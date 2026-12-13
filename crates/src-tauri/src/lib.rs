use std::sync::OnceLock;

use tauri::{AppHandle, Manager};

pub mod bridge;
pub mod state;
pub mod utils;

pub static APP_HANDLE: OnceLock<&'static AppHandle> = OnceLock::new();

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub async fn run() -> tauri::Result<()> {
    launcher_core::logger::init(
        launcher_core::logger::LoggerConfig::default().with_file_log(true),
    );
    launcher_core::config::init_config();
    launcher_core::launch::init();
    launcher_core::database::init_database().await;
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            bridge::get_config,
            bridge::set_config,
            bridge::fetch_internet_servers,
            bridge::ping_server,
            bridge::pick_game_exe,
            bridge::list_versions,
            bridge::list_installed_versions,
            bridge::scan_legacy_versions,
            bridge::download_version,
            bridge::cancel_download,
            bridge::random_object_id,
            bridge::list_favourites,
            bridge::add_favourite,
            bridge::remove_favourite,
            bridge::list_history,
            bridge::read_vcmp_config,
            bridge::pick_vcmp_config,
            bridge::save_vcmp_config,
            bridge::launch
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
    Ok(())
}
