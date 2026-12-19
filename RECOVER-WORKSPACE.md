# RECOVER-WORKSPACE — vcmp_launcher_v3

> 恢复工作区/交接用。最后更新：2026-12-19（UTC）。以 `git log` 和 GitHub Releases 为准。

## 1. 项目

- 工作目录：`/develop/vcmp/vcmp_launcher_v3`
- 仓库：`git@github.com:tianxiu2b2t/vcmp_launcher_v3.git`，分支 `main`（v2 仓库的 `v3` 分支已删除，`v2` 仅保留作历史 remote）
- 技术栈：Rust workspace + **Tauri 2.11.6** + Vue 3 + TypeScript + Vite + vue-i18n
  - **Windows 7 兼容锁定（重要）**：Tauri 2.12 起 `windows` 0.62 / `windows-sys` 0.61 会链接 Win8+ 才有的 `combase.dll`，Win7 直接无法启动。当前锁在 Tauri 2.11.6 / wry 0.55.1 / tao 0.35.3 / webview2-com 0.38.2 / windows 0.61.3 / windows-core 0.61.2 / windows-sys 0.60.2 / tokio 1.47.5 / mio 1.0.4 / socket2 0.6.2 / schannel 0.1.27 / softbuffer 0.4.6 / rustls-platform-verifier 0.6.1 / iana-time-zone 0.1.63。不要 `cargo update` 这些包，也不要升 Tauri 2.12+。**Win7 运行要求**：64 位 Win7 SP1 + KB3080149（`download.microsoft.com` id=48636 x64 / id=48638 x86；WebView2Loader 导入 `EventSetInformation`，不装会报 advapi32 找不到入口）+ WebView2 Runtime 109（手动装，Tauri 2.11 的 bootstrapper/msi 已不能在 Win7 安装）。另有 `vendor/ctor`、`vendor/dtor`（根 `Cargo.toml` 的 `[patch.crates-io]`）：win7 目标的 `target_vendor = "win7"` 不被 ctor 0.8 / dtor 0.3 的编译期目标判断接受，补丁只加入 win7 这个 vendor（链接段不变）。
  - `crates/launcher_core`：配置、数据库、服务器查询、下载/安装、启动
  - `crates/vcmp_core`：i686 Windows 注入器（CreateProcessW + LoadLibraryW）
  - `crates/vcmp_downloader`：vendored 的 store 资源下载器（上游 tianxiu2b2t/vcmp_downloader commit d0ebc5a；包名 `downloader`，二进制 `vcmp_downloader`）
  - `crates/src-tauri`：Tauri 命令桥 + 单实例插件 + 文件对话框
- 前端：`src/`（无 vue-router，`App.vue` 直接渲染 `Launcher.vue`；设置/关于为页面切换）
- 版本：`package.json` / `tauri.conf.json` / 三个 workspace crate 当前 `0.2.1`；CI 发布时按 tag/日期覆盖 `tauri.conf.json` 和 `package.json` 版本号（`Cargo.toml` 不随 tag 改，关于页用 `tauri.conf.json` 的版本）
- 当前 HEAD：`c50ffde`（接入 vcmp_downloader：加入服务器前预下载 store 资源；修复 downloader 用 i686 console target 构建）。此前：`4cfe440` 点击服务器行刷新 + 版本 0.2.1；`0ad7704` 互联网/官方标签自动刷新 + SignPath 暂缓 + 版本 0.2.0；`b2e4314` 曾接入 SignPath（已撤销）；`66ff641` 收藏地址校验修复 + 服务器表格列宽拖动/记忆；`18376a8` 标题栏/switchbar 抖动修复 + 启动 profile 选择 + 关于页构建信息 + 重复启动提示音；`300ca8b` 设置页 switchbar 分节/可选来源迁移/隐藏引导配置 `.vcmp_launcher.toml`/首次启动关于/隐藏 vcmp_core 控制台；`1b7968d` 迁移 `%APPDATA%\VCMP\04beta` 运行数据到 `game_data`；`7e04ecd` VC:MP 配置固定托管 + 内置默认配置 + 自定义 ROOT；`3a4fb19` Windows 7 兼容
- 已发布稳定版：v0.1.0、v0.1.1、v0.1.2、v0.1.3、v0.1.5、v0.1.6、v0.1.7、v0.1.8、v0.1.9、v0.2.0、v0.2.1（v0.1.4 因未提交 Cargo.lock 失败，未产出；v0.2.0 无签名，v0.2.1 含“点击服务器行刷新”）
- Nightly：tag `nightly`（prerelease），当前停在 `0.1.0-nightly.20261213` 旧构建，需要用 `nightly-*` 标签重新触发
- Release 页面：<https://github.com/tianxiu2b2t/vcmp_launcher_v3/releases>

