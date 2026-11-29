//! The single-executable Windows launcher and its game worker.

mod window;

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::windows::fs::MetadataExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, ensure};
use serde::{Deserialize, Serialize};
use victory_hle::streamline::Mode;
use windows::{
    Win32::{
        Foundation::HANDLE,
        Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT,
        System::{
            Console::{ATTACH_PARENT_PROCESS, AttachConsole},
            JobObjects::{
                AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob,
                JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JobObjectBasicAccountingInformation,
                OpenJobObjectW, QueryInformationJobObject,
            },
            SystemServices::{JOB_OBJECT_ASSIGN_PROCESS, JOB_OBJECT_QUERY},
            Threading::{CREATE_NO_WINDOW, GetCurrentProcess},
        },
    },
    core::w,
};

use crate::play;

const PROFILE: &str = include_str!("../../../scripts/wtf-series-s-dlss.txt");
const GAME_JOB: windows::core::PCWSTR = w!("Local\\WelcomeToFlorida.Game");
const GAME_WORKER: &str = "WTF_LAUNCHER_GAME_JOB";
const STREAMLINE_BIN: &str = r"Streamline\bin\x64";
const DLSS_DLLS: &[&str] = &[
    "sl.interposer.dll",
    "sl.common.dll",
    "sl.dlss.dll",
    "nvngx_dlss.dll",
];
const LAUNCHER_LOG: &str = "launcher.log";
const DOWNLOAD_LOG: &str = "streamline-download.log";
const STDOUT_LOG: &str = "game-stdout.log";
const STDERR_LOG: &str = "game-stderr.log";
const CRASH_LOG: &str = "crashes.log";
const STREAMLINE_LOG: &str = "sl.log";
const LOG_NAMES: &[&str] = &[
    LAUNCHER_LOG,
    DOWNLOAD_LOG,
    STDOUT_LOG,
    STDERR_LOG,
    CRASH_LOG,
    STREAMLINE_LOG,
];

pub fn launch() -> Result<()> {
    if let Err(error) = Paths::discover().and_then(window::run) {
        window::show_error(None, &format!("启动器无法打开。\r\n\r\n{error:#}"));
        return Err(error);
    }
    Ok(())
}

pub fn attach_cli_console() {
    if std::env::var_os(GAME_WORKER).is_none() {
        // SAFETY: attaching to the parent is optional; redirected handles are inherited.
        let _ = unsafe { AttachConsole(ATTACH_PARENT_PROCESS) };
    }
}

pub fn join_game_job() -> Result<()> {
    if std::env::var_os(GAME_WORKER).is_none() {
        return Ok(());
    }
    // SAFETY: the named job is held open by the supervisor, or by the game during a relaunch.
    unsafe {
        let handle = OpenJobObjectW(
            JOB_OBJECT_ASSIGN_PROCESS | JOB_OBJECT_QUERY,
            false,
            GAME_JOB,
        )
        .context("opening the launcher game job")?;
        let _owned = OwnedHandle::from_raw_handle(handle.0);
        let process = GetCurrentProcess();
        let mut member = windows::core::BOOL(0);
        IsProcessInJob(process, Some(handle), &mut member)?;
        if !member.as_bool() {
            AssignProcessToJobObject(handle, process).context("tracking the game process")?;
        }
    }
    Ok(())
}

#[derive(Clone)]
struct Paths {
    program: PathBuf,
    local: PathBuf,
}

impl Paths {
    fn discover() -> Result<Self> {
        Ok(Self {
            program: std::env::current_exe().context("无法取得启动器路径")?,
            local: std::env::var_os("LOCALAPPDATA")
                .filter(|path| !path.is_empty())
                .map(PathBuf::from)
                .context("无法找到当前用户的 LOCALAPPDATA 目录")?,
        })
    }

    fn root(&self) -> PathBuf {
        self.local.join("WelcomeToFlorida")
    }

    fn logs(&self) -> PathBuf {
        self.root().join("logs")
    }

    fn defaults(&self) -> Settings {
        Settings {
            game_dir: self.program.parent().map(Path::to_owned),
            data_dir: Some(self.local.join(r"WTFVI\Data")),
            cache_dir: Some(self.root().join(r"nvidia\cache")),
            ..Settings::default()
        }
    }

