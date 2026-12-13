//! 内置客户端 build 清单与版本能力表。
//!
//! 数据来自任务书（2026-12 实测）与 u04 镜像页面。静态表是首选来源；
//! 页面解析只作为兜底（DL-04 的增强项），不在启动路径上阻塞。
//!
//! 注意：只有 `04rel004` / `04rel006` 的导入表被实测过（Subsystem 5.1、无 bcrypt），
//! 所以只有它们被标成 `xp_compatible`；`04rel003/005` 保守地按「未确认」处理。

use serde::{Deserialize, Serialize};

use crate::constant::VERSIONS;

#[derive(Debug, Clone, Copy)]
pub struct BuildInfo {
    /// 对用户展示/目录使用的版本名。
    pub version: &'static str,
    /// u04 镜像上的 build id（`build<id>.7z`）。
    pub build_id: &'static str,
    /// 能否在 Windows XP SP3 上运行（依据 PE 导入表实测）。
    pub xp_compatible: bool,
}

/// 新版本在前。新增 build 时只改这张表。
pub const BUILDS: &[BuildInfo] = &[
    BuildInfo { version: "0.4.7.1", build_id: "66B660F1", xp_compatible: false },
    BuildInfo { version: "0.4.7.0", build_id: "66883FEA", xp_compatible: false },
    BuildInfo { version: "04rel006", build_id: "62A35348", xp_compatible: true },
    BuildInfo { version: "04rel005", build_id: "5B2FAF0E", xp_compatible: false },
    BuildInfo { version: "04rel004", build_id: "5B2D7C82", xp_compatible: true },
    BuildInfo { version: "04rel003", build_id: "571C093D", xp_compatible: false },
];

/// 已安装的客户端版本（`appdata/versions/<version>`）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledVersion {
    /// 规范版本名（能从 build id 反查时以表为准，否则用目录名）。
    pub version: String,
    /// 包内 `version.txt` 的内容（u04 上是 build id，如 `66B660F1`）。
    pub build_id: String,
    /// 绝对路径。
    pub path: String,
}

/// 给前端版本管理页用的合并视图：内置表 + 是否已安装。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionStatus {
    pub version: String,
    pub build_id: String,
    pub xp_compatible: bool,
    pub installed: bool,
    /// 已安装目录里实际读到的 build id（可用于发现「目录名对但内容旧」）。
    pub installed_build: Option<String>,
}

pub fn find(version: &str) -> Option<&'static BuildInfo> {
    BUILDS
        .iter()
        .find(|info| info.version.eq_ignore_ascii_case(version))
}

pub fn find_by_build_id(build_id: &str) -> Option<&'static BuildInfo> {
    BUILDS
        .iter()
        .find(|info| info.build_id.eq_ignore_ascii_case(build_id))
}

pub fn archive_file_name(info: &BuildInfo) -> String {
    format!("build{}.7z", info.build_id)
}

/// 扫描 `appdata/versions/`，返回已安装版本（忽略 `.tmp-*` / 目录不完整的情况）。
pub fn installed() -> Vec<InstalledVersion> {
    let entries = match std::fs::read_dir(&*VERSIONS) {
        Ok(entries) => entries,
        Err(_) => return Vec::new(),
    };

    let mut result = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let dir_name = entry.file_name().to_string_lossy().to_string();
        if dir_name.starts_with('.') {
            continue;
        }
        // 解包完成前不会写 version.txt，所以它同时是「安装完整」的标记。
        let build_id = match std::fs::read_to_string(path.join("version.txt")) {
            Ok(text) => text.trim().to_string(),
            Err(_) => continue,
        };
        if build_id.is_empty() {
            continue;
        }
        let version = find_by_build_id(&build_id)
            .map(|info| info.version.to_string())
            .unwrap_or_else(|| dir_name.clone());
        result.push(InstalledVersion {
            version,
            build_id,
            path: path.to_string_lossy().to_string(),
        });
    }

    // 按 BUILDS 的顺序排（新版本在前），表外的版本排最后。
    result.sort_by_key(|item| {
        BUILDS
            .iter()
            .position(|info| info.version == item.version)
            .unwrap_or(usize::MAX)
    });
    result
}

