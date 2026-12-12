# 任务提示词：vcmp_launcher_v2 改造（UTF-8 + 中文补丁集成）

> 用法：把下面「任务书」整段丢给做 `tianxiu2b2t/vcmp_launcher_v2` 的 agent/会话。它自带背景，不需要读其它项目的上下文。

---

## 角色

你是 `vcmp_launcher_v2`（Rust + Tauri 2 + Vue 3 的 VC:MP 启动器）的维护者。当前分支 `main`。
仓库结构：`crates/launcher_core`（下载/配置/服务器查询/启动）、`crates/vcmp_core`（CreateProcessW + 远程注入 DLL 的 32 位 launcher）、`crates/src-tauri`（Tauri 命令桥）、`src/`（Vue 前端）。

## 背景（外部已实测确认，直接采信）

1. VC:MP 0.4 客户端是 `vcmp.exe` + `vcmp-game.dll`（PE32 i386，无导出表）；`vcmp_core` 已经能 `CreateProcessW(CREATE_SUSPENDED)` + `CreateRemoteThread(LoadLibraryW)` 注入指定路径的 DLL，这条链路可用。
2. 官方更新服 `u04.vc-mp.org/check` 已 404；**可用镜像**：`http://u04.thijn.ovh/files/build*.7z`，页面 `http://u04.thijn.ovh/` 直接列出全部 build（形如 `build66B660F1.7z` = 0.4.7.1）。`vcmp.txit.top` 的 `POST /download`（multipart 字段 `json={"version","password"}`）目前返回 500/404，需要容错。
3. 客户端版本兼容矩阵（实测导入表）：
   - `0.4.7.0` / `0.4.7.1`：Subsystem 6.0 + `bcrypt!BCryptGenRandom` ⇒ **Vista+，不能在 XP 跑**
   - `04rel006`（2022）、`04rel004`（2018）：Subsystem 5.1、无 bcrypt ⇒ **可在 XP 跑**
4. VC:MP 服务器查询协议（UDP）：发 `"VCMP" + ip(BE u32) + port(BE u16) + 'i'` 和 `+'c'`；回包里 `version` 是 12 字节 ASCII（如 `04rel006`），`servername/gamemode/map` 历史上是 **GBK**（现有代码用 `decode_gbk` 是对的），玩家列表同理。
5. 客户端文本链路：GDI `DrawTextA/CreateFontA` + 自带字体，系统 ANSI 代码页；默认**没有 CJK 字形**，所以中文“能解码但看不见”。
6. 服务端 0.4.7.1（Linux v39）声明的是 **插件 API 2.0**（不是 2.1），插件 `apiMinorVersion` 必须写 0。

## 总目标

0. **双前端**：Tauri（Win7+）与**原生 Win32 GUI（XP SP3）**，共享磁盘布局/配置/补丁契约（见 T7）。
1. **全线 UTF-8**：Rust 内部字符串、日志、配置文件、SQLite、前端、Tauri IPC 一律 UTF-8；GBK 只保留在「和旧数据交互的边界」上，并且必须打 warning。
2. **把中文输入补丁纳入启动器管理**：下载/校验/部署/注入/开关/回滚，玩家不需要手动往游戏目录拷 DLL。
3. 修掉现有下载与配置的坑，保证在没有 `vcmp.txit.top` 的情况下也能拿到客户端。

## 任务清单（按顺序做，每项都要有测试或可复现验证）

### T1. 修 `get_update_url` 的 fallback bug
`crates/launcher_core/src/config.rs` 里 `InternetConfig::get_update_url` 的 `unwrap_or_else` 用的是 `MIRROR_MASTER_URLS[0]`，应改成 `MIRROR_UPDATE_URLS[0]`。顺手补一个单测。

