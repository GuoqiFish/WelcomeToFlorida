//! The single-executable Windows launcher and its game worker.

mod maintenance;
mod window;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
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
const MENU_RESTART_REQUEST: &str = "menu-restart.request";
const STREAMLINE_BIN: &str = r"Streamline\bin\x64";
const DLSS_DLLS: &[&str] = &[
    "sl.interposer.dll",
    "sl.common.dll",
    "sl.dlss.dll",
    "nvngx_dlss.dll",
];
const FRAME_GENERATION_DLLS: &[&str] = &[
    "sl.dlss_g.dll",
    "sl.reflex.dll",
    "sl.pcl.dll",
    "nvngx_dlssg.dll",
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
    let result = Paths::discover().and_then(window::run);
    if let Err(error) = &result {
        window::show_fatal_error(&format!("启动器无法继续运行。\r\n\r\n{error:#}"));
    }
    result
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

    fn imported_sdk(&self) -> PathBuf {
        self.root().join(r"nvidia\imported-sdk\2.14.16")
    }

    fn config(&self) -> PathBuf {
        self.root().join("launcher.toml")
    }

    fn menu_file(&self) -> PathBuf {
        self.root().join("victory-settings.txt")
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum DlssMode {
    #[default]
    Quality,
    Performance,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
enum FrameGeneration {
    #[default]
    #[serde(rename = "off")]
    Off,
    #[serde(rename = "2x")]
    X2,
    #[serde(rename = "3x")]
    X3,
    #[serde(rename = "4x")]
    X4,
    #[serde(rename = "5x")]
    X5,
    #[serde(rename = "6x")]
    X6,
}

impl FrameGeneration {
    const OPTIONS: [Self; 6] = [Self::Off, Self::X2, Self::X3, Self::X4, Self::X5, Self::X6];

    fn multiplier(self) -> Option<&'static str> {
        match self {
            Self::Off => None,
            Self::X2 => Some("2"),
            Self::X3 => Some("3"),
            Self::X4 => Some("4"),
            Self::X5 => Some("5"),
            Self::X6 => Some("6"),
        }
    }

    fn label(self) -> String {
        self.multiplier().map_or_else(|| "关闭".to_owned(), |times| format!("{times}×"))
    }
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
    frame_generation: FrameGeneration,
}

impl Settings {
    fn load(paths: &Paths) -> Result<Self> {
        let path = paths.config();
        match fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text)
                .with_context(|| format!("解析配置文件 {}", path.display()))
                .context("配置格式无效。当前使用默认配置。"),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error)
                .with_context(|| format!("读取配置文件 {}", path.display()))
                .context("无法读取配置。当前使用默认配置。"),
        }
    }

    fn save(&self, paths: &Paths) -> Result<()> {
        let path = paths.config();
        let root = paths.root();
        fs::create_dir_all(&root).with_context(|| format!("创建配置目录 {}", root.display()))?;
        let mut file = tempfile::NamedTempFile::new_in(&root)
            .with_context(|| format!("在 {} 创建临时配置文件", root.display()))?;
        let text = toml::to_string_pretty(self).context("生成启动器配置 TOML")?;
        file.write_all(text.as_bytes())
            .with_context(|| format!("写入临时配置文件 {}", file.path().display()))?;
        file.persist(&path)
            .with_context(|| format!("写入配置文件 {}", path.display()))?;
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

    fn game_executable(&self) -> Result<PathBuf> {
        let game = self
            .game_dir
            .as_ref()
            .context("无法判断游戏目录。")?
            .join(play::GAME);
        ensure!(
            game.is_absolute(),
            "游戏目录需要使用完整路径。\n游戏程序路径 {}",
            game.display()
        );
        let metadata = fs::metadata(&game).map_err(|error| {
            let summary = if error.kind() == io::ErrorKind::NotFound {
                "未找到游戏。请在「配置」中选择游戏目录。"
            } else {
                "无法读取游戏程序。请检查游戏目录。"
            };
            anyhow::Error::from(error)
                .context(format!("游戏程序路径 {}", game.display()))
                .context(summary)
        })?;
        ensure!(
            metadata.is_file(),
            "游戏程序路径应指向文件。\n当前路径 {}",
            game.display()
        );
        Ok(game)
    }

    fn upscaler_label(&self) -> &'static str {
        match (self.fidelityfx, self.dlss_mode) {
            (true, _) => "FidelityFX Quality",
            (false, DlssMode::Quality) => "DLSS Quality",
            (false, DlssMode::Performance) => "DLSS Performance",
        }
    }

    fn frame_generation(&self) -> FrameGeneration {
        if self.fidelityfx {
            FrameGeneration::Off
        } else {
            self.frame_generation
        }
    }

    fn launch_profile(&self) -> BTreeMap<&'static str, &'static str> {
        let mut profile: BTreeMap<_, _> = PROFILE
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.split_once('='))
            .collect();
        // Match the Series S route tested at 720p → 1080p on an 8 GB NVIDIA GPU.
        // Keep the sampler order identical when preparing and opening its PSO cache.
        profile.extend([
            ("VICTORY_SAMPLER_ORDER", "1"),
            ("VICTORY_CARD_AWAKE", "0"),
            ("VICTORY_CARD_ACCOUNTING", "1"),
            ("VICTORY_CARD_ROOM_FOR_TARGETS_MB", "2048"),
            ("VICTORY_ASK_ONCE_GAP_KB", "8192"),
            ("VICTORY_PIPELINE_WORKERS", "8"),
            ("VICTORY_FULLSCREEN", "1"),
            ("VICTORY_FULLSCREEN_RES", "1920x1080"),
        ]);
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
        if let Some(times) = self.frame_generation().multiplier() {
            profile.extend([
                ("VICTORY_FRAMEGEN", "1"),
                ("VICTORY_FRAMEGEN_X", times),
                ("VICTORY_TEXTURE_ROOM_PERCENT", "80"),
            ]);
        }
        profile
    }
}

