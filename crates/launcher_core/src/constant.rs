use std::{
    path::{Path, PathBuf},
    sync::{LazyLock, OnceLock},
};

pub fn serde_false() -> bool {
    false
}

macro_rules! static_urls {
    ($name:ident: [$($url:literal),+ $(,)?]) => {
        pub static $name: std::sync::LazyLock<Vec<url::Url>> = std::sync::LazyLock::new(|| {
            vec![$(
                url::Url::parse($url).unwrap(),
            )+]
        });
    };
}

static_urls!(MASTER_URLS: [
    "http://master.vc-mp.org",
    "http://master.thijn.ovh",
    "http://master.adtec.ovh"
]);

static_urls!(MIRROR_MASTER_URLS: [
    "https://vcmp.txit.top"
]);

static_urls!(UPDATE_URLS: [
    "http://u04.vc-mp.org",
    "http://u04.thijn.ovh",
    "http://u04.adtec.ovh"
]);

static_urls!(MIRROR_UPDATE_URLS: [
    "https://vcmp.txit.top"
]);

/// 启动器引导配置文件（exe 同目录，默认加隐藏属性）；记录自定义数据根。
/// 文件不存在 = 首次启动（启动时创建它，并把起始页设为“关于”）。
pub const LAUNCHER_CONFIG_FILE: &str = ".vcmp_launcher.toml";
/// 旧版数据根指针文件，仅用于升级时读取并迁移到 .vcmp_launcher.toml。
pub const LEGACY_ROOT_POINTER_FILE: &str = "vcmp_root.txt";
/// 环境变量指定数据根目录（优先级高于配置文件）。
pub const ROOT_ENV: &str = "VCMP_LAUNCHER_ROOT";

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
struct LauncherBootstrap {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    root: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RootSource {
    Arg,
    Env,
    Pointer,
    Default,
}

impl RootSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Arg => "arg",
            Self::Env => "env",
            Self::Pointer => "pointer",
            Self::Default => "default",
        }
    }
}

/// 启动器 exe 所在目录（快捷方式/计划任务启动时以它为基准，而不是 CWD）。
pub fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn current_dir() -> PathBuf {
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn absolute_from(path: impl AsRef<Path>, base: &Path) -> PathBuf {
    let path = path.as_ref();
    let joined = if path.is_absolute() {
        path.to_path_buf()
    } else {
        base.join(path)
    };
    std::path::absolute(&joined).unwrap_or(joined)
}

/// 默认数据根：发布版 = exe 同目录的 .vcmp；debug = 仓库 runner/.vcmp。
pub fn default_root() -> PathBuf {
    #[cfg(debug_assertions)]
    {
        absolute_from("../../runner/.vcmp", &current_dir())
    }

    #[cfg(not(debug_assertions))]
    {
        exe_dir().join(".vcmp")
    }
}

pub fn root_pointer_path() -> PathBuf {
    exe_dir().join(LAUNCHER_CONFIG_FILE)
}

fn legacy_root_pointer_path() -> PathBuf {
    exe_dir().join(LEGACY_ROOT_POINTER_FILE)
}

#[cfg(windows)]
fn hide_file(path: &Path) {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        GetFileAttributesW, SetFileAttributesW, FILE_ATTRIBUTE_HIDDEN, FILE_FLAGS_AND_ATTRIBUTES,
        INVALID_FILE_ATTRIBUTES,
    };

    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let attrs = unsafe { GetFileAttributesW(PCWSTR(wide.as_ptr())) };
    if attrs != INVALID_FILE_ATTRIBUTES {
        let flags = FILE_FLAGS_AND_ATTRIBUTES(attrs | FILE_ATTRIBUTE_HIDDEN.0);
        let _ = unsafe { SetFileAttributesW(PCWSTR(wide.as_ptr()), flags) };
    }
}

#[cfg(not(windows))]
fn hide_file(_path: &Path) {}

