use std::sync::OnceLock;

use tauri::{AppHandle, Manager};

pub mod bridge;
pub mod state;
pub mod utils;

pub static APP_HANDLE: OnceLock<&'static AppHandle> = OnceLock::new();

/// release 是 windows 子系统，没有控制台；启动失败（典型是 Win7 没装 WebView2）
/// 时用原生 MessageBox 把原因显示出来，而不是静默退出。
#[cfg(windows)]
fn show_startup_error(message: &str) {
    use windows::core::PCWSTR;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};

    let title: Vec<u16> = "VCMP Launcher".encode_utf16().chain(std::iter::once(0)).collect();
    let text: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let _ = MessageBoxW(
            None,
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}

/// 重复启动时给一个系统提示音（第一个实例会收到 single-instance 回调）。
#[cfg(windows)]
fn play_already_running_sound() {
    use windows::Win32::System::Diagnostics::Debug::MessageBeep;
    use windows::Win32::UI::WindowsAndMessaging::MB_ICONINFORMATION;

    unsafe {
        let _ = MessageBeep(MB_ICONINFORMATION);
    }
}

#[cfg(not(windows))]
fn play_already_running_sound() {}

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
            play_already_running_sound();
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
            bridge::download_store,
            bridge::cancel_download,
            bridge::random_object_id,
            bridge::list_favourites,
            bridge::add_favourite,
            bridge::remove_favourite,
            bridge::list_history,
            bridge::read_vcmp_config,
            bridge::save_vcmp_config,
            bridge::migrate_data,
            bridge::get_launch_state,
            bridge::get_build_info,
            bridge::get_data_root,
            bridge::set_data_root,
            bridge::pick_data_root,
            bridge::pick_migration_source,
            bridge::launch
        ])
        .run(tauri::generate_context!())
        .map_err(|error| {
            #[cfg(windows)]
            show_startup_error(&format!(
                "启动器启动失败：{error}\n\n如果是 Windows 7，请确认系统为 64 位 Win7 SP1，已安装 KB3080149（x64 下载 id=48636）以及 WebView2 Runtime 109（微软最后支持 Windows 7 的版本）。"
            ));
            error
        })
        .expect("error while running tauri application");
    Ok(())
}