fn menu_overrides(path: &Path, profile: &mut BTreeMap<String, String>) -> Result<()> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(error).with_context(|| format!("读取 F1 设置文件 {}", path.display()));
        }
    };
    for (name, value) in play::parse_menu(&text) {
        if name == "VICTORY_MENU_FPS" {
            if let Ok(fps @ (30 | 60 | 120 | 1000)) = value.parse::<u32>() {
                let interval = (1_000_000 + fps / 2) / fps;
                profile.insert("VICTORY_FRAME_INTERVAL_US".to_owned(), interval.to_string());
                profile.insert(name, value);
            }
        } else if victory_hle::is_menu_renderer_setting(&name, &value) {
            if value.is_empty() {
                profile.remove(&name);
            } else {
                profile.insert(name, value);
            }
        }
    }
    Ok(())
}

fn now() -> String {
    play::stamp(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
    )
}

#[derive(Debug)]
struct ErrorReport {
    summary: String,
    details: String,
}

impl From<anyhow::Error> for ErrorReport {
    fn from(error: anyhow::Error) -> Self {
        let summary = error.to_string();
        let summary = summary.lines().next().unwrap_or("操作失败。").to_owned();
        let details = error
            .chain()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n\n");
        Self { summary, details }
    }
}

impl ErrorReport {
    fn with_session(mut self, session: &Path) -> Self {
        for name in [
            CRASH_LOG,
            STDERR_LOG,
            DOWNLOAD_LOG,
            STREAMLINE_LOG,
            STDOUT_LOG,
        ] {
            match log_tail(&session.join(name)) {
                Ok(Some(text)) => {
                    let _ = write!(self.details, "\n\n{name}\n{text}");
                }
                Ok(None) => {}
                Err(error) => {
                    let _ = write!(self.details, "\n\n无法读取 {name}\n{error}");
                }
            }
        }
        let _ = write!(
            self.details,
            "\n\n本次运行的日志目录\n{}",
            session.display()
        );
        self
    }
}

