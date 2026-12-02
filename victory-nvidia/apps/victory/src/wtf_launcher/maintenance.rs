use std::fs::{self, File, Metadata, OpenOptions};
use std::io::{self, Seek};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_REPARSE_POINT, FILE_SHARE_READ};

use super::{Paths, Settings, check_streamline, idle_game_job, nvidia_dlls};

const CACHE_SUBDIRECTORIES: [&str; 2] = ["shaders", "pipelines"];
const SDK_BIN: &str = "bin/x64";
// Published for streamline-sdk-v2.14.16.zip (Windows x64) by NVIDIA on GitHub.
const SDK_SHA256: &str = "32041e51db0cab709a271b72a352281b690c2abbd669a827809401a5dd23956b";
const SDK_BIN_LICENSES: [&str; 3] = [
    "nis.license.txt",
    "nvngx_dlss.license.txt",
    "reflex.license.txt",
];

pub(super) fn clear_shader_cache(paths: &Paths, settings: &Settings) -> Result<usize> {
    let _idle = idle_game_job()?;
    let settings = settings.resolved(paths);
    clear_cache_directories(paths, &settings).context("无法清除着色器缓存。")
}

fn clear_cache_directories(paths: &Paths, settings: &Settings) -> Result<usize> {
    let cache = settings
        .cache_dir
        .as_deref()
        .context("无法判断缓存目录。")?;
    ensure!(
        cache.is_absolute(),
        "缓存目录需要使用完整路径。\n路径 {}",
        cache.display()
    );
    victory_core::ensure_outside_repo(cache)?;
    let Some(root) = canonical_if_present(cache)? else {
        return Ok(0);
    };
    ensure!(
        root.parent().is_some() && root.is_dir(),
        "请选择专用缓存目录。\n路径 {}",
        root.display()
    );

    let game = match settings.game_dir.as_deref() {
        Some(path) => canonical_if_present(path)?,
        None => None,
    };
    if let Some(game) = &game {
        ensure!(
            fold_path(&root) != fold_path(game),
            "缓存目录与游戏目录相同。\n路径 {}",
            root.display()
        );
    }
    let sdk = paths.sdk();
    let imported = paths.imported_sdk();
    let logs = paths.logs();
    let protected_paths = [
        settings.data_dir.as_deref(),
        settings.streamline_dir.as_deref(),
        Some(sdk.as_path()),
        Some(imported.as_path()),
        Some(logs.as_path()),
    ];
    let mut protected = Vec::new();
    for path in protected_paths.into_iter().flatten() {
        if let Some(real) = canonical_if_present(path)? {
            protected.push(real);
        }
    }

    // Validate both targets before deleting either. The configured root itself is never removed.
    let mut targets = Vec::new();
    for name in CACHE_SUBDIRECTORIES {
        let path = root.join(name);
        let Some(metadata) = metadata_if_present(&path)? else {
            continue;
        };
        ensure!(
            plain_directory(&metadata),
            "缓存子目录必须是普通目录。\n路径 {}",
            path.display()
        );
        let real =
            fs::canonicalize(&path).with_context(|| format!("解析路径 {}", path.display()))?;
        ensure!(
            fold_path(&real) == fold_path(&path),
            "缓存子目录已重定向到其他位置。\n路径 {}\n实际位置 {}",
            path.display(),
            real.display()
        );
        victory_core::ensure_outside_repo(&real)?;
        let compare = fold_path(&real);
        for other in &protected {
            let other_path = fold_path(other);
            ensure!(
                !compare.starts_with(&other_path) && !other_path.starts_with(&compare),
                "缓存子目录与存档、日志或 SDK 路径重叠。\n缓存 {}\n相关路径 {}",
                real.display(),
                other.display()
            );
        }
        if let Some(game) = &game {
            ensure!(
                !fold_path(game).starts_with(&compare),
                "缓存子目录包含游戏目录。\n缓存 {}\n游戏 {}",
                real.display(),
                game.display()
            );
        }
        targets.push(real);
    }

    for path in &targets {
        fs::remove_dir_all(path).with_context(|| format!("清除缓存子目录 {}", path.display()))?;
    }
    Ok(targets.len())
}

pub(super) fn import_nvidia_sdk(paths: &Paths, archive: &Path) -> Result<PathBuf> {
    let _idle = idle_game_job()?;
    install_sdk(archive, &paths.imported_sdk(), SDK_SHA256)
        .with_context(|| format!("SDK 文件 {}", archive.display()))
        .context("无法导入 NVIDIA SDK。")
}

