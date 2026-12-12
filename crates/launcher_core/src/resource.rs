//! 客户端包下载与安装（M1）。
//!
//! 源优先级：配置的 `update_url`（静态文件 GET）→ 内置 u04 镜像（GET）→
//! 同一个 `update_url` 的 txit 私有接口（POST /download/，兼容旧镜像）。
//! 任一步成功即返回；全部失败时把每个源的失败原因汇总给上层。
//!
//! 安装是两阶段的：先解到 `versions/.tmp-<version>-<pid>`，校验
//! `vcmp-game.dll` 存在后再原子替换 `versions/<version>`（DL-07）。

use std::{
    fmt,
    io::{self, BufReader, Cursor},
    path::{self, Path},
    time::Duration,
};

use futures_util::StreamExt;
use sevenz_rust2::{ArchiveReader, Password};

use crate::{
    builds::{self, BuildInfo, InstalledVersion},
    config::get_config,
    client::http_client,
    constant::{UPDATE_URLS, VERSIONS},
    utils::{ProgressBar, ProgressbarBase},
};

/// 单次请求（含读 body）的总超时；连接超时另有 `CLIENT` 上的 5s。
///
/// 实测 u04.thijn.ovh 只有 ~14 KB/s，`build66B660F1.7z` 是 4.0 MB，完整下载约 5 分钟；
/// 120s 会在中途掐断（"error decoding response body"）。这里给足 15 分钟，取消/断点见 DL-06。
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(15 * 60);

#[derive(Debug)]
pub enum DownloadError {
    UnknownVersion(String),
    NoSource { version: String, details: Vec<String> },
    Http { url: String, status: u16 },
    Network { url: String, detail: String },
    Empty(String),
    Unpack { detail: String },
    Io(io::Error),
}

impl fmt::Display for DownloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DownloadError::UnknownVersion(version) => {
                write!(f, "unknown client version: {version}")
            }
            DownloadError::NoSource { version, details } => write!(
                f,
                "no download source could provide {version}: {}",
                details.join(" | ")
            ),
            DownloadError::Http { url, status } => write!(f, "HTTP {status} for {url}"),
            DownloadError::Network { url, detail } => {
                write!(f, "network error for {url}: {detail}")
            }
            DownloadError::Empty(url) => write!(f, "empty response body from {url}"),
            DownloadError::Unpack { detail } => {
                write!(f, "failed to unpack the archive: {detail}")
            }
            DownloadError::Io(err) => write!(f, "io error: {err}"),
        }
    }
}

impl std::error::Error for DownloadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DownloadError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for DownloadError {
    fn from(value: io::Error) -> Self {
        DownloadError::Io(value)
    }
}

/// 候选静态文件地址（`files/build<ID>.7z`）。
fn archive_candidates(info: &BuildInfo) -> Vec<url::Url> {
    let mut urls = Vec::new();
    let mut push = |base: &url::Url| {
        if let Ok(url) = base.join(&format!("files/{}", builds::archive_file_name(info))) {
            if !urls.iter().any(|known| known == &url) {
                urls.push(url);
            }
        }
    };
    push(&get_config().internet.get_update_url());
    for base in UPDATE_URLS.iter() {
        push(base);
    }
    urls
}

async fn read_response(
    url: url::Url,
    response: reqwest::Response,
    progressbar: &mut dyn ProgressbarBase,
) -> Result<Vec<u8>, DownloadError> {
    let status = response.status();
    if !status.is_success() {
        return Err(DownloadError::Http {
            url: url.to_string(),
            status: status.as_u16(),
        });
    }

    let total = response.content_length().unwrap_or(0) as usize;
    progressbar.reset();
    progressbar.set_total(total);

    let mut data = Vec::with_capacity(total);
    let mut stream = response.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| DownloadError::Network {
            url: url.to_string(),
            detail: format!("{e:#}"),
        })?;
        data.extend_from_slice(&chunk);
        progressbar.update(chunk.len());
    }

    if data.is_empty() {
        return Err(DownloadError::Empty(url.to_string()));
    }
    Ok(data)
}