fn log_tail(path: &Path) -> io::Result<Option<String>> {
    const LIMIT: u64 = 8 * 1024;

    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let start = file.metadata()?.len().saturating_sub(LIMIT);
    file.seek(SeekFrom::Start(start))?;
    let mut bytes = Vec::new();
    file.take(LIMIT).read_to_end(&mut bytes)?;
    let bytes = if start > 0 {
        bytes
            .iter()
            .position(|&byte| byte == b'\n')
            .map_or(bytes.as_slice(), |line_end| &bytes[line_end + 1..])
    } else {
        bytes.as_slice()
    };
    let text = String::from_utf8_lossy(bytes);
    let text = text.trim_start_matches('\u{feff}').trim();
    if text.is_empty() {
        return Ok(None);
    }
    if start > 0 {
        Ok(Some(format!("（显示日志末尾，完整内容可导出）\n{text}")))
    } else {
        Ok(Some(text.to_owned()))
    }
}

#[derive(Clone, Copy)]
enum LaunchUpdate {
    RestartingFromMenu,
    PreparingNvidiaDownload,
    NvidiaDownload(play::DownloadProgress),
    UsingInstalledNvidia,
    VerifyingNvidia,
    UsingFidelityFx,
    StartingGame,
    GameStarted,
}

fn start_game(
    paths: &Paths,
    settings: &Settings,
    report_progress: impl Fn(LaunchUpdate),
) -> Result<(), ErrorReport> {
    let mut settings = settings.clone();
    while start_game_session(paths, &settings, &report_progress)? {
        report_progress(LaunchUpdate::RestartingFromMenu);
        settings = Settings::load(paths)?;
    }
    Ok(())
}

fn start_game_session(
    paths: &Paths,
    settings: &Settings,
    report_progress: impl Fn(LaunchUpdate),
) -> Result<bool, ErrorReport> {
    let logs = paths.logs();
    fs::create_dir_all(&logs)
        .with_context(|| format!("创建目录 {}", logs.display()))
        .context("无法创建启动日志目录。")?;
    let session = tempfile::Builder::new()
        .prefix(&format!("run-{}-", now()))
        .tempdir_in(&logs)
        .with_context(|| format!("在 {} 创建会话目录", logs.display()))
        .context("无法创建本次启动的日志目录。")?
        .keep();
    let log = session.join(LAUNCHER_LOG);
    File::create(&log)
        .with_context(|| format!("创建文件 {}", log.display()))
        .context("无法创建启动日志。")
        .and_then(|mut log| {
            let result = run_game(paths, settings, &session, &mut log, report_progress);
            if let Err(error) = &result {
                let _ = writeln!(log, "{} UTC  {error:#}", now());
            }
            result
        })
        .map_err(|error| ErrorReport::from(error).with_session(&session))
}