    fn sdk(&self) -> PathBuf {
        self.root().join(r"nvidia\sdk")
    }

    fn config(&self) -> PathBuf {
        self.root().join("launcher.toml")
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum DlssMode {
    #[default]
    Quality,
    Performance,
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
struct Settings {
    game_dir: Option<PathBuf>,
    data_dir: Option<PathBuf>,
    cache_dir: Option<PathBuf>,
    streamline_dir: Option<PathBuf>,
    fidelityfx: bool,
    dlss_mode: DlssMode,
}

impl Settings {
    fn load(paths: &Paths) -> Result<Self> {
        match fs::read_to_string(paths.config()) {
            Ok(text) => toml::from_str(&text).context("无法读取启动器配置"),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error).context("无法打开启动器配置"),
        }
    }

    fn save(&self, paths: &Paths) -> Result<()> {
        fs::create_dir_all(paths.root())?;
        let mut file = tempfile::NamedTempFile::new_in(paths.root())?;
        file.write_all(toml::to_string_pretty(self)?.as_bytes())?;
        file.persist(paths.config()).context("无法保存启动器配置")?;
        Ok(())
    }

    fn resolved(&self, paths: &Paths) -> Self {
        let defaults = paths.defaults();
        Self {
            game_dir: self.game_dir.clone().or(defaults.game_dir),
            data_dir: self.data_dir.clone().or(defaults.data_dir),
            cache_dir: self.cache_dir.clone().or(defaults.cache_dir),
            ..self.clone()
        }
    }

    fn upscaler_label(&self) -> &'static str {
        match (self.fidelityfx, self.dlss_mode) {
            (true, _) => "FidelityFX Quality",
            (false, DlssMode::Quality) => "DLSS Quality",
            (false, DlssMode::Performance) => "DLSS Performance",
        }
    }

    fn launch_profile(&self) -> BTreeMap<&'static str, &'static str> {
        let mut profile: BTreeMap<_, _> = PROFILE
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.split_once('='))
            .collect();
        let mode = match (self.fidelityfx, self.dlss_mode) {
            (true, _) => {
                profile.extend([
                    ("VICTORY_DLSS", "0"),
                    ("VICTORY_STREAMLINE_PRESENT", "0"),
                    ("VICTORY_FSR_PATH", "1"),
                ]);
                Mode::Quality
            }
            (false, DlssMode::Quality) => Mode::Quality,
            (false, DlssMode::Performance) => Mode::Performance,
        };
        profile.insert("VICTORY_DLSS_MODE", mode.name());
        profile
    }
}

fn now() -> String {
    play::stamp(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
    )
}

fn start_game(paths: &Paths, settings: &Settings, show: impl Fn(&str)) -> Result<()> {
    let logs = paths.logs();
    fs::create_dir_all(&logs)?;
    let session = tempfile::Builder::new()
        .prefix(&format!("run-{}-", now()))
        .tempdir_in(&logs)?
        .keep();
    let mut log = File::create(session.join(LAUNCHER_LOG))?;
    let result = run_game(paths, settings, &session, &mut log, show);
    if let Err(error) = &result {
        let _ = writeln!(log, "{} UTC  {error:#}", now());
    }
    result
}

