# 入口 — vcmp_launcher_v3

> **这是什么**：v3 工作区的唯一入口。本文件讲**要解决什么问题、按什么顺序做、做到什么算完成**；将来的 README 只讲怎么用。
> **需求来源**：[vcmp_launcher_v2.md](vcmp_launcher_v2.md)（任务书原文，未改动）。本文件是它的**去重、核实、排序**版本，不是副本。
> **核对基线**：v2 源码 `/develop/rust/vcmp_launcher_v2` @ `299ad43`（2026-10-12），已逐文件核对；下文 `path:line` 均相对该目录。
> **相关项目**：[game/ENTRY.md](/develop/vcmp/game/ENTRY.md)（中文补丁与协议研究）、`/develop/vcmp/game/client/out/d3d8.dll`（探针，不是正式补丁）。
> **维护规则**：问题增删必须同步 §4 编号与 §4.9 覆盖矩阵；契约变更写 §5 并在 §9 记一笔；每轮工作结束更新 `CHANGELOG.md`（精确到时间）与 `AGENT-CONTEXT.md`。
> **已决（2026-12-12）**：Q1 复用 v2 代码（保留历史）；Q2 阶段一先做「和原版一样」的启动器，补丁后置；Q7 优先 stable（已移除 nightly 依赖）。

---

## 0. 速览

| 项 | 结论 |
|---|---|
| 定位 | **在 v2 上修复 + 扩建**，不是推倒重写。Tauri 2 + Vue 3 保留，Rust 核心复用，新增 XP 原生前端。**阶段一 = 与原版浏览器功能对齐（无补丁）；补丁是阶段二。** |
| 必须达成 | ① 下载在 txit.top 挂掉时仍可用 ② 全线 UTF-8（GBK 只做边界兼容） ③ 中文补丁由启动器托管（**阶段二**） ④ XP SP3 能跑。 |
| v2 真实状态 | 注入链路可用（这是唯一已闭环的部分）；下载单源、编码默认 GBK、零补丁管理、零测试、前端主流程是空壳。 |
| 最大风险 | 正式补丁 DLL 尚未存在（只有探针）；XP 无法在当前环境验证；`Config` 丢未知键会直接破坏双端共享。 |
| 先做 | **M0 + M1 + M4 第一刀已完成**（10 个单测、前端构建通过）；下一步 M2 编码/配置，然后 M3 与 M4 余项。 |
| 问题规模 | 65 条：P0 **27** / P1 **29** / P2 **8** + 1 条边界声明。 |
| 工具链 | **stable 1.100**（Q7）：`junction_point` 已换成 `mklink /J`，`cargo +stable test` 可跑。 |

---

## 1. 目标与边界

### 1.1 四件必须达成的事

1. **双前端**：Tauri（Win7+）与原生 Win32 GUI（XP SP3），共享同一套磁盘布局、`config.toml`、补丁契约，可互相接力（T7.2）。
2. **全线 UTF-8**：Rust 内部字符串、日志、配置、SQLite、前端、IPC 一律 UTF-8；GBK 只保留在「和旧数据交互的边界」，且必须打 warning（T3）。
3. **补丁托管**（阶段二）：下载 → 校验 → 部署 → 注入 → 开关 → 回滚，玩家不碰游戏目录（T4）。
4. **下载可靠**：多源 + 重试 + 可解释错误；没有 `vcmp.txit.top` 也能拿到客户端（T2）。

### 1.2 边界（不做，避免范围膨胀）

- **不改** `vcmp-game.dll`，不假设它有导出表；不做客户端内部的特征匹配（那是补丁自己的事）。
- **不改** VC:MP 聊天协议、不实现 IME/CJK 渲染 —— 属于 [game 项目](/develop/vcmp/game/ENTRY.md)（见 ENC-07）。
- **不做**服务端插件；启动器只负责「放文件、注入、开关、解码显示」。
- XP 端**不做** WebView UI、自动更新（除非 HTTP+校验）、多语言动态加载（任务书 T7.4）。
- 不在 v3 里重写 `vcmp_core` 的注入原理；只做参数化、错误检测与顺序控制（PAT-03/04、INJ-02）。

---

## 2. 已确认事实（外部实测，直接采信）

| # | 事实 | 对 v3 的含义 |
|---|---|---|
| 1 | VC:MP 0.4 客户端 = `vcmp.exe` + `vcmp-game.dll`（PE32 i386，无导出表）；`CreateProcessW(CREATE_SUSPENDED)` + `CreateRemoteThread(LoadLibraryW)` 注入链路可用 | 注入机制沿用，问题在「多 DLL、失败检测、环境块」（INJ-*、PAT-03） |
| 2 | 官方 `u04.vc-mp.org/check` 已 404；可用镜像 `http://u04.thijn.ovh/files/build<ID>.7z`；`vcmp.txit.top` 的 `POST /download` 目前 500/404 | 下载必须多源、不能依赖 txit（DL-02） |
| 3 | 兼容矩阵：`0.4.7.0/0.4.7.1` = Subsystem 6.0 + `bcrypt!BCryptGenRandom` ⇒ Vista+；`04rel006/04rel004` = Subsystem 5.1、无 bcrypt ⇒ 可 XP | 版本能力表 + XP 白名单（DL-04、UI-08、XP-05） |
| 4 | 查询协议 UDP：`"VCMP"+ip(BE u32)+port(BE u16)+'i'/'c'`；回包 `version` 12 字节 ASCII，`servername/gamemode/map` 与玩家名历史上是 **GBK** | `decode_auto`：先严格 UTF-8，失败再 GBK（ENC-01/02） |
| 5 | 客户端文本链路 = GDI `DrawTextA/CreateFontA` + 自带字体，系统 ANSI 代码页，默认无 CJK 字形 | 中文「能解码但看不见」是补丁要解决的，不是启动器（ENC-07） |
| 6 | 服务端 0.4.7.1（Linux v39）声明插件 API **2.0**，`apiMinorVersion` 必须写 0 | 只影响 game 项目的插件；v3 引用时别写成 2.1 |

**M1 复核项**（任务书说可直接采信，但代码实现前值得各花 5 分钟确认）：

- `u04.thijn.ovh` 首页是否仍稳定列出 `/files/build*.7z`（解析兜底用，不是唯一来源）。
- 内置 build id 表是否与镜像现存文件一致：`0.4.7.1=66B660F1`、`0.4.7.0=66883FEA`、`04rel006=62A35348`、`04rel004=5B2D7C82`、`04rel005=5B2FAF0E`、`04rel003=571C093D`。
- `vcmp.txit.top` 当前状态（2026-12-12 仍是 500/404？）以及它的 `password` 语义。

---

## 3. v2 现状核验（任务书 vs 代码）

结论先说：**v2 只有「注入一个 DLL」这一条链路是通的**。任务书描述的很多前提（可下载、可管理版本、有补丁开关）在代码里并不存在，v3 不能按「小修小补」估工。

### 3.1 任务书与代码不一致的地方

1. **「T8：前端 `src/locales/*.json` 现在是空对象」— 已过时。** `en.json` / `zh_cn.json` / `common.json` 都已有内容，`i18n.ts` 还有 `${common.x}` 模板机制。真正的问题是 `Settings.vue`、`Debug.vue` 硬编码中文、键覆盖不全（ENC-05）。
2. **「玩家不需要手动往游戏目录拷 DLL」— 前提不存在。** 没有版本管理页、没有下载入口（只在 Debug 页手填版本号）、首页是空壳、服务器列表没有「加入」按钮（UI-01/02/03）。
3. **「T4 补丁开关/回滚」— 完全为零。** 全仓搜不到 patch / vcmpcn / sha256 / d3d8（PAT-01~09）。
4. **「T2 下载层」— 只有一条路。** 默认 `update_url = https://vcmp.txit.top`，`resource.rs` 只对它发 `POST /download/`；`constant.rs` 里的 `UPDATE_URLS`（u04 三个镜像）**下载代码从未使用**（DL-02）。
5. **「T7 XP 前端」— 没有 `xp/` 目录**，也没有任何 C/C++ 代码（XP-01）。

### 3.2 任务书没写、但会挡路的问题