fn run_game(
    paths: &Paths,
    settings: &Settings,
    session: &Path,
    log: &mut File,
    report_progress: impl Fn(LaunchUpdate),
) -> Result<bool> {
    writeln!(
        log,
        "{} UTC  WelcomeToFlorida {}",
        now(),
        env!("CARGO_PKG_VERSION")
    )
    .context("无法写入启动日志。")?;
    let settings = settings.resolved(paths);
    let menu_file = paths.menu_file();
    let restart_request = session.join(MENU_RESTART_REQUEST);
    let mut profile: BTreeMap<_, _> = settings
        .launch_profile()
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value.to_owned()))
        .collect();
    profile.extend([
        ("VICTORY_FPS_LINE".to_owned(), "1".to_owned()),
        ("VICTORY_PANEL".to_owned(), "0".to_owned()),
        ("VICTORY_MENU_FPS".to_owned(), "30".to_owned()),
    ]);
    let upscaler = settings.upscaler_label();
    let frame_generation = settings.frame_generation();
    writeln!(log, "超分辨率 = {upscaler}").context("无法写入启动日志。")?;
    writeln!(log, "帧生成请求 = {}", frame_generation.label()).context("无法写入启动日志。")?;
    writeln!(log, "F1 设置文件 = {}", menu_file.display()).context("无法写入启动日志。")?;
    if let Err(error) = menu_overrides(&menu_file, &mut profile) {
        writeln!(log, "无法读取 F1 设置，使用启动器预设。{error:#}")
            .context("无法写入启动日志。")?;
    }
    let game = settings.game_executable()?;
    let data = settings.data_dir.as_deref().context("无法判断存档目录。")?;
    let cache = settings
        .cache_dir
        .as_deref()
        .context("无法判断缓存目录。")?;
    writeln!(
        log,
        "游戏程序 = {}\n存档目录 = {}\n缓存目录 = {}",
        game.display(),
        data.display(),
        cache.display()
    )
    .context("无法写入启动日志。")?;
    ensure!(
        data.is_absolute() && cache.is_absolute(),
        "存档和缓存目录需要使用完整路径。\n存档目录 {}\n缓存目录 {}",
        data.display(),
        cache.display()
    );
    victory_core::ensure_outside_repo(data).context("无法使用所选存档目录。")?;
    victory_core::ensure_outside_repo(cache).context("无法使用所选缓存目录。")?;
    fs::create_dir_all(data)
        .with_context(|| format!("创建目录 {}", data.display()))
        .context("无法创建存档目录。")?;
    fs::create_dir_all(cache)
        .with_context(|| format!("创建目录 {}", cache.display()))
        .context("无法创建缓存目录。")?;
    let real_data = fs::canonicalize(data)
        .with_context(|| format!("解析目录 {}", data.display()))
        .context("无法访问存档目录。")?;
    let real_cache = fs::canonicalize(cache)
        .with_context(|| format!("解析目录 {}", cache.display()))
        .context("无法访问缓存目录。")?;
    let compare_data = real_data.to_string_lossy().to_lowercase();
    let compare_cache = real_cache.to_string_lossy().to_lowercase();
    ensure!(
        !Path::new(&compare_data).starts_with(&compare_cache)
            && !Path::new(&compare_cache).starts_with(&compare_data),
        "存档和缓存需要使用互相独立的目录。\n存档目录 {}\n缓存目录 {}",
        real_data.display(),
        real_cache.display()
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
        writeln!(log, "{name}={value}").context("无法写入启动日志。")?;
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
        .env("VICTORY_MENU_FILE", &menu_file)
        .env("VICTORY_MENU_RESTART_FILE", &restart_request)
        .env("VICTORY_CRASH_LOG", session.join(CRASH_LOG));

    let job = idle_game_job()?;

    if settings.fidelityfx {
        report_progress(LaunchUpdate::UsingFidelityFx);
    } else {
        let streamline = streamline_dir(
            paths,
            settings.streamline_dir.as_deref(),
            frame_generation != FrameGeneration::Off,
            session,
            &report_progress,
        )?;
        command
            .env("VICTORY_STREAMLINE_DIR", &streamline)
            .env("VICTORY_STREAMLINE_LOG", session)
            .env("VICTORY_STREAMLINE_LOG_VERBOSE", "0");
        writeln!(log, "Streamline = {}", streamline.display()).context("无法写入启动日志。")?;
    }

    report_progress(LaunchUpdate::StartingGame);
    let mut child = command
        .spawn()
        .with_context(|| {
            format!(
                "启动 {}，游戏程序 {}",
                paths.program.display(),
                game.display()
            )
        })
        .context("无法启动游戏进程。")?;
    report_progress(LaunchUpdate::GameStarted);
    let pid = child.id();
    let _ = writeln!(log, "{} UTC  游戏进程 PID {pid}", now());
    let status = child
        .wait()
        .with_context(|| format!("等待游戏进程 PID {pid} 退出"))
        .context("无法查询游戏退出状态。")?;
    // The title can replace its own process. The replacement inherits the job and logs.
    while active_processes(&job).context("无法检查游戏是否已退出。")? > 0 {
        thread::sleep(Duration::from_millis(250));
    }
    let crash = session.join(CRASH_LOG).is_file();
    let result = if status.success() && !crash {
        Ok(())
    } else {
        let code = status.code().map_or_else(
            || status.to_string(),
            |code| format!("0x{:08X}", code as u32),
        );
        Err(anyhow!(
            "游戏异常退出。\n游戏程序 {}\n超分辨率 {upscaler}\n初始游戏进程 PID {pid}\n退出代码 {code}{}",
            game.display(),
            if crash {
                "\n本次运行生成了崩溃日志。"
            } else {
                ""
            }
        ))
    };
    let log_result =
        writeln!(log, "{} UTC  游戏进程 {status}", now()).context("无法写入启动日志。");
    result.and(log_result)?;
    if restart_request
        .try_exists()
        .context("无法检查 F1 重启请求。")?
    {
        fs::remove_file(&restart_request).context("无法清理已处理的 F1 重启请求。")?;
        writeln!(log, "{} UTC  F1 菜单请求重启游戏", now())
            .context("无法写入启动日志。")?;
        return Ok(true);
    }
    Ok(false)
}

