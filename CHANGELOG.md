# CHANGELOG

> 记录本仓库的实际改动，**精确到时间（时区 UTC，括号内为 UTC+8）**。
> 格式：`## [YYYY-MM-DD HH:MM UTC (HH:MM UTC+8)] 标题`，下面按「新增 / 修改 / 验证 / 备注」列出具体内容。

## [2026-12-19 13:15 UTC (2026-12-19 21:15 UTC+8)] 接入 vcmp_downloader：加入服务器前预下载 store 资源

### 新增
- 引入 `crates/vcmp_downloader`（上游 tianxiu2b2t/vcmp_downloader commit `d0ebc5a`，包名 `downloader`，二进制名 `vcmp_downloader`）；构建后在 `build/vcmp_downloader.exe`，由 `launcher_core/build.rs` / `launch::unpack` 内嵌到 `<ROOT>/libs/vcmp_downloader.exe`。
- 加入服务器对话框新增“服务器资源”区：下载/取消、百分比、文件数、当前文件、完成/取消/错误状态；下载到 `<ROOT>/game_data/store`（启动游戏时由 link.rs 复用）；资源下载期间禁用“启动”。
- 新增 Tauri 命令 `download_store(server, version, password, echoId)`，复用 `cancel_download` 取消；解析下载器 stdout 的 JSON `progress` 事件并转发到同 echo_id 事件；解析 `download_done.failed`，非 0 视为失败。
- `launcher_core::store_download`：版本→target 映射（0.4.7.1/0.4.7.0/04rel004/04rel006），目标目录与唯一假客户端名（`vcmpbot<8位hex>`，避免同名 ghost 会话）。
- `cli.py`、CI/release/nightly 构建并 stage `vcmp_downloader.exe`；发布资产新增 `vcmp_downloader-$version.exe`；Win7 import 检查也覆盖 downloader。downloader 使用 **i686-win7-windows-msvc**（console 子系统）构建：x86_64-win7 target 的 rustflags 被 launcher 固定为 `/SUBSYSTEM:WINDOWS,6.01`，直接给 downloader 用会链接失败。

### 修改
- `launcher_core/build.rs` 同时注入 `VCMP_CORE_BYTES` 与 `VCMP_DOWNLOADER_BYTES`；Windows release 缺少任一构建产物会直接报错。
- Linux 上 `cargo check -p downloader --locked`；Windows job 构建/检查 downloader。

### 验证
- `cargo test -p launcher_core --locked`：18 passed / 1 ignored（新增 3 个 store_download 测试）；`cargo check -p downloader --locked` 与 win7 target check 通过；`pnpm build` 通过。
- 实测 vendored downloader：`--list-files` 读取 183.234.156.54:8189 的 111 个 store 文件；`--only script/main.nut --progress-json` 成功下载并输出 overall/file progress JSON（验证解析格式）。
- Windows CI 通过（run `50492414219`）：vcmp_core/vcmp_downloader（i686）构建、Stage、launcher_core 测试、Tauri 构建、Win7 import 检查、artifact 上传均成功。未打新 tag。

### 备注
- 资源下载入口在“加入服务器”对话框里；不支持 04rel003/04rel005（下载器协议不支持），会禁用按钮并提示。
- 版本号仍为 0.2.1，未打新 tag；需要发版时再决定版本号。
- 上游同步：覆盖 `crates/vcmp_downloader/src`，保留本仓库 Cargo.toml 的 `[[bin]] name = "vcmp_downloader"` 与 SOURCE.md。

## [2026-12-18 20:10 UTC (2026-12-19 04:10 UTC+8)] v0.2.1：点击服务器行刷新该服务器信息

### 修改
- 点击服务器表格行（不含 Ctrl/Cmd 多选）时异步 ping 该服务器（3000ms），成功后原地更新该行、选中详情和玩家列表；失败时把该行标记为离线（保留行，不消失）。
- 同一行正在刷新时忽略重复点击（`refreshingServerKeys`），避免并发 ping 同一服务器。
- 版本号改为 **0.2.1**：`package.json`、`crates/src-tauri/tauri.conf.json`、`crates/src-tauri/Cargo.toml`、`crates/launcher_core/Cargo.toml`、`crates/vcmp_core/Cargo.toml`、`Cargo.lock`。

### 验证
- `pnpm build` 通过；workflow YAML 语法检查通过；`cargo metadata --locked` 通过。
- GitHub Release v0.2.1 无签名构建成功，产物为 `vcmp_launcher-0.2.1.exe` / `vcmp_core-0.2.1.exe` / `CHANGELOG.md`。

### 备注
- v0.2.0 标签已先行推送（不含“点击行刷新”改动）；本提交作为 v0.2.1 补丁发布。

## [2026-12-18 20:05 UTC (2026-12-19 04:05 UTC+8)] v0.2.0：点击互联网/官方标签自动刷新；版本号 0.2.0（SignPath 暂缓）

### 修改
- 点击“互联网”/“官方”标签切换时自动调用 `refreshInternetServers()`；再次点击当前互联网/官方标签也会刷新；处理中由 `refreshInternetServers()` 的 loading 守卫防止并发重复请求。
- 版本号从 0.1.0 改为 **0.2.0**：`package.json`、`crates/src-tauri/tauri.conf.json`、`crates/src-tauri/Cargo.toml`、`crates/launcher_core/Cargo.toml`、`crates/vcmp_core/Cargo.toml`、`Cargo.lock`。
- 尝试接入 SignPath 两阶段签名（先签 core 再嵌入，再签 launcher）后发现需要配置 SignPath 项目/变量；按用户要求暂缓，release workflow 恢复为无签名流程，并删除 `.signpath/` 与 `docs/SIGNPATH.md`（相关实验保留在历史提交 `b2e4314`）。

### 验证
- `pnpm build` 通过；`cargo +stable test -p launcher_core --locked` 15 passed / 1 ignored；workflow YAML 语法检查通过；`cargo metadata --locked` 通过。
- 已推送 `v0.2.0` 标签并触发无签名 release 构建（结果见最终回复）。