### T2. 下载层：多源 + 重试 + 可解释错误
- `resource.rs` 里 `get_update_url().join("download/")` 现在会得到带尾斜杠的 URL，实测镜像对尾斜杠返回 404；改成不依赖尾斜杠的形式，并在 404/500 时回退。
- 增加「build 清单」数据源：解析 `http://u04.thijn.ovh/` 页面里的 `/files/build<ID>.7z` + 版本名，作为 `version -> url` 的兜底；建议内置一张静态表（0.4.7.1=66B660F1、0.4.7.0=66883FEA、04rel006=62A35348、04rel004=5B2D7C82、04rel005=5B2FAF0E、04rel003=571C093D）。
- 错误类型化（网络 / 404 / 500 / 解包失败 / 版本不存在），前端能看到具体原因。
- 验收：断掉 `vcmp.txit.top`（或让它返回 500）时，仍能用 u04.thijn.ovh 下到 0.4.7.1 并解包成功。

### T3. 编码策略（强制 UTF-8）
- 删除「默认按 GBK 解」的假设：新增 `decode_auto(bytes) -> (String, Encoding)`：先严格 UTF-8 校验，失败再 GBK，并 `tracing::warn!` 记录来源（server list / chat / config）。
- `decode_gbk` / `encode_to_gbk` 只保留给「旧服务端/旧配置」边界，调用点必须写明原因。
- 所有 `tracing` 日志、`config.toml`、SQLite 的 TEXT 一律 UTF-8；读旧文件（ANSI）时先 `decode_auto`。
- 前端 `i18n` 语言文件默认 UTF-8，不要 BOM。
- 验收：`tests/` 里给 6 组字节样本（纯 ASCII / 合法 UTF-8 中文 / GBK 中文 / UTF-8 被截断 / 混合 / 非法字节），断言解码结果和 warning。

### T4. 中文补丁的部署与注入（核心）
补丁是一个 32 位 DLL（当前形态：`d3d8.dll` 代理；后续也支持直接注入的形态），文件名先用 `vcmpcn.dll`。

- **布局**：`appdata/versions/<version>/vcmp-game.dll` 旁边放 `appdata/patch/<version>/vcmpcn.dll`；不要污染 `versions/` 里官方包的内容。
- **配置**：`Config` 增加
  ```toml
  [patch]
  enabled = true
  source = "https://.../vcmpcn-<ver>.dll"   # 可选；留空则用内置/本地
  mode = "inject"    # inject | proxy
  ```
- **注入**：`vcmp_core` 现在只支持一个 `--dll-file`，改成可重复参数（`--dll-file a.dll --dll-file b.dll`，按顺序注入），或新增 `--patch-dll`；保持旧参数兼容。注入顺序：先 `vcmp-game.dll`，再补丁。
- **代理模式**（不改 vcmp_core 时）：把 `vcmpcn.dll` 复制成游戏目录的 `d3d8.dll`，启动前检查系统目录里有没有同名文件冲突；退出/关闭开关时删除并还原。
- **校验**：下载后校验 SHA-256（内置期望值或服务端清单），不匹配拒绝加载并把错误显示到 UI。
- **回滚/卸载**：一个按钮「移除中文补丁」，清掉 `patch/` 与游戏目录代理文件。
- 验收：在没有手动拷贝任何文件的情况下，勾选开关 → 进服中文可用；取消勾选 → 恢复原样；DLL 损坏/哈希不符时启动被安全拒绝且提示明确。

### T5. 版本能力标注（UI）
- 根据 build 判断能力：`0.4.7.x` 标「Vista+」、`04rel004/04rel006` 标「XP 可用」，并在选中版本时提示。
- 若当前系统是 XP 且选了 0.4.7.x，直接禁用启动并解释原因。

### T6. 诊断与日志
- 启动器接管补丁后，在 UI 提供「打开补丁日志」：指向 `%TEMP%\vcmpcn.log`（补丁自己写）和启动器日志。
- `vcmp_core` 启动失败时把 `GetLastError`/退出码翻译成人话（已有 `GameLauncherError`，补上前端展示）。

### T7. XP 启动器（原生 Win32 GUI，必须有）