1. **`Config` 会丢未知键**：`config.rs:88-92` 只有 `internet`/`game`，serde 默认忽略未知字段，`save_config` 一写就把 `[patch]` 和未来键全抹掉 ⇒ 双端共享直接坏（CFG-01）。
2. **Windows 构建依赖 nightly**：`launcher_core/src/lib.rs:1` 的 `feature(junction_point)`（本机 rustc 1.101.0-nightly，但 Windows 分支从未在本环境编译过）（ENG-03）。
3. **进度条是死 UI**：`constants.ts:50` 的 `progressbar` 没有任何写入点，`App.vue` 的 `Progressbar.vue` 永远 0；真正的事件只在 Debug 页且 `listen` 不 `unlisten`（UI-06）。
4. **启动失败被吞成成功**：`launcher_core/launch.rs:75-94` 读不到 `pid:` 就返回 `Ok(0)`，stderr 丢弃、退出码不检查（INJ-03）。
5. **注入失败不检测**：`windows.rs:145-151` 只等线程结束，没有 `GetExitCodeThread`（INJ-02）。
6. **环境块只保留 `SystemRoot`**，且把 UTF-8 字节当 ANSI 块（`windows.rs:16-72`）⇒ 补丁拿不到 `TEMP`，日志可能落到 `C:\`（INJ-01）。
7. **SQLite 满屏 `unwrap`、无迁移**（`database.rs`）（CFG-04、ENG-04）。
8. **零测试**：仓库没有 `tests/`，`cargo test` 0 用例（ENG-01）。

---

## 4. 问题清单

**约定**：`文件:行` 均相对 v2 根目录。P0 = 会丢数据 / 启动失败 / 核心目标不可用；P1 = 主要功能或体验受损；P2 = 工程化与可维护性。每条格式：**问题 → 证据 → 修复方向 → 验收**（验收较长的统一放 §7）。

### 4.1 下载与更新（DL）

- **DL-01 [P0] `get_update_url` 回退到错误的表** — `config.rs:68` 用 `MIRROR_MASTER_URLS[0]`，update 解析失败时拿到 master 镜像；顺带 `:63` 日志文案也写成 master。修复：改 `MIRROR_UPDATE_URLS[0]`（**M0 已修**）。验收：单测 `update_url_falls_back_to_update_mirror`（已补 3 个）。
- **DL-02 [P0] 下载只有 `vcmp.txit.top` 一条路** — `resource.rs:9` 只用 `get_update_url()`，默认值即 txit（`config.rs:32`）；`UPDATE_URLS`（`constant.rs:29-33`）从未被下载代码使用。txit 已 500/404 ⇒ 目标 3 当前不成立。修复：源优先级 = 配置项 → 内置 u04 镜像（GET `files/build<ID>.7z`）→ txit（可选加速）；逐个回退并保留每个源的失败原因。（M1 已做）
- **DL-03 [P1] `join("download/")` 尾斜杠 + 私有 POST 协议** — `resource.rs:9` 在 base 后拼 `download/`，镜像对尾斜杠返回 404；`POST + multipart json={version,password}` 只适配 txit。修复：URL 规范化（两种斜杠都试）+ 镜像走 GET 静态路径。
- **DL-04 [P1] 没有 build 清单 / 版本表** — 全仓搜不到 `0.4.7` / `66B660F1`；版本号完全靠用户输入（Debug 页）。修复：内置静态表（见 §2 复核项），可选解析 u04 首页兜底；版本不存在要有明确错误。
- **DL-05 [P1] 错误不分类** — `anyhow` 字符串直传前端（`bridge.rs:40-47`），前端拿到 reqwest 英文原文；404 / 500 / 解包失败 / 版本不存在 / 磁盘失败无法区分，也没有错误码。修复见 §5.5。
- **DL-06 [P1] 无超时 / 重试 / 取消 / 断点；整包进内存** — `resource.rs:15-26` 全量 `Vec<u8>`；`CLIENT` 只有 5s connect timeout（`constant.rs:104`），无 read timeout，不可取消，失败不重试。（实测直连 ~14 KB/s；超时已放宽到 15 分钟，仍缺断点/重试/取消）
- **DL-07 [P0] 解包不清理、非原子** — `resource.rs:42-50` 直接解到 `versions/<version>/`，已存在目录里的旧 `vcmp-game.dll`/`libpng*` 会被静默保留；解包中途失败留下半成品，下次启动可能拿到坏 DLL。修复：解到 `versions/.tmp-<version>`，校验后原子替换，失败清理。（M1 已做）
- **DL-08 [P1] 没有客户端包 SHA-256** — HTTP 源尤其需要；期望值来源要定义（内置表或清单文件），损坏包必须拒绝解包。
- **DL-09 [P2] 下载+解包合成一个 command，阶段不可观测** — `bridge.rs:40-47` 只发英文 status 字符串；没有「下载中/解包中/安装完成/失败」的稳定状态；解包失败后已下载数据丢弃。

### 4.2 编码（ENC）

- **ENC-01 [P0] 服务端信息默认按 GBK 解** — `server.rs:18,22,29,36,48` 全部 `decode_gbk`，连 12 字节的 `version` 也走 `decode_gbk_trim_zero`。任务书要求「先严格 UTF-8，失败再 GBK + warning」。
- **ENC-02 [P0] 没有 `decode_auto`** — `utils.rs:46-55` 只有 GBK 解码；没有来源 warning，也不回传实际编码，调用方无法知道走了 GBK 分支。
- **ENC-03 [P0] 旧 ANSI 配置会被覆盖** — `config.rs:97` `read_to_string` 遇非 UTF-8 直接 Err → `init_config` 回落默认（`:102-110`）→ 任意一次 UI 改动触发 `save_config`（`:117-123`）写回默认值，原文件丢失。修复：按字节读 + `decode_auto` + 迁移一次并留 `.bak`。
- **ENC-04 [P1] 日志/DB/config 的 UTF-8 未声明；日志默认不落盘** — `logger.rs:27` `file_log: false`（`:29` 的 `logs_dir` 还是相对路径），`src-tauri/lib.rs:13` 用默认值 ⇒ `logs/` 不存在，T6 的「打开启动器日志」无从谈起。
- **ENC-05 [P1] i18n 不完整 + 硬编码中文** — `locales/*.json` 已有内容（任务书 T8 过时），但 `Settings.vue` 5 个 placeholder、`Debug.vue`、`About.vue` 标题「Launcher V2」都是硬编码；`en` 缺 `about.*`，`zh_cn` 缺 `tabs.debug` 等。
- **ENC-06 [P2] `version` 字段语义错** — 12 字节 ASCII build 号却按 GBK 解码，结果等价但概念错；应显式按 ASCII/UTF-8 处理并校验长度。
- **ENC-07 [边界] 聊天/输入/字体渲染不在本仓库** — 任务书背景 5 属于 game 项目；v3 只保证「启动器交给客户端/服务端的字符串是 UTF-8」，不实现 IME/CJK 渲染。

### 4.3 中文补丁（PAT）

> 阶段二（Q2 决策）：正式 `vcmpcn.dll` 未就绪，本阶段只冻结 §5.3 契约、不写实现；下列问题全部后置到 M6。

- **PAT-01 [P0] 配置没有 `[patch]`** — `config.rs:88-92` 只有两段；T4 的 `enabled/source/mode` 无处存。
- **PAT-02 [P0] 没有补丁布局与生命周期** — 全仓无 `patch/` 目录、无 `vcmpcn.dll`、无部署/校验/回滚代码；`bridge.rs` 也没有相关 command。
- **PAT-03 [P0] 注入器只接受一个 DLL** — `vcmp_core/src/main.rs:18-19` `dll_file: PathBuf`、`windows.rs:30` 单字段。需 `--dll-file` 可重复或 `--patch-dll`，并保持旧参数兼容（`launch.rs:50-53` 只传一个）。
- **PAT-04 [P0] 注入顺序与失败语义未定义** — 现在只有单 DLL 路径，没有「先 `vcmp-game.dll` 后补丁」的代码；任一失败必须终止进程、不能 `ResumeThread`（见 INJ-02）。
- **PAT-05 [P1] proxy（`d3d8.dll`）模式完全缺失** — 需要：冲突检查（游戏目录已有真 `d3d8.dll` 时备份）、标记文件、关闭/崩溃后还原、系统目录同名文件检查（T4）。
- **PAT-06 [P0] 无哈希校验** — 任务书红线「未校验哈希不加载第三方 DLL」；当前没有 SHA-256 代码（`Cargo.toml` 无 sha2 依赖）。
- **PAT-07 [P0] 补丁产物尚不存在** — game 项目只有探针 `client/out/d3d8.dll`，没有正式 `vcmpcn.dll`。v3 先以「本地文件 + 期望哈希」跑通契约，正式 DLL 就绪后只换 source。
- **PAT-08 [P1] 补丁日志入口缺失** — T6 要求打开 `%TEMP%\vcmpcn.log`；Tauri 没有 opener command（`bridge.rs:34-37` 的 `open_folder_dialog` 返回 `None` 且未注册），且注入器不给 `TEMP`（INJ-01）。
- **PAT-09 [P1] 移除补丁不幂等** — 要同时清 `patch/<version>/`、游戏目录 `d3d8.dll`、标记文件；文件被占用/权限不足要给可读错误。

### 4.4 注入与启动（INJ）

- **INJ-01 [P0] 环境块只带 `SystemRoot` 且类型错** — `windows.rs:16-18` 白名单只有 SystemRoot；`:60-72` 把 `String` 的 UTF-8 字节直接当环境块（`CREATE_UNICODE_ENVIRONMENT` 被注释，`:81`），非 ASCII 值会坏。后果：补丁 `GetTempPath` 可能落到 `C:\`，缺 `USERPROFILE`/`APPDATA`/`PATH`。修复：按 CreateProcessW 要求构造（UTF-16 + 标志，或系统 ANSI），至少带 `SystemRoot/TEMP/TMP/USERPROFILE/APPDATA/PATH`。
- **INJ-02 [P0] `LoadLibraryW` 失败不检测** — `windows.rs:145-151` 只 `WaitForSingleObject`，没有 `GetExitCodeThread`；DLL 不存在/位数不符/加载失败时远程线程正常结束，函数返回成功，随后 `clean()` 里 `ResumeThread`（`:164`）⇒ 游戏起来了但没注入，用户只看到黑屏/无补丁。
- **INJ-03 [P0] 启动失败被吞成 pid 0** — `launcher_core/launch.rs:75-94` 同步读 stdout 直到 `pid: `，读不到返回 `Ok(0)`；vcmp_core 错误只走 stderr 且被丢弃（`:70-72` 只 pipe stdout），退出码不检查。前端 `launch`（`bridge.rs:56-58`）因此永远「成功」。（M1 已修）
- **INJ-04 [P1] 注入路径与文件校验** — `windows.rs:90` 直接用 `self.dll_file`，没有 `absolute()`/存在性/PE 位数校验；`launch.rs:26-29` 的架构检查只针对注入器自身。
- **INJ-05 [P1] 游戏命令行参数可疑且分散** — `vcmp_core/src/launch.rs:72-79` 拼 `-c -h <ip> -c -p <port> -n <name> [-z <pass>]`：`-c` 重复，`-z` 密码参数需实测；参数契约同时存在于 clap（`main.rs:13-34`）与拼串处，易漂移。需一次官方客户端参数实测并集中定义。
- **INJ-06 [P1] 系统错误码未翻译** — `lib.rs:31-65` 输出 `CreateProcessWFailed 123` 这类原文；T6 要求「人话」。需要 `FormatMessage`/错误码表 + 建议操作。
- **INJ-07 [P1] 线程/进程句柄生命周期** — `windows.rs:129-143` 创建的 `inject_thread` 从未存进 `self.inject_thread`（`:32` 字段永远是 `None`），`clean()`（`:167-170`）不会关闭它 ⇒ 每次启动泄漏一个句柄；`ResumeThread` 依赖 `Drop`（`:158-174`），错误路径语义要显式化。
- **INJ-08 [P2] `byte_len = dll_wide.len() * 2 + 1`**（`windows.rs:91`）多算 1 字节（字符串已含 NUL），无害但错误；改为 `* 2`。
- **INJ-09 [P2] 空占位注入器继续启动** — `launch.rs:7-12` 解包失败只记日志；dev 构建可能嵌入 0 字节 `vcmp_core.exe`（`build.rs` 兜底），spawn 失败信息也不指向根因。

### 4.5 配置与数据（CFG）

- **CFG-01 [P0] 未知键会被丢弃** — serde 默认忽略未知字段，`Config`（`config.rs:88-92`）只有两段；`save_config`（`:117-123`）序列化回去时 `[patch]`、未来键、注释全丢。T7.2 要求双端「读-改-写不丢字段」，必须先解决（`#[serde(flatten)] extra: toml::Table` 或 `toml_edit`）。**（M0 未动，排 M2）**
- **CFG-02 [P1] 无 schema 版本/迁移** — 默认值写死在 `Default`（`config.rs:28-36`），没有 `schema_version`，没地方挂「从 v2 迁移」。
- **CFG-03 [P1] 根路径随构建变化** — `constant.rs:39-52` debug 用 `../../runner`、release 用 `./`；同一份 `appdata/` 在两端/两构建间可能对不上，XP 契约要求固定。
- **CFG-04 [P1] SQLite 无迁移、满屏 unwrap** — `database.rs:18-22` 连接/建表 unwrap；`:28-37`、`:118-131` 查询 unwrap；`servers` 表无主键；T7.2 要求 XP 端「不读 db 但不能破坏」。
- **CFG-05 [P1] `.appdata` 共享文件被无条件覆盖** — `launch.rs:42-44` 每次启动写 `GAME_DATA/.appdata`（内容 `\x00../../`），多版本并发/双端切换会互覆盖，语义无注释。
- **CFG-06 [P1] 没有安装状态** — 哪些版本装过、补丁是否部署、上次启动是否成功都没有持久化；UI 只能盲扫目录（现在连扫都没有）。

### 4.6 前端与交互（UI）

- **UI-01 [P0] 首页是空壳** — `Home.vue` 只有注释；没有「选版本 → 启动 → 进服务器」的主入口。（M4 已做：首页版本管理）
- **UI-02 [P0] 服务器列表不能启动** — `ServerList.vue` 只有展示表格，没有 Join/收藏/密码按钮；`launch` 只在 `Debug.vue:41` 出现。（M4 已做：列表 Join + 密码框）
- **UI-03 [P0] 没有版本管理页** — 下载只在 `Debug.vue:28-34` 手填版本号；没有「已安装/可下载/校验中/失败重试」。（M4 已做）
- **UI-04 [P0] 没有补丁 UI** — 开关、状态、哈希错误、日志入口、移除按钮全部缺失（T4/T6）。
- **UI-05 [P1] 设置页不可用** — 5 个裸 `InputEdit` 硬编码中文；没有目录选择（`bridge.rs:34-37` 的 `open_folder_dialog` 返回 `None` 且未注册到 handler）。
- **UI-06 [P1] 进度条是死 UI + 事件泄漏** — `constants.ts:50` 的 `progressbar` 只被 `Progressbar.vue` 读，从没人写；真正的事件监听在 `Debug.vue:28-34`，每次下载 `listen` 不 `unlisten`（任务书坑 5 的「事件串台」会以内存泄漏形式出现）。
- **UI-07 [P1] 错误文案缺失** — 后端错误直接拼接展示（`Internet.vue:21`），没有 code→i18n 映射；Windows 错误码/解包错误用户看不懂。
- **UI-08 [P1] 版本能力标注/XP 禁用缺失** — 代码里没有版本能力表（T5），选 0.4.7.x 时不会提示 Vista+，XP 上也不会禁用。
- **UI-09 [P2] 体验/遗留问题** — `index.html:10` 字体路径错误（构建告警、运行时回退）；`Switchbar` 点击会 `router.push` 但 `active` 不跟随路由（刷新后高亮错位，`App.vue:22` 写死 0）；`ScreenToSmall.vue` 只 `console.log`；`Debug` 混在正式导航（`App.vue:16-21`）。

### 4.7 XP 原生前端（XP）

- **XP-01 [P0] 没有 XP 前端** — 仓库无 `xp/` 目录、无 C/C++ 代码；T7 是硬性交付。
- **XP-02 [P0] 工具链与 PE 约束** — MSVC v141_xp 或 MinGW-w64 i686，Subsystem **5.01**，导入表白名单（禁 `bcrypt`/`InitializeCriticalSectionEx`/`GetSystemTimePreciseAsFileTime` 等）；`dumpbin /imports` 作为门禁。
- **XP-03 [P0] 网络只能 HTTP** — XP Schannel 不支持 TLS 1.2，默认走 `http://u04.thijn.ovh/files/*.7z`；UI 必须标注「HTTP + SHA-256 校验」；HTTPS 需静态链接 TLS 库（暂不做）。
- **XP-04 [P0] 7z/LZMA2 解码** — 内置公有领域 LZMA SDK（`7zDec`），不依赖外部 exe；需覆盖 LZMA/LZMA2/BCJ 的测试样本。
- **XP-05 [P0] 版本白名单与共享契约** — 只允许 `04rel004`/`04rel006`，其它置灰并说明原因；C 侧读写 `config.toml` 必须保留未知键（同 CFG-01），不能破坏 Tauri 端写入的 `[patch]`。
- **XP-06 [P0] 注入实现** — `CreateProcessW(CREATE_SUSPENDED)` + 两次 `VirtualAllocEx/WriteProcessMemory/CreateRemoteThread(LoadLibraryW)`（game → patch）+ 检查 `GetExitCodeThread` + `ResumeThread`；错误码翻译与 Rust 版一致。
- **XP-07 [P1] `decode_auto` 的 C 实现** — 先 `MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS)` 严格校验，失败再 `CP_ACP`（中文 XP = 936），并记 warning；不要用 `IsTextUnicode`。
- **XP-08 [P0] 验收环境** — 需要 XP SP3 真机/VM + 网络；产物要在干净目录完成「下载 04rel004 → 解包 → 校验 → 启动 → 进服 → 补丁开关」。当前环境（Linux 无 GUI）无法验证（见 Q3）。

### 4.8 工程化（ENG）

- **ENG-01 [P1] 零测试** — 没有 `tests/`，`cargo test` 0 用例；任务书要求至少 3 个单测（T1/T3/T4）。属交付硬要求。（现有 10 个单测，集成/E2E 仍缺）
- **ENG-02 [P1] 无 CI** — 无 `.github/`；`cargo check --target i686-pc-windows-msvc` 从未跑通（本机 Linux 只能 check host）。
- **ENG-03 [P1] 依赖 nightly（M0 已解决）** — v2 的 `feature(junction_point)` 已删除；`link.rs` 改用 `cmd /C mklink /J`（`CREATE_NO_WINDOW`），失败退化为真实目录。stable 1.100 下验证（见 §6.1）。
- **ENG-04 [P1] 满屏 unwrap/panic** — `database.rs` 多处、`state.rs:65` `emit().unwrap()`（窗口关闭即 panic）、`config.rs:110/114`、`launch.rs:81`；网络/磁盘抖动会变崩溃。
- **ENG-05 [P1] 文档** — `README.md` 仍是 Tauri 模板；没有 `docs/patch.md`、`docs/xp.md`（任务书交付物 2）。
- **ENG-06 [P2] 构建兜底掩盖问题** — `build.rs` 缺 `build/vcmp_core.exe` 时嵌入空文件（release+Windows 才 panic），dev 下错误延迟到启动；需要更早、更可读的失败。
- **ENG-07 [P2] 提交/分支规范** — 任务书要求一项一提交、PR 手动合并；v2 最后几个提交混了文档与格式化，v3 要立规矩。
- **ENG-08 [P2] 发布打包** — `tauri.conf.json` `targets: "all"`、无签名/版本策略；XP 产物与 Tauri 产物如何分发未定。

### 4.9 任务书覆盖矩阵（T1–T8）

| 任务书 | 对应问题 |
|---|---|
| T1 修 fallback | DL-01 |
| T2 下载层 | DL-02 ~ DL-09 |
| T3 编码策略 | ENC-01 ~ ENC-06 |
| T4 补丁部署/注入 | PAT-01 ~ PAT-09、INJ-01 ~ INJ-04 |
| T5 版本能力标注 | DL-04、UI-08、XP-05 |
| T6 诊断与日志 | INJ-06、PAT-08、UI-04、UI-07 |
| T7 XP 前端 | XP-01 ~ XP-08、CFG-01、PAT-03、INJ-06 |
| T8 清理与工程化 | ENG-01 ~ ENG-08、UI-05、UI-09 |
| 关键实现注意 1~6 | INJ-01/02/04、DL-07、CFG-04、UI-06、DL-02 |
| 交付物 1~5 | §6、§7、ENG-05 |

---

## 5. 契约（写代码前先冻结）

### 5.1 目录布局（两个前端共用）

```
<root>/
  config.toml                 # UTF-8，无 BOM；未知键保留
  appdata/
    versions/<version>/       # 只放官方包解出的内容（vcmp-game.dll、bass.dll、libpng*、version.txt…）
    patch/<version>/vcmpcn.dll     # 补丁本体，不污染 versions/
    patch/<version>/vcmpcn.dll.sha256  # 可选，source 旁清单
    game_data/                # serverlogs/、store/、vcmp_config.txt、debuglog.txt、.appdata
    appdata.db                # SQLite；XP 端只读或不读，不能破坏
  libs/vcmp_core.exe          # 从 include_bytes 解包
  logs/                       # 启动器日志（按天轮转）
  build/                      # 构建产物（vcmp_core.exe 来源）
```

### 5.2 `config.toml`（v3 schema）

```toml
[internet]
master_url = "http://master.vc-mp.org"
update_url = "http://u04.thijn.ovh"
password = ""

[game]
game_exe = "C:\\Games\\GTA Vice City\\gta-vc.exe"
username = "player"

[patch]
enabled = true
source = ""          # 空 = 用内置/本地 patch/<version>/vcmpcn.dll
mode = "inject"      # inject | proxy
sha256 = ""          # 空 = 用内置期望值
```

规则：

1. **UTF-8 无 BOM**；读旧文件先 `decode_auto`，迁移一次并留 `.bak`。
2. **未知键原样保留**：读取时把未识别字段收进 `extra: toml::Table`（或直接 `toml_edit` 原地改），写回时合并；否则 XP 端/Tauri 端会互相抹字段（CFG-01）。
3. **原子写**（tmp + rename），失败不破坏旧文件。
4. 空字符串 = 未设置；不要用 `null`/`""` 混用表达两种语义。
5. `password` 等敏感值不进日志、不进错误详情。
6. XP 端实现同一 schema，不认识的键必须原样写回。

> `[patch]` 段属阶段二（Q2）：阶段一不写入它，但读取/保存必须原样保留（CFG-01），这样阶段二开启时不需要再做配置迁移。

### 5.3 补丁契约

- **文件**：`appdata/patch/<version>/vcmpcn.dll`，PE32 i386；不写进 `versions/`。
- **部署**：下载到临时文件 → 校验 SHA-256 → 原子 rename；校验失败删除并拒绝启用。
- **注入顺序**：`vcmp-game.dll` → `vcmpcn.dll`；参数用绝对路径；必须在 `ResumeThread` 之前完成，且每个 `LoadLibraryW` 都要用 `GetExitCodeThread` 确认。
- **失败策略**：任一 DLL 注入失败 ⇒ `TerminateProcess`，不启动游戏，返回 `Inject{stage, code}`。
- **proxy 模式**：复制到游戏目录 `d3d8.dll`；启动前检查目标已存在（备份或拒绝）、检查系统目录同名文件；关闭/崩溃后还原；用标记文件实现「下次启动自愈」。
- **哈希**：内置期望值或 `source` 旁 `.sha256`；不匹配 → 删除 + 拒绝 + UI 错误码 `PATCH_HASH_MISMATCH`。
- **开关**：`enabled=true` = 部署 + 注入；`false` = 不注入 + proxy 还原（缓存可留）。
- **移除**：清 `patch/<version>/` + 游戏目录代理 + 标记，幂等，可重复执行。
- **日志**：补丁写 `%TEMP%\vcmpcn.log`；启动器写 `logs/`；注入前必须把 `TEMP/TMP/USERPROFILE` 放进环境块。

### 5.4 编码契约

- 内部字符串、日志、配置、SQLite TEXT、前端 JSON、IPC：**UTF-8**。
- 边界 `decode_auto(bytes) -> (String, Encoding)`：先严格 UTF-8，失败再 GBK，并 `warn!(source=...)`；调用点必须写清「为什么这里是边界」。
- **禁止**「默认 GBK、UTF-8 兜底」（任务书明确反向）。
- 旧 ANSI 配置/DB 行：迁移前备份，不做有损转换；迁移结果落 UTF-8。
- `version` 字段按 ASCII/UTF-8 处理并校验 12 字节。

### 5.5 错误模型

- 后端错误枚举至少覆盖：`Network{url}`、`HttpStatus{code,url}`、`Unpack`、`VersionNotFound`、`HashMismatch`、`Inject{stage,code}`、`Config`、`PatchConflict`。
- 序列化给前端：`code` + `message_key`（i18n）+ `detail`（折叠展示）。
- 日志保留原始错误链（含 reqwest/io 的 `source`），UI 不显示英文堆栈。
- Windows 错误码用 `FormatMessage` 转文本，再配一条「怎么办」。

### 5.6 进程与参数契约

| 参数 | 必填 | 说明 |
|---|---|---|
| `--gta-exe` | 是 | `gta-vc.exe` 绝对路径 |
| `--dll-file` | 可重复 | 按顺序注入；第一个通常是 `vcmp-game.dll` |
| `--patch-dll` | 否 | 补丁 DLL；与可重复的 `--dll-file` 二选一，内部合并到同一注入列表 |
| `--username` / `--ip` / `--port` / `--password` | 是 / 是 / 是 / 否 | 与现有 clap 定义一致 |

- **stdout 协议**：成功输出 `pid: <n>`；失败写 stderr 并返回非 0 退出码。
- **启动器侧**：30s 超时；超时 kill 并报错；解析失败不返回 0；stderr/退出码进入错误详情。
- 游戏命令行（`-c -h/-p -n/-z`）集中在一个函数生成，先实测对齐官方客户端再冻结（INJ-05）。

---

## 6. 里程碑（按依赖排序）

| 阶段 | 里程碑 | 内容 | 退出条件 | 覆盖问题 |
|---|---|---|---|---|
| 一 | **M0 基线**（已完成） | 导入 v2 代码（保留历史）、修 DL-01、移 nightly、建测试骨架 | stable `cargo test -p launcher_core` 通过 | DL-01、ENG-01、ENG-03 |
| 一 | **M1 下载层** | 多源、静态 build 表、错误分类、超时/重试、原子解包、SHA-256 | 屏蔽 txit 后仍能装 0.4.7.1；损坏包被拒 | DL-02~09、ENG-06 |
| 一 | **M2 编码与配置** | `decode_auto`、配置迁移、未知键保留、日志落盘 | 6 组字节样本单测；旧 ANSI 配置无损迁移；双端往返不丢键 | ENC-01~06、CFG-01~05 |
| 一 | **M3 启动链路** | pid/退出码/stderr、注入失败检测、错误翻译、安装状态 | 失败原因 UI 可见；不再出现 pid 0 | INJ-02~06、INJ-08~09、CFG-06、UI-07 |
| 一 | **M4 原版功能对齐** | 首页、版本管理、服务器列表 Join/收藏/历史、设置、能力标注、i18n | 「选版本 → 下载 → 选服 → 启动」闭环，等价原版浏览器 | UI-01~03、UI-05~08 |
| 一 | **M5 XP 前端（无补丁）** | `xp/` 工程、Win32 GUI、HTTP、LZMA、单 DLL 注入、白名单 | XP SP3 能下载 04rel004 并进服；`dumpbin` 检查通过 | XP-01~05、XP-06（单 DLL）、XP-07、XP-08 |
| 二 | **M6 补丁** | `[patch]`、部署/校验/回滚、多 DLL 注入、环境块、proxy、补丁 UI | 不手工拷文件开中文；哈希不符被拒；开关后目录还原 | PAT-01~09、INJ-01、INJ-07、UI-04、XP-06（补丁） |
| 二 | **M7 工程化** | CI、Windows/i686 验证、文档、打包、遗留清理 | `README`/docs 完整、CI 绿、发布包可复现 | ENG-02~08、UI-09 |

> **阶段一 = 原版功能对齐（M0–M5），阶段二 = 补丁（M6）+ 工程化（M7）。** Q2 决策：`vcmpcn.dll` 就绪前不进入 M6。
> M4 与 M5 可在 M2 后并行（不同人）；M6 依赖 M3 的注入器改造与正式 DLL（Q2），不阻塞阶段一发布。

### 6.1 当前进度（2026-12-12）

| 项 | 状态 |
|---|---|
| 代码导入 | ✅ v2 `299ad43` 已进入 v3，git 历史保留 |
| M1 下载层 | ✅ 多源（静态 GET → 镜像回退 → txit POST 兜底）、静态 build 表、错误汇总、原子解包；✅ 端到端：经代理 20s 装出 `0.4.7.1` + `vcmp-game.dll`；⏳ 断点续传 / 页面解析 / SHA-256 未做（DL-06/08） |
| M4 原版界面 | ✅ 收藏 / 互联网 / 官方 / 历史四个标签、可排序服务器表、玩家面板、底部信息栏、设置里的客户端版本与目录选择、添加服务器；✅ 服务器逐条加载（先回先显示） |
| 启动错误 | ✅ 启动失败不再返回 pid 0，stderr/退出码进入错误（INJ-03） |
| nightly → stable | ✅ 移除 `feature(junction_point)`，`link.rs` 改用 `mklink /J`（失败退化为真实目录） |
| 测试 | ✅ `cargo +stable test -p launcher_core --locked`：**10 passed**（build 表 4 + 下载/安装 2 + 配置 3 + 未知版本 1） |
| 前端构建 | ✅ `npm run build`（`vue-tsc --noEmit && vite build`，78 modules）；pnpm 在本沙箱因只读 store 不可用，改用 npm + 复制 v2 `node_modules` |
| Windows/i686 | ✅ 云电脑（Win10 LTSC）实测：i686 注入器构建、Tauri 构建、VC:MP 进服（`183.234.156.54:8189`，玩家 `tianxiu_test`）；mklink / 文件对话框已随启动器运行 |

### 6.2 本轮交付（M1 + M4 第一刀）

- 新增 `crates/launcher_core/src/builds.rs`：6 个 build 的静态表、能力标注、已安装扫描；版本名与 build id 双向查找。
- 重写 `resource.rs`：静态镜像 GET（配置 → u04 三镜像）→ txit POST 兜底；每个源的失败原因汇总成一条错误；先解到 `.tmp-*`，校验 `vcmp-game.dll` 后原子替换（DL-02/03/04/05/07）。
- `config.rs`：默认 `update_url` 改为实测可用的 `http://u04.thijn.ovh`（Q5）。
- Tauri：新增 `list_versions` / `list_installed_versions` / `download_version` / `pick_game_exe`，初始化 dialog 插件。
- 前端：首页版本管理（下载进度/选择/重装）、服务器列表 Join、密码对话框、设置分组 + Browse、版本能力徽标、移除 Debug 导航。
- `launch.rs` / `vcmp_core`：vcmp-core 失败时非 0 退出，启动器返回 stderr/退出码而不是 `Ok(0)`（INJ-03）。
- 下载超时 120s → 15 分钟：实测直连 u04.thijn.ovh ≈14 KB/s（4.0 MB 约 5 分钟），经 `http://192.168.2.253:7890` ≈826 KB/s（约 20s）。
- `#[ignore]` 端到端测试 `e2e_download_and_install`：真实下载 0.4.7.1 → 安装 → 断言 `version.txt=66B660F1` 与 `vcmp-game.dll` 存在（需代理）。

---

## 7. 验收

### 7.1 自动化（必须可重复跑）

- `cargo test -p launcher_core`：
  - DL-01：`get_update_url` 回退表。
  - ENC-02：6 组样本（纯 ASCII / 合法 UTF-8 中文 / GBK 中文 / UTF-8 截断 / 混合 / 非法字节）+ warning 断言。
  - PAT-02：部署/回滚在临时目录的布局断言（含 proxy 文件、标记文件）。
  - CFG-01：未知键往返保留。
  - ENC-03 / CFG-02：旧 ANSI 配置迁移（含 `.bak`）。
- 下载层用 mock HTTP server 覆盖 404 / 500 / 超时 / 断流 / 坏 7z，断言回退顺序与错误码。
- 7z fixture（LZMA/LZMA2）解包测试，解包后目录不得残留旧文件。
- 阶段一先落 DL-01、ENC、CFG 的用例；`PAT-02`/哈希等补丁用例随 M6 补上。
- `cargo check --target i686-pc-windows-msvc`（Windows/CI）与 `pnpm build`。

### 7.2 Windows 手工验收（Win7 / 10 / 11）

**阶段一（原版功能）**

1. 屏蔽 `vcmp.txit.top`（hosts 或把 update_url 指向 `127.0.0.1:1`）→ 仍能下载 0.4.7.1。
2. 配置一个 404/500 源 → 错误可读、能回退、不卡死。
3. 删除 `versions/0.4.7.1` 后重装 → 目录干净、无残留。
4. 启动失败（如 DLL 位数不对）→ UI 出现具体原因，不是 pid 0。
5. 选 0.4.7.x 时说明「Vista+」；在 XP 上禁用并解释。
6. 启动器 `logs/` 能一键打开。

**阶段二（补丁）**

7. 开启补丁 → 进服中文可用；关闭 → 游戏目录 `d3d8.dll` 消失。
8. 篡改 `vcmpcn.dll` 一个字节 → 拒绝加载 + 明确提示。
9. 强制结束进程后重启启动器 → 上次 proxy 残留被清理。
10. 双端往返：Tauri 改配置 → XP 端改 → Tauri 读，`[patch]` 与未知键都在。
11. `%TEMP%\vcmpcn.log` 一键打开。

### 7.3 XP 验收（SP3）

- 全新目录 → 只显示 `04rel004`/`04rel006` → 下载 → 解包 → 校验 → 启动 → 进服。
- 补丁开启/关闭各一次，中文显示与目录还原都正确（阶段二）。
- `dumpbin /imports` 无 Vista+ API；PE Subsystem = 5.01。
- 同一 `appdata/` 在 XP 与 Tauri 端来回切换不损坏。

### 7.4 故障演练（每次发布前）

断网、源返回 500、包被截断、哈希不符、磁盘只读、文件被占用 —— 六种情况都必须有明确错误且不破坏已有安装。

---

## 8. 未决问题（需发起人拍板，附默认假设）

| # | 问题 | 决策 / 默认假设 | 状态 |
|---|---|---|---|
| Q1 | v3 是拷贝 v2 代码改，还是新仓库（保留 git 历史）？ | 复用 v2 代码：已把 `299ad43` 导入 v3，git 历史保留，后续提交叠加在 v2 之上 | ✅ 已决 2026-12-12 |
| Q2 | 正式 `vcmpcn.dll` 何时可用？谁提供哈希？ | **暂不做** `vcmpcn.dll`；阶段一先做「和原版一样」的启动器（M0–M5），补丁放阶段二（M6） | ✅ 已决 2026-12-12 |
| Q7 | Rust 工具链：固定 nightly 还是改 stable？ | **优先 stable**：已移除 `feature(junction_point)`，junction 改 `mklink /J`；Windows 侧仍需真机验证 | ✅ 已决 2026-12-12 |
| Q3 | 有 XP SP3 真机/VM 和网络吗？ | 默认有；按 §7.3 手动验收，不要求 CI 覆盖 | ⏳ 待定 |
| Q4 | 要兼容 v2 的旧 `appdata/`（升级用户）吗？ | 兼容读取 + 一次性迁移，保留备份 | ⏳ 待定 |
| Q5 | `vcmp.txit.top` 还作为源吗？ | 仅可选加速源，不设为默认；失败不阻塞 | ⏳ 待定 |
| Q6 | `0.4.7.0` 是否保留？ | 保留，标 Vista+（与 0.4.7.1 同） | ⏳ 待定 |
| Q8 | 前端是重做页面还是延续 v2 布局？ | 重做页面信息架构，保留 `InputEdit`/`Switchbar` 等可用组件 | ⏳ 待定 |
| Q9 | 启动器要不要内置代理设置（直连镜像很慢）？ | 阶段一先依赖系统 `HTTP_PROXY`/`HTTPS_PROXY`；M4 余项时再评估是否加 `[internet] proxy` | ⏳ 待定 |

---

## 9. 工作约定

- **文档链**：`ENTRY.md`（本文件：目标/问题/契约）→ `AGENT.md`（操作手册：命令、目录、坑）→ `AGENT-CONTEXT.md`（会话快照）→ `CHANGELOG.md`（精确到时间）→ `.agents/summary_<datetime>.md`（每轮纪要）。
- **提交**：一项一提交，`feat(scope): ...` / `fix(scope): ...` / `chore: ...`；PR 由发起人手动合并。
- **测试**：每个 P0 修复必须带一个失败前/通过后的用例；纯 UI 至少给出手工步骤。
- **日志**：代码/日志尽量英文，docs 与 UI 文案可中英；错误文案走 i18n。
- **安全红线**：未校验哈希不加载第三方 DLL；不改 `vcmp-game.dll`；不把 GBK 当默认编码；不把补丁写死到某个 build 的绝对偏移。
- **阶段划分**：阶段一（M0–M5）只做原版功能，不引入补丁依赖；阶段二（M6）再开 `[patch]` 与注入器扩展。
- **工具链**：stable 1.100（Q7）。本机 `/root/.cargo/registry` 只读，用工作区 `.cargo-home`（已 gitignore）；Windows/i686 构建与真机行为需发起人验证（见 v2 `AGENT-CONTEXT.md` §4）。
- **网络**：直连 u04 镜像约 14 KB/s，`http://192.168.2.253:7890` 代理约 826 KB/s。跑下载/E2E 时设置 `HTTP_PROXY`/`HTTPS_PROXY`（reqwest 自动读取）；产品是否内置代理见 Q9。

---

## 10. 参考

- 任务书：[vcmp_launcher_v2.md](vcmp_launcher_v2.md)
- v2 源码：`/develop/rust/vcmp_launcher_v2`（`AGENT.md`、`AGENT-CONTEXT.md`、`CHANGELOG.md` 记录了环境限制与已知坑）
- 补丁/协议研究：[game/ENTRY.md](/develop/vcmp/game/ENTRY.md)；探针 `/develop/vcmp/game/client/out/d3d8.dll`
- 下载源：`http://u04.thijn.ovh/`（build 列表）、`http://u04.thijn.ovh/files/build<ID>.7z`
- 社区资料：`forum.vc-mp.org`、`wiki.thijn.ovh`、`wiki.vc-mp.org`（内容有重叠，部分过期）