fn install_sdk(archive: &Path, destination: &Path, expected_hash: &str) -> Result<PathBuf> {
    // Deny writes and renames while the same file is hashed and unpacked.
    let mut file = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ.0)
        .open(archive)
        .context("无法打开所选 ZIP。")?;
    let mut hash = Sha256::new();
    io::copy(&mut file, &mut hash).context("计算 ZIP 的 SHA-256")?;
    let hash = format!("{:x}", hash.finalize());
    ensure!(
        hash == expected_hash,
        "ZIP 与 NVIDIA 官方 Streamline 2.14.16 Windows x64 包不匹配。\n预期 SHA-256 {expected_hash}\n实际 SHA-256 {hash}"
    );
    file.rewind().context("读取 ZIP 文件头")?;
    let mut zip = zip::ZipArchive::new(file).context("打开 SDK 压缩包")?;
    let prefix = zip
        .file_names()
        .find_map(|name| {
            let prefix = name.strip_suffix("bin/x64/sl.interposer.dll")?;
            ((prefix.is_empty() || prefix.ends_with('/'))
                && !prefix
                    .split('/')
                    .any(|part| part.eq_ignore_ascii_case("development")))
            .then_some(prefix)
        })
        .context("SDK ZIP 缺少 Windows x64 组件目录。")?
        .to_owned();

    let parent = destination.parent().context("无法判断 SDK 安装位置。")?;
    victory_core::ensure_outside_repo(destination)?;
    fs::create_dir_all(parent).with_context(|| format!("创建目录 {}", parent.display()))?;
    let staging = tempfile::Builder::new()
        .prefix(".sdk-import-")
        .tempdir_in(parent)
        .with_context(|| format!("在 {} 创建导入暂存目录", parent.display()))?;
    let incoming = staging.path().join("incoming");
    let bin = incoming.join(SDK_BIN);
    fs::create_dir_all(&bin).with_context(|| format!("创建目录 {}", bin.display()))?;
    for name in nvidia_dlls(true).chain(SDK_BIN_LICENSES) {
        extract_sdk_entry(
            &mut zip,
            &format!("{prefix}{SDK_BIN}/{name}"),
            &bin.join(name),
        )?;
    }
    extract_sdk_entry(
        &mut zip,
        &format!("{prefix}license.txt"),
        &incoming.join("license.txt"),
    )?;
    check_streamline(&bin, true).context("SDK 组件校验失败。")?;

    let previous = staging.path().join("previous");
    let had_previous = if let Some(metadata) = metadata_if_present(destination)? {
        ensure!(
            plain_directory(&metadata),
            "SDK 安装路径必须是普通目录。\n路径 {}",
            destination.display()
        );
        fs::rename(destination, &previous)
            .with_context(|| format!("暂存已导入的 SDK {}", destination.display()))?;
        true
    } else {
        false
    };
    if let Err(error) = fs::rename(&incoming, destination) {
        if had_previous && let Err(restore) = fs::rename(&previous, destination) {
            let backup = staging.keep().join("previous");
            return Err(error).with_context(|| {
                format!(
                    "无法恢复旧 SDK（{restore}）。\n备份目录 {}",
                    backup.display()
                )
            });
        }
        return Err(error).with_context(|| format!("安装 SDK 到 {}", destination.display()));
    }
    Ok(destination.join(SDK_BIN))
}

fn extract_sdk_entry(zip: &mut zip::ZipArchive<File>, name: &str, to: &Path) -> Result<()> {
    let mut entry = zip
        .by_name(name)
        .with_context(|| format!("读取 ZIP 条目 {name}"))?;
    ensure!(
        entry.is_file() && entry.size() > 0,
        "SDK 文件无效。\n条目 {name}"
    );
    let mut output = File::create(to).with_context(|| format!("创建文件 {}", to.display()))?;
    io::copy(&mut entry, &mut output).with_context(|| format!("解压文件 {}", to.display()))?;
    Ok(())
}

fn fold_path(path: &Path) -> PathBuf {
    PathBuf::from(path.to_string_lossy().to_lowercase())
}

fn canonical_if_present(path: &Path) -> Result<Option<PathBuf>> {
    match fs::canonicalize(path) {
        Ok(real) => Ok(Some(real)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("解析路径 {}", path.display())),
    }
}