## 2. 用户偏好（重要）

- UI 要自己原来的青绿色现代主题，不要 Win32 老式界面；窗口无边框、自定义标题栏，整条标题栏可拖。
- 顶部标签：收藏 / 互联网 / 官方 / 历史 / 关于；在设置页/关于页时隐藏这些标签和工具按钮。
- 不要在标题栏显示“客户端：按服务器自动选择”这类小字。
- 客户端版本不让用户选，加入服务器时按服务器版本自动匹配；设置里的客户端面板只做下载/批量下载（可取消）。
- 加入服务器只保留当前对话框，启动成功显示 PID，按钮变“确定”关闭，不弹别的小窗。
- 无密码服务器不显示密码框；收藏里离线服务器也要显示；右键加入/取消收藏、编辑地址；Ctrl 多选批量删除。
- 下载进度要显示在顶部（全局进度条 + 标题栏百分比）。
- 设置里要有外观（主题/强调色/字号/自定义 CSS）、玩家 profiles、VC:MP 配置编辑、数据目录（ROOT）设置。
- VC:MP 客户端配置由启动器自己管理：固定在 `<ROOT>\game_data\vcmp_config.txt`，不再自动查找游戏目录/AppData，也不再提供自定义 vcmp_config 路径；缺失或为空时写入用户提供的 04beta 默认配置（`crates/launcher_core/assets/vcmp_config.txt`）。
- 数据目录 ROOT 支持自定义：`--root <PATH>` > 环境变量 `VCMP_LAUNCHER_ROOT` > exe 同目录 `.vcmp_launcher.toml`（唯一引导配置，默认隐藏）> 默认 `<exe dir>\.vcmp`。设置页写这个文件，重启启动器后生效；现有数据不自动迁移。
- 首次启动（`.vcmp_launcher.toml` 不存在、刚创建时）起始页是“关于”；之后收藏为空时落到“官方服务器”，否则收藏。
- 设置页增加 switchbar 跳转，顺序：游戏 → 数据目录 → 外观 → 客户端配置 → 网络 → 客户端版本。数据迁移来源可选目录（留空 = `%APPDATA%\VCMP\04beta`），只迁移运行数据（vcmp_config/debuglog/serverlogs/store），**不迁移客户端版本**（版本仍由客户端版本面板/“搜索旧目录”管理）。
- 顶部标签栏高度固定（56px）、标签高度固定（30px），激活态不改字重；设置 switchbar 激活态也不改字重，避免点击时宽度抖动；switchbar 平滑滚动期间不按滚动位置回算高亮（避免从“游戏”一路跳过去）。
- 加入服务器对话框里直接选择玩家配置（profile）启动；只影响本次启动，不改设置里的默认 username。
- 加入服务器对话框里可以预先下载该服务器的 store 资源（vcmp_downloader），下载到 `<ROOT>/game_data/store`；下载期间不能启动游戏。
- 关于页显示版本号 + 构建日期 + git 短哈希；重复启动（single-instance 回调）播放系统提示音并聚焦已有窗口。
- 服务器表格各列宽度可以拖动表头右边缘调整（最后一列也能拖），宽度 px 存在 localStorage（`vcmp.serverColumnWidths`）；容器尺寸变化时优先伸缩服务器名称列。
- 收藏/添加服务器地址用共享 `utils.parseAddress`（`host:port`，端口 1~65535）；不要再用散落的临时正则。

## 3. 数据与配置

启动器数据根 ROOT 默认是 exe 同目录的 `.vcmp\`（启动器自己的东西不写 AppData）；可用 `--root <PATH>`、环境变量 `VCMP_LAUNCHER_ROOT` 或 exe 同目录的 `.vcmp_launcher.toml`（`root = "..."`，相对路径相对 exe 目录；Windows 默认隐藏）覆盖，优先级同此顺序。该文件不存在即“首次启动”：启动时创建它（迁移旧 `vcmp_root.txt` 内容后删除旧文件）并把起始页设为“关于”。设置页的“数据目录（ROOT）”改这个文件，需要重启生效：

```text
<exe dir>\.vcmp_launcher.toml  # 引导配置（默认隐藏）：root = 自定义数据根；空/省略 = 默认
<exe dir>\.vcmp\               # 默认 ROOT
<exe dir>\.vcmp\            # 默认 ROOT
  config.toml
  versions\<版本>\          # 客户端版本，例如 0.4.7.1、04rel006
  game_data\
    vcmp_config.txt         # VC:MP 客户端配置（唯一权威副本）
    .appdata / serverlogs / store
  appdata.db                # sqlite（收藏/历史）
  libs\vcmp_core.exe        # 启动时解包的注入器
  logs\YYYY-MM-DD.log
