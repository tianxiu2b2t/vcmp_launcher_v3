//! 构建脚本：把可选的 `build/vcmp_core.exe`、`build/vcmp_downloader.exe`
//! 转成环境变量交给 `constant.rs` 的 `env!`。
//!
//! 背景：注入器 `vcmp_core` 只能编译出 **Windows i686** 的 exe，资源下载器
//! `vcmp_downloader` 是 Windows x64 exe，都由 `cli.py` / CI 产出并放到 `build/`。
//! 以前 `constant.rs` 直接写死 `include_bytes!("../../build/vcmp_core.exe")`，
//! 只要没先跑 `cli.py`，源码就**无法编译**（Linux/macOS 上尤其明显）。
//!
//! 现在的规则（两个二进制各自处理）：
//! - `build/<name>.exe` 存在 → 原样嵌入；
//! - 不存在 → 嵌入空字节，并打印警告（源码仍可编译；功能在运行时不可用）；
//! - 不存在 **且** 宿主是 Windows 且是 release → 直接报错退出，避免打出「缺少 libs」的发布包。
//!
//! `cargo:rerun-if-changed` 只在路径存在时才会由 Cargo 生效，所以这里始终监视 `build/` 目录，
//! 这样 `cli.py` 之后生成 exe 也能让构建脚本重跑、重新嵌入。

use std::{env, path::{Path, PathBuf}};

/// 内嵌 exe 的来源路径，必须和 `src/constant.rs` 里的 `env!` 保持一致。
const EMBEDDED: &[(&str, &str, &str)] = &[
    ("vcmp_core.exe", "VCMP_CORE_BYTES", "../../build/vcmp_core.exe"),
    (
        "vcmp_downloader.exe",
        "VCMP_DOWNLOADER_BYTES",
        "../../build/vcmp_downloader.exe",
    ),
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // 监视目录（而非文件）——文件不存在时 rerun-if-changed 不会生效
    println!("cargo:rerun-if-changed=build");
    for (_, _, rel) in EMBEDDED {
        println!("cargo:rerun-if-changed={rel}");
    }

    let is_windows_host = env::var("HOST").is_ok_and(|h| h.contains("windows"));
    let is_release = env::var("PROFILE").is_ok_and(|p| p == "release");
    // 必须给绝对路径：`include_bytes!` 里写死的相对路径是相对**当前源文件**解析的
    // （constant.rs 在 src/ 下），环境变量里的相对路径则由 rustc 相对 `--crate-root`（crate 根）解析，
    // 两者差一层目录，所以这里统一拼绝对路径，避免歧义。
    let root = env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is always set by cargo");
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR is always set by cargo");

    let mut missing = Vec::new();
    for (file_name, env_key, rel) in EMBEDDED {
        let path: PathBuf = Path::new(&root).join(rel);
        let resolved = if path.is_file() {
            path
        } else {
            // 兜底：`include_bytes!` 不接受空字符串，所以这里在 OUT_DIR 里放一个空文件当占位，
            // 让源码在缺少二进制时也能编译（例如 Linux 上只做 `cargo check`）。
            let placeholder = Path::new(&out_dir).join(file_name);
            std::fs::write(&placeholder, []).expect("failed to write the placeholder binary");
            println!(
                "cargo:warning={rel} not found; embedding an empty {file_name} \
                 (run `python cli.py` / build the corresponding crate first)."
            );
            missing.push(format!("{rel} ({env_key})"));
            placeholder
        };
        println!("cargo:rustc-env={env_key}={}", resolved.display());
    }

    if !missing.is_empty() && is_windows_host && is_release {
        panic!(
            "missing release binaries: {}; build them first with `python cli.py build`",
            missing.join(", ")
        );
    }
}