fn metadata_if_present(path: &Path) -> Result<Option<Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("检查路径 {}", path.display())),
    }
}

fn plain_directory(metadata: &Metadata) -> bool {
    metadata.is_dir() && metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 == 0
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;
    use zip::write::SimpleFileOptions;

    fn fixture_paths(root: &Path) -> Paths {
        Paths {
            program: root.join(r"游戏\WelcomeToFlorida.exe"),
            local: root.join("本地配置"),
        }
    }

    #[test]
    fn cache_reset_keeps_game_data_and_the_rest_of_the_cache() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let paths = fixture_paths(fixture.path());
        let cache = fixture.path().join("自定义缓存");
        let data = fixture.path().join("当前存档");
        let settings = Settings {
            cache_dir: Some(cache.clone()),
            data_dir: Some(data.clone()),
            ..paths.defaults()
        };
        for dir in [
            cache.join("Shaders"),
            cache.join("pipelines"),
            cache.join("images"),
            data.clone(),
        ] {
            fs::create_dir_all(&dir)?;
            fs::write(dir.join("keep.bin"), b"fixture")?;
        }
        fs::write(cache.join("diagnostics.log"), b"fixture")?;

        assert_eq!(clear_cache_directories(&paths, &settings)?, 2);
        assert_eq!(clear_cache_directories(&paths, &settings)?, 0);
        assert!(!cache.join("shaders").exists());
        assert!(!cache.join("pipelines").exists());
        for file in [
            cache.join("images/keep.bin"),
            cache.join("diagnostics.log"),
            data.join("keep.bin"),
        ] {
            assert_eq!(fs::read(file)?, b"fixture");
        }
        Ok(())
    }

    #[test]
    fn cache_reset_checks_both_targets_before_deleting_anything() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let paths = fixture_paths(fixture.path());
        let mut settings = paths.defaults();
        let cache = settings.cache_dir.as_deref().unwrap();
        let shaders = cache.join("shaders");
        let pipelines = cache.join("pipelines");
        let data = pipelines.join("用户存档");
        fs::create_dir_all(&shaders)?;
        fs::create_dir_all(&data)?;
        fs::write(data.join("save"), b"keep")?;
        settings.data_dir = Some(data.clone());

        let error = clear_cache_directories(&paths, &settings).unwrap_err();
        assert!(error.to_string().contains("路径重叠"));
        assert!(shaders.is_dir());
        assert_eq!(fs::read(data.join("save"))?, b"keep");
        Ok(())
    }

    #[test]
    fn verified_zip_installs_all_plugins_and_preserves_install_on_bad_input() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let paths = fixture_paths(fixture.path());
        let archive = fixture.path().join("离线 SDK.zip");
        let destination = paths.imported_sdk();
        let mut zip = zip::ZipWriter::new(File::create(&archive)?);
        zip.start_file("streamline/license.txt", SimpleFileOptions::default())?;
        zip.write_all(b"official license fixture")?;
        for name in nvidia_dlls(true).chain(SDK_BIN_LICENSES) {
            zip.start_file(
                format!("streamline/bin/x64/{name}"),
                SimpleFileOptions::default(),
            )?;
            zip.write_all(name.as_bytes())?;
        }
        zip.start_file("streamline/bin/x64/extra.dll", SimpleFileOptions::default())?;
        zip.write_all(b"unneeded")?;
        zip.finish()?;
        let correct = format!("{:x}", Sha256::digest(fs::read(&archive)?));

        let bin = install_sdk(&archive, &destination, &correct)?;
        assert_eq!(bin, destination.join(SDK_BIN));
        check_streamline(&bin, true)?;
        assert!(!bin.join("extra.dll").exists());
        assert_eq!(
            fs::read(destination.join("license.txt"))?,
            b"official license fixture"
        );

        let replaced = bin.join("sl.common.dll");
        fs::write(&replaced, b"old install")?;
        let error = install_sdk(&archive, &destination, SDK_SHA256).unwrap_err();
        assert!(error.to_string().contains(&correct));
        assert_eq!(fs::read(&replaced)?, b"old install");
        assert_eq!(install_sdk(&archive, &destination, &correct)?, bin);
        assert_eq!(fs::read(&replaced)?, b"sl.common.dll");
        assert_eq!(fs::read_dir(destination.parent().unwrap())?.count(), 1);
        Ok(())
    }
}