fn idle_game_job() -> Result<OwnedHandle> {
    // SAFETY: ownership of the job handle is transferred to OwnedHandle.
    let job = unsafe {
        let handle = CreateJobObjectW(None, GAME_JOB).context("无法创建游戏进程跟踪对象。")?;
        OwnedHandle::from_raw_handle(handle.0)
    };
    let active = active_processes(&job).context("无法检查现有游戏进程。")?;
    ensure!(
        active == 0,
        "已有游戏实例正在运行。请从游戏窗口退出后再试。\n同一实例正在运行的进程数 {active}"
    );
    Ok(job)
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

fn append_log(path: PathBuf) -> Result<File> {
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .with_context(|| format!("打开日志文件 {}", path.display()))
        .context("无法写入启动日志。")
}

fn streamline_dir(
    paths: &Paths,
    chosen: Option<&Path>,
    frame_generation: bool,
    session: &Path,
    report_progress: &impl Fn(LaunchUpdate),
) -> Result<PathBuf> {
    let complete = |dir: &Path| nvidia_dlls(frame_generation).all(|dll| dir.join(dll).is_file());
    if let Some(dir) = chosen {
        report_progress(LaunchUpdate::UsingInstalledNvidia);
        let summary = if frame_generation {
            "所选 Streamline 目录缺少帧生成所需的 NVIDIA 组件。"
        } else {
            "所选 Streamline 目录的 DLSS 文件不可用。"
        };
        check_streamline(dir, frame_generation).context(summary)?;
        return Ok(dir.to_owned());
    }
    let target = paths.sdk();
    let bin = target.join(STREAMLINE_BIN);
    let existing = std::env::var_os("VICTORY_STREAMLINE_DIR").map(PathBuf::from);
    let imported = paths.imported_sdk().join(r"bin\x64");
    let shared = paths.local.join(r"victory\nvidia-sdk").join(STREAMLINE_BIN);
    if let Some(dir) = existing
        .into_iter()
        .chain([imported, bin.clone(), shared])
        .find(|dir| dir.is_absolute() && complete(dir))
    {
        report_progress(LaunchUpdate::UsingInstalledNvidia);
        return Ok(dir);
    }
    report_progress(LaunchUpdate::PreparingNvidiaDownload);
    let log = append_log(session.join(DOWNLOAD_LOG))?;
    let on_progress = |update| report_progress(LaunchUpdate::NvidiaDownload(update));
    play::fetch(
        &target,
        !frame_generation,
        Some(play::FetchOutput {
            log: &log,
            on_progress: &on_progress,
        }),
    )
    .context("无法安装 NVIDIA 组件。")?;
    report_progress(LaunchUpdate::VerifyingNvidia);
    check_streamline(&bin, frame_generation).context("下载结束后所需的 NVIDIA 组件仍不可用。")?;
    Ok(bin)
}

fn nvidia_dlls(frame_generation: bool) -> impl Iterator<Item = &'static str> {
    let additional = if frame_generation { FRAME_GENERATION_DLLS } else { &[] };
    DLSS_DLLS.iter().chain(additional).copied()
}