async fn try_get(url: &url::Url, progressbar: &mut dyn ProgressbarBase) -> Result<Vec<u8>, DownloadError> {
    let response = http_client()
        .get(url.clone())
        .timeout(DOWNLOAD_TIMEOUT)
        .send()
        .await
        .map_err(|e| DownloadError::Network {
            url: url.to_string(),
            detail: format!("{e:#}"),
        })?;
    read_response(url.clone(), response, progressbar).await
}

/// txit.top 的私有接口：`POST /download/` + multipart `json={"version","password"}`。
async fn try_mirror_post(
    base: &url::Url,
    version: &str,
    progressbar: &mut dyn ProgressbarBase,
) -> Result<Vec<u8>, DownloadError> {
    let url = base.join("download/").map_err(|e| DownloadError::Network {
        url: base.to_string(),
        detail: e.to_string(),
    })?;
    let payload = serde_json::json!({
        "version": version,
        "password": get_config().internet.password.unwrap_or_default(),
    });

    let response = http_client()
        .post(url.clone())
        .timeout(DOWNLOAD_TIMEOUT)
        .multipart(reqwest::multipart::Form::new().text("json", payload.to_string()))
        .send()
        .await
        .map_err(|e| DownloadError::Network {
            url: url.to_string(),
            detail: format!("{e:#}"),
        })?;
    read_response(url, response, progressbar).await
}

/// 下载指定版本的客户端包（7z 字节）。
pub async fn download_archive(
    version: &str,
    progressbar: Option<&mut dyn ProgressbarBase>,
) -> Result<Vec<u8>, DownloadError> {
    let info =
        builds::find(version).ok_or_else(|| DownloadError::UnknownVersion(version.to_string()))?;
    let mut default_progressbar = ProgressBar::default();
    let progressbar = progressbar.unwrap_or(&mut default_progressbar);

    let mut details = Vec::new();
    for url in archive_candidates(info) {
        match try_get(&url, &mut *progressbar).await {
            Ok(data) => return Ok(data),
            Err(err) => {
                tracing::warn!(%url, error = %err, "download source failed");
                details.push(err.to_string());
            }
        }
    }

    // 静态镜像都失败后再试 txit 的私有协议；对 u04 这类静态镜像发 POST 只会拿到空 200，
    // 所以只在「配置的不是内置静态镜像」时才尝试。
    let base = get_config().internet.get_update_url();
    let is_static_mirror = UPDATE_URLS
        .iter()
        .any(|known| known.host_str() == base.host_str());
    if !is_static_mirror {
        match try_mirror_post(&base, version, &mut *progressbar).await {
            Ok(data) => return Ok(data),
            Err(err) => details.push(err.to_string()),
        }
    }

    Err(DownloadError::NoSource {
        version: version.to_string(),
        details,
    })
}

/// 从 7z 包根读取 `version.txt`（u04 上内容是 build id）。
fn read_build_id(data: &[u8]) -> Result<String, DownloadError> {
    let mut reader = ArchiveReader::new(BufReader::new(Cursor::new(data)), Password::empty())
        .map_err(|e| DownloadError::Unpack {
            detail: format!("open 7z: {e}"),
        })?;
    let bytes = reader.read_file("version.txt").map_err(|e| DownloadError::Unpack {
        detail: format!("read version.txt: {e}"),
    })?;
    let text = String::from_utf8(bytes).map_err(|e| DownloadError::Unpack {
        detail: format!("version.txt is not UTF-8: {e}"),
    })?;
    Ok(text.trim().to_string())
}