### 备注
- v0.2.0 由无签名 release 流程发布；SignPath 以后再配置。
- v0.1.9 标签在 SignPath 实验之前推送，release 工作流可能已经/将会单独发布；如不需要可在 GitHub 删除。

## [2026-12-18 19:10 UTC (2026-12-19 03:10 UTC+8)] 收藏编辑地址校验修复、服务器表格列宽可拖动并记忆

### 修正
- `EditFavouriteModal` 的地址正则 `/^([^:]+):(d+)$/` 少了反斜杠，`192.168.2.9:10003` 这类合法地址全部误报“请使用 host:port”；改为共享 `utils.parseAddress`（`([^:\s]+):(\d+)` 且端口 1~65535），`AddServerModal` 也使用同一校验。

### 新增
- 服务器表格支持拖动表头右边缘调整各列宽度；`<colgroup>` + fixed 布局，宽度（px）持久化到 localStorage（`vcmp.serverColumnWidths`）；容器/窗口尺寸变化时优先伸缩服务器名称列；每列有最小宽度，最后一列右侧也可拖动。
- 列宽调整手柄悬停高亮，拖动时禁止选中文本；点击表头排序不受影响。

### 验证
- `pnpm build` 通过；用 node 验证 `parseAddress('192.168.2.9:10003')` → `{ip:'192.168.2.9', port:10003}`，缺端口/端口为 0 或 >65535 返回 null。
- 本轮未轮询 CI；Windows 构建待 CI。

### 备注
- 列宽存在 WebView localStorage（UI 偏好），不进 `.vcmp/config.toml`；删除数据目录不受影响。

## [2026-12-18 19:05 UTC (2026-12-19 03:05 UTC+8)] 标题栏/switchbar 抖动修复、启动 profile 选择、关于页构建信息、重复启动提示音

### 修改
- 标题栏固定 56px、顶部标签固定 30px/18px 行高，去掉激活态粗体，修复点击顶部标签时标题栏/标签宽度抖动。
- 设置 switchbar 激活态去掉 `font-weight`；平滑滚动期间暂停 scroll-spy，避免点击“客户端版本”后高亮从“游戏”一路跳到目标；滚动到底部正确高亮最后一节。
- 加入服务器对话框新增“玩家配置（profile）”下拉框，启动时作为可选 `username` 传给 `launch`（优先于设置里的 username），不修改设置默认值；无 profile 时禁用启动并提示去设置添加。
- 关于页显示 `v{version} · {build_date} · {git_commit}`；新增 `get_build_info` 命令；`crates/src-tauri/build.rs` 注入 `VCMP_BUILD_DATE`（环境变量优先，否则当前 UTC 时间）和 `VCMP_GIT_COMMIT`（`GITHUB_SHA` 或 git 短哈希）；release/nightly workflow 设置 `VCMP_BUILD_DATE`。
- 重复启动时在 single-instance 回调里播放系统提示音（Windows `MessageBeep(MB_ICONINFORMATION)`）并继续聚焦已有窗口；windows 依赖增加 `Win32_System_Diagnostics_Debug` feature。

### 验证
- `pnpm build` 通过；`cargo +stable test -p launcher_core --locked` 15 passed / 1 ignored；locale JSON 校验通过。
- 用 win7 target 编译验证了 `MessageBeep` API；本轮未轮询 CI，Windows 完整构建待 CI。

### 备注
- 启动 profile 选择只影响本次启动；如需改默认值仍可在设置里切换。
- 发布版本号仍由 tag 写入 `tauri.conf.json`；关于页的构建日期/提交号来自 Rust 构建时注入。

## [2026-12-18 18:35 UTC (2026-12-19 02:35 UTC+8)] 设置页 switchbar / 可选来源迁移 / 隐藏引导配置 .vcmp_launcher.toml / 首次启动页

### 新增
- 设置页 switchbar 分节跳转（游戏 → 数据目录 → 外观 → 客户端配置 → 网络 → 客户端版本），各节带锚点，滚动时同步高亮。
- 数据迁移可选择来源目录（浏览或手输；留空 = `%APPDATA%\VCMP\04beta`）；只迁移运行数据（`vcmp_config.txt` / `debuglog.txt` / `serverlogs/` / `store/`），跳过 `.appdata`、客户端二进制/版本文件；来源若包含 `game_data/` 会自动下钻。新增命令 `migrate_data` / `pick_migration_source`。
- 引导配置改为 exe 同目录隐藏的 `.vcmp_launcher.toml`（TOML：`root = "..."`，空/省略 = 默认 ROOT），首次启动（文件不存在）时创建；Windows 用 `SetFileAttributesW` 加隐藏属性；兼容读取旧 `vcmp_root.txt` 并迁移后删除。新增命令 `get_launch_state` 返回 `first_run`。
- 启动页逻辑：首次启动（刚创建 `.vcmp_launcher.toml`）先打开“关于”；之后收藏为空时默认到“官方服务器”，否则“收藏”。

### 修改
- 设置页数据目录卡片显示 `.vcmp_launcher.toml` 路径，新增迁移来源输入/浏览/迁移控件；VCMP 配置卡片仍固定 `<ROOT>/game_data/vcmp_config.txt`。
- `set_data_root` 改为重写 `.vcmp_launcher.toml`（不再删除引导文件，保留首次启动标记）；`RootSource::Pointer` 来源名保持不变。
- `launcher_core` 为 Windows 增加 `windows` 0.61.3（Win32_Storage_FileSystem）依赖，仅用于设置隐藏属性（Win7 可用）。

### 验证
- `cargo +stable test -p launcher_core --locked`：15 passed / 1 ignored；`pnpm build` 通过。
- 用临时示例验证：`.vcmp_launcher.toml` 首次创建 `first_run=true`、第二次 false、写入 `root` 后 ROOT 切换到该路径；Windows 隐藏属性 API 用 win7 target 做了 `cargo check`（本沙箱不能完整链接 Windows 目标）。
- 本轮未轮询 CI；Windows 完整构建待 CI 结果。

### 备注
- 客户端版本不参与数据迁移，仍由客户端版本面板下载或“搜索旧目录”导入。
- 旧 `vcmp_root.txt` 首次升级时会被读入并删除；之后只认 `.vcmp_launcher.toml`。

