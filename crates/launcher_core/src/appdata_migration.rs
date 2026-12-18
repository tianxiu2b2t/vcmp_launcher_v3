use std::path::{Path, PathBuf};

use crate::constant::GAME_DATA;
use crate::vcmp_config::{DEFAULT_VCMP_CONFIG, VCMP_CONFIG_FILE};

/// VC:MP 0.4 在 Windows 上的默认 AppData 目录名。
pub const LEGACY_VERSION_DIR: &str = "04beta";
/// 由启动器自己控制的文件，不参与迁移。
pub const LAUNCHER_MANAGED_FILES: &[&str] = &[".appdata"];
/// 只迁移 VC:MP 的运行数据（客户端版本/二进制不迁移，版本用“搜索旧目录”单独导入）。
pub const MIGRATE_DIRS: &[&str] = &["serverlogs", "store"];
pub const MIGRATE_FILES: &[&str] = &["vcmp_config.txt", "debuglog.txt"];

#[derive(Debug, Clone, serde::Serialize)]
pub struct AppdataMigrationReport {
    /// 实际迁移来源（%APPDATA%\\VCMP\\04beta）；不存在时为 None。
    pub source: Option<String>,
    pub copied_files: usize,
    pub copied_dirs: usize,
    pub skipped: usize,
    pub errors: Vec<String>,
}

impl AppdataMigrationReport {
    fn empty() -> Self {
        Self {
            source: None,
            copied_files: 0,
            copied_dirs: 0,
            skipped: 0,
            errors: Vec::new(),
        }
    }
}

pub fn legacy_appdata_dir() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    if appdata.is_empty() {
        return None;
    }
    Some(
        PathBuf::from(appdata)
            .join("VCMP")
            .join(LEGACY_VERSION_DIR),
    )
}

/// 从任意来源目录把启动器尚未拥有的文件复制到 <ROOT>/game_data。
///
/// 规则（非破坏性）：
/// - 只复制目标不存在的文件/目录；已存在且非空的文件不覆盖；
/// - 目标是空文件时允许覆盖；
/// - 目标 vcmp_config.txt 仍等于内置默认配置、而来源里有非空且不同的配置时，用来源覆盖；
/// - 跳过 .appdata（启动器会在启动时重写它）；
/// - 不删除来源目录。
pub fn migrate_from(source: &Path) -> Result<AppdataMigrationReport, String> {
    if !source.is_dir() {
        return Err(format!("迁移来源目录不存在：{}", source.display()));
    }
    // 允许直接选择 ROOT（包含 game_data/），也允许选择 04beta 这类数据目录。
    let effective = if source.join("game_data").is_dir() {
        source.join("game_data")
    } else {
        source.to_path_buf()
    };
    let mut report = migrate_tree(&effective, &GAME_DATA);
    report.source = Some(source.to_string_lossy().to_string());
    Ok(report)
}

/// 默认迁移来源：%APPDATA%\\VCMP\\04beta；不存在时返回空报告。
pub fn migrate_appdata_data() -> AppdataMigrationReport {
    let Some(source) = legacy_appdata_dir() else {
        return AppdataMigrationReport::empty();
    };
    if !source.is_dir() {
        return AppdataMigrationReport::empty();
    }
    migrate_from(&source).unwrap_or_else(|error| {
        let mut report = AppdataMigrationReport::empty();
        report.source = Some(source.to_string_lossy().to_string());
        report.errors.push(error);
        report
    })
}

fn migrate_tree(source: &Path, dest: &Path) -> AppdataMigrationReport {
    let mut report = AppdataMigrationReport::empty();
    match std::fs::create_dir_all(dest) {
        Ok(_) => {}
        Err(error) => {
            report
                .errors
                .push(format!("create {}: {error}", dest.display()));
            return report;
        }
    }

    let entries = match std::fs::read_dir(source) {
        Ok(entries) => entries,
        Err(error) => {
            report
                .errors
                .push(format!("read {}: {error}", source.display()));
            return report;
        }
    };

    for entry in entries.flatten() {
        let name = entry.file_name();
        if LAUNCHER_MANAGED_FILES
            .iter()
            .any(|managed| name.to_string_lossy() == *managed)
        {
            report.skipped += 1;
            continue;
        }
        let src = entry.path();
        let dst = dest.join(&name);
        let file_type = match std::fs::symlink_metadata(&src) {
            Ok(metadata) => metadata.file_type(),
            Err(error) => {
                report
                    .errors
                    .push(format!("stat {}: {error}", src.display()));
                continue;
            }
        };

        if file_type.is_symlink() {
            report.skipped += 1;
        } else if file_type.is_dir() {
            if !MIGRATE_DIRS
                .iter()
                .any(|item| *item == name.to_string_lossy().as_ref())
            {
                report.skipped += 1;
                continue;
            }
            migrate_dir(&src, &dst, &mut report);
        } else if file_type.is_file() {
            if !MIGRATE_FILES
                .iter()
                .any(|item| *item == name.to_string_lossy().as_ref())
            {
                report.skipped += 1;
                continue;
            }
            copy_file_if_needed(&src, &dst, &mut report);
        }
    }

    report
}