fn cli_root_arg() -> Option<PathBuf> {
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        let Some(text) = arg.to_str() else { continue };
        if text == "--root" {
            return args
                .next()
                .map(|value| absolute_from(PathBuf::from(value), &current_dir()));
        }
        if let Some(value) = text.strip_prefix("--root=") {
            if !value.is_empty() {
                return Some(absolute_from(PathBuf::from(value), &current_dir()));
            }
        }
    }
    None
}

fn env_root() -> Option<PathBuf> {
    let value = std::env::var_os(ROOT_ENV)?;
    if value.is_empty() {
        return None;
    }
    Some(absolute_from(PathBuf::from(value), &current_dir()))
}

fn read_bootstrap_root_raw() -> Option<String> {
    let text = std::fs::read_to_string(root_pointer_path()).ok()?;
    let parsed: LauncherBootstrap = toml::from_str(&text).ok()?;
    parsed
        .root
        .map(|root| root.trim().to_string())
        .filter(|root| !root.is_empty())
}

fn read_legacy_root_raw() -> Option<String> {
    let text = std::fs::read_to_string(legacy_root_pointer_path()).ok()?;
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    let line = line.trim_matches('"');
    if line.is_empty() {
        None
    } else {
        Some(line.to_string())
    }
}

fn write_bootstrap_file(root: Option<&str>) -> std::io::Result<()> {
    let path = root_pointer_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let bootstrap = LauncherBootstrap {
        root: root.map(|value| value.trim().to_string()).filter(|value| !value.is_empty()),
    };
    let mut content = String::from(
        "# VCMP Launcher bootstrap config (hidden by default).\n# root = custom data directory; empty/omitted uses <exe dir>/.vcmp\n",
    );
    content.push_str(&toml::to_string(&bootstrap).unwrap_or_default());
    std::fs::write(&path, content)?;
    hide_file(&path);
    Ok(())
}

/// 写 .vcmp_launcher.toml 的 root（None/空 = 默认数据根），并清理旧指针文件。
pub fn write_configured_root(root: Option<&str>) -> std::io::Result<()> {
    write_bootstrap_file(root)?;
    let legacy = legacy_root_pointer_path();
    if legacy.exists() {
        let _ = std::fs::remove_file(legacy);
    }
    Ok(())
}

/// 文件不存在 => 首次启动：创建隐藏的 .vcmp_launcher.toml（并迁移旧 vcmp_root.txt）。
fn ensure_bootstrap_file() -> bool {
    let path = root_pointer_path();
    if path.exists() {
        // 保证引导配置文件始终是隐藏的（用户手动取消隐藏时也恢复）。
        hide_file(&path);
        return false;
    }

    let legacy_root = read_legacy_root_raw();
    match write_bootstrap_file(legacy_root.as_deref()) {
        Ok(_) => {
            if legacy_root.is_some() {
                let _ = std::fs::remove_file(legacy_root_pointer_path());
            }
            true
        }
        Err(error) => {
            eprintln!("failed to create {}: {error}", path.display());
            false
        }
    }
}

/// 读取 .vcmp_launcher.toml 的 root（相对路径相对于 exe 目录）。
fn pointer_root() -> Option<PathBuf> {
    let raw = read_bootstrap_root_raw()?;
    Some(absolute_from(PathBuf::from(raw), &exe_dir()))
}

/// 下次启动使用的数据根（不含本次启动的 --root / 环境变量）。
pub fn configured_root() -> PathBuf {
    pointer_root().unwrap_or_else(default_root)
}

fn resolve_root() -> (PathBuf, RootSource) {
    let first_run = ensure_bootstrap_file();
    let _ = FIRST_RUN.set(first_run);

    if let Some(root) = cli_root_arg() {
        return (root, RootSource::Arg);
    }
    if let Some(root) = env_root() {
        return (root, RootSource::Env);
    }
    if let Some(root) = pointer_root() {
        return (root, RootSource::Pointer);
    }
    (default_root(), RootSource::Default)
}

static ROOT_SOURCE: OnceLock<RootSource> = OnceLock::new();
static FIRST_RUN: OnceLock<bool> = OnceLock::new();