## [2026-12-18 18:20 UTC (2026-12-19 02:20 UTC+8)] 修复通过 vcmp_core 启动时的黑色 cmd 弹窗

### 修改
- `launcher_core/src/launch.rs` 启动 `vcmp_core.exe` 时在 Windows 上使用 `CommandExt::creation_flags(CREATE_NO_WINDOW)`，不再弹出控制台窗口；stdout/stderr 管道保持可用，PID/错误读取逻辑不变。

### 验证
- `cargo +stable test -p launcher_core --locked` 15 passed / 1 ignored；`pnpm build` 未受影响。Windows CI 构建/导入检查待确认。

### 备注
- 仅隐藏启动器拉起的 vcmp_core 子进程控制台；直接双击或终端运行 vcmp_core 仍保留控制台输出（方便调试）。`link.rs` 的 `cmd /C mklink` 原本就带 CREATE_NO_WINDOW。

## [2026-12-18 17:35 UTC (2026-12-19 01:35 UTC+8)] 自动迁移 %APPDATA%\VCMP\04beta 数据到 game_data

### 新增
- `launcher_core::appdata_migration`：启动时把 `%APPDATA%\VCMP\04beta` 下缺失的文件/目录复制到 `<ROOT>/game_data`；可手动触发 Tauri 命令 `migrate_appdata`，设置页数据目录卡片新增“从 AppData 迁移”按钮。
- 迁移规则：跳过 `.appdata`/符号链接；目标缺失才复制；已有非空文件不覆盖；目标为空文件允许覆盖；如果目标 `vcmp_config.txt` 仍是内置默认配置而来源配置非空且不同，用来源配置覆盖（用于此前版本已写入默认配置的升级场景）；不删除来源目录，可重复执行（幂等）。

### 修改
- `launch::init` 启动时先执行 AppData 迁移，再执行默认 `vcmp_config.txt` 创建，避免默认配置先占位。
- bridge / 前端新增 `migrate_appdata` / `migrateAppdata()`；数据目录提示补充自动迁移说明。

### 验证
- 新增 2 个迁移单测：`cargo +stable test -p launcher_core --locked` 15 passed / 1 ignored；`pnpm build` 通过。
- GitHub Actions CI run `50350199209` 全绿（frontend / Linux tests / Windows win7 构建与验证通过）。

### 备注
- 迁移是“复制”，不会删除 `%APPDATA%\VCMP\04beta` 原目录；确认新数据无误后可自行删除。
- 只处理 `04beta` 目录；其他旧版本目录仍需用“搜索旧目录”导入客户端。

## [2026-12-18 16:30 UTC (2026-12-18 22:30 UTC+8)] VC:MP 配置改由启动器托管（game_data/vcmp_config.txt）+ 自定义数据目录 ROOT

### 新增
- 内置 VC:MP 0.4 默认客户端配置（`crates/launcher_core/assets/vcmp_config.txt`，来自用户提供的 04beta 配置，CRLF 原样保留）；`<ROOT>/game_data/vcmp_config.txt` 缺失或为空时自动写入默认配置。
- 自定义数据目录 ROOT：`--root <PATH>` > 环境变量 `VCMP_LAUNCHER_ROOT` > exe 同目录 `vcmp_root.txt`（一行路径）> 默认 `<exe dir>/.vcmp`。设置页新增“数据目录（ROOT）”卡片（当前路径、输入、浏览、应用/恢复默认、重启生效提示；用 `--root`/环境变量启动时锁定编辑）。
- Tauri 命令 `get_data_root` / `set_data_root` / `pick_data_root`；`set_data_root` 会创建目标目录并做可写探测后写指针文件。

### 修改
- `read_vcmp_config` / `save_vcmp_config` 不再接受 path 参数，固定读写 `<ROOT>/game_data/vcmp_config.txt`；删除游戏目录/AppData 自动探测与 `pick_vcmp_config` 命令。
- `[game] vcmp_config` 字段移除（旧配置里的键会被 serde 忽略）；设置页去掉 VC:MP 配置路径输入/浏览/自动按钮，只显示托管路径并编辑内容。
- `link::create_symlink` 在建立硬链接前先确保默认配置存在；`launch::init` 启动时也创建默认配置。
- 默认 ROOT 改为绝对路径（发布版 `<exe dir>/.vcmp`，debug 仍是 `runner/.vcmp`），并在 `constant::RootSource` 记录来源（arg/env/pointer/default）。

### 验证
- `cargo +stable test -p launcher_core --locked` 13 passed / 1 ignored（新增默认配置存在性/幂等测试）；`pnpm build` 通过。
- GitHub Actions CI run `50338160213` 全绿（frontend / Linux tests / Windows win7 构建与验证通过）；Win7 真机行为待用户确认。

### 备注
- 切换 ROOT 不会自动迁移旧数据；旧根目录里的 versions/logs 等仍在原处（界面已提示）。
- VC:MP 客户端实际读取的 `<ROOT>/versions/<版本>/vcmp_config.txt` 是 `game_data/vcmp_config.txt` 的硬链接（启动时重建），因此在设置页保存即对游戏生效。

## [2026-12-18 14:30 UTC (2026-12-18 22:30 UTC+8)] Windows 7 兼容：修复 ProcessPrng / bcryptprimitives 启动失败

