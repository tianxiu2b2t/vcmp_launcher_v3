//! 游戏外 store 资源下载：调用嵌入的 `vcmp_downloader` 二进制。
//!
//! 下载器源码 vendored 在 `crates/vcmp_downloader`（上游 tianxiu2b2t/vcmp_downloader）。
//! 这里只负责版本映射、目标目录和下载器可执行文件路径等公共逻辑；
//! 子进程启动/进度读取在 Tauri bridge 里完成。

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::constant::GAME_DATA;

/// VC:MP 客户端版本名 → vcmp_downloader 的 `--target`。
/// 下游下载器只支持这四个协议版本（04rel003/005 不支持）。
pub fn target_for_version(version: &str) -> Option<&'static str> {
    match version.trim().to_ascii_lowercase().as_str() {
        "0471" | "0.4.7.1" => Some("0471"),
        "0470" | "0.4.7.0" => Some("0470"),
        "rel004" | "04rel004" => Some("rel004"),
        "rel006" | "04rel006" => Some("rel006"),
        _ => None,
    }
}

/// store 资源统一放在 `<ROOT>/game_data/store`，启动时 link.rs 会把它联接到版本目录。
pub fn store_dir() -> PathBuf {
    GAME_DATA.join("store")
}

static BOT_SEQUENCE: AtomicU32 = AtomicU32::new(0);

/// 每次下载使用不同的假客户端昵称，避免服务端保留同名 ghost 会话。
pub fn bot_name() -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0);
    let sequence = BOT_SEQUENCE.fetch_add(1, Ordering::Relaxed) as u64;
    let pid = std::process::id() as u64;
    let suffix = (millis ^ (pid << 16) ^ sequence) & 0xFFFF_FFFF;
    format!("vcmpbot{suffix:08x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_supported_versions() {
        assert_eq!(target_for_version("0.4.7.1"), Some("0471"));
        assert_eq!(target_for_version("0.4.7.0"), Some("0470"));
        assert_eq!(target_for_version("04rel004"), Some("rel004"));
        assert_eq!(target_for_version("04rel006"), Some("rel006"));
        assert_eq!(target_for_version("04REL004"), Some("rel004"));
    }

    #[test]
    fn rejects_unsupported_versions() {
        assert_eq!(target_for_version("04rel003"), None);
        assert_eq!(target_for_version("04rel005"), None);
        assert_eq!(target_for_version(""), None);
    }

    #[test]
    fn bot_name_is_non_empty() {
        let name = bot_name();
        assert!(name.starts_with("vcmpbot"));
        assert!(name.len() > "vcmpbot".len());
    }
}