/// 所有数据都放在 ROOT 下（默认 exe 同目录 .vcmp）：
/// config.toml、versions/、game_data/、appdata.db、logs/、libs/。
/// 可通过 --root <PATH>、环境变量 VCMP_LAUNCHER_ROOT 或 exe 同目录 .vcmp_launcher.toml 覆盖。
pub static ROOT: LazyLock<PathBuf> = LazyLock::new(|| {
    let (root, source) = resolve_root();
    if std::fs::create_dir_all(&root).is_ok() {
        let _ = ROOT_SOURCE.set(source);
        return root;
    }

    let fallback = default_root();
    eprintln!(
        "failed to create data root {}; falling back to {}",
        root.display(),
        fallback.display()
    );
    let _ = std::fs::create_dir_all(&fallback);
    let _ = ROOT_SOURCE.set(RootSource::Default);
    fallback
});

/// 本次启动实际使用的数据根来源。
pub fn root_source() -> RootSource {
    let _ = &*ROOT;
    ROOT_SOURCE.get().copied().unwrap_or(RootSource::Default)
}

/// 本次启动是否刚刚创建了 .vcmp_launcher.toml（首次启动）。
pub fn first_run() -> bool {
    let _ = &*ROOT;
    FIRST_RUN.get().copied().unwrap_or(false)
}

/// ROOT 本身就是数据根，不再套一层 appdata/。
pub static APPDATA_DIR: LazyLock<PathBuf> = LazyLock::new(|| ROOT.to_path_buf());
pub static CONFIG_PATH: LazyLock<PathBuf> = LazyLock::new(|| ROOT.join("./config.toml"));
pub static VCMP_CORE_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    let path = ROOT.join("libs");
    if !path.exists() {
        std::fs::create_dir_all(&path).unwrap();
    }
    path.join("vcmp_core.exe")
});
pub static VCMP_DOWNLOADER_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    let path = ROOT.join("libs");
    if !path.exists() {
        std::fs::create_dir_all(&path).unwrap();
    }
    path.join("vcmp_downloader.exe")
});
pub static LIBRARY_REDIRECTOR_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    let path = ROOT.join("libs");
    if !path.exists() {
        std::fs::create_dir_all(&path).unwrap();
    }
    path.join("library_redirector.dll")
});

pub static VERSIONS: LazyLock<PathBuf> = LazyLock::new(|| {
    let path = APPDATA_DIR.join("versions");
    if !path.exists() {
        std::fs::create_dir_all(&path).unwrap();
    }
    path
});

pub static GAME_DATA: LazyLock<PathBuf> = LazyLock::new(|| {
    let path = APPDATA_DIR.join("game_data");
    if !path.exists() {
        std::fs::create_dir_all(&path).unwrap();
    }
    path
});
pub static DATABASE_FILE: LazyLock<PathBuf> = LazyLock::new(|| {
    let path = APPDATA_DIR.join("appdata.db");
    if !path.exists() {
        std::fs::File::create(&path).unwrap();
    }
    path
});

// 内嵌的注入器。绝对路径由 build.rs（VCMP_CORE_BYTES）注入：
// 有 build/vcmp_core.exe 时指向它，否则指向 OUT_DIR 里的空占位文件。
pub static VCMP_CORE: &[u8] = include_bytes!(env!("VCMP_CORE_BYTES"));

// 内嵌的 store 资源下载器（vcmp_downloader）。同样由 build.rs 注入绝对路径，
// 缺失时是 OUT_DIR 里的空占位文件，方便 Linux 上只做 cargo check。
pub static VCMP_DOWNLOADER: &[u8] = include_bytes!(env!("VCMP_DOWNLOADER_BYTES"));

// serverlogs(dir)
// store(dir)
// .appdata (file)
// debuglog.txt (file)
// vcmp_config.txt (file)

pub static SYMLINK_DIRS: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    vec![
        "serverlogs",
        "store",
    ]
});

pub static SYMLINK_FILES: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    vec![
        "vcmp_config.txt",
        "debuglog.txt",
        ".appdata",
    ]
});
