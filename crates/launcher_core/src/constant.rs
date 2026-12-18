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

/// 数据根目录指针文件（exe 同目录）；内容是一行路径，空/不存在 = 默认根。
/// 设置页修改 ROOT 时写这个文件，重启后生效。
pub const ROOT_POINTER_FILE: &str = "vcmp_root.txt";
/// 也可以用环境变量指定数据根目录（优先级高于指针文件）。
pub const ROOT_ENV: &str = "VCMP_LAUNCHER_ROOT";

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
    exe_dir().join(ROOT_POINTER_FILE)
}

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

/// 读取 exe 同目录的 vcmp_root.txt（相对路径相对于 exe 目录）。
fn pointer_root() -> Option<PathBuf> {
    let text = std::fs::read_to_string(root_pointer_path()).ok()?;
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    let line = line.trim_matches('"');
    if line.is_empty() {
        return None;
    }
    Some(absolute_from(PathBuf::from(line), &exe_dir()))
}

/// 下次启动使用的数据根（不含本次启动的 --root / 环境变量）。
pub fn configured_root() -> PathBuf {
    pointer_root().unwrap_or_else(default_root)
}

fn resolve_root() -> (PathBuf, RootSource) {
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

/// 所有数据都放在 ROOT 下（默认 exe 同目录 .vcmp）：
/// config.toml、versions/、game_data/、appdata.db、logs/、libs/。
/// 可通过 --root <PATH>、环境变量 VCMP_LAUNCHER_ROOT 或 exe 同目录 vcmp_root.txt 覆盖。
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
