// use launcher_core::config::Config;

use launcher_core::models::{Server, ServerInfo};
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

#[tauri::command]
pub async fn download_version(
    app_handle: AppHandle,
    version: &str,
    echo_id: &str,
) -> tauri::Result<launcher_core::builds::InstalledVersion> {
    let mut progressbar = TauriProgressbar::new(echo_id.to_string(), app_handle);
    progressbar.set_status("Downloading");
    let data = launcher_core::resource::download_archive(version, Some(&mut progressbar))
        .await
        .map_err(anyhow::Error::new)?;
    progressbar.set_status("Unpacking");
    let installed = launcher_core::resource::install_archive(version, &data)
        .map_err(anyhow::Error::new)?;
    progressbar.set_status("Done");
    Ok(installed)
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