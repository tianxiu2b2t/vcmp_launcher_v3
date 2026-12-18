use std::path::{self, Path};

use tracing::{Level, event};

use crate::constant::{SYMLINK_DIRS, SYMLINK_FILES, VERSIONS};

fn create_symlink_for_file(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> anyhow::Result<()> {
    let src = path::absolute(src.as_ref())?;
    let dst = path::absolute(dst.as_ref())?;
    // remove link first
    if dst.exists() {
        std::fs::remove_file(&dst)?;
    }
    // if src is not exists, create file
    if !src.exists() {
        std::fs::write(&src, b"")?;
    }
    // #[cfg(target_family = "windows")]
    // std::os::windows::fs::symlink_file(src, dst)?;
    // #[cfg(not(target_family = "windows"))]
    // std::os::unix::fs::symlink(src, dst)?;3
    std::fs::hard_link(src, dst)?;
    Ok(())
}

/// 在 Windows 上创建目录联接（junction）。
///
/// v2 用的是 nightly-only 的 `std::os::windows::fs::junction_point`，会把整个
/// workspace 锁在 nightly（Q7 要求尽量 stable）。这里改用系统自带的
/// `mklink /J`：Win7+ 可用、无需管理员权限，也不引入新依赖。
#[cfg(target_family = "windows")]
fn create_junction(target: &Path, link: &Path) -> std::io::Result<()> {
    use std::os::windows::process::CommandExt;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let status = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .creation_flags(CREATE_NO_WINDOW)
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!(
            "`mklink /J {}` -> `{}` failed: {status}",
            link.display(),
            target.display()
        )))
    }
}

fn create_symlink_for_dir(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> anyhow::Result<()> {
    let src = path::absolute(src.as_ref())?;
    let dst = path::absolute(dst.as_ref())?;
    // remove link first
    if dst.exists() {
        // for to remove
        std::fs::remove_dir_all(&dst)?;
    }
    // if src is not exists, create dir
    if !src.exists() {
        std::fs::create_dir_all(&src)?;
    }
    #[cfg(target_family = "windows")]
    if let Err(e) = create_junction(&src, &dst) {
        // 建不了 junction（例如 cmd/mklink 不可用）就退化成真实目录：
        // 游戏仍能启动，只是 serverlogs/store 不再跨版本共享。
        event!(
            Level::WARN,
            "Failed to create junction {} -> {}: {}; fallback to plain directory",
            dst.display(),
            src.display(),
            e
        );
        std::fs::create_dir_all(&dst)?;
    }
    Ok(())
}

pub fn create_symlink(version: &str) -> anyhow::Result<()> {
    // vcmp_config.txt 由启动器统一维护，缺失/为空时先写入默认配置，
    // 再硬链接到版本目录，避免游戏看到空配置。
    crate::vcmp_config::ensure_default()
        .map_err(|error| anyhow::anyhow!("failed to create default vcmp_config.txt: {error}"))?;

    let version_path = VERSIONS.join(version);
    for dir in SYMLINK_DIRS.iter() {
        let link = path::absolute(version_path.join(dir))?;
        let target = path::absolute(crate::constant::GAME_DATA.join(dir))?;
        match create_symlink_for_dir(target, link) {
            Ok(_) => {}
            Err(e) => {
                event!(Level::ERROR, "Failed to create symlink for {}: {}", dir, e);
            }
        }
    }

    for file in SYMLINK_FILES.iter() {
        let link = path::absolute(version_path.join(file))?;
        let target = path::absolute(crate::constant::GAME_DATA.join(file))?;
        match create_symlink_for_file(target, link) {
            Ok(_) => {}
            Err(e) => {
                event!(Level::ERROR, "Failed to create symlink for {}: {}", file, e);
            }
        }
    }

    // create symlink
    // so VERSIONS/version/serverlogs -> GAME_DATA/serverlogs
    // and VERSIONS/version/serverlogs -> GAME_DATA/serverlogs

    Ok(())
}