fn check_streamline(dir: &Path, frame_generation: bool) -> Result<()> {
    let failures: Vec<_> = nvidia_dlls(frame_generation)
        .filter_map(|dll| match fs::metadata(dir.join(dll)) {
            Ok(metadata) if metadata.is_file() => None,
            Ok(_) => Some(format!("{dll} 应为文件")),
            Err(error) => Some(format!("{dll}  {error}")),
        })
        .collect();
    ensure!(
        failures.is_empty(),
        "Streamline 目录 {}\n{}",
        dir.display(),
        failures.join("\n")
    );
    Ok(())
}

fn export_logs(logs: &Path, destination: &Path) -> Result<usize> {
    ensure!(
        destination
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("zip")),
        "请将诊断日志保存为 .zip 文件。\n所选文件 {}",
        destination.display()
    );
    let entries = fs::read_dir(logs).map_err(|error| {
        let summary = if error.kind() == io::ErrorKind::NotFound {
            "还没有可导出的启动日志。请先启动一次游戏。"
        } else {
            "无法读取日志目录。"
        };
        anyhow::Error::from(error)
            .context(format!("日志目录 {}", logs.display()))
            .context(summary)
    })?;
    let mut sessions = Vec::new();
    for entry in entries {
        let entry =
            entry.with_context(|| format!("无法列出日志目录。\n日志目录 {}", logs.display()))?;
        if entry.file_name().to_string_lossy().starts_with("run-") {
            let metadata = fs::symlink_metadata(entry.path()).with_context(|| {
                format!("无法访问日志会话。\n会话路径 {}", entry.path().display())
            })?;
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
                    return Err(error).with_context(|| {
                        format!("无法读取日志文件。\n日志文件 {}", path.display())
                    });
                }
            }
        }
    }
    ensure!(
        !files.is_empty(),
        "还没有可导出的启动日志。请先启动一次游戏。\n日志目录 {}",
        logs.display()
    );
    let directory = destination.parent().with_context(|| {
        format!(
            "请选择用于保存 ZIP 的目录。\n所选文件 {}",
            destination.display()
        )
    })?;
    victory_core::ensure_outside_repo(destination).context("无法在所选位置保存日志 ZIP。")?;
    let mut temp = tempfile::NamedTempFile::new_in(directory)
        .with_context(|| format!("无法创建临时日志 ZIP。\n所选目录 {}", directory.display()))?;
    let mut archive = zip::ZipWriter::new(temp.as_file_mut());
    for path in &files {
        let name = path
            .strip_prefix(logs)
            .with_context(|| {
                format!(
                    "无法取得日志在 ZIP 中的文件名。\n日志文件 {}",
                    path.display()
                )
            })?
            .to_string_lossy()
            .replace('\\', "/");
        let file = File::open(path)
            .with_context(|| format!("无法打开日志文件。\n日志文件 {}", path.display()))?;
        let length = file
            .metadata()
            .with_context(|| format!("无法读取日志大小。\n日志文件 {}", path.display()))?
            .len();
        archive
            .start_file(
                name,
                zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Deflated)
                    .large_file(length >= u64::from(u32::MAX)),
            )
            .with_context(|| format!("无法在 ZIP 中创建日志条目。\n日志文件 {}", path.display()))?;
        // Snapshot the available portion even while the game is writing to it.
        io::copy(&mut file.take(length), &mut archive).with_context(|| {
            format!(
                "无法将日志写入 ZIP。\n日志文件 {}\n所选文件 {}",
                path.display(),
                destination.display()
            )
        })?;
    }
    archive
        .finish()
        .with_context(|| format!("无法完成日志打包。\n所选文件 {}", destination.display()))?;
    temp.persist(destination)
        .with_context(|| format!("无法保存日志 ZIP。\n所选文件 {}", destination.display()))?;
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
        assert_eq!(defaults.frame_generation(), FrameGeneration::Off);

        let custom = fixture.path().join("隔离 存档");
        fs::create_dir(&custom)?;
        fs::write(custom.join("save"), b"existing save")?;
        Settings {
            data_dir: Some(custom.clone()),
            dlss_mode: DlssMode::Performance,
            frame_generation: FrameGeneration::X2,
            ..Settings::default()
        }
        .save(&paths)?;
        let config = Settings::load(&paths)?.resolved(&paths);
        assert_eq!(config.data_dir.as_deref(), Some(custom.as_path()));
        assert!(!config.fidelityfx);
        assert_eq!(config.dlss_mode, DlssMode::Performance);
        assert_eq!(config.frame_generation(), FrameGeneration::X2);
        assert_eq!(fs::read(custom.join("save"))?, b"existing save");
        Ok(())
    }

    #[test]
    fn default_launcher_uses_the_series_s_route_profile() {
        let profile = Settings::default().launch_profile();
        for (name, expected) in [
            ("VICTORY_DISPLAY_MODE", "1920x1080"),
            ("VICTORY_FULLSCREEN", "1"),
            ("VICTORY_FULLSCREEN_RES", "1920x1080"),
            ("VICTORY_DLSS_MODE", "quality"),
            ("VICTORY_DLSS", "1"),
            ("VICTORY_FRAMEGEN", "0"),
            ("VICTORY_STREAMLINE_PRESENT", "1"),
            ("VICTORY_BVH_BUILDER", "0"),
            ("VICTORY_SAMPLER_ORDER", "1"),
            ("VICTORY_CARD_AWAKE", "0"),
            ("VICTORY_CARD_ACCOUNTING", "1"),
            ("VICTORY_CARD_ROOM_FOR_TARGETS_MB", "2048"),
            ("VICTORY_ASK_ONCE_GAP_KB", "8192"),
            ("VICTORY_PIPELINE_WORKERS", "8"),
        ] {
            assert_eq!(profile[name], expected, "{name}");
        }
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
        assert_eq!(settings.frame_generation, FrameGeneration::Off);
        settings.dlss_mode = DlssMode::Performance;
        settings.frame_generation = FrameGeneration::X4;

        let profile = settings.launch_profile();
        assert_eq!(profile["VICTORY_DLSS"], "0");
        assert_eq!(profile["VICTORY_DLSS_MODE"], "quality");
        assert_eq!(profile["VICTORY_STREAMLINE_PRESENT"], "0");
        assert_eq!(profile["VICTORY_FSR_PATH"], "1");
        assert_eq!(profile["VICTORY_FRAMEGEN"], "0");
        assert!(!profile.contains_key("VICTORY_FRAMEGEN_X"));
        assert!(!profile.contains_key("VICTORY_TEXTURE_ROOM_PERCENT"));
        Ok(())
    }

    #[test]
    fn frame_generation_passes_the_selected_multiplier_and_keeps_dlss_pacing() -> Result<()> {
        let defaults = Settings::default().launch_profile();
        assert_eq!(defaults["VICTORY_FRAMEGEN"], "0");
        assert!(!defaults.contains_key("VICTORY_FRAMEGEN_X"));

        for (times, expected) in (2..=6).zip(FrameGeneration::OPTIONS.into_iter().skip(1)) {
            let settings: Settings = toml::from_str(&format!(
                "dlss_mode = 'performance'\nframe_generation = '{times}x'"
            ))?;
            assert_eq!(settings.frame_generation(), expected);
            let profile = settings.launch_profile();
            assert_eq!(profile["VICTORY_FRAMEGEN"], "1");
            assert_eq!(profile["VICTORY_FRAMEGEN_X"], times.to_string());
            assert_eq!(profile["VICTORY_TEXTURE_ROOM_PERCENT"], "80");
            assert_eq!(profile["VICTORY_DLSS_MODE"], "performance");
            assert_eq!(profile["VICTORY_THIN"], "1");
            assert_eq!(profile["VICTORY_STREAMLINE_PRESENT"], "1");
        }
        Ok(())
    }

    #[test]
    fn a_dlss_only_sdk_is_accepted_until_frame_generation_is_requested() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let bin = fixture.path();
        for dll in DLSS_DLLS {
            fs::write(bin.join(dll), [])?;
        }
        check_streamline(bin, false)?;
        let error = check_streamline(bin, true).unwrap_err().to_string();
        for dll in FRAME_GENERATION_DLLS {
            assert!(error.contains(dll));
            fs::write(bin.join(dll), [])?;
        }
        check_streamline(bin, true)?;
        Ok(())
    }

    #[test]
    fn f1_settings_override_renderer_defaults_without_changing_launcher_options() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let path = fixture.path().join("victory-settings.txt");
        let settings = Settings {
            dlss_mode: DlssMode::Performance,
            ..Settings::default()
        };
        let mut profile: BTreeMap<_, _> = settings
            .launch_profile()
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect();
        let defaults = profile.clone();
        menu_overrides(&path, &mut profile)?;
        assert_eq!(profile, defaults);
        fs::write(&path, "\
            VICTORY_FPS_LINE=0\n\
            VICTORY_AMBIENT=0.5\n\
            VICTORY_AMBIENT=1\n\
            VICTORY_AMBIENT_SPECULAR=\n\
            VICTORY_MENU_FPS=60\n\
            VICTORY_MENU_FPS=0\n\
            VICTORY_DLSS_MODE=quality\n\
            VICTORY_MENU_DLSS=off\n\
            VICTORY_MENU_CONSOLE=series-x\n\
            VICTORY_FRAMEGEN=1\n\
            VICTORY_DATA_DIR=bad-path\n")?;
        menu_overrides(&path, &mut profile)?;
        assert_eq!(profile["VICTORY_FPS_LINE"], "0");
        assert_eq!(profile["VICTORY_AMBIENT"], "1");
        assert!(!profile.contains_key("VICTORY_AMBIENT_SPECULAR"));
        assert_eq!(profile["VICTORY_MENU_FPS"], "60");
        assert_eq!(profile["VICTORY_FRAME_INTERVAL_US"], "16667");
        assert_eq!(profile["VICTORY_DLSS_MODE"], "performance");
        assert_eq!(profile["VICTORY_FRAMEGEN"], "0");
        assert!(!profile.contains_key("VICTORY_MENU_CONSOLE"));
        assert!(!profile.contains_key("VICTORY_DATA_DIR"));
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
        assert_eq!(error.summary, "未找到游戏。请在「配置」中选择游戏目录。");
        assert!(error.details.contains(play::GAME));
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
        assert!(message.contains("未找到"));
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

    #[test]
    fn error_details_include_current_session_and_bounded_log_excerpt() -> Result<()> {
        let session = tempfile::tempdir()?;
        fs::write(
            session.path().join(DOWNLOAD_LOG),
            format!("{}\nHTTP 503", "省略这行\n".repeat(4096)),
        )?;
        let report =
            ErrorReport::from(anyhow!("下载脚本退出，代码 1").context("无法安装 NVIDIA 组件。"))
                .with_session(session.path());
        assert_eq!(report.summary, "无法安装 NVIDIA 组件。");
        assert!(report.details.contains(&*session.path().to_string_lossy()));
        assert!(report.details.contains("下载脚本退出，代码 1"));
        assert!(report.details.contains(DOWNLOAD_LOG));
        assert!(report.details.contains("HTTP 503"));
        assert!(report.details.contains("显示日志末尾"));
        assert!(report.details.len() < 10 * 1024);
        assert!(!report.details.contains(STDERR_LOG));
        assert!(!report.details.contains('\u{fffd}'));
        Ok(())
    }
}
