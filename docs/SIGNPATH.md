# SignPath 代码签名

发布工作流 `.github/workflows/release.yml` 使用 [SignPath.io](https://signpath.io/) 给 Windows 产物做 Authenticode 签名，适用于开源项目的 SignPath Foundation 方案。

## 签名流程

1. 先构建 `vcmp_core.exe`（i686，Win7 目标），上传为 GitHub Actions artifact，提交 SignPath 签名并等待完成。
2. 用**已签名的** `vcmp_core.exe` 作为嵌入资源（`build/vcmp_core.exe`）构建 `vcmp_launcher.exe`；这样启动器运行时解包到 `<ROOT>/libs/vcmp_core.exe` 的也是签名版本。
3. 再上传 `vcmp_launcher.exe`，提交 SignPath 签名并等待完成。
4. 用 `Get-AuthenticodeSignature` 检查两个产物的签名状态必须为 `Valid`，最后才发布 GitHub Release。

只对稳定版（`v*` 标签）签名；`nightly` 工作流当前不签名。

## 一次性配置

### 1. SignPath 侧

- 申请并开通 SignPath Foundation（开源项目免费签名），或使用你自己的 SignPath 组织。
- 安装 **SignPath GitHub App**，并允许它访问本仓库。
- 在 SignPath 组织里添加预定义的 **GitHub.com** trusted build system，并链接到项目。
- 创建（或使用已有）SignPath 项目和 **signing policy**。
- 项目的 **default artifact configuration** 使用仓库里的 [`.signpath/artifact-configuration.xml`](../.signpath/artifact-configuration.xml)：

  ```xml
  <?xml version="1.0" encoding="utf-8"?>
  <artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
    <zip-file>
      <pe-file path="*.exe" max-matches="unbounded">
        <authenticode-sign/>
      </pe-file>
    </zip-file>
  </artifact-configuration>
  ```

  工作流每次提交一个只含一个 `.exe` 的 zip（`vcmp_core.exe` 或 `vcmp_launcher.exe`），该配置同时适用于两次请求。如果在 SignPath 里用了**命名 artifact configuration**，需要在 `release.yml` 的两个 `Sign ... with SignPath` 步骤里都加上 `artifact-configuration-slug: <slug>`。

- signing policy 建议允许 GitHub trusted build 自动签名；如果需要人工审批，SignPath 页面要手动批准，GitHub Action 默认最多等 600 秒（可在 SignPath 步骤调 `wait-for-completion-timeout-in-seconds`）。
- SignPath Foundation 要求签名前的工作流作业运行在 GitHub 托管的 runner 上（当前是 `windows-latest`，满足）。

### 2. GitHub 仓库配置

在 **Settings → Secrets and variables → Actions** 添加：

| 类型 | 名称 | 内容 |
| --- | --- | --- |
| Variable | `SIGNPATH_ORGANIZATION_ID` | SignPath 组织 ID（UUID） |
| Variable | `SIGNPATH_PROJECT_SLUG` | SignPath 项目 slug |
| Variable | `SIGNPATH_SIGNING_POLICY_SLUG` | 签名策略 slug |
| Secret | `SIGNPATH_API_TOKEN` | 有 submitter 权限的 SignPath API token |

用 GitHub CLI 也可以：

```bash
gh variable set SIGNPATH_ORGANIZATION_ID --body "<organization-id>"
gh variable set SIGNPATH_PROJECT_SLUG --body "<project-slug>"
gh variable set SIGNPATH_SIGNING_POLICY_SLUG --body "<signing-policy-slug>"
gh secret set SIGNPATH_API_TOKEN
```

如果缺少其中任何一个，release 工作流会在最开始的 `Check SignPath configuration` 步骤直接失败并给出缺失项，不会先花时间构建。

## 发版

```bash
git tag -a v0.2.0 -m "v0.2.0"
git push origin v0.2.0
```

工作流需要权限 `contents: write`（发布 Release）和 `actions: read`（SignPath 读取上传的 artifact）。

## 排查

- `Check SignPath configuration` 失败：按上面的表补齐变量/secret。
- SignPath 返回 4xx/5xx：检查组织 ID、项目 slug、signing policy slug、API token 是否有 submitter 权限；确认 SignPath GitHub App 已安装且 trusted build system 已链接到项目。
- SignPath artifact configuration 报错：确认项目 default artifact configuration 与上面的 XML 一致（zip 根目录下是 `*.exe`）。如果上传后的 zip 根目录结构不同，SignPath 会在提交时拒绝；以 SignPath 的 artifact sample 页面生成的配置为准修改 XML。
- `Get-AuthenticodeSignature` 不是 `Valid`：查看签名步骤里 SignPath 的 signing request 链接和状态，必要时在 SignPath 里检查证书/时间戳服务。