### 修改
- 依赖锁定到最后一个支持 Windows 7 的 Tauri 2 系列：tauri 2.11.6 / tauri-build 2.6.3 / tauri-runtime 2.11.3 / tauri-runtime-wry 2.11.4 / wry 0.55.1 / tao 0.35.3 / webview2-com 0.38.2 / windows 0.61.3 / windows-core 0.61.2 / windows-sys 0.60.2（Tauri 2.12 起 windows-rs 0.62 会链接 Win8+ 才有的 combase.dll）。
- 相关传递依赖锁到 Win7 兼容版本：tokio 1.47.5、mio 1.0.4、socket2 0.6.2、schannel 0.1.27、softbuffer 0.4.6、rustls-platform-verifier 0.6.1、iana-time-zone 0.1.63、home 0.5.11、tempfile 3.21.0、winapi-util 0.1.10；前端 @tauri-apps/api 2.11.1、@tauri-apps/cli 2.11.5、@tauri-apps/plugin-opener 2.5.5。
- vcmp_core 去掉 clap（clap → anstream → windows-sys 0.61），改为 main.rs 内手工解析参数；兼容启动器使用的 `--gta-exe/--dll-file/--username/--ip/--port/--password`（密码短参为 `-P`）。
- `.cargo/config.toml` 不再给 `*-pc-windows-msvc` 强制 `/SUBSYSTEM:CONSOLE`（截图里黑色控制台窗口的来源）；只给 `*-win7-windows-msvc` 设置子系统 6.01 和 `+crt-static`。
- CI / nightly / release 的 Windows 构建改用 nightly-2026-10-05 + rust-src，目标 `i686-win7-windows-msvc`（vcmp_core）与 `x86_64-win7-windows-msvc`（launcher），加 `-Z build-std=std`；launcher 直接 `cargo build --features tauri/custom-protocol`，不再使用会拒绝 Tier-3 目标的 `pnpm tauri build`。
- `Cargo.lock` 把 `winapi-util`（→ walkdir → tauri-utils）的 `windows-sys` 依赖从 0.48.0 调到 0.60.2：`windows_x86_64_msvc` 0.48.5 的 build.rs 只认完整 triple `x86_64-pc-windows-msvc`，在 win7 目标上不输出 lib 搜索路径，链接会报 `LNK1181: cannot open input file 'windows.0.48.5.lib'`；0.52.6/0.53.x 改为无条件输出搜索路径，win7 可用。
- 新增 `vendor/ctor`、`vendor/dtor` 本地补丁（根 `Cargo.toml` 的 `[patch.crates-io]`）：ctor 0.8 / dtor 0.3 只认 `target_vendor = "pc"`，在 win7 目标上报 `#[ctor]/#[dtor] is not supported on the current target`（tauri-utils 用它缓存 exe 路径）；补丁只把 `target_vendor = "win7"` 加进 Windows 目标判断，链接段仍是 `.CRT$XCU`。
- 新增 `scripts/verify-win7-imports.ps1`：CI 用 `dumpbin /IMPORTS` 检查产物不得导入 `combase.dll` / `bcryptprimitives.dll` / `ProcessPrng` / `EventSetInformation` 等 Win8+ API。

### 验证
- `pnpm build` 通过；`cargo +stable test -p launcher_core --locked` 11 passed / 1 ignored。
- `RUSTC_BOOTSTRAP=1 cargo +stable check -p vcmp_core --target i686-win7-windows-msvc -Z build-std=std --locked` 通过；vcmp_core `--help`、缺参、非法 IP 行为验证。
- GitHub Actions CI run `50326099913` 全绿：Windows job 用 win7 目标完成 vcmp_core + Tauri 发布构建，`verify-win7-imports.ps1` 通过（仅 EventSetInformation 作为 KB3080149 已知项提示），产物已上传；Win7 真机启动仍需用户确认。

### 备注
- Windows 7 运行要求：64 位 Win7 SP1 + **KB3080149**（x64 `download.microsoft.com` id=48636 / x86 id=48638）+ **WebView2 Runtime 109**（最后一个支持 Win7 的版本，手动安装；Tauri 2.11 自带的 WebView2 bootstrapper 在 Win7 上已不可用）。WebView2Loader（webview2-com-sys 的静态库）会导入 `EventSetInformation`，KB3080149 才有该导出（与 tauri-apps/tauri#5163 的结论一致）；CI 的导入检查把它作为 warning，ProcessPrng / bcryptprimitives / combase 等仍是 fatal。
- 不要升级 Tauri 2.12+ / windows 0.62+ / windows-sys 0.61+ / tokio 1.48+，否则 Win7 会再次因 `combase.dll` 缺失无法启动；具体版本以 `Cargo.lock` 为准。

## [2026-12-13 14:44 UTC (2026-12-13 22:44 UTC+8)] 现代主题回归、设置/关于页、profiles、代理与域名、收藏编辑与批量删除、nightly 发布

### 新增
- 现代青绿色主题 + 无边框窗口 + 自定义标题栏；标题栏整条可拖动，窗口控制按钮最小化/关闭。
- 设置页（非 modal）：游戏路径、网络、HTTP 代理、客户端版本下载/全部下载、玩家 profiles（多昵称切换/添加/删除）。
- 关于页：版本号、功能、GitHub / VC:MP / 反馈链接，版本号通过 `getVersion()` 读取。
- 收藏：离线服务器保留并标“离线”；右键“加入/取消收藏”“编辑地址”；Ctrl 多选 + 批量删除。
- 客户端版本按服务器自动匹配；缺失时在加入对话框内下载；顶部全局下载进度条/标签。
- 启动成功后按钮变“确定”，只显示 PID，不再弹其他消息。
- 后端：`[internet] proxy`（HTTP/SOCKS，自动补 `http://`）；`Server.ip` 支持域名，查询/启动前解析 IPv4；`[game] profiles`。
- 数据统一到 exe 同目录 `.vcmp/`：`config.toml`、`versions/`、`app_data`、`appdata.db`、`libs/`。
- GitHub Actions `nightly.yml`：按 `0.1.0-nightly.YYYYMMDD` 改版本、生成自上次 nightly 的 changelog、版本化附件、强制移动 `nightly` 标签并更新 Release。

### 修改
- 设置/关于页隐藏收藏/互联网/官方/历史标签和工具按钮；移除标题栏“客户端：按服务器自动选择”小字。
- 取消按钮统一为 ghost 样式（同高、同圆角），修正文字换行/对齐。
- 加入对话框：无密码服务器不显示密码框；离线收藏不能 Join。

### 验证
- `pnpm build`、`cargo test -p launcher_core` 通过；云电脑 Windows 10 LTSC 上反复构建并启动。
- VC:MP 进服 `183.234.156.54:8192` / `8189`（玩家 `tianxiu_test`），`8192` 查询返回 `CN Input Test`。
- nightly 首次发布成功；本次改为带版本号与 changelog 的发布流程。