```

`config.toml` 结构（字段均可选/有默认值）：

```toml
[internet]
master_url = "http://master.vc-mp.org"
update_url = "http://u04.thijn.ovh"
password = ""
proxy = ""                 # 空 = 直连；支持 host:port（自动补 http://）或完整 URL

[game]
game_exe = "D:\\Files\\VC\\gta-vc.exe"
username = "2b2ttianxiu"
profiles = ["2b2ttianxiu", "..."]
# vcmp_config 字段已移除（VC:MP 配置固定为 <ROOT>/game_data/vcmp_config.txt）

[ui]
accent = "#0fc6c2"
theme = "system"           # system / light / dark
font_size = 13
custom_css = ""
```

VC:MP 客户端配置（`launcher_core::vcmp_config`）：

1. 唯一权威路径：`<ROOT>\game_data\vcmp_config.txt`；不存在或为空时写入内置默认配置（`crates/launcher_core/assets/vcmp_config.txt`，来自用户提供的 VC:MP 04beta 默认配置，CRLF 原样保留）。
2. 启动时 `link::create_symlink` 把 `<ROOT>\versions\<版本>\vcmp_config.txt` 硬链接到它，游戏客户端（从版本目录加载 `vcmp-game.dll`）实际读的就是这份文件；设置页保存直接写 game_data 中的文件。
3. 不再读取/写入 `<GTA:VC>\VCMP\*` 或 `%APPDATA%\VCMP\*` 的旧配置；`[game] vcmp_config` 字段已删除（旧配置文件中的该键会被 serde 忽略）。

VC:MP 运行数据迁移（`launcher_core::appdata_migration`，启动时自动迁移 AppData；设置页/命令 `migrate_data` 可选择任意来源目录）：

- 默认来源：`%APPDATA%\VCMP\04beta`；手动可选择任意目录（若该目录下存在 `game_data/`，则自动取其 `game_data/`）。
- 只迁移运行数据：`vcmp_config.txt`、`debuglog.txt`、`serverlogs/`、`store/`；`.appdata`、符号链接、客户端二进制/版本文件全部跳过（**客户端版本不迁移**，仍用“搜索旧目录”/下载管理）。
- 目标：`<ROOT>\game_data`；只复制目标缺失的文件/目录；已有非空文件不覆盖；目标为空文件允许覆盖；如果目标 `vcmp_config.txt` 仍等于内置默认配置、而来源里有非空且不同的配置，用来源配置覆盖。
- 不删除来源目录；迁移在 `launch::init` 中 `ensure_default` 之前执行，每次启动都会补充缺失项（幂等）。

旧目录资源扫描（“搜索旧目录”）会看：`%APPDATA%\VCMP`、旧启动器 `appdata\versions`、游戏目录 `VCMP\*`，把带 `version.txt` / `vcmp-game.dll` 的客户端复制进 `.vcmp\versions`。

## 4. 主要功能

- 收藏 / 互联网 / 官方 / 历史 / 关于 标签；服务器表可点表头排序（默认出现顺序）；首次启动先显示“关于”，之后收藏为空时默认落到“官方服务器”；点击“互联网/官方”标签（或再次点击当前标签）自动触发服务器列表刷新
- 逐条 ping、先回先显示；加载状态栏
- 收藏：离线保留、“离线”标签、右键加入/取消收藏/编辑地址、Ctrl 多选批量删除
- 客户端：内置 build 表（0.4.7.1 / 0.4.7.0 / 04rel006 / 04rel005 / 04rel004 / 04rel003），状态与安装；下载/全部下载/取消；旧目录扫描
- 加入服务器：按服务器 `version` 自动匹配；缺版本在对话框内下载并显示进度；无密码不显示密码框；对话框内可选玩家配置（profile）作为本次 `--username`（不改设置默认值）
- 加入服务器对话框的“服务器资源”：调用内嵌的 `vcmp_downloader.exe` 预下载 store 到 `<ROOT>/game_data/store`，显示文件数/百分比/当前文件，可取消；支持 0.4.7.1 / 0.4.7.0 / 04rel004 / 04rel006（04rel003/005 禁用）
- 玩家 profiles（设置页管理 + 启动对话框选择；无 profile 时启动按钮禁用）
- 服务器表支持拖动表头右边缘调整列宽并持久化；收藏编辑/添加共用 host:port 校验；点击服务器行会重新 ping 并原地更新/标记离线
- 设置页：switchbar 分节（游戏 → 数据目录 → 外观 → 客户端配置 → 网络 → 客户端版本）；游戏路径/浏览、外观（主题/强调色/字号/CSS）、网络/代理、VC:MP 配置编辑（固定 `<ROOT>/game_data/vcmp_config.txt`）、数据目录（ROOT）自定义（写 `.vcmp_launcher.toml`，重启生效）、可选来源目录迁移运行数据按钮
- 关于页：版本 + 构建日期 + git 短哈希（`get_build_info`；构建时由 `crates/src-tauri/build.rs` 注入 `VCMP_BUILD_DATE` / `VCMP_GIT_COMMIT`）、功能、链接
- 单实例：`tauri-plugin-single-instance`，重复启动时 Windows 用 `MessageBeep(MB_ICONINFORMATION)` 播放系统提示音，并聚焦已有窗口

## 5. 关键后端命令（src-tauri/bridge.rs）

`get_config` / `set_config`、`fetch_internet_servers`、`ping_server`、`pick_game_exe`、`list_versions`、`list_installed_versions`、`scan_legacy_versions`、`download_version`、`download_store`、`cancel_download`、`random_object_id`、`list_favourites` / `add_favourite` / `remove_favourite`、`list_history`、`read_vcmp_config` / `save_vcmp_config`（无 path 参数，固定 game_data/vcmp_config.txt）、`migrate_data`（可选来源目录）、`get_launch_state`、`get_build_info`、`get_data_root` / `set_data_root` / `pick_data_root` / `pick_migration_source`、`launch`（多一个可选 `username`，优先于设置里的 username）。

- 下载取消：`download_version` 用 `tokio::select!` + `Notify`，`cancel_download(echo_id)` 触发；前端在进度旁显示取消按钮。`download_store` 复用同一张取消表；取消时 kill 下载器子进程并返回 `{cancelled:true}`。
- 资源下载：`download_store` 通过 `tokio::process::Command` 启动 `<ROOT>/libs/vcmp_downloader.exe`（Windows 加 CREATE_NO_WINDOW），stdout 的 JSON progress 通过 echo_id 事件转发；检查 `download_done.failed`，非 0 返回错误；列表/文件数等人类日志只保留尾部用于报错。
- 域名：`Server.ip` 现在是 `String`；查询用 `tokio::net::lookup_host`，启动前 `to_socket_addrs` 解析 IPv4。
- 日志：`LoggerConfig { console: cfg!(debug_assertions), file_log: true }`（src-tauri 里 `with_file_log(true)`）；release 不输出控制台，日志写 `.vcmp\logs\YYYY-MM-DD.log`。

## 6. CI / Release

- `.github/workflows/ci.yml`：push main / PR / 手动；frontend、Linux Rust 测试、Windows（i686 vcmp_core + Tauri，均用 Win7 目标）
- `.github/workflows/nightly.yml`：push `nightly-*` 标签；版本 `0.1.0-nightly.YYYYMMDD`（UTC 日期）；改 `tauri.conf.json`/`package.json` 版本；生成“自上次 nightly 的 commits”到 `nightly-notes.md`；版本化附件；强制移动 `nightly` 标签；清理旧的无版本附件；附 `CHANGELOG.md`；发布 prerelease `nightly`
- `.github/workflows/release.yml`：push `v*` 标签；版本 = tag 去掉 `v`；稳定 release（`make_latest: true`），附件含 `CHANGELOG.md`。当前**不签名**（无签名 release）；SignPath 两阶段签名的尝试保留在历史提交 `b2e4314`，相关 workflow 修改/文档已撤销，以后需要时再接入。
- 发布/nightly 的版本计算步骤会写 `VCMP_BUILD_DATE` 到 `GITHUB_ENV`（`build.rs` 读它并注入关于页；本地构建则用当前 UTC 时间）；`VCMP_GIT_COMMIT` 优先取 `GITHUB_SHA` 前 7 位
- Windows job 工具链：`nightly-2026-10-05` + `rust-src`（Win7 目标是 Tier-3，rustup 不分发 std）。构建命令必须带 `-Z build-std=std`：
  - vcmp_downloader：`cargo build -p downloader --release --bin vcmp_downloader --target i686-win7-windows-msvc -Z build-std=std --locked`，stage 到 `build/vcmp_downloader.exe`（必须在 launcher 构建之前）；launcher_core/build.rs 会把它和 vcmp_core 一起嵌入。**不要用 x86_64-win7 target**：.cargo/config.toml 给该 target 固定了 launcher 的 `/SUBSYSTEM:WINDOWS,6.01`，console 程序的 downloader 会链接失败（CI run 50491725784 证实）。
  - vcmp_core：`cargo build -p vcmp_core --release --target i686-win7-windows-msvc -Z build-std=std --locked`
  - launcher：先 `pnpm build`，再 `cargo build -p vcmp_launcher --release --bins --target x86_64-win7-windows-msvc --features tauri/custom-protocol -Z build-std=std --locked`（**不能**用 `pnpm tauri build`，Tauri CLI 会拒绝 rustup 不认识的目标）
  - 产物路径：`target/x86_64-win7-windows-msvc/release/vcmp_launcher.exe`、`target/i686-win7-windows-msvc/release/vcmp_core.exe`、`target/i686-win7-windows-msvc/release/vcmp_downloader.exe`；发布资产额外包含 `vcmp_downloader-$version.exe`
  - CI 末尾跑 `scripts/verify-win7-imports.ps1`（`dumpbin /IMPORTS`）：`combase.dll` / `bcryptprimitives.dll` / `ProcessPrng` / Win8+ API 是 fatal；`EventSetInformation` 是 WebView2Loader 带来的已知项，只警告（Win7 SP1 需装 KB3080149）
- 缓存：Windows job 用 `Swatinem/rust-cache@v2`，`shared-key: vcmp-windows`，`cache-on-failure: true`；pnpm 由 `setup-node` 缓存；CI/nightly/release 共享 Rust 缓存
- 发布流程：`git tag vX.Y.Z && git push origin vX.Y.Z`；nightly：`git tag nightly-YYYYMMDD && git push origin nightly-YYYYMMDD`
- 新增依赖后必须提交 `Cargo.lock`，否则 CI 的 `--locked` 步骤失败（v0.1.4 就是这样失败的；用 scp 从云电脑取回 `Cargo.lock` 最快）

## 7. 云电脑（Windows 构建机）

- 地址：`Administrator@10.233.0.246`（EasyTier），SSH key：`~/.ssh/id_personal`，不要提交密钥
- 仓库：`D:\develop_workspaces\vcmp_launcher_v3`（通过 git bundle 同步，不是直连 GitHub）
- 工具：NASM `D:\develop_workspaces\tools\nasm-2.16.03`；cargo home `D:\develop_workspaces\.cargo-home`；pnpm wrapper 在 node 目录
- 游戏：`D:\VC\gta-vc.exe`；VC:MP 客户端资源在 `D:\develop_workspaces\client\0.4.7.1`
- 计划任务：`VCMPLauncher`（启动启动器）、`VCMPShot`（截图到 `D:\develop_workspaces\screen.png`）、`VCMPPlay`（直接跑 vcmp_core）、`VCMPFocus`
- 构建环境变量：
  - `CARGO_HOME=D:\develop_workspaces\.cargo-home`
  - `CARGO_HTTP_CHECK_REVOKE=false`
  - `CARGO_BUILD_JOBS=4`
  - `CARGO_PROFILE_RELEASE_LTO=false`
  - `CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`
  - PATH 加 NASM、CMake、Ninja
  - 然后先 `pnpm build`，再 `cargo build -p vcmp_launcher --release --bins --target x86_64-win7-windows-msvc --features tauri/custom-protocol -Z build-std=std --locked`（不要再用 `pnpm tauri build`；工具链需要 `nightly-2026-10-05` + `rust-src`，并已不再需要单独 `rustup target add`）
- 典型同步：本地 `git bundle create /tmp/vX.bundle --all` → scp 到 `D:/develop_workspaces/` → SSH 里 `git fetch D:\develop_workspaces\vX.bundle main; git reset --hard FETCH_HEAD` → 构建
- 构建前先停掉 `vcmp_launcher.exe`，否则链接会报 `failed to remove ... vcmp_launcher.exe (os error 5)`

## 8. 沙箱 / 网络

- 沙箱 IP：`192.168.2.9`，网关 `192.168.2.253`（ImmortalWrt，SSH 用 `id_personal`）
- 代理：`http://192.168.2.253:7890`（GitHub API / 下载用）
- 云电脑访问不了 `192.168.2.9`（EasyTier 两边都宣告 `192.168.2.0/24` 路由冲突），但沙箱自己能访问 `192.168.2.9:8192`
- 已实测可进的服务器：`b.atxa.top:8192` = `183.234.156.54:8192`（Cops/CN Input Test）、`183.234.156.54:8189`；`114.66.10.206:8188` 也可查询到
- 旧沙箱测试服：`192.168.2.9:8192`（CN Input Test）

