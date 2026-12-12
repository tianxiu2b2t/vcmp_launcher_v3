use std::time::Duration;

use reqwest::Client;

use crate::config::get_config;

/// 按当前配置创建 HTTP 客户端；`[internet] proxy` 非空时走代理。
pub fn http_client() -> Client {
    let mut builder = Client::builder().connect_timeout(Duration::from_secs(5));
    if let Some(proxy) = get_config().internet.get_proxy() {
        match reqwest::Proxy::all(proxy.as_str()) {
            Ok(parsed) => builder = builder.proxy(parsed),
            Err(error) => tracing::warn!("invalid proxy {}: {error}", proxy),
        }
    }
    builder.build().unwrap_or_else(|error| {
        tracing::warn!("failed to build http client: {error}");
        Client::new()
    })
}