### 备注
- nightly Release 固定 URL：<https://github.com/tianxiu2b2t/vcmp_launcher_v3/releases/tag/nightly>，标题/附件带 `0.1.0-nightly.YYYYMMDD`。
- 普通 push 到 `main` 只跑 CI；推送 `nightly-*` 标签才触发 nightly 发布。

## [2026-12-12 16:30 UTC (2026-12-13 00:30 UTC+8)] 按原版浏览器重做界面：收藏/官方/历史、玩家面板、逐条加载与排序

### 新增
- `components/Launcher.vue`：原版 VB 浏览器布局（收藏 / 互联网 / 官方 / 历史、服务器表、右侧玩家面板、底部 Server Info）。
- `components/SettingsModal.vue` + `VersionList.vue`：设置对话框内嵌客户端版本管理（安装/重装/选择）。
- `components/AddServerModal.vue`：Add Server（host:port）写入收藏。
- Tauri：`list_favourites` / `add_favourite` / `remove_favourite` / `list_history`；`launch` 成功后写 history。
- 表头可点击排序（名称/延迟/玩家/版本/模式，再点切换升降序），默认按“出现顺序”。

### 修改
- 服务器列表改为**逐条 ping、先回先显示**，状态栏显示 `加载中 — 已出现/总数`。
- 删除未使用的路由、页面与组件（Home/Internet/Settings/About/Debug、Switchbar、InputEdit、ServerList 等），启动壳直接渲染 Launcher。
- `constant.rs`：发布版 ROOT 改为 **exe 所在目录**，避免从快捷方式/计划任务启动时 appdata 落到 System32。

### 验证
- ✅ 云电脑 Windows 10 LTSC：Tauri release 构建成功；启动器界面正常渲染。
- ✅ 通过启动器链路进入 `183.234.156.54:8189`（Cops vs Criminal），服务端玩家列表显示 `tianxiu_test`。
- ✅ `npm run build`（61 modules）通过；Linux CI 与前端 CI 通过。
- ⚠️ 收藏/历史仅验证了“能编译/界面可开”，按钮点击后的运行时行为待用户点一下确认。

### 备注
- Windows 本地构建需 `CARGO_BUILD_JOBS=4` 且 `CARGO_PROFILE_RELEASE_LTO=false`（16GB 机器 LTO 会 OOM）。
- 原版界面不带客户端管理，客户端版本放在 Settings 里；首次使用先安装 0.4.7.1。## [2026-12-12 15:04 UTC (2026-12-12 23:04 UTC+8)] 下载超时修正 + 0.4.7.1 端到端安装验证

### 问题
- 直连 u04.thijn.ovh 只有 ~14 KB/s；`build66B660F1.7z` 是 4.0 MB，完整下载约 5 分钟，
  原 120s 超时会在中途掐断（`error decoding response body`）。

### 修改
- `crates/launcher_core/src/resource.rs`：
  - `DOWNLOAD_TIMEOUT` 120s → 15 分钟，并注明实测速度。
  - txit 的 `POST /download/` 只在「配置的不是内置静态镜像」时尝试，避免对 u04 发 POST 拿到空 200。
  - 每个源失败时 `tracing::warn!(url, error)`，便于排查。
- 新增 `#[ignore]` 的 `e2e_download_and_install`：真实下载 0.4.7.1 → 安装 → 断言 build id 与 `vcmp-game.dll`。
- `.gitignore`：忽略运行时 `appdata/`。

### 验证
- ✅ 代理（`http://192.168.2.253:7890`）下 E2E 20.4s 通过；`runner/appdata/versions/0.4.7.1` 含 7 个文件（`vcmp-game.dll`、`bass.dll`、`libpng16.dll`…），`version.txt=66B660F1`。
- ✅ 单测 10 passed / 1 ignored。
- ✅ 测速：代理 ≈826 KB/s；直连 ≈14 KB/s。
- ⚠️ Windows/i686 与 Tauri 命令仍未编译验证。

### 备注
- 产品是否内置代理配置见 `ENTRY.md` Q9；当前依赖系统 `HTTP_PROXY`/`HTTPS_PROXY`。## [2026-12-12 14:55 UTC (2026-12-12 22:55 UTC+8)] M1 下载层 + M4 第一刀：版本管理、Join、设置分组

### 新增
- `crates/launcher_core/src/builds.rs`：6 个 build 的静态表（0.4.7.1/0.4.7.0/04rel006/04rel005/04rel004/04rel003）、XP 能力标注、已安装扫描、版本名/build id 双向查找。
- `crates/src-tauri/src/bridge.rs`：`list_versions`、`list_installed_versions`、`download_version`、`pick_game_exe`（原生文件对话框）。
- 前端：`JoinDialog.vue`、首页版本管理、ServerList 的 Join 列、设置页分组 + Browse、版本能力徽标、i18n 键（zh_cn/en）。

### 修改
- `resource.rs` 重写：配置静态源 → u04 三镜像 GET → txit POST 兜底；逐源汇总失败原因；先解到 `versions/.tmp-<version>-<pid>`，校验 `vcmp-game.dll` 后原子替换旧目录（DL-02/03/04/05/07）。
- `config.rs`：默认 `update_url` 改为 `http://u04.thijn.ovh`（实测 206；txit 与 u04.vc-mp.org 均 404）。
- `launch.rs` / `vcmp_core`：vcmp-core 失败以非 0 退出；启动器读取 stderr + 退出码并返回错误，不再把「没读到 pid」当成 `Ok(0)`（INJ-03）。
- 前端 `Internet.vue` / `Settings.vue` / `Debug.vue` / `App.vue`：Join 流程、Browse、去掉 Debug 导航；`About.vue`/locales 去掉 V2 字样。
- `.gitignore`：忽略 `.pnpm-store`。

### 验证
- ✅ `CARGO_HOME=$PWD/.cargo-home cargo +stable test -p launcher_core --locked`：**10 passed / 0 failed**。
- ✅ `cargo +stable check -p vcmp_core --locked` 通过。
- ✅ `npm run build`（`vue-tsc --noEmit && vite build`）：78 modules，0 error（字体 404 告警仍在，UI-09）。
- ✅ 镜像探测：`u04.thijn.ovh/files/build66B660F1.7z` = HTTP 206；`u04.vc-mp.org` = 404；`vcmp.txit.top/download/` = 404。
- ⚠️ 本机无法编译 `src-tauri`（缺 GTK/WebKit）与 Windows 目标；Tauri 命令、`mklink /J`、文件对话框、注入分支需在 Windows 上验证。

### 备注
- 本沙箱 pnpm 不可用（全局 store 只读 + 版本管理锁），前端验证改用 npm，并复用 v2 的 `node_modules`；`pnpm-lock.yaml` 未改动。
- 下载仍是整包进内存、单次尝试；断点/重试/取消/SHA-256 留给 DL-06/DL-08。
- 收藏 / 历史 / Add Server 仍是 M4 余项。## [2026-12-12 14:36 UTC (2026-12-12 22:36 UTC+8)] v3 启动：导入 v2 基线、修 update_url 回退、迁移 stable

### 新增
- `ENTRY.md`：v3 入口文档（目标/边界、v2 代码核验、65 条问题、契约、阶段化里程碑、验收、决策）。
- `vcmp_launcher_v2.md`：任务书归档（与 `/develop/vcmp/game/vcmp_launcher_v2.md` 一致）。
- `crates/launcher_core/src/config.rs`：3 个单测（update/master 回退、配置值生效）。

### 修改
- 工作区从 v2 `299ad43` 导入（`git archive` 导出 + `.git` 复制，历史保留）。
- `config.rs::get_update_url`：解析失败回退 `MIRROR_UPDATE_URLS[0]`（原为 `MIRROR_MASTER_URLS[0]`），日志文案改为 update（DL-01）。
- `link.rs` / `lib.rs`：删除 `cfg_attr(..., feature(junction_point))`；目录联接改 `cmd /C mklink /J`（`CREATE_NO_WINDOW`），失败退化为真实目录并打 WARN（ENG-03 / Q7）。
- `.gitignore`：忽略工作区 `.cargo-home`（本机 registry 只读时的副本）。

### 验证
- ✅ `CARGO_HOME=$PWD/.cargo-home cargo +stable test -p launcher_core --locked` → 3 passed / 0 failed（stable 1.100）。
- ✅ `lib.rs` 不再有 nightly feature 属性，crate 可在 stable 编译。
- ⚠️ Windows/i686 目标未验证（本机无 Windows 工具链/真机）；`mklink /J` 分支需在 Windows 上实测。

### 备注
- 决策（Q1/Q2/Q7）：复用 v2 代码；阶段一先做「和原版一样」的启动器，补丁（`vcmpcn.dll`）后置；优先 stable。
- 环境坑：`/root/.cargo` 只读，且 `/tmp` 在每条命令里是独立临时目录，`CARGO_HOME` 必须放在工作区内（`.cargo-home`，已 gitignore）。
- 前端依赖（`node_modules`）尚未安装，`pnpm build` 未跑。

## [2026-10-12 14:17 UTC (2026-10-12 22:17 UTC+8)] 修复服务器列表获取失败导致的 panic，并把网络错误呈现到界面

### 问题（用户实测日志）
`launcher_core/src/internet.rs` 里是 `inner_fetch_internet(...).await.unwrap()`：
镜像站 `https://vcmp.txit.top/servers/` 连接被重置（`received fatal alert: InternalError`）、
或返回 HTML（`error decoding response body ... expected value at line 1 column 1`）时，
直接在 tokio worker 线程上 panic，前端 `Internet` 页 `onMounted` 一进去就刷屏一堆 panic。

### 修改
- `crates/launcher_core/src/internet.rs`（重写）：
  - `fetch_internet_servers()` 返回 `Result<Vec<Server>>`，**不再 unwrap**，错误交给上层。
  - 加入**镜像站回退**：先用配置里的 master URL，失败后依次尝试内置 `MASTER_URLS`（master.vc-mp.org / thijn.ovh / adtec.ovh），只有前一个失败才发下一个。
  - 单次请求 10s 超时（`tokio::time::timeout`，连接超时另有 `CLIENT` 上的 5s）。
  - 解析失败时给出可读信息：HTTP 状态码 + serde 错误 + 响应开头 120 字符（`expected value at line 1 column 1` 这类错误的根源就是拿回了 HTML）。
- `crates/src-tauri/src/bridge.rs`：`fetch_internet_servers` 命令用 `?` 把错误转成 command 错误返回前端（原来 `Ok(...)` 会把 panic/错误吞掉）。
- `crates/launcher_core/src/server.rs`：
  - UDP 收包处加短包判断，避免 `buf[origin_packet.len()..size]` / `data[0]` 在畸形包上 panic。
  - `elapsed.unwrap()` + `try_from(...).unwrap()` 改为返回错误（`没有收到任何响应包` / `{server}: {e}`）。
- 前端：
  - `src/bridge.ts` 新增 `errorMessage()`，统一把 invoke 抛出的字符串/Error 转成可展示文本。
  - `src/constants.ts` 新增 `internetServersLoading` / `internetServersError`；`refreshInternetServers()` 改为
    try/catch/finally：拉列表失败写入 `internetServersError`，**单个服务器 ping 失败不再中断整个列表**（逐个捕获并 console.warn）。
  - `src/views/Internet.vue`：加刷新按钮 + 加载中 / 失败（含错误信息与提示）/ 空列表三种状态。
  - `src/locales/{zh_cn,en}.json`：补充 `internet.*`、`list.empty`、`tabs.about` 等文案（并统一了两份文件的键结构）。

### 验证
- ✅ `cargo check -p launcher_core --target x86_64-unknown-linux-gnu` —— 通过（仅 build.rs 的 vcmp_core.exe 缺失告警）。
- ✅ `pnpm build`（`vue-tsc --noEmit && vite build`）—— 退出码 0，71 modules。
- ⚠️ 真实网络失败路径无法在本沙箱复现（需要 Windows/GUI 跑起来点进 Internet 页）；逻辑上错误已不再进入 panic 分支。

### 备注
- 官方 master（`http://master.vc-mp.org` 等）是 **http**，镜像站是 https；如果以后要强制 https 或更换默认镜像，改 `crates/launcher_core/src/constant.rs` 的 `MASTER_URLS` / `MIRROR_MASTER_URLS` 即可。
- 排版布局问题依旧未动（见 `AGENT-CONTEXT.md`，等用户提供截图/描述）。

## [2026-10-11 17:44 UTC (2026-10-12 01:44 UTC+8)] 更新 Tauri 依赖 + 修复「找不到 vcmp_core.exe」导致的编译失败

### 修改（Tauri 相关依赖）
- Rust（`Cargo.lock` 由 `cargo update` 刷新到 2.x 最新）：
  | crate | 旧 | 新 |
  | --- | --- | --- |
  | `tauri` | 2.11.3 | **2.12.3** |
  | `tauri-build` | 2.6.3 | **2.7.2** |
  | `tauri-plugin-opener` | 2.5.4 | **2.7.1** |
  | `tauri-plugin-dialog` | 2.7.1 | **2.8.2** |
  | `wry` | 0.55.1 | **0.57.0** |
  同时把 `crates/src-tauri/Cargo.toml` 里 `"2"` / `"2.6.0"` 这类浮动的版本要求钉到上述具体版本，避免下次解析漂移。
- 前端（`package.json` + `pnpm-lock.yaml`，`pnpm install` 自更新）：
  | 包 | 旧 | 新 |
  | --- | --- | --- |
  | `@tauri-apps/api` | 2.12.2 | **2.12.3** |
  | `@tauri-apps/plugin-opener` | 2.7.0 | **2.7.1** |
  | `@tauri-apps/cli` | 2.12.1 | **2.12.2** |

### 修复（Linux 上报「找不到 vcmp_core」导致编译不过）
问题根源有两处，都会让 `cargo check` 在非 Windows 上直接失败：

1. **`launcher_core/src/constant.rs` 写死 `include_bytes!("../../../build/vcmp_core.exe")`**
   —— 注入器 exe 只能由 `cli.py` 在 Windows/i686 下产出，没产出前源码根本没法编译；
   而且这个相对路径实际指向 **仓库外**（`crates/launcher_core/src/` 往上三层是 `crates/`，第四层才是仓库根），
   与 `cli.py` 写入的 `<repo>/build/vcmp_core.exe` 并不一致。
   现在改为由新增的 **`crates/launcher_core/build.rs`** 在编译期决定，输出 `VCMP_CORE_BYTES` 环境变量：
   - `build/vcmp_core.exe` 存在 → 指向其绝对路径，**嵌入真实注入器（Windows 行为不变）**；
   - 不存在 → 在 `OUT_DIR` 写一个空占位文件并 `cargo:warning` 提示，源码仍可编译；
   - 不存在 **且** 宿主为 Windows **且** release → 直接 panic，防止打出没有注入器的发布包。
   `cargo:rerun-if-changed` 同时监视 `build/` 目录，`cli.py` 之后生成 exe 会触发重新嵌入。
2. **`vcmp_core/src/launch.rs` 末尾的 `windows::launcher_common_game(...)` 是无条件编译的**
   —— 该 crate 的 `windows` 依赖现在按 `[target.'cfg(windows)'.dependencies]` 引入，非 Windows 上会报 `E0433: cannot find module or crate 'windows'`。
   已给这一行加上同样的 `#[cfg(target_os = "windows")]` 门槛（前面两个 early-return 已保证非 Windows/非 x86 到不了这里）。
   顺带把 `crates/vcmp_core/Cargo.toml` 里的 `windows` 依赖挪到 `cfg(windows)` 段，Linux 上不再尝试编译它。

### 验证
- ✅ `cargo check -p launcher_core --target x86_64-unknown-linux-gnu` —— **通过**，唯一输出是预期的
  `warning: ../../build/vcmp_core.exe not found; embedding an empty vcmp_core.exe (run 'python cli.py' ...)`。
- ✅ `cargo check -p vcmp_core --target x86_64-unknown-linux-gnu` —— **通过**（旧代码在此报 E0433）。
- ✅ build.rs 两条分支都实测过：`build/vcmp_core.exe` 存在时 `cargo:rustc-env=VCMP_CORE_BYTES=<绝对路径>`；
  删掉后自动回落到 OUT_DIR 的空占位文件（`-vv` 输出确认）。
- ✅ `pnpm install && pnpm build` —— 退出码 0，71 modules，`dist/` 正常（验证后已删）。
- ⚠️ `cargo check --workspace` 在 Linux 上仍会失败：Tauri 的 GUI 依赖链（glib/pango/gdk/cairo/atk、libdbus-sys 等）
  需要 GTK/WebKit 系统库，本环境 `/usr` 只读、apt/oma 都装不了，**属环境限制，按约定忽略**（Windows 上正常）。

### 备注
- `Cargo.lock` 是一次整体 `cargo update`，除上面的 tauri 系外还顺带升级了不少间接依赖（diff 看起来很大属正常）。
- 本轮工作环境里似乎有工具会在文件变动后跑 `rustfmt`，把 `launcher_core` / `src-tauri` / `vcmp_core` 多个**与本次无关**的源文件格式化了；
  已全部 `git checkout` 还原，最终 diff 只保留上面列出的真实改动。
- 未验证：`pnpm tauri dev/build`（需要 GUI + Windows 侧产物）、以及 Windows/i686 目标的真实构建。
- `cli.py` 的 `cp_build()` 写入的是 **仓库根 `build/vcmp_core.exe`**，与修好后的路径一致（旧的三层相对路径是错的）。

## [2026-10-11 16:55 UTC (2026-10-12 00:55 UTC+8)] 包管理器从 yarn 迁移到 pnpm

### 修改
- `crates/src-tauri/tauri.conf.json`：`beforeDevCommand` 改为 `pnpm dev`，`beforeBuildCommand` 改为 `pnpm build`（原为 `yarn dev` / `yarn build`）。
- `cli.py`：`dev_tauri()` 改为 `pnpm tauri dev`，构建分支改为 `pnpm tauri build`（原为 `yarn ...`）。
- `package.json`：新增 `"packageManager": "pnpm@12.8.1"` 用于钉住包管理器版本。