pub fn statuses() -> Vec<VersionStatus> {
    let installed = installed();
    BUILDS
        .iter()
        .map(|info| {
            let hit = installed.iter().find(|item| {
                item.version.eq_ignore_ascii_case(info.version)
                    || item.build_id.eq_ignore_ascii_case(info.build_id)
            });
            VersionStatus {
                version: info.version.to_string(),
                build_id: info.build_id.to_string(),
                xp_compatible: info.xp_compatible,
                installed: hit.is_some(),
                installed_build: hit.map(|item| item.build_id.clone()),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_builds_are_present() {
        let info = find("0.4.7.1").expect("0.4.7.1 must be in the table");
        assert_eq!(info.build_id, "66B660F1");
        assert_eq!(archive_file_name(info), "build66B660F1.7z");
    }

    #[test]
    fn xp_matrix_matches_measurements() {
        assert!(!find("0.4.7.1").unwrap().xp_compatible);
        assert!(!find("0.4.7.0").unwrap().xp_compatible);
        assert!(find("04rel006").unwrap().xp_compatible);
        assert!(find("04rel004").unwrap().xp_compatible);
    }

    #[test]
    fn lookup_is_case_insensitive_and_reverses_build_id() {
        assert_eq!(find("04REL004").unwrap().build_id, "5B2D7C82");
        assert_eq!(find_by_build_id("62a35348").unwrap().version, "04rel006");
    }

    #[test]
    fn unknown_version_is_rejected() {
        assert!(find("9.9.9.9").is_none());
        assert!(find_by_build_id("DEADBEEF").is_none());
    }
}

/// 扫描旧版启动器 / 旧 VC:MP 目录里的客户端资源，复制到 `.vcmp/versions`。
/// 返回本次新导入的版本名。
pub fn import_legacy_versions() -> Vec<String> {
    use std::path::{Path, PathBuf};

    fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(to)?;
        for entry in std::fs::read_dir(from)? {
            let entry = entry?;
            let target = to.join(entry.file_name());
            if entry.path().is_dir() {
                copy_dir(&entry.path(), &target)?;
            } else {
                std::fs::copy(entry.path(), &target)?;
            }
        }
        Ok(())
    }

    fn roots() -> Vec<PathBuf> {
        let mut roots = Vec::new();
        if let Some(exe_dir) = crate::constant::ROOT.parent() {
            roots.push(exe_dir.join("appdata").join("versions"));
            if let Some(parent) = exe_dir.parent() {
                roots.push(parent.join("appdata").join("versions"));
                if let Ok(entries) = std::fs::read_dir(parent) {
                    for entry in entries.flatten() {
                        let candidate = entry.path().join("appdata").join("versions");
                        if candidate.is_dir() {
                            roots.push(candidate);
                        }
                    }
                }
            }
        }
        if let Some(appdata) = std::env::var_os("APPDATA") {
            let base = std::path::PathBuf::from(appdata).join("VCMP");
            roots.push(base.clone());
            if let Ok(entries) = std::fs::read_dir(&base) {
                for entry in entries.flatten() {
                    roots.push(entry.path());
                }
            }
        }
        if let Some(game_dir) = crate::config::get_config().game.game_dir() {
            let vcmp = game_dir.join("VCMP");
            if let Ok(entries) = std::fs::read_dir(&vcmp) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir()
                        && (path.join("vcmp-game.dll").exists()
                            || path.join("version.txt").exists())
                    {
                        roots.push(path);
                    }
                }
            }
        }
        roots
    }

    let mut imported = Vec::new();
    for root in roots() {
        let entries = match std::fs::read_dir(&root) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let source = entry.path();
            if !source.is_dir() {
                continue;
            }
            let dir_name = entry.file_name().to_string_lossy().to_string();
            if dir_name.starts_with('.') {
                continue;
            }
            let build_id = std::fs::read_to_string(source.join("version.txt"))
                .map(|text| text.trim().to_string())
                .unwrap_or_default();
            let version = find_by_build_id(&build_id)
                .map(|info| info.version.to_string())
                .or_else(|| find(&dir_name).map(|info| info.version.to_string()))
                .unwrap_or_else(|| dir_name.clone());
            if version.is_empty() {
                continue;
            }
            let target = VERSIONS.join(&version);
            if target.exists() {
                continue;
            }
            if !source.join("version.txt").exists() && !source.join("vcmp-game.dll").exists() {
                continue;
            }
            if copy_dir(&source, &target).is_ok()
                && !imported.iter().any(|item| item == &version)
            {
                imported.push(version);
            }
        }
    }
    imported
}