fn run_game(
    paths: &Paths,
    settings: &Settings,
    session: &Path,
    log: &mut File,
    show: impl Fn(&str),
) -> Result<()> {
    writeln!(
        log,
        "{} UTC  WelcomeToFlorida {}",
        now(),
        env!("CARGO_PKG_VERSION")
    )?;
    let settings = settings.resolved(paths);
    let profile = settings.launch_profile();
    writeln!(log, "超分辨率 = {}", settings.upscaler_label())?;
    let game = settings
        .game_dir
        .context("无法判断游戏目录")?
        .join(play::GAME);
    let data = settings.data_dir.context("无法判断存档目录")?;
    let cache = settings.cache_dir.context("无法判断缓存目录")?;
    writeln!(
        log,
        "游戏程序 = {}\n存档目录 = {}\n缓存目录 = {}",
        game.display(),
        data.display(),
        cache.display()
    )?;
    ensure!(
        game.is_absolute() && game.is_file(),
        "找不到 {}。请在配置中选择完整的游戏目录。",
        game.display()
    );
    ensure!(
        data.is_absolute() && cache.is_absolute(),
        "存档和缓存目录需要使用完整路径。"
    );
    victory_core::ensure_outside_repo(&data)?;
    victory_core::ensure_outside_repo(&cache)?;
    fs::create_dir_all(&data).context("无法创建存档目录")?;
    fs::create_dir_all(&cache).context("无法创建缓存目录")?;
    let real_data = fs::canonicalize(&data)?.to_string_lossy().to_lowercase();
    let real_cache = fs::canonicalize(&cache)?.to_string_lossy().to_lowercase();
    ensure!(
        !Path::new(&real_data).starts_with(&real_cache)
            && !Path::new(&real_cache).starts_with(&real_data),
        "存档和缓存需要使用互相独立的目录。"
    );

    let mut command = Command::new(&paths.program);
    command
        .args(["run"])
        .arg(&game)
        .args(["--console", "series-s", "--execute"])
        .current_dir(session)
        .creation_flags(CREATE_NO_WINDOW.0)
        .stdin(Stdio::null())
        .stdout(append_log(session.join(STDOUT_LOG))?)
        .stderr(append_log(session.join(STDERR_LOG))?);

    for (name, _) in std::env::vars_os() {
        if let Some(upper) = name.to_str().map(str::to_ascii_uppercase)
            && (upper.starts_with("VICTORY_")
                || upper.starts_with("KELVAROQ_")
                || upper == "RUST_LOG")
        {
            command.env_remove(name);
        }
    }
    for (name, value) in &profile {
        writeln!(log, "{name}={value}")?;
    }
    command
        .envs(profile)
        .env(GAME_WORKER, "1")
        .env("NO_COLOR", "1")
        .env(
            "VICTORY_GAME_DIR",
            game.parent().context("游戏程序缺少上级目录")?,
        )
        .env("VICTORY_DATA_DIR", data)
        .env("VICTORY_CACHE_DIR", cache)
        .env("VICTORY_CRASH_LOG", session.join(CRASH_LOG));

    // SAFETY: ownership of the job handle is transferred to OwnedHandle.
    let job = unsafe { OwnedHandle::from_raw_handle(CreateJobObjectW(None, GAME_JOB)?.0) };
    ensure!(
        active_processes(&job)? == 0,
        "已有游戏实例正在运行。请从游戏窗口退出后再试。"
    );

    if !settings.fidelityfx {
        let streamline = streamline_dir(paths, settings.streamline_dir.as_deref(), session, &show)?;
        command
            .env("VICTORY_STREAMLINE_DIR", &streamline)
            .env("VICTORY_STREAMLINE_LOG", session)
            .env("VICTORY_STREAMLINE_LOG_VERBOSE", "0");
        writeln!(log, "Streamline = {}", streamline.display())?;
    }

    let mut game = command.spawn().context("无法启动游戏引擎")?;
    show("游戏进程已启动。首次运行需要建立着色器缓存，进度可在日志目录查看。");
    let _ = writeln!(log, "{} UTC  游戏进程 PID {}", now(), game.id());
    let status = game.wait().context("无法查询游戏退出状态")?;
    // The title can replace its own process. The replacement inherits the job and logs.
    while active_processes(&job)? > 0 {
        thread::sleep(Duration::from_millis(250));
    }
    writeln!(log, "{} UTC  游戏进程 {status}", now())?;
    ensure!(
        status.success() && !session.join(CRASH_LOG).is_file(),
        "游戏异常退出（{status}）。可导出日志 ZIP 供诊断。"
    );
    Ok(())
}