## 9. 踩过的坑（防止重复）

1. WebView2 用户目录被占用：多次启动残留 vcmp_launcher.exe/WebView2 进程会导致 HRESULT(0x800700AA) panic（启动器直接退出、无日志）。已加 `tauri-plugin-single-instance`；排查时先杀所有 `vcmp_launcher.exe` 和 commandline 含 `vcmp_launcher` 的 `msedgewebview2.exe`。
2. 日志双点：`RollingFileAppender` 自己拼 `<date>.<suffix>`，suffix 不能再带前导点；现在是 `YYYY-MM-DD.log`。
3. Windows 上 LTO 内存不足：16GB 机器 release 构建要设 `CARGO_PROFILE_RELEASE_LTO=false`、`CARGO_BUILD_JOBS=4`。
4. Rustls/aws-lc 需要 NASM（CI 用 `ilammy/setup-nasm@v1`；云电脑用本地 NASM）。
5. `--locked` 失败：忘记提交 `Cargo.lock`；新增依赖后先 `cargo check`/从云电脑取回锁文件。
6. CI 慢：Windows release 冷缓存 15~30 分钟；已用 `shared-key: vcmp-windows` 共享缓存。
7. Tauri 无边框窗口拖动：除了 `data-tauri-drag-region`，必须在 capabilities 里加 `core:window:allow-start-dragging`（以及 minimize/close）；JS 侧用 `getCurrentWindow().startDragging()`（排除按钮/输入/标签）。
8. 隐藏 release 控制台：`#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` 已在 `main.rs`；日志层 release 不再写 stdout。
9. 路径：启动器数据只在 `.vcmp`；VC:MP 配置默认游戏目录，AppData 回退；用户明确不喜欢默认写 AppData。
10. v2 仓库：不要再往 `vcmp_launcher_v2` 推 `v3` 分支。
11. **Windows 7 报「无法定位程序输入点 ProcessPrng 于 bcryptprimitives.dll」**：根因是 Rust std 1.78+ 默认目标静态导入 Win10 的 `bcryptprimitives!ProcessPrng`；Tauri 2.12 起又叠加 `windows` 0.62 / `windows-sys` 0.61 链接 Win8+ 的 `combase.dll`。修复 = Tauri 2.11.6 + windows-rs 0.61/0.60 + 用 `*-win7-windows-msvc` 目标 + `-Z build-std=std`（std 在 win7 目标下改用 advapi32!RtlGenRandom）。另外 Win7 仍需 **WebView2 Runtime 109**（微软最后支持 Win7 的版本）；Tauri 2.11 的 bootstrapper/msi 在 Win7 上已不能安装，需用户手动装旧版 Evergreen/离线安装包。
12. **win7 目标专属编译坑**：`target_vendor = "win7"` 会让只认 `pc` 的宏/链接段判断失败。已发现 `ctor`（tauri-utils 的 `starting_binary`）会在编译期报 `#[ctor]/#[dtor] is not supported on the current target`，用 `vendor/ctor`+`vendor/dtor` 补丁解决。以后新增依赖若在 win7 目标编译失败，先搜 `target_vendor = "pc"` / `compile_error!` 这类目标判断。旧版 `windows-targets/windows_*_msvc`（0.42/0.48）的 build.rs 只认精确 triple，会报 `LNK1181: cannot open input file 'windows.0.48.5.lib'`；当前已把 winapi-util 的 windows-sys 边在 Cargo.lock 里调到 0.60.2，Windows 图里只剩 windows-sys 0.59/0.60.2（windows-targets 0.52.6/0.53.5）。
13. 之前 `.cargo/config.toml` 给 `*-pc-windows-msvc` 加了 `/SUBSYSTEM:CONSOLE`，导致 Tauri GUI release 也带黑色控制台窗口（截图里那个黑框）。现已改为只给 win7 目标设置：launcher `/SUBSYSTEM:WINDOWS,6.01`、vcmp_core `/SUBSYSTEM:CONSOLE,6.01`，并加 `+crt-static`。
14. **自定义 ROOT / 首次启动**：`constant::ROOT` 是 `LazyLock`，进程启动后不会变；设置页改 `.vcmp_launcher.toml` 后必须重启启动器才生效（当前不自动迁移旧数据）。该文件不存在时视为首次启动：创建它、设置 Windows 隐藏属性、`first_run()` 返回 true（前端打开“关于”）；若存在旧 `vcmp_root.txt` 会读入新文件并删除旧文件。若用 `--root` 或 `VCMP_LAUNCHER_ROOT` 启动，设置页会锁定 ROOT 编辑并提示改启动参数/环境变量。设置 `set_data_root` 会先创建目标目录并做可写探测，再重写 `.vcmp_launcher.toml`（不会删除该文件，保持首次启动标记）。
15. **运行数据迁移**：不要改成“覆盖目标”或“删除来源”，否则会覆盖启动器里编辑过的配置。当前只迁移 `vcmp_config.txt` / `debuglog.txt` / `serverlogs/` / `store/`，刻意不迁移客户端二进制/版本；`import_legacy_versions` 仍只负责把旧客户端目录复制到 `versions`。手动来源目录若含 `game_data/` 会自动下钻到它。当前规则只补缺失/空文件（见 §3）；如果目标配置是内置默认而来源有用户配置，会优先用来源（用于升级已有 `.vcmp/game_data` 的情况）。
16. **启动时弹黑色 cmd 窗口**：`vcmp_core.exe` 是控制台子系统程序，Tauri 启动器是 GUI 子系统；从启动器 `Command::spawn` 时 Windows 会给子进程创建控制台窗口。已在 `launcher_core/src/launch.rs` 加 `CommandExt::creation_flags(CREATE_NO_WINDOW)`（0x08000000），stdout/stderr 管道仍有效。直接双击/终端运行 vcmp_core 仍显示控制台，这是预期（调试用）。不要为了隐藏窗口把 vcmp_core 改成 windows 子系统（会破坏直接运行时的输出）。
17. **标题栏 / switchbar 抖动**：`titlebar` 曾因 `.tab.active` 改 `font-weight` 及高度不固定，点击顶部标签时标题栏高度/标签宽度会抖。现在标题栏固定 56px、`.tab` 固定 30px/18px 行高，两个导航的激活态都不改 `font-weight`（激活只改背景/文字颜色）。设置 switchbar 的 scroll-spy 用 `suppressScrollSpy` 在平滑滚动期间暂停，滚到底额外高亮最后一节。
18. **关于页版本号**：Tauri `getVersion()` 的版本来自构建时的 `tauri.conf.json`（release/nightly workflow 已用 tag/日期覆盖）；构建日期和 commit 由 `crates/src-tauri/build.rs` 注入（`VCMP_BUILD_DATE` / `VCMP_GIT_COMMIT`）。如果 `env!("VCMP_BUILD_DATE")` 在编译时报未定义，检查 build.rs 是否在 src-tauri 下、`build-dependencies` 是否有 chrono。
19. **重复启动提示音**：`tauri-plugin-single-instance` 的回调在第一个实例执行（Windows 上由隐藏目标窗口收到 `WM_COPYDATA`）；在那里调用 `MessageBeep` 才有效，且需要 windows 的 `Win32_System_Diagnostics_Debug` feature（`MessageBeep` 在 Diagnostics::Debug 模块里）。
20. **host:port 校验**：`EditFavouriteModal` 曾写成 `/^([^:]+):(d+)$/`（漏了反斜杠），导致合法端口永远不匹配；现在统一用 `utils.parseAddress`。改地址相关逻辑时同时检查 `AddServerModal` / `EditFavouriteModal`。
21. **服务器表列宽**：表格是 `table-layout: fixed` + `<colgroup>` 像素列宽 + 内联 table 总宽度；拖动表头右边缘的 `.col-resizer` 修改 `columnWidths`，`localStorage` key 是 `vcmp.serverColumnWidths`。`fitColumnsToWrap` 只优先改服务器名称列，不要改成用 ResizeObserver 重算所有列（会与拖动手柄打架/抖动）。
22. **SignPath（暂缓）**：2026-12-18 曾接入两阶段签名（先签 `vcmp_core.exe` 再嵌入 launcher，再签 launcher），commit `b2e4314`；因需要额外配置 SignPath 项目/变量，按用户要求暂缓并撤销（workflow 恢复无签名，删除 `.signpath/` 和 `docs/SIGNPATH.md`）。以后重做时保留这些经验：必须先签 core 再嵌入，否则运行时解包出的 `<ROOT>/libs/vcmp_core.exe` 仍无签名；上传的 artifact 让 zip 根目录直接是 exe（`upload-artifact` 通配路径）；需要 `actions: read`、SignPath GitHub App 和 trusted build system，OSS 要求签名前步骤都在 GitHub 托管 runner。
23. **store 资源下载器集成**：`crates/vcmp_downloader` 是 vendored 上游（包名 `downloader`；二进制名 `vcmp_downloader`）。构建顺序必须是 vcmp_core → vcmp_downloader → launcher；downloader 必须用 i686-win7 target（console 子系统），x86_64-win7 target 的 rustflags 强制 WINDOWS 子系统会导致链接失败；`launcher_core/build.rs` 把两者都嵌入并在 Windows release 缺失时报错，`launch::unpack` 写到 `<ROOT>/libs/`。下载器协议只支持 0.4.7.1/0.4.7.0/04rel004/04rel006；JOIN 文件名可能是 GBK/含空格（不要转 String 处理）；下载器 stdout 的 JSON progress 行是 `--progress-json` 输出，另有 `download_done` JSON（failed 非 0 要报错）。第一次测试用了固定名字 `vcmpbot` 被服务器断开，因为同名 ghost 会话；`store_download::bot_name()` 已生成唯一名。

