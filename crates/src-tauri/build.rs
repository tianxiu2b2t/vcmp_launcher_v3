use std::process::Command;

fn git_commit() -> String {
    if let Ok(sha) = std::env::var("GITHUB_SHA") {
        let sha = sha.trim();
        if !sha.is_empty() {
            return sha.chars().take(7).collect();
        }
    }
    Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|sha| !sha.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn build_date() -> String {
    if let Ok(date) = std::env::var("VCMP_BUILD_DATE") {
        let date = date.trim();
        if !date.is_empty() {
            return date.to_string();
        }
    }
    chrono::Utc::now().format("%Y-%m-%d %H:%M UTC").to_string()
}

fn main() {
    println!("cargo:rerun-if-env-changed=VCMP_BUILD_DATE");
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    println!("cargo:rustc-env=VCMP_BUILD_DATE={}", build_date());
    println!("cargo:rustc-env=VCMP_GIT_COMMIT={}", git_commit());
    tauri_build::build()
}