fn active_processes(job: &OwnedHandle) -> Result<u32> {
    let mut info = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
    // SAFETY: info is a writable accounting structure of the indicated size.
    unsafe {
        QueryInformationJobObject(
            Some(HANDLE(job.as_raw_handle())),
            JobObjectBasicAccountingInformation,
            (&mut info as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
            size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
            None,
        )?;
    }
    Ok(info.ActiveProcesses)
}

fn append_log(path: PathBuf) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

fn streamline_dir(
    paths: &Paths,
    chosen: Option<&Path>,
    session: &Path,
    show: &impl Fn(&str),
) -> Result<PathBuf> {
    let complete = |dir: &Path| DLSS_DLLS.iter().all(|dll| dir.join(dll).is_file());
    if let Some(dir) = chosen {
        ensure!(
            complete(dir),
            "Streamline 目录缺少 DLSS 文件。请选择包含 {} 的目录。",
            DLSS_DLLS.join("、")
        );
        return Ok(dir.to_owned());
    }
    let target = paths.sdk();
    let bin = target.join(STREAMLINE_BIN);
    let existing = std::env::var_os("VICTORY_STREAMLINE_DIR").map(PathBuf::from);
    let shared = paths.local.join(r"victory\nvidia-sdk").join(STREAMLINE_BIN);
    if let Some(dir) = existing
        .into_iter()
        .chain([bin.clone(), shared])
        .find(|dir| dir.is_absolute() && complete(dir))
    {
        return Ok(dir);
    }
    show("正在从 NVIDIA 下载 Streamline 和 DLSS。首次启动需要联网。");
    let log = append_log(session.join(DOWNLOAD_LOG))?;
    play::fetch(&target, Some(&log))
        .context("NVIDIA 组件下载失败。请查看日志后重试，或在配置中选择已有目录。")?;
    ensure!(
        complete(&bin),
        "下载结束后仍缺少 DLSS 文件。请查看下载日志。"
    );
    Ok(bin)
}

fn export_logs(logs: &Path, destination: &Path) -> Result<usize> {
    ensure!(
        destination
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("zip")),
        "请将诊断日志保存为 .zip 文件。"
    );
    let entries = fs::read_dir(logs).context("还没有可导出的启动日志")?;
    let mut sessions = Vec::new();
    for entry in entries {
        let entry = entry?;
        if entry.file_name().to_string_lossy().starts_with("run-") {
            let metadata = fs::symlink_metadata(entry.path())?;
            if metadata.is_dir() && metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0
            {
                sessions.push(entry.path());
            }
        }
    }
    sessions.sort();
    let mut files = Vec::new();
    for session in sessions {
        for name in LOG_NAMES {
            let path = session.join(name);
            match fs::symlink_metadata(&path) {
                Ok(metadata)
                    if metadata.is_file()
                        && metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0
                        && metadata.len() > 0 =>
                {
                    files.push(path)
                }
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(error).with_context(|| format!("无法读取 {}", path.display()));
                }
            }
        }
    }
    ensure!(
        !files.is_empty(),
        "还没有可导出的启动日志。请先启动一次游戏。"
    );
    let directory = destination
        .parent()
        .ok_or_else(|| anyhow!("请选择用于保存 ZIP 的目录"))?;
    victory_core::ensure_outside_repo(destination)?;
    let mut temp =
        tempfile::NamedTempFile::new_in(directory).context("无法在所选目录中写入 ZIP")?;
    let mut archive = zip::ZipWriter::new(temp.as_file_mut());
    for path in &files {
        let name = path
            .strip_prefix(logs)?
            .to_string_lossy()
            .replace('\\', "/");
        let file = File::open(path).with_context(|| format!("无法打开 {}", path.display()))?;
        let length = file.metadata()?.len();
        archive.start_file(
            name,
            zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated)
                .large_file(length >= u64::from(u32::MAX)),
        )?;
        // Snapshot the available portion even while the game is writing to it.
        io::copy(&mut io::Read::take(file, length), &mut archive)?;
    }
    archive.finish()?;
    temp.persist(destination).context("无法保存日志 ZIP")?;
    Ok(files.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn defaults_and_saved_settings_use_the_right_directories() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let paths = Paths {
            program: fixture.path().join(r"游戏 目录\WelcomeToFlorida.exe"),
            local: fixture.path().join("本地 数据"),
        };
        let defaults = Settings::load(&paths)?.resolved(&paths);
        assert_eq!(defaults.game_dir.as_deref(), paths.program.parent());
        assert_eq!(defaults.data_dir, Some(paths.local.join(r"WTFVI\Data")));
        assert_eq!(defaults.cache_dir, Some(paths.root().join(r"nvidia\cache")));
        assert!(!defaults.fidelityfx);
        assert_eq!(defaults.dlss_mode, DlssMode::Quality);

        let custom = fixture.path().join("隔离 存档");
        fs::create_dir(&custom)?;
        fs::write(custom.join("save"), b"existing save")?;
        Settings {
            data_dir: Some(custom.clone()),
            dlss_mode: DlssMode::Performance,
            ..Settings::default()
        }
        .save(&paths)?;
        let config = Settings::load(&paths)?.resolved(&paths);
        assert_eq!(config.data_dir.as_deref(), Some(custom.as_path()));
        assert!(!config.fidelityfx);
        assert_eq!(config.dlss_mode, DlssMode::Performance);
        assert_eq!(fs::read(custom.join("save"))?, b"existing save");
        Ok(())
    }

    #[test]
    fn dlss_performance_changes_only_the_dlss_mode() {
        let mut expected = Settings::default().launch_profile();
        assert_eq!(
            expected.insert("VICTORY_DLSS_MODE", "performance"),
            Some("quality"),
        );
        let settings = Settings {
            dlss_mode: DlssMode::Performance,
            ..Settings::default()
        };
        assert_eq!(settings.launch_profile(), expected);
    }

    #[test]
    fn fidelityfx_keeps_quality_and_loads_old_configs() -> Result<()> {
        let mut settings: Settings = toml::from_str("fidelityfx = true")?;
        assert!(settings.fidelityfx);
        assert_eq!(settings.dlss_mode, DlssMode::Quality);
        settings.dlss_mode = DlssMode::Performance;

        let profile = settings.launch_profile();
        assert_eq!(profile["VICTORY_DLSS"], "0");
        assert_eq!(profile["VICTORY_DLSS_MODE"], "quality");
        assert_eq!(profile["VICTORY_STREAMLINE_PRESENT"], "0");
        assert_eq!(profile["VICTORY_FSR_PATH"], "1");
        Ok(())
    }

    #[test]
    fn diagnostics_zip_contains_only_session_logs() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let paths = Paths {
            program: fixture.path().join(r"游戏 目录\WelcomeToFlorida.exe"),
            local: fixture.path().join("本地 数据"),
        };
        let error = start_game(&paths, &Settings::default(), |_| {}).unwrap_err();
        ensure!(error.to_string().contains(play::GAME));
        assert!(!paths.local.join(r"WTFVI\Data").exists());
        let logs = paths.logs();
        let session = fs::read_dir(&logs)?
            .next()
            .context("missing run folder")??;
        let session = session.path();
        for file in [
            "saves.txt",
            "dump.dmp",
            "shot.png",
            "cache.bin",
            "player.dll",
        ] {
            fs::write(session.join(file), b"excluded")?;
        }
        fs::write(session.join(STDERR_LOG), "渲染器输出\n")?;
        fs::write(session.join(CRASH_LOG), "崩溃日志\n")?;
        fs::write(session.join(STREAMLINE_LOG), "Streamline log\n")?;
        fs::write(logs.join("unrelated.log"), b"excluded")?;
        let destination = fixture.path().join("日志 导出.zip");
        assert_eq!(export_logs(&logs, &destination)?, 4);
        let mut zip = zip::ZipArchive::new(File::open(destination)?)?;
        assert_eq!(zip.len(), 4);
        let prefix = session
            .file_name()
            .context("missing run name")?
            .to_string_lossy();
        let mut message = String::new();
        zip.by_name(&format!("{prefix}/{LAUNCHER_LOG}"))?
            .read_to_string(&mut message)?;
        assert!(message.contains(play::GAME));
        assert!(message.contains("找不到"));
        let mut message = String::new();
        zip.by_name(&format!("{prefix}/{STDERR_LOG}"))?
            .read_to_string(&mut message)?;
        assert_eq!(message, "渲染器输出\n");
        for name in [CRASH_LOG, STREAMLINE_LOG] {
            assert_eq!(
                zip.by_name(&format!("{prefix}/{name}"))?.compression(),
                zip::CompressionMethod::Deflated
            );
        }
        Ok(())
    }
}