## 10. 待办 / 后续

- Nightly 需要重新触发：`git tag nightly-YYYYMMDD && git push origin nightly-YYYYMMDD`，让 `nightly` 追上最新功能（nightly 工作流当前不签名）
- v0.2.0、v0.2.1 均已发布（无签名）：v0.2.0 在“点击服务器行刷新”之前打 tag；v0.2.1 是含该改动的后续补丁（release run `50379053516` 成功，附带 `vcmp_launcher-0.2.1.exe` / `vcmp_core-0.2.1.exe` / `CHANGELOG.md`）。SignPath 仍暂缓。
- **store 资源下载（当前 HEAD）**：已接入 vcmp_downloader（vendored）、构建/embedding、JoinDialog 入口与进度/取消；Windows CI run `50492414219` 全绿（含 downloader i686 构建与 Win7 import 检查）；版本号保持 0.2.1，尚未发 tag。需要发版时再 bump 版本并打 tag。
- 若用户在 `D:\apps\vcmp` 的安装看不到最新功能，确认其 Release 版本 ≥ v0.1.5；v0.1.8 已含单实例/自定义路径/日志修复
- 启动失败排查：先看 `.vcmp\logs\YYYY-MM-DD.log` 和 `%APPDATA%\VCMP\04beta\debuglog.txt`；若日志有 `Launching vcmp-core ...` 且 debuglog 有 `Injecting phase`，说明游戏已拉起，问题在游戏/服务器连接，不是启动器
- 可考虑：更细的下载队列/暂停、服务器密码收藏、稳定版自动更新（当前未做）

