use std::cmp::Ordering;
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    if cfg!(feature = "wtf-launcher")
        && env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc")
    {
        println!("cargo:rustc-link-arg-bin=victory=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bin=victory=/MANIFESTDEPENDENCY:type='win32' name='Microsoft.Windows.Common-Controls' version='6.0.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'"
        );
        let resource = compile_icon();
        println!("cargo:rustc-link-arg-bin=victory={}", resource.display());
    }
}

/// Compiles `assets/wtfvi.rc` so the executable, its windows and its taskbar button
/// all carry the WelcomeToFlorida logo instead of the generic Windows icon.
fn compile_icon() -> PathBuf {
    let assets = Path::new(&env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"))
        .join("assets");
    let script = assets.join("wtfvi.rc");
    println!("cargo:rerun-if-changed={}", script.display());
    println!("cargo:rerun-if-changed={}", assets.join("wtfvi.ico").display());

    let output =
        Path::new(&env::var_os("OUT_DIR").expect("OUT_DIR")).join("wtfvi_icon.res");
    let compiler = resource_compiler().unwrap_or_else(|| {
        panic!(
            "no resource compiler found: install the Windows SDK (rc.exe) or LLVM (llvm-rc.exe), \
             or set RC to its path"
        )
    });
    let result = Command::new(&compiler)
        .current_dir(&assets)
        .arg("/fo")
        .arg(&output)
        .arg(&script)
        .output()
        .unwrap_or_else(|error| panic!("cannot run {}: {error}", compiler.display()));
    if !result.status.success() {
        panic!(
            "{} failed to compile {}:\n{}{}",
            compiler.display(),
            script.display(),
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
    output
}

/// Finds `rc.exe` from the Windows SDK, falling back to LLVM's `llvm-rc.exe`.
fn resource_compiler() -> Option<PathBuf> {
    let architectural = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86") => "x86",
        Ok("aarch64") => "arm64",
        _ => "x64",
    };
    if let Some(path) = env::var_os("RC").map(PathBuf::from) {
        if path.is_file() {
            return Some(path);
        }
    }
    for name in ["rc.exe", "llvm-rc.exe"] {
        if let Some(path) = search_path(name) {
            return Some(path);
        }
    }
    let kits = [
        env::var_os("WindowsSdkDir").map(PathBuf::from),
        env::var_os("ProgramFiles(x86)")
            .map(|root| PathBuf::from(root).join("Windows Kits\\10\\bin")),
        env::var_os("ProgramFiles").map(|root| PathBuf::from(root).join("Windows Kits\\10\\bin")),
    ];
    for root in kits.into_iter().flatten() {
        if let Some(path) = newest_sdk_compiler(&root, architectural) {
            return Some(path);
        }
    }
    for root in ["ProgramFiles", "ProgramFiles(x86)"]
        .into_iter()
        .filter_map(|variable| env::var_os(variable).map(PathBuf::from))
        .map(|root| root.join("LLVM\\bin\\llvm-rc.exe"))
    {
        if root.is_file() {
            return Some(root);
        }
    }
    None
}

fn search_path(name: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .map(|directory| directory.join(name))
        .find(|candidate| candidate.is_file())
}

/// Picks `<kits>/<version>/<arch>/rc.exe` for the highest installed SDK version.
fn newest_sdk_compiler(kits: &Path, architectural: &str) -> Option<PathBuf> {
    let mut versions: Vec<(Vec<u32>, OsString)> = fs::read_dir(kits)
        .ok()?
        .filter_map(|entry| {
            let name = entry.ok()?.file_name();
            let version = name
                .to_str()?
                .split('.')
                .map(str::parse)
                .collect::<Result<Vec<u32>, _>>()
                .ok()?;
            Some((version, name))
        })
        .collect();
    versions.sort_by(|left, right| compare_versions(&left.0, &right.0));
    versions
        .into_iter()
        .rev()
        .map(|(_, name)| kits.join(name).join(architectural).join("rc.exe"))
        .find(|candidate| candidate.is_file())
}

fn compare_versions(left: &[u32], right: &[u32]) -> Ordering {
    left.iter().cmp(right.iter())
}
