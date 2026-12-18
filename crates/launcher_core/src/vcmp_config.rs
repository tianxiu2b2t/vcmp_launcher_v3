use std::path::{Path, PathBuf};

use crate::constant::GAME_DATA;

/// VC:MP 0.4 (cfg_version 4) 默认客户端配置；原样保留 CRLF 与行尾空格。
pub const DEFAULT_VCMP_CONFIG: &[u8] = include_bytes!("../assets/vcmp_config.txt");
pub const VCMP_CONFIG_FILE: &str = "vcmp_config.txt";

/// 启动器管理的 VC:MP 客户端配置：<ROOT>/game_data/vcmp_config.txt。
/// 启动时会硬链接到 <ROOT>/versions/<version>/vcmp_config.txt，游戏读取的就是它。
pub fn path() -> PathBuf {
    GAME_DATA.join(VCMP_CONFIG_FILE)
}

/// 路径写入默认配置：文件不存在或为空时写入 DEFAULT_VCMP_CONFIG。
pub fn ensure_default_at(path: &Path) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    match std::fs::metadata(path) {
        Ok(metadata) if metadata.len() > 0 => Ok(()),
        Ok(_) => std::fs::write(path, DEFAULT_VCMP_CONFIG),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            std::fs::write(path, DEFAULT_VCMP_CONFIG)
        }
        Err(error) => Err(error),
    }
}

pub fn ensure_default() -> std::io::Result<PathBuf> {
    let path = path();
    ensure_default_at(&path)?;
    Ok(path)
}

pub fn read_to_string() -> std::io::Result<(PathBuf, String)> {
    let path = ensure_default()?;
    let content = std::fs::read_to_string(&path)?;
    Ok((path, content))
}

pub fn write(content: &str) -> std::io::Result<PathBuf> {
    let path = path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, content)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!(
                "vcmp-launcher-config-test-{}-{name}",
                std::process::id()
            ))
            .join(VCMP_CONFIG_FILE)
    }

    #[test]
    fn default_config_matches_vcmp_04beta() {
        let text = std::str::from_utf8(DEFAULT_VCMP_CONFIG).expect("default config must be utf-8");
        assert!(text.contains("game_antialias 0"));
        assert!(text.contains("cfg_version 4"));
        assert!(text.ends_with("\r\n"));
    }

    #[test]
    fn ensure_default_creates_missing_empty_and_keeps_existing() {
        let path = temp_path("layout");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());

        ensure_default_at(&path).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), DEFAULT_VCMP_CONFIG);

        std::fs::write(&path, b"custom").unwrap();
        ensure_default_at(&path).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"custom");

        std::fs::write(&path, b"").unwrap();
        ensure_default_at(&path).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), DEFAULT_VCMP_CONFIG);

        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
