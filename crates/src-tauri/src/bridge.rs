// use launcher_core::config::Config;

use std::{
    collections::HashMap,
    process::Stdio,
    sync::{Arc, Mutex, OnceLock},
};

use launcher_core::models::{Server, ServerInfo};
use tokio::sync::Notify;
use tauri::{AppHandle, Emitter};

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

#[derive(serde::Serialize)]
pub struct StoreDownloadResult {
    pub cancelled: bool,
    pub exit_code: Option<i32>,
}

/// 在启动游戏前调用内嵌的 vcmp_downloader，把服务器的 store 资源下载到
/// `<ROOT>/game_data/store`。进度通过 `echo_id` 同名事件转发（JSON progress 行）。
#[tauri::command]
pub async fn download_store(
    app: AppHandle,
    server: Server,
    version: String,
    password: Option<String>,
    echo_id: String,
) -> Result<StoreDownloadResult, String> {
    let target = launcher_core::store_download::target_for_version(&version)
        .ok_or_else(|| format!("客户端版本 {version} 暂不支持资源下载"))?;
    let downloader = launcher_core::constant::VCMP_DOWNLOADER_PATH.to_path_buf();
    let metadata = std::fs::metadata(&downloader)
        .map_err(|error| format!("找不到资源下载器 {}: {error}", downloader.display()))?;
    if metadata.len() == 0 {
        return Err("资源下载器尚未构建（vcmp_downloader.exe 为空）".to_string());
    }
    let store_dir = launcher_core::store_download::store_dir();
    std::fs::create_dir_all(&store_dir)
        .map_err(|error| format!("无法创建 store 目录 {}: {error}", store_dir.display()))?;

    let mut command = tokio::process::Command::new(&downloader);
    command
        .arg("download")
        .arg("--host")
        .arg(&server.ip)
        .arg("--port")
        .arg(server.port.to_string())
        .arg("--target")
        .arg(target)
        .arg("--out")
        .arg(&store_dir)
        .arg("--name")
        .arg(launcher_core::store_download::bot_name())
        .arg("--progress-json")
        .arg("--progress-interval")
        .arg("0.25")
        .arg("--timeout")
        .arg("1800")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(password) = password
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        command.arg("--password").arg(password);
    }
    #[cfg(target_os = "windows")]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = command
        .spawn()
        .map_err(|error| format!("启动资源下载器失败: {error}"))?;
    let notify = Arc::new(Notify::new());
    if let Ok(mut map) = download_cancels().lock() {
        map.insert(echo_id.clone(), notify.clone());
    }
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "资源下载器 stdout 未捕获".to_string())?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| "资源下载器 stderr 未捕获".to_string())?;

    let app_for_stdout = app.clone();
    let echo_for_stdout = echo_id.clone();
    let stdout_task = tokio::spawn(async move {
        use tokio::io::AsyncBufReadExt;

        let mut reader = tokio::io::BufReader::new(stdout).lines();
        let mut tail = Vec::new();
        let mut failed_files = None;
        while let Ok(Some(line)) = reader.next_line().await {
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(&line) {
                match value.get("type").and_then(|field| field.as_str()) {
                    Some("progress") => {
                        let _ = app_for_stdout.emit(&echo_for_stdout, value);
                        continue;
                    }
                    Some("download_done") => {
                        failed_files = value.get("failed").and_then(|field| field.as_u64());
                        continue;
                    }
                    _ => {}
                }
            }
            tail.push(line);
            if tail.len() > 40 {
                tail.remove(0);
            }
        }
        (tail, failed_files)
    });
    let stderr_task = tokio::spawn(async move {
        use tokio::io::AsyncBufReadExt;

        let mut reader = tokio::io::BufReader::new(stderr).lines();
        let mut tail = Vec::new();
        while let Ok(Some(line)) = reader.next_line().await {
            tail.push(line);
            if tail.len() > 40 {
                tail.remove(0);
            }
        }
        tail
    });

    let wait_result = tokio::select! {
        result = child.wait() => Some(result),
        _ = notify.notified() => {
            let _ = child.kill().await;
            None
        }
    };

    if let Ok(mut map) = download_cancels().lock() {
        if map
            .get(&echo_id)
            .is_some_and(|existing| Arc::ptr_eq(existing, &notify))
        {
            map.remove(&echo_id);
        }
    }

    let (stdout_tail, failed_files) = stdout_task.await.unwrap_or_default();
    let stderr_tail = stderr_task.await.unwrap_or_default();

    match wait_result {
        None => Ok(StoreDownloadResult {
            cancelled: true,
            exit_code: None,
        }),
        Some(Ok(status)) => {
            if status.success() && failed_files.unwrap_or(0) == 0 {
                Ok(StoreDownloadResult {
                    cancelled: false,
                    exit_code: status.code(),
                })
            } else {
                let mut detail = stderr_tail.join("\n");
                if detail.is_empty() {
                    detail = stdout_tail.join("\n");
                }
                if detail.is_empty() {
                    detail = "下载器没有输出错误信息".to_string();
                }
                if status.success() {
                    Err(format!(
                        "资源下载不完整（{} 个文件失败）：{detail}",
                        failed_files.unwrap_or(0)
                    ))
                } else {
                    Err(format!(
                        "资源下载失败（退出码 {:?}）：{detail}",
                        status.code()
                    ))
                }
            }
        }
        Some(Err(error)) => Err(format!("等待资源下载器失败: {error}")),
    }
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
pub async fn launch(
    server: Server,
    version: &str,
    password: Option<String>,
    username: Option<String>,
) -> tauri::Result<u32> {
    let pid = launcher_core::launch::launch(server.clone(), version, password, username)?;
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

/// 读取 <ROOT>/game_data/vcmp_config.txt；不存在/为空时先写入内置默认配置。
#[tauri::command]
pub fn read_vcmp_config() -> Result<VcmpConfigFile, String> {
    let (path, content) =
        launcher_core::vcmp_config::read_to_string().map_err(|error| error.to_string())?;
    Ok(VcmpConfigFile {
        path: path.to_string_lossy().to_string(),
        content,
        exists: true,
    })
}

/// 保存 VC:MP 客户端配置到 <ROOT>/game_data/vcmp_config.txt。
#[tauri::command]
pub fn save_vcmp_config(content: String) -> Result<VcmpConfigFile, String> {
    let path = launcher_core::vcmp_config::write(&content).map_err(|error| error.to_string())?;
    Ok(VcmpConfigFile {
        path: path.to_string_lossy().to_string(),
        content,
        exists: true,
    })
}

/// 手动迁移：source 为空则用 %APPDATA%\VCMP\04beta，否则用指定目录（相对路径相对 exe 目录）。
#[tauri::command]
pub fn migrate_data(
    source: Option<String>,
) -> Result<launcher_core::appdata_migration::AppdataMigrationReport, String> {
    let source = source
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    match source {
        Some(raw) => {
            let path = std::path::PathBuf::from(raw);
            let path = if path.is_absolute() {
                path
            } else {
                launcher_core::constant::exe_dir().join(path)
            };
            launcher_core::appdata_migration::migrate_from(&path)
        }
        None => Ok(launcher_core::appdata_migration::migrate_appdata_data()),
    }
}

#[derive(serde::Serialize)]
pub struct LaunchState {
    /// 本次启动是否刚刚创建 .vcmp_launcher.toml（首次启动）。
    pub first_run: bool,
}

#[tauri::command]
pub fn get_launch_state() -> LaunchState {
    LaunchState {
        first_run: launcher_core::constant::first_run(),
    }
}

#[derive(serde::Serialize)]
pub struct BuildInfo {
    pub version: String,
    pub build_date: String,
    pub git_commit: String,
}

/// 关于页展示的版本 / 构建日期 / 提交号（构建时由 build.rs 注入）。
#[tauri::command]
pub fn get_build_info(app: tauri::AppHandle) -> BuildInfo {
    BuildInfo {
        version: app.package_info().version.to_string(),
        build_date: env!("VCMP_BUILD_DATE").to_string(),
        git_commit: env!("VCMP_GIT_COMMIT").to_string(),
    }
}

#[derive(serde::Serialize)]
pub struct DataRootInfo {
    /// 本次启动实际使用的数据根。
    pub current_root: String,
    /// 默认数据根（exe 同目录 .vcmp）。
    pub default_root: String,
    /// 下次启动将使用的数据根（按指针文件计算）。
    pub configured_root: String,
    /// exe 同目录的引导配置文件路径（.vcmp_launcher.toml，默认隐藏）。
    pub pointer_file: String,
    /// 本次启动的数据根来源：arg / env / pointer / default。
    pub source: String,
    /// 修改数据根后需要重启启动器才会切换。
    pub restart_required: bool,
    /// 旧 VC:MP 的默认数据目录（%APPDATA%\VCMP\04beta）。
    pub legacy_appdata_dir: String,
}

fn data_root_info() -> DataRootInfo {
    use launcher_core::constant::{self, RootSource};

    let current = constant::ROOT.to_path_buf();
    let default = constant::default_root();
    let configured = constant::configured_root();
    let source = constant::root_source();
    let restart_required = matches!(source, RootSource::Pointer | RootSource::Default)
        && current != configured;

    DataRootInfo {
        current_root: current.to_string_lossy().to_string(),
        default_root: default.to_string_lossy().to_string(),
        configured_root: configured.to_string_lossy().to_string(),
        pointer_file: constant::root_pointer_path()
            .to_string_lossy()
            .to_string(),
        source: source.as_str().to_string(),
        restart_required,
        legacy_appdata_dir: launcher_core::appdata_migration::legacy_appdata_dir()
            .map(|path| path.to_string_lossy().to_string())
            .unwrap_or_default(),
    }
}

#[tauri::command]
pub fn get_data_root() -> DataRootInfo {
    data_root_info()
}

/// 设置数据根（写 exe 同目录 .vcmp_launcher.toml；传空/None 恢复默认）。
/// 新根目录会立即创建并做可写检查；当前进程不会切换，重启启动器后生效。
#[tauri::command]
pub fn set_data_root(path: Option<String>) -> Result<DataRootInfo, String> {
    use launcher_core::constant::{self, RootSource};

    let source = constant::root_source();
    if matches!(source, RootSource::Arg) {
        return Err(
            "当前通过 --root 启动，无法在设置里修改数据目录；请修改启动参数。".to_string(),
        );
    }
    if matches!(source, RootSource::Env) {
        return Err(
            "当前通过环境变量 VCMP_LAUNCHER_ROOT 指定数据目录，请先移除或修改该环境变量。"
                .to_string(),
        );
    }

    let base = constant::exe_dir();
    let default = constant::default_root();
    let requested = path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    let root_to_write = match requested {
        Some(raw) => {
            let target = std::path::PathBuf::from(raw);
            let target = if target.is_absolute() {
                target
            } else {
                base.join(target)
            };
            let target = std::path::absolute(&target).map_err(|error| error.to_string())?;

            if target == default {
                None
            } else {
                std::fs::create_dir_all(&target).map_err(|error| {
                    format!("无法创建数据目录 {}: {error}", target.display())
                })?;
                let probe = target.join(".vcmp_write_test");
                std::fs::write(&probe, b"").map_err(|error| {
                    format!("数据目录不可写 {}: {error}", target.display())
                })?;
                let _ = std::fs::remove_file(&probe);
                Some(target.to_string_lossy().to_string())
            }
        }
        None => None,
    };

    constant::write_configured_root(root_to_write.as_deref()).map_err(|error| {
        format!(
            "无法写入 {}: {error}",
            constant::root_pointer_path().display()
        )
    })?;

    Ok(data_root_info())
}

#[tauri::command]
pub fn pick_data_root(app: tauri::AppHandle) -> Option<String> {
    pick_folder(app)
}

#[tauri::command]
pub fn pick_migration_source(app: tauri::AppHandle) -> Option<String> {
    pick_folder(app)
}

fn pick_folder(app: tauri::AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;

    app.dialog()
        .file()
        .blocking_pick_folder()
        .and_then(|path| path.into_path().ok())
        .map(|path| path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn scan_legacy_versions() -> Vec<String> {
    launcher_core::builds::import_legacy_versions()
}