> 说明：Tauri 2 依赖 WebView2（Win7+），**在 XP 上跑不了**。所以启动器做成**双前端**：现代前端（Tauri，Win7+）与 **XP 前端（原生 Win32 GUI）**，两者共用同一套磁盘布局、配置格式和补丁契约，可以互相接力。

#### T7.1 技术约束（XP）

- 目标：**Windows XP SP3 32 位**，PE 头 Subsystem 5.01，不能出现 Vista+ 的导入（`bcrypt`/`InitializeCriticalSectionEx`/`GetSystemTimePreciseAsFileTime` 等一律禁止）；发布前用 `dumpbin /imports` 或等价工具核对。
- 语言/工具链：**C 或 C++**，MSVC v141_xp（VS2017 的 XP 工具集）或 MinGW-w64 i686（`-Wl,--major-subsystem-version=5,--minor-subsystem-version=1`）。**不要**用 Rust（当前 rustc 无 XP target，最低 `*-win7-windows-*`）。
- GUI：Win32 API + 资源脚本（dialog/comctl32）。**不要**用 WebView、Electron、.NET（XP 最高 .NET 4.0，且不可靠）。
- 网络：XP 的 Schannel 基本不支持 TLS 1.2 ⇒ **默认走 HTTP 源**（`http://u04.thijn.ovh/files/build*.7z`）；如果以后要 HTTPS，必须自带 OpenSSL/mbedTLS 静态链接，不能依赖系统。UI 上明确标注「当前走 HTTP，已用 SHA-256 校验」。

#### T7.2 共享契约（两个前端必须完全一致）

- 配置：同一份 `config.toml`（`[internet] master_url/update_url/password`、`[game] game_exe/username`、`[patch] enabled/source/mode`）。XP 端不认识的键必须**原样保留**（读-改-写，别丢字段）。
- 目录：`appdata/versions/<version>/vcmp-game.dll`、`appdata/patch/<version>/vcmpcn.dll`、`appdata/game_data/`、`appdata/appdata.db`（XP 端可不读 db，但不能破坏）。
- 日志：启动器日志 `logs/`、补丁日志 `%TEMP%\vcmpcn.log`。
- 补丁契约：DLL 名 `vcmpcn.dll`，32 位，注入顺序 = 先 `vcmp-game.dll` 再补丁；`mode=proxy` 时由启动器负责把 `vcmpcn.dll` 复制成游戏目录的 `d3d8.dll` 并负责还原。

#### T7.3 功能集（XP 版必须有的最小闭环）

1. 读取 `config.toml`（没有就生成默认；游戏路径用文件选择框）。
2. 版本列表：内置 build 表（0.4.7.1=66B660F1、0.4.7.0=66883FEA、04rel006=62A35348、04rel004=5B2D7C82…），XP 上**只允许 04rel006 / 04rel004**，其它版本置灰并提示原因。
3. 下载：HTTP 多源（镜像 → 官方备份 → 内置表），带进度条、取消、失败重试、断点续传可选。
4. 解包：7z（LZMA/LZMA2）。**用公有领域的 LZMA SDK（`7zDec` 或 `7z` 解码部分）**自己编进去，别依赖外部 exe。
5. 校验：下载后 SHA-256 比对（CryptoAPI `CALG_SHA_256`，XP SP3 支持）；不匹配就删文件并报错。
6. 服务器列表：UDP 查询（`"VCMP"+ip+port+'i'/'c'`），编码按 `decode_auto`（UTF-8 优先，GBK 兜底 + 提示）。
7. 启动：`CreateProcessW(gta-vc.exe, CREATE_SUSPENDED)` → `VirtualAllocEx`/`WriteProcessMemory`/`CreateRemoteThread(LoadLibraryW)` 依次注入 `vcmp-game.dll` 与 `vcmpcn.dll` → `ResumeThread`；参数（`--ip/--port/--username/--password`）与 `vcmp_core` 保持一致。
8. 补丁开关：勾选=部署+注入；不勾=不注入并在 proxy 模式下还原 `d3d8.dll`；提供「打开补丁日志」按钮。
9. 崩溃/失败提示：注入失败要把 `GetLastError` + 退出码翻译成人话。