fn migrate_dir(src: &Path, dst: &Path, report: &mut AppdataMigrationReport) {
    match std::fs::metadata(dst) {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => {
            report.skipped += 1;
            return;
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            if let Err(error) = std::fs::create_dir_all(dst) {
                report
                    .errors
                    .push(format!("create {}: {error}", dst.display()));
                return;
            }
            report.copied_dirs += 1;
        }
        Err(error) => {
            report
                .errors
                .push(format!("stat {}: {error}", dst.display()));
            return;
        }
    }

    let entries = match std::fs::read_dir(src) {
        Ok(entries) => entries,
        Err(error) => {
            report
                .errors
                .push(format!("read {}: {error}", src.display()));
            return;
        }
    };

    for entry in entries.flatten() {
        let src = entry.path();
        let dst = dst.join(entry.file_name());
        let file_type = match std::fs::symlink_metadata(&src) {
            Ok(metadata) => metadata.file_type(),
            Err(error) => {
                report
                    .errors
                    .push(format!("stat {}: {error}", src.display()));
                continue;
            }
        };
        if file_type.is_symlink() {
            report.skipped += 1;
        } else if file_type.is_dir() {
            migrate_dir(&src, &dst, report);
        } else if file_type.is_file() {
            copy_file_if_needed(&src, &dst, report);
        }
    }
}

fn copy_file_if_needed(src: &Path, dst: &Path, report: &mut AppdataMigrationReport) {
    if let Err(error) = std::fs::metadata(src) {
        report
            .errors
            .push(format!("stat {}: {error}", src.display()));
        return;
    }

    let should_copy = match std::fs::metadata(dst) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => true,
        Ok(metadata) if metadata.is_file() => {
            if metadata.len() == 0 {
                true
            } else if is_vcmp_config(dst) && metadata.len() == DEFAULT_VCMP_CONFIG.len() as u64 {
                // 之前版本可能已经在 game_data 里写过默认配置；如果 AppData 有用户配置，优先用用户配置。
                matches!(
                    (std::fs::read(dst), std::fs::read(src)),
                    (Ok(current), Ok(incoming))
                        if current == DEFAULT_VCMP_CONFIG
                            && !incoming.is_empty()
                            && incoming != DEFAULT_VCMP_CONFIG
                )
            } else {
                false
            }
        }
        Ok(_) => false,
        Err(error) => {
            report
                .errors
                .push(format!("stat {}: {error}", dst.display()));
            false
        }
    };

    if !should_copy {
        report.skipped += 1;
        return;
    }

    if let Some(parent) = dst.parent() {
        if let Err(error) = std::fs::create_dir_all(parent) {
            report
                .errors
                .push(format!("create {}: {error}", parent.display()));
            return;
        }
    }
    match std::fs::copy(src, dst) {
        Ok(_) => report.copied_files += 1,
        Err(error) => report
            .errors
            .push(format!("copy {} -> {}: {error}", src.display(), dst.display())),
    }
}

fn is_vcmp_config(path: &Path) -> bool {
    path.file_name()
        .is_some_and(|name| name == VCMP_CONFIG_FILE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "vcmp-launcher-appdata-test-{}-{name}",
            std::process::id()
        ))
    }

    fn write(path: &Path, bytes: &[u8]) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(path, bytes).unwrap();
    }

    #[test]
    fn migrates_missing_entries_and_prefers_appdata_config_over_default() {
        let base = temp_root("basic");
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("04beta");
        let dst = base.join("game_data");
        write(&src.join("vcmp_config.txt"), b"game_antialias 1\r\n");
        write(&src.join("store/item.bin"), b"item");
        write(&src.join("serverlogs/a.log"), b"log");
        write(&src.join("vcmp.exe"), b"client binary");
        write(&src.join(".appdata"), b"ignored");
        write(&dst.join("vcmp_config.txt"), DEFAULT_VCMP_CONFIG);
        write(&dst.join("store/keep.bin"), b"keep");

        let report = migrate_tree(&src, &dst);

        assert_eq!(
            std::fs::read(dst.join("vcmp_config.txt")).unwrap(),
            b"game_antialias 1\r\n"
        );
        assert_eq!(std::fs::read(dst.join("store/item.bin")).unwrap(), b"item");
        assert_eq!(std::fs::read(dst.join("store/keep.bin")).unwrap(), b"keep");
        assert_eq!(std::fs::read(dst.join("serverlogs/a.log")).unwrap(), b"log");
        assert!(!dst.join(".appdata").exists());
        assert!(!dst.join("vcmp.exe").exists());
        assert_eq!(report.copied_files, 3);
        assert!(report.errors.is_empty());

        // 第二次运行不会覆盖已迁移的配置，也不会再复制已有文件。
        write(&src.join("vcmp_config.txt"), b"changed\r\n");
        let second = migrate_tree(&src, &dst);
        assert_eq!(
            std::fs::read(dst.join("vcmp_config.txt")).unwrap(),
            b"game_antialias 1\r\n"
        );
        assert_eq!(second.copied_files, 0);
        assert!(second.skipped > 0);

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn keeps_non_default_destination_config_and_fills_empty_files() {
        let base = temp_root("keep");
        let _ = std::fs::remove_dir_all(&base);
        let src = base.join("04beta");
        let dst = base.join("game_data");
        write(&src.join("vcmp_config.txt"), b"from-appdata\r\n");
        write(&src.join("debuglog.txt"), b"debug\r\n");
        write(&dst.join("vcmp_config.txt"), b"user-edited\r\n");
        write(&dst.join("debuglog.txt"), b"");

        let report = migrate_tree(&src, &dst);

        assert_eq!(
            std::fs::read(dst.join("vcmp_config.txt")).unwrap(),
            b"user-edited\r\n"
        );
        assert_eq!(
            std::fs::read(dst.join("debuglog.txt")).unwrap(),
            b"debug\r\n"
        );
        assert_eq!(report.copied_files, 1);

        let _ = std::fs::remove_dir_all(&base);
    }
}
