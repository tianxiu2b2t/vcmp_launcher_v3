use std::{io::{BufRead, BufReader, Read}, path};

use tracing::event;

use crate::{config::get_config, constant::{GAME_DATA, VCMP_CORE, VCMP_CORE_PATH, VCMP_DOWNLOADER, VCMP_DOWNLOADER_PATH, VERSIONS}, link::create_symlink, models::Server, utils::is_empty};

fn unpack_binary(label: &str, path: &std::path::Path, bytes: &[u8]) {
    match std::fs::write(path, bytes) {
        Ok(_) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Ok(metadata) = std::fs::metadata(path) {
                    let mut permissions = metadata.permissions();
                    permissions.set_mode(0o755);
                    let _ = std::fs::set_permissions(path, permissions);
                }
            }
            event!(tracing::Level::INFO, "Unpacked {}", label)
        }
        Err(e) => event!(tracing::Level::ERROR, "Failed to unpack {}: {}", label, e),
    }
}

pub fn unpack() {
    unpack_binary("vcmp-core", VCMP_CORE_PATH.as_path(), VCMP_CORE);
    unpack_binary("vcmp-downloader", VCMP_DOWNLOADER_PATH.as_path(), VCMP_DOWNLOADER);
}

pub fn init() {
    unpack();

    // 先把旧 %APPDATA%\VCMP\04beta 里的数据（配置/日志/serverlogs/store 等）
    // 迁移到 <ROOT>/game_data；必须在 ensure_default 之前，避免默认配置先占位。
    let migration = crate::appdata_migration::migrate_appdata_data();
    if migration.copied_files > 0 || migration.copied_dirs > 0 {
        event!(
            tracing::Level::INFO,
            "Migrated AppData VC:MP data from {:?}: {} files, {} dirs (skipped {})",
            migration.source,
            migration.copied_files,
            migration.copied_dirs,
            migration.skipped
        );
    }
    for error in &migration.errors {
        event!(tracing::Level::WARN, "AppData migration: {}", error);
    }

    if let Err(error) = crate::vcmp_config::ensure_default() {
        event!(
            tracing::Level::ERROR,
            "Failed to create default vcmp_config.txt: {}",
            error
        );
    }
}

fn resolve_ipv4(host: &str, port: u16) -> anyhow::Result<std::net::Ipv4Addr> {
    use std::net::{IpAddr, ToSocketAddrs};

    if let Ok(ip) = host.parse::<std::net::Ipv4Addr>() {
        return Ok(ip);
    }
    (host, port)
        .to_socket_addrs()?
        .find_map(|addr| match addr.ip() {
            IpAddr::V4(ip) => Some(ip),
            IpAddr::V6(_) => None,
        })
        .ok_or_else(|| anyhow::anyhow!("no IPv4 address for {host}"))
}

pub fn launch(
    server: Server,
    version: impl Into<String>,
    password: Option<String>,
    username: Option<String>,
) -> anyhow::Result<u32> {
    let version = version.into();
    let config = get_config();
    // 启动对话框里选择的玩家配置优先；没有传时回退到设置里的当前用户名。
    let username = username
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .or_else(|| {
            config
                .game
                .username
                .as_ref()
                .map(|name| name.trim().to_string())
                .filter(|name| !name.is_empty())
        })
        .ok_or_else(|| anyhow::anyhow!("Username not set in config"))?;
    let ref_game = config.game.get_game_exe();
    let gta_exe = match ref_game.as_ref() {
        Some(path) => path,
        None => Err(anyhow::anyhow!("GTA exe path not set in config"))?,
    };
    let version_path = VERSIONS.join(&version);
    let dll_file = version_path.join("vcmp-game.dll");
    // create symlink to game data
    match create_symlink(&version) {
        Ok(_) => event!(tracing::Level::INFO, "Created symlink for version {}", version),
        Err(e) => {
            event!(tracing::Level::ERROR, "Failed to create symlink for version {}: {}", version, e);
            return Err(e);
        },
    };
    // copy some version to game dir
    // overwrite .appdata
    let appdata_file = GAME_DATA.join(".appdata");
    // write ../../
    std::fs::write(appdata_file, "\x00../../")?;

    // vcmp_core 只接收 IPv4，所以主机名先在这里解析。
    let ip = resolve_ipv4(&server.ip, server.port)?;

    // std
    let args = vec![
        "--gta-exe".to_string(),
        gta_exe.to_string_lossy().to_string(),
        "--dll-file".to_string(),
        path::absolute(dll_file)?.to_str().unwrap().to_string(),
        "--username".to_string(),
        username.clone(),
        "--ip".to_string(),
        ip.to_string(),
        "--port".to_string(),
        server.port.to_string(),
    ];

    let password_args = if is_empty(&password) {
        vec![]
    } else {
        vec!["--password".to_string(), password.unwrap()]
    };

    let merged_args = args.into_iter().chain(password_args).collect::<Vec<String>>();
    event!(tracing::Level::INFO, "Launching vcmp-core with args: {:?}", merged_args);

    let mut vcmp_core = std::process::Command::new(VCMP_CORE_PATH.to_path_buf());
    vcmp_core
        .args(merged_args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;

        // vcmp_core 是控制台子系统程序；启动器是 GUI 子系统，不创建窗口的话
        // Windows 会给子进程弹出黑色 cmd 窗口。CREATE_NO_WINDOW 让它没有控制台窗口，
        // 同时 stdout/stderr 管道仍然可用（启动器靠它读取 pid / 错误）。
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        vcmp_core.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = vcmp_core
        .spawn()
        .map_err(|e| anyhow::anyhow!("Failed to launch vcmp-core: {e}"))?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| anyhow::anyhow!("vcmp-core stdout was not captured"))?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| anyhow::anyhow!("vcmp-core stderr was not captured"))?;

    // vcmp-core 成功时先打印 `pid: <n>` 再退出；失败时只写 stderr 并以非 0 退出。
    // 旧实现把「没读到 pid」当成 Ok(0)，前端因此永远显示启动成功（INJ-03）。
    let mut reader = BufReader::new(stdout);
    let mut line = String::new();
    while reader.read_line(&mut line).unwrap_or(0) > 0 {
        if let Some(pid) = line.trim().strip_prefix("pid: ") {
            if let Ok(pid) = pid.parse::<u32>() {
                return Ok(pid);
            }
        }
        line.clear();
    }

    let status = child.wait()?;
    let mut error_text = String::new();
    let _ = BufReader::new(stderr).read_to_string(&mut error_text);
    Err(anyhow::anyhow!(
        "vcmp-core failed ({status}): {}",
        if error_text.trim().is_empty() {
            "no stderr output".to_string()
        } else {
            error_text.trim().to_string()
        }
    ))

        
        

}