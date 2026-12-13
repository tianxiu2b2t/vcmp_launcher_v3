use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};

use serde::{Deserialize, Serialize};
use tracing::{Level, event};

use crate::constant::{CONFIG_PATH, MIRROR_MASTER_URLS, MIRROR_UPDATE_URLS, UPDATE_URLS};
use crate::utils::is_empty;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InternetConfig {
    #[serde(skip_serializing_if = "is_empty")]
    master_url: Option<String>,
    #[serde(skip_serializing_if = "is_empty")]
    update_url: Option<String>,
    #[serde(skip_serializing_if = "is_empty")]
    pub password: Option<String>,
    /// 可选 HTTP/SOCKS 代理，例如 `http://127.0.0.1:7890`。
    #[serde(skip_serializing_if = "is_empty")]
    pub proxy: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct GameConfig {
    #[serde(skip_serializing_if = "is_empty")]
    game_exe: Option<String>,
    #[serde(skip_serializing_if = "is_empty")]
    pub username: Option<String>,
    /// 多个昵称配置（profiles），`username` 是当前使用的那个。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub profiles: Vec<String>,
    /// 手动指定的 VC:MP 客户端配置文件；空表示自动查找。
    #[serde(skip_serializing_if = "is_empty")]
    pub vcmp_config: Option<String>,
}

impl Default for InternetConfig {
    fn default() -> Self {
        Self {
            master_url: Some(MIRROR_MASTER_URLS[0].clone().to_string()),
            // 默认走实测可用的静态镜像；txit.top 已 404，只保留为可选加速源（DL-02/Q5）。
            update_url: Some(UPDATE_URLS[1].clone().to_string()),
            password: None,
            proxy: None,
        }
    }
}

impl InternetConfig {
    pub fn get_master_url(&self) -> url::Url {
        self.master_url
            .as_ref()
            .and_then(|url_str| {
                url::Url::parse(url_str)
                    .map_err(|e| {
                        event!(
                            Level::ERROR,
                            "Failed to parse master url: '{url_str}', use default, {e}"
                        )
                    })
                    .ok()
            })
            .unwrap_or_else(|| MIRROR_MASTER_URLS[0].clone())
    }

    pub fn get_update_url(&self) -> url::Url {
        self.update_url
            .as_ref()
            .and_then(|url_str| {
                url::Url::parse(url_str)
                    .map_err(|e| {
                        event!(
                            Level::ERROR,
                            "Failed to parse update url: '{url_str}', use default, {e}"
                        )
                    })
                    .ok()
            })
            // 注意：这里必须回退到 update 镜像；v2 曾误用 MIRROR_MASTER_URLS（DL-01）。
            .unwrap_or_else(|| MIRROR_UPDATE_URLS[0].clone())
    }

    /// 读取代理设置；没有 scheme 时按 http:// 处理。
    pub fn get_proxy(&self) -> Option<url::Url> {
        let raw = self.proxy.as_ref()?.trim();
        if raw.is_empty() {
            return None;
        }
        let candidate = if raw.contains("://") {
            raw.to_string()
        } else {
            format!("http://{raw}")
        };
        match url::Url::parse(&candidate) {
            Ok(url) => Some(url),
            Err(error) => {
                event!(Level::WARN, "invalid proxy '{raw}': {error}");
                None
            }
        }
    }
}

impl GameConfig {
    /// 游戏目录（不要求 exe 一定存在），用于定位 VCMP 客户端配置。
    pub fn game_dir(&self) -> Option<PathBuf> {
        self.game_exe
            .as_ref()
            .map(PathBuf::from)
            .and_then(|path| path.parent().map(|parent| parent.to_path_buf()))
    }

    pub fn get_game_exe(&self) -> Option<PathBuf> {
        self.game_exe.as_ref().map_or_else(
            || None,
            |v| {
                let path = PathBuf::from(v);
                if !path.exists() {
                    event!(Level::WARN, "Game application '{v}' does not exist");
                    return None;
                }
                Some(path)
            },
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UiConfig {
    #[serde(skip_serializing_if = "is_empty")]
    pub accent: Option<String>,
    /// light / dark / system
    #[serde(skip_serializing_if = "is_empty")]
    pub theme: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_size: Option<u32>,
    #[serde(skip_serializing_if = "is_empty")]
    pub custom_css: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    pub internet: InternetConfig,
    pub game: GameConfig,
    #[serde(default)]
    pub ui: UiConfig,
}

static CONFIG: OnceLock<RwLock<Config>> = OnceLock::new();

fn load_config_from_file() -> anyhow::Result<Config> {
    let content = std::fs::read_to_string(CONFIG_PATH.to_path_buf())?;
    let config = toml::from_str::<Config>(&content)?;
    Ok(config)
}

pub fn init_config() {
    let config = match load_config_from_file() {
        Ok(config) => config,
        Err(e) => {
            event!(Level::WARN, "failed to load config: {}", e);
            Config::default()
        }
    };
    CONFIG.set(RwLock::new(config)).unwrap();
}

pub fn get_config() -> Config {
    CONFIG.get().unwrap().read().unwrap().clone()
}

pub fn save_config(config: &Config) -> anyhow::Result<()> {
    // first save to memory
    CONFIG.get().unwrap().write().unwrap().clone_from(config);
    // then save to file
    let content = toml::to_string_pretty(config)?;
    std::fs::write(CONFIG_PATH.to_path_buf(), content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn invalid() -> Option<String> {
        Some("not a url".to_string())
    }

    #[test]
    fn update_url_falls_back_to_update_mirror() {
        let config = InternetConfig {
            master_url: None,
            update_url: invalid(),
            password: None,
            proxy: None,
        };
        assert_eq!(config.get_update_url(), MIRROR_UPDATE_URLS[0].clone());
    }

    #[test]
    fn master_url_falls_back_to_master_mirror() {
        let config = InternetConfig {
            master_url: invalid(),
            update_url: None,
            password: None,
            proxy: None,
        };
        assert_eq!(config.get_master_url(), MIRROR_MASTER_URLS[0].clone());
    }

    #[test]
    fn update_url_keeps_configured_value() {
        let config = InternetConfig {
            master_url: None,
            update_url: Some("http://u04.thijn.ovh".to_string()),
            password: None,
            proxy: None,
        };
        assert_eq!(config.get_update_url().as_str(), "http://u04.thijn.ovh/");
    }

    #[test]
    fn proxy_defaults_to_http_scheme() {
        let config = InternetConfig {
            master_url: None,
            update_url: None,
            password: None,
            proxy: Some("127.0.0.1:7890".to_string()),
        };
        assert_eq!(
            config.get_proxy().unwrap().as_str(),
            "http://127.0.0.1:7890/"
        );
    }
}
