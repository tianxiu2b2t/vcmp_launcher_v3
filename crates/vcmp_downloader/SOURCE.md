# vcmp_downloader (vendored)

来源：<https://github.com/tianxiu2b2t/vcmp_downloader>，vendored at commit `d0ebc5a`（2026-12-18）。

- 二进制名：`vcmp_downloader`（由 `cargo build -p downloader --bin vcmp_downloader` 产出）
- 只保留下载功能；上游的 `README.md` / `ENTRY.md` 可到上游仓库查看。
- 同步上游时把上游 `src/` 覆盖到此目录，并保留本 `Cargo.toml` 的 `[[bin]]` 段；不要把上游的 `download_prepare/` 带进来。