#### T7.4 明确不做（XP 版）

- 不做 WebView 渲染的任何 UI；不做自动更新（除非用 HTTP + 校验）。
- 不做多语言动态加载（中文硬编码 + 英文资源，二选一即可）。

#### T7.5 验收

- 在 **XP SP3 真机或 VM** 上：全新目录 → 选 `04rel004` → 下载 → 解包 → 校验 → 启动 → 进 `04rel004` 服务器；补丁开启后中文可用、关闭后恢复。
- `dumpbin /imports` 检查产物无 Vista+ API；Subsystem 5.01。
- 同一份 `appdata/` 在 XP 端与 Tauri 端之间来回切换不损坏。

### T8. 清理与工程化

- `README.md` 现在是 Tauri 模板，改成真正的项目说明（构建命令、目录布局、补丁开关、已知限制）。
- 前端 `src/locates/*.json` 现在是空对象，补中英文；UI 文案不要出现 ANSI 假设。
- CI（可选）：`cargo +stable check --target i686-pc-windows-msvc`（或 gnu）跑通。
- 提交规范：`feat(launcher): ...` / `fix(core): ...`，每项任务一个 commit。

## 关键实现注意（踩过的坑）

1. `vcmp_core` 用 `CreateProcessW` 自建环境块：只保留了 `SystemRoot`，**会被写坏**的字符串拼接（`env_block.as_bytes_mut()`）需要检查；补丁若用 `%TEMP%` 依赖 `TEMP` 变量，记得把 `TEMP/TMP/USERPROFILE` 也带上，否则补丁日志会落到 `C:\`。
2. 注入必须在 `ResumeThread` 之前；`LoadLibraryW` 的参数路径要用绝对路径（`std::path::absolute`）。
3. `sevenz-rust2` 解包要按条目解，`version.txt` 在包根；解包目录已存在时先清空（现在是直接覆盖，可能残留旧 DLL）。
4. SQLite 里 `servers/history_servers` 的 TEXT 列；迁移到 UTF-8 时不要做有损转换。
5. 前端 `Progressbar` 事件 id（`echo_id`）要唯一，重复下载时避免事件串台。
6. 不要假设 `vcmp.txit.top` 可用；它是**可选加速源**，不是唯一源。

## 交付物

1. 代码按 T1–T8 落地，`cargo +stable check` 通过（i686 目标）；**XP 前端单独一个 `xp/` 目录（C/C++ + Win32 GUI），产出 32 位 XP 可执行文件**（Subsystem 5.01，无 Vista+ 导入）。
2. `README.md` 更新 + 一份 `docs/patch.md`（补丁契约：文件名、注入方式、日志位置、开关语义）+ 一份 `docs/xp.md`（XP 构建/验证步骤、只能选 04rel004/04rel006 的原因、HTTP-only 的安全说明）。
3. XP 端的验收脚本或清单：全新目录 → 下载 04rel004 → 解包 → 校验 → 注入启动 → 开关补丁，能在 XP SP3 上复现。
4. 至少 3 个单测：`get_update_url` fallback、`decode_auto` 六组样本、补丁部署/回滚的文件布局。
5. 在 PR/commit 描述里写清楚：改了哪些文件、如何验证、还缺什么。

## 不要做的事

- 不要修改 `vcmp-game.dll` 本身，也不要假设它有导出表。
- 不要把 GBK 当成默认编码再“兜底 UTF-8”（顺序必须反过来）。
- 不要为了跑通而把补丁写死成某个 build 的绝对偏移；补丁侧自己做特征匹配，启动器只负责放文件/注入。
- 不要在未校验哈希的情况下加载第三方 DLL。