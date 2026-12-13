// use launcher_core::config::Config;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, OnceLock},
};

use launcher_core::models::{Server, ServerInfo};
use tokio::sync::Notify;
use tauri::AppHandle;

use crate::{state::TauriProgressbar, utils::object_id};

#[tauri::command]
pub fn get_config() -> launcher_core::config::Config {
    launcher_core::config::get_config()
}

#[tauri::command]
pub fn set_config(config: launcher_core::config::Config) -> tauri::Result<()> {
    launcher_core::config::save_config(&config)?;
    Ok(())
}

#[tauri::command]
pub async fn fetch_internet_servers() -> tauri::Result<Vec<launcher_core::models::Server>> {
    // 网络失败不再 panic，而是作为 command 错误返回给前端
    Ok(launcher_core::internet::fetch_internet_servers().await?)
}

#[tauri::command]
pub async fn ping_server(
    server: launcher_core::models::Server,
    millis: u64,
) -> tauri::Result<ServerInfo> {
    Ok(launcher_core::server::get_server_info(&server, millis).await?)
}

/// 让用户选择 GTA: Vice City 的可执行文件（原版启动器的 Browse）。
#[tauri::command]
pub async fn pick_game_exe(app: tauri::AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;

    app.dialog()
        .file()
        .add_filter("GTA: Vice City", &["exe"])
        .blocking_pick_file()
        .and_then(|path| path.into_path().ok())
        .map(|path| path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn list_versions() -> Vec<launcher_core::builds::VersionStatus> {
    launcher_core::builds::statuses()
}

#[tauri::command]
pub fn list_installed_versions() -> Vec<launcher_core::builds::InstalledVersion> {
    launcher_core::builds::installed()
}

static DOWNLOAD_CANCELS: OnceLock<Mutex<HashMap<String, Arc<Notify>>>> = OnceLock::new();

fn download_cancels() -> &'static Mutex<HashMap<String, Arc<Notify>>> {
    DOWNLOAD_CANCELS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 取消一个正在进行的下载（由前端在进度旁点“取消”触发）。
#[tauri::command]
pub fn cancel_download(echo_id: String) {
    if let Some(notify) = download_cancels()
        .lock()
        .ok()
        .and_then(|mut map| map.remove(&echo_id))
    {
        notify.notify_one();
    }
}

#[tauri::command]
pub async fn download_version(
    app_handle: AppHandle,
    version: &str,
    echo_id: &str,
) -> tauri::Result<launcher_core::builds::InstalledVersion> {
    let notify = Arc::new(Notify::new());
    if let Ok(mut map) = download_cancels().lock() {
        map.insert(echo_id.to_string(), notify.clone());
    }

    let mut progressbar = TauriProgressbar::new(echo_id.to_string(), app_handle);
    progressbar.set_status("Downloading");

    let download = async {
        let data = launcher_core::resource::download_archive(version, Some(&mut progressbar))
            .await
            .map_err(anyhow::Error::new)?;
        progressbar.set_status("Unpacking");
        let installed = launcher_core::resource::install_archive(version, &data)
            .map_err(anyhow::Error::new)?;
        progressbar.set_status("Done");
        Ok::<_, anyhow::Error>(installed)
    };
    tokio::pin!(download);

    let result = tokio::select! {
        res = &mut download => res,
        _ = notify.notified() => Err(anyhow::anyhow!("已取消")),
    };

    if let Ok(mut map) = download_cancels().lock() {
        map.remove(echo_id);
    }
    Ok(result?)
}

#[tauri::command]
pub fn random_object_id() -> String {
    object_id()
}

#[tauri::command]
pub async fn list_favourites() -> tauri::Result<Vec<launcher_core::models::ServerFromDatabase>> {
    Ok(launcher_core::database::get_database()
        .query_favourites()
        .await)
}

#[tauri::command]
pub async fn add_favourite(server: Server, password: Option<String>) -> tauri::Result<()> {
    let database = launcher_core::database::get_database();
    match password {
        Some(password) if !password.is_empty() => {
            database.add_favourite_with_password(&server, password).await
        }
        _ => database.add_favourite(&server).await,
    }
    Ok(())
}

#[tauri::command]
pub async fn remove_favourite(server: Server) -> tauri::Result<()> {
    launcher_core::database::get_database()
        .remove_favourite(&server)
        .await;
    Ok(())
}

#[tauri::command]
pub async fn list_history(limit: usize) -> tauri::Result<Vec<launcher_core::models::HistoryServerFromDatabase>> {
    Ok(launcher_core::database::get_database()
        .query_history(0, limit)
        .await)
}

#[tauri::command]
pub async fn launch(server: Server, version: &str, password: Option<String>) -> tauri::Result<u32> {
    let pid = launcher_core::launch::launch(server.clone(), version, password)?;
    // 原版浏览器会在 History 里留下“刚加入过的服务器”。
    let _ = launcher_core::database::get_database()
        .insert_history(&server, version)
        .await;
    Ok(pid)
}
#[derive(serde::Serialize)]
pub struct VcmpConfigFile {
    pub path: String,
    pub content: String,
    pub exists: bool,
}

fn vcmp_config_path(custom: Option<&str>) -> Result<std::path::PathBuf, String> {
    if let Some(path) = custom {
        let path = path.trim();
        if !path.is_empty() {
            return Ok(std::path::PathBuf::from(path));
        }
    }

    let mut candidates = Vec::new();
    let mut default_path = None;

    // 优先使用游戏目录下的 VCMP（便于便携安装，也不会写用户 AppData）。
    if let Some(game_dir) = launcher_core::config::get_config().game.game_dir() {
        let base = game_dir.join("VCMP");
        let preferred = base.join("04beta").join("vcmp_config.txt");
        default_path.get_or_insert(preferred.clone());
        candidates.push(preferred);
        if let Ok(entries) = std::fs::read_dir(&base) {
            for entry in entries.flatten() {
                candidates.push(entry.path().join("vcmp_config.txt"));
            }
        }
    }

    // 旧版客户端可能已经把配置写在 %APPDATA%\VCMP\<version>\，作为回退。
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let base = std::path::PathBuf::from(appdata).join("VCMP");
        let preferred = base.join("04beta").join("vcmp_config.txt");
        default_path.get_or_insert(preferred.clone());
        candidates.push(preferred);
        if let Ok(entries) = std::fs::read_dir(&base) {
            for entry in entries.flatten() {
                candidates.push(entry.path().join("vcmp_config.txt"));
            }
        }
    }

    for candidate in &candidates {
        if candidate.exists() {
            return Ok(candidate.clone());
        }
    }
    default_path
        .or_else(|| candidates.into_iter().next())
        .ok_or_else(|| "找不到 VC:MP 配置目录".to_string())
}

/// 读取 \VCMP\04beta\vcmp_config.txt（找不到时自动尝试 VCMP 下其他版本目录）。
#[tauri::command]
pub fn read_vcmp_config(path: Option<String>) -> Result<VcmpConfigFile, String> {
    let path = vcmp_config_path(path.as_deref())?;
    let exists = path.exists();
    let content = if exists {
        std::fs::read_to_string(&path).map_err(|error| error.to_string())?
    } else {
        String::new()
    };
    Ok(VcmpConfigFile {
        path: path.to_string_lossy().to_string(),
        content,
        exists,
    })
}

/// 保存 VC:MP 客户端配置（文件不存在时创建）。
#[tauri::command]
pub fn save_vcmp_config(
    content: String,
    path: Option<String>,
) -> Result<VcmpConfigFile, String> {
    let path = vcmp_config_path(path.as_deref())?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    std::fs::write(&path, content).map_err(|error| error.to_string())?;
    Ok(VcmpConfigFile {
        path: path.to_string_lossy().to_string(),
        content: std::fs::read_to_string(&path).map_err(|error| error.to_string())?,
        exists: true,
    })
}


#[tauri::command]
pub fn scan_legacy_versions() -> Vec<String> {
    launcher_core::builds::import_legacy_versions()
}

#[tauri::command]
pub async fn pick_vcmp_config(app: tauri::AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;

    app.dialog()
        .file()
        .add_filter("VC:MP config", &["txt", "ini"])
        .blocking_pick_file()
        .and_then(|path| path.into_path().ok())
        .map(|path| path.to_string_lossy().to_string())
}