## 11. 快速检查命令

```bash
# 本地
cd /develop/vcmp/vcmp_launcher_v3
git status --short
pnpm build
CARGO_HOME=$PWD/.cargo-home cargo +stable test -p launcher_core --locked
CARGO_HOME=$PWD/.cargo-home cargo +stable check -p vcmp_core --target x86_64-unknown-linux-gnu --locked

# Windows 7 目标本地检查（Linux 上只能 check，不能链接 MSVC）
CARGO_HOME=$PWD/.cargo-home RUSTC_BOOTSTRAP=1 cargo +stable check -p vcmp_core \
  --target i686-win7-windows-msvc -Z build-std=std --locked

# 构建机同步（示例）
git bundle create /tmp/vN.bundle --all
scp -i ~/.ssh/id_personal /tmp/vN.bundle Administrator@10.233.0.246:D:/develop_workspaces/
# 然后在构建机：fetch/reset + pnpm build + cargo build -p vcmp_launcher --release --bins --target x86_64-win7-windows-msvc --features tauri/custom-protocol -Z build-std=std --locked（环境变量见 §7）

# 发布
git tag vX.Y.Z && git push origin vX.Y.Z          # 稳定版
git tag nightly-YYYYMMDD && git push origin nightly-YYYYMMDD  # nightly
```