### 新增
- `pnpm-lock.yaml`：pnpm 生成的唯一 lockfile（`lockfileVersion: '9.0'`，518 个条目，`pnpm install` 成功生成）。
- `pnpm-workspace.yaml`：pnpm 设置文件，内含 `allowBuilds: { esbuild: true }`。
  pnpm 10+ 默认拦截依赖的 postinstall 脚本，不放行时 `pnpm install` 会以 `ERR_PNPM_IGNORED_BUILDS` 结束；
  pnpm 12 起不再读取 `package.json` 里的 `pnpm` 字段，因此该配置只能写在 `pnpm-workspace.yaml`（由 `pnpm approve-builds` 写入）。

### 删除
- `yarn.lock`、`package-lock.json`：迁移后不再需要，避免三个 lockfile 互相干扰（可从 git 历史找回）。
- 旧 `node_modules/`（由 npm 安装）一并清空，改由 pnpm 重新链接。

### 验证
- ✅ `pnpm install`（清空 `node_modules` 后从零安装）：退出码 **0**，8.6s 完成 494 个包，无 `ERR_PNPM_IGNORED_BUILDS`。
- ✅ `pnpm install` 二次运行：`Already up to date`，退出码 0（lockfile 稳定，无二次改动）。
- ✅ `pnpm build`（`vue-tsc --noEmit && vite build`）：退出码 **0**，71 modules，0 error，产物在 `dist/`（验证后已删）。
- ✅ `node_modules/.pnpm/esbuild@0.25.12/node_modules/esbuild/bin/esbuild` 存在 —— 证实 esbuild 的 postinstall 确实执行了。
- ✅ `node_modules/.bin/tauri --version` → `tauri-cli 2.12.1`，说明 `pnpm tauri` 链路可用。
- ⚠️ 每次安装会打印 WARN：`The store at /root/.local/share/pnpm/store/v11 is not used because packages cannot be hard linked from it`
  —— 沙箱限制，pnpm 自动降级到工作区内的 `node_modules/.pnpm-store/v11`，不影响结果。

### 备注
- 本轮仍未改动任何前端/后端源码；排版布局依旧留到下一轮。
- 未跑 `pnpm tauri dev/build`：需要图形环境，且 `launcher_core` 的 `include_bytes!(".../build/vcmp_core.exe")` 目前缺文件，Rust 侧无法编译（见上一条记录）。
- `pnpm-workspace.yaml` 的缩进由 `pnpm approve-builds` 生成时为 2 空格，本次手工统一为仓库风格的 4 空格；若下次用 `approve-builds` 重写会回到 2 空格（YAML 语义相同）。

## [2026-10-11 16:10 UTC (2026-10-12 00:10 UTC+8)] 建立项目文档与会话上下文

### 新增
- `AGENT.md`：项目操作手册。覆盖项目定位（Tauri 2 + Vue 3）、技术栈版本、完整目录结构、前后端构建命令、Rust 各 crate 的职责地图（配置/常量路径/心跳协议/启动编排/注入器）、前端布局与主题变量约定（`App.vue` / `Switchbar.vue` / `constants.ts` / i18n `common.json` 模板机制），以及 9 条已知坑位（浏览器无 `invoke` 会白屏、`vcmp_core` 必须 i686+Windows、`include_bytes!` 依赖 `build/vcmp_core.exe`、npm 缓存只读、`ROOT` 相对路径等）。
- `AGENT-CONTEXT.md`：会话上下文快照。记录本轮范围决策（用户选择「只做基础工作」，排版改动留到下一轮）、`ENTRY.md` 的待办、下一轮起点建议（Home 空壳 / Settings 无分组 / ServerList 裸表格 / Switchbar 高亮不同步）、本机环境实测状态与未验证项。
- `CHANGELOG.md`：本文件，建立时间基准与记录约定。

### 变更（依赖）
- 安装前端依赖 `node_modules/`（此前不存在）：因沙箱内 npm 全局缓存 `/root/.npm/_cacache` 只读（EROFS），改用
  `npm install --no-audit --no-fund --cache /tmp/npm-cache`，共 494 个包。
- `package-lock.json`：由上述 `npm install` 重写（+7874 / −3727 行），与当前 npm 11 的 lockfile 格式对齐。
- `yarn.lock`：`npm install` 期间被改写为 Yarn 1 格式的解析结果（+510 / −721 行，主要为 esbuild 多平台可选依赖被裁剪），**已 `git checkout` 还原**，保持仓库原有 lockfile 不变。

### 验证
- `npm run build`（`vue-tsc --noEmit && vite build`）**通过**：71 modules transformed，产物生成于 `dist/`（验证后已删除）。仅有 1 条无害警告：
  `./fonts/HarmonyOS_Sans_SC_Regular.ttf referenced in ./fonts/... didn't resolve at build time`
  —— `index.html` 的 `@font-face` 用的是相对根路径 `/fonts/...`，而字体实际位于 `src/assets/fonts/`，属既有问题（运行时回退到系统字体），本轮未改。
- `cargo check -p launcher_core` **失败（预期）**：
  `error: couldn't read crates/launcher_core/src/../../../build/vcmp_core.exe: No such file or directory`
  —— 印证 `constant.rs` 的 `include_bytes!` 需要先由 `python cli.py` 产出 `build/vcmp_core.exe`，否则整个 workspace 无法编译。本轮未生成该文件（需要 i686-pc-windows-msvc target）。

### 备注
- 未修改任何前端 / Rust 源码，排版布局按用户要求留到下一轮。
- 会话期间 `screenshots/origin/` 下新增了 VC-MP 原版服务器浏览器的参考截图
  （`internet.png`、`official.png`、`history.png`、`favourite.png`、`settings.png`、`add server.png`，16:08–16:09 上传；`favourite.png` 为更早的 05:59）。
  这些是「原版布局参考」，本轮未据其改动代码。
- 排版方向已定（16:2x，用户选择）：**不复刻原版 Win32 观感，做现代化重构** —— 保留现有信息架构，重做间距、层次与主题一致性；
  原版截图仅作信息/字段参考。执行顺序（下一轮）：`App.vue` 外壳 → `Internet.vue`+`ServerList.vue` 试点 → `Settings.vue` 分组 → `Home.vue` 首页。