/// 把已下载的包安装到 `appdata/versions/<version>`。
pub fn install_archive(version: &str, data: &[u8]) -> Result<InstalledVersion, DownloadError> {
    let info =
        builds::find(version).ok_or_else(|| DownloadError::UnknownVersion(version.to_string()))?;
    if data.is_empty() {
        return Err(DownloadError::Empty(version.to_string()));
    }

    let build_id = read_build_id(data)?;
    let staged = VERSIONS.join(format!(".tmp-{}-{}", info.version, std::process::id()));
    if staged.exists() {
        let _ = std::fs::remove_dir_all(&staged);
    }
    std::fs::create_dir_all(&staged)?;

    let unpacked = (|| -> Result<(), DownloadError> {
        sevenz_rust2::decompress(BufReader::new(Cursor::new(data)), &staged).map_err(|e| {
            DownloadError::Unpack {
                detail: format!("{e}"),
            }
        })?;
        if !staged.join("vcmp-game.dll").is_file() {
            return Err(DownloadError::Unpack {
                detail: "vcmp-game.dll is missing from the archive".to_string(),
            });
        }
        Ok(())
    })();

    if let Err(err) = unpacked {
        let _ = std::fs::remove_dir_all(&staged);
        return Err(err);
    }

    let target = VERSIONS.join(info.version);
    replace_dir(&target, &staged)?;

    let absolute = path::absolute(&target)?;
    Ok(InstalledVersion {
        version: info.version.to_string(),
        build_id,
        path: absolute.to_string_lossy().to_string(),
    })
}

/// 用 `staged` 原子替换 `target`；失败时把旧目录还原。
fn replace_dir(target: &Path, staged: &Path) -> io::Result<()> {
    let backup = target.with_file_name(format!(
        "{}.old",
        target
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_else(|| "version".to_string())
    ));
    if backup.exists() {
        std::fs::remove_dir_all(&backup)?;
    }

    let had_target = target.exists();
    if had_target {
        std::fs::rename(target, &backup)?;
    }

    match std::fs::rename(staged, target) {
        Ok(()) => {
            if had_target {
                let _ = std::fs::remove_dir_all(&backup);
            }
            Ok(())
        }
        Err(err) => {
            if had_target {
                let _ = std::fs::rename(&backup, target);
            }
            Err(err)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn unique_root(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "vcmp-launcher-test-{}-{name}",
            std::process::id()
        ))
    }

    #[test]
    fn replace_dir_swaps_contents() {
        let root = unique_root("replace");
        let target = root.join("0.4.7.1");
        let staged = root.join(".tmp-0.4.7.1");
        fs::create_dir_all(&target).unwrap();
        fs::write(target.join("old.dll"), b"old").unwrap();
        fs::create_dir_all(&staged).unwrap();
        fs::write(staged.join("new.dll"), b"new").unwrap();

        replace_dir(&target, &staged).unwrap();

        assert!(target.join("new.dll").exists());
        assert!(!target.join("old.dll").exists());
        assert!(!staged.exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn archive_candidates_include_static_mirrors() {
        crate::config::init_config();
        let info = builds::find("0.4.7.1").unwrap();
        let urls = archive_candidates(info);
        assert!(urls
            .iter()
            .any(|url| url.as_str() == "http://u04.thijn.ovh/files/build66B660F1.7z"));
        assert!(urls.iter().any(|url| url.as_str().contains("u04.vc-mp.org")));
    }

    /// 真正下载 0.4.7.1 并安装到 `runner/appdata`，验证镜像、7z、原子替换整条链路。
    /// 默认忽略；手动跑：`cargo test -p launcher_core -- --ignored e2e_download_and_install`。
    #[test]
    #[ignore = "hits the network"]
    fn e2e_download_and_install() {
        crate::config::init_config();
        let runtime = tokio::runtime::Runtime::new().expect("tokio runtime");
        let data = runtime
            .block_on(download_archive("0.4.7.1", None))
            .expect("download 0.4.7.1");
        assert!(data.len() > 1024 * 1024, "archive too small: {} bytes", data.len());

        let installed = install_archive("0.4.7.1", &data).expect("install 0.4.7.1");
        assert_eq!(installed.build_id, "66B660F1");
        let dll = std::path::Path::new(&installed.path).join("vcmp-game.dll");
        assert!(dll.is_file(), "missing {}", dll.display());
    }

    #[test]
    fn install_rejects_unknown_version() {
        let err = install_archive("9.9.9.9", b"not-a-7z").unwrap_err();
        assert!(matches!(err, DownloadError::UnknownVersion(_)));
    }
}
