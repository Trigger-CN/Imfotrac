# Imfotrac 原生平台打包

Imfotrac 意为 **Trigger`s Image Form Transformer Client**。桌面程序名为 `imfotrac-desktop`（Windows 带 `.exe`），CLI 命令为 `imfotrac`，CLI 归档名为 `imfotrac-cli-<version>-<target>.zip` / `.tar.gz`；桌面安装包使用 Imfotrac 产品名称。

内部 Rust 包名仍为 `imgconv-*`。为保留已有安装与设置，应用标识 `com.triggercn.imgconv`、配置目录和 `IMGCONV_DATA_DIR` 环境变量不变；这不影响对外产品名称。

在对应系统运行，不是从 Windows 交叉生成三平台安装包。需要 Rust 1.88+、Node 20+、npm、CMake、原生 C/C++ 工具链，以及 Tauri 平台依赖。先在 `apps/desktop` 执行 `npm ci`。图标已纳入仓库，修改图标时用 `python scripts/generate_icon.py` 重建。

| 系统 | 目标 | 桌面产物 | 独立无界面 CLI |
| --- | --- | --- | --- |
| Windows | x86_64-pc-windows-msvc | NSIS setup.exe | zip |
| Linux | x86_64-unknown-linux-gnu | AppImage + deb | tar.gz |
| macOS | aarch64-apple-darwin / x86_64-apple-darwin | DMG | tar.gz |

```powershell
# Windows，仓库根目录
.\scripts\package-windows.ps1
.\scripts\package-windows.ps1 -DryRun
```

```sh
# Linux，仓库根目录（不要求脚本 executable bit）
sh scripts/package-linux.sh
# macOS：默认当前 Node 架构；双架构分别在对应原生环境构建
sh scripts/package-macos.sh --target aarch64-apple-darwin
sh scripts/package-macos.sh --target x86_64-apple-darwin
# 任意系统仅检查参数和打印计划，不编译、不写文件
node scripts/package.mjs linux --dry-run
node scripts/package.mjs --help
```

- 脚本在独立 `.cache/p/b<run>/` 短目录运行 locked release 构建，避免 Windows MSBuild 的 260 字符路径限制；目标与 rustc host 相同则省略冗余 target 子目录。启用 Tauri bundling，不从旧 bundle 目录捡取安装包。失败返回非零，不生成“成功”提示。
- 默认 Cargo、npm、Tauri 工具、XDG 缓存、临时文件都留在仓库；保留显式 Cargo/npm 缓存环境覆盖。Windows 使用与开发入口相同的本地 MSVC/CMake 环境。首次构建可能下载 Cargo 依赖、NSIS、AppImage 等工具，需要网络；脚本不安装系统依赖或 Rust targets。
- 输出：`dist/packages/<version>/<target>/build-<unique>/`，含桌面安装包、CLI archive、CLI 展开目录、依赖清单、开发包分发提示、SHA256SUMS。每次唯一目录，不覆盖已有产物。构建缓存会比较大，可在确认无构建运行后自行清理对应目录。
- GUI 正常运行使用系统应用配置目录，构建进程的 `IMGCONV_DATA_DIR` 不嵌入安装包；不会要求最终用户写仓库目录。
- Windows 默认采用 Tauri 的 WebView2 下载引导策略，安装环境可能需要联网；不包含完整离线运行时。Linux 需在预期最低 glibc 基线系统构建，并核对 WebKitGTK/系统动态依赖，CLI archive 不代表全静态二进制；macOS 需 Xcode Command Line Tools，不能假设 Intel/ARM 编码器二进制可互换。
- 目前无签名、公证配置，不注入或读取签名凭据。macOS/Windows 对未签名开发产物可能显示系统警告；正式发布需另行配置并验证签名/公证。GitHub tag 构建和草稿 Release 见下节。

## GitHub tag 自动构建

`.github/workflows/release.yml` 在推送 `v*` tag 时运行；版本必须为 `vMAJOR.MINOR.PATCH`（可带 `-rc.1` 等 SemVer 预发布后缀，不支持 `+build`）。tag 去掉 `v` 后必须与以下版本全部一致，否则在编译前失败：

- 根 `Cargo.toml` 的 `[workspace.package].version`。
- `apps/desktop/src-tauri/tauri.conf.json` 的 `version`。
- `apps/desktop/package.json`、`package-lock.json` 根及根 package 的 `version`。

例如当前版本 `0.1.0`，先提交版本/代码改动，再由维护者执行：

```sh
git tag v0.1.0
git push origin v0.1.0
```

新版本还应同步 `Cargo.lock` 内本项目包的版本，并在 `apps/desktop` 更新 npm lock；工作流使用 locked Cargo 构建及 `npm ci`，锁文件过期会失败。不自动改版本、不创建或推送 tag。

四个 GitHub-hosted 原生构建任务：Windows `windows-2022` x64，Linux `ubuntu-22.04` x64，macOS `macos-15-intel` Intel 和 `macos-15` Apple Silicon。Linux 任务安装 Tauri/WebKitGTK 4.1 及原生编码库的构建依赖；各任务安装 Node 22、Rust stable、Python 3.12，复用 `package.mjs`，必带对应 pngquant。CI 不签名、不公证，也不需要额外 PAT 或签名 secrets。

所有构建成功后汇总为同一 **Draft Release（草稿）**：Windows NSIS、Linux AppImage/deb、双架构 macOS DMG、各目标独立 CLI 归档及按 target 区分的依赖清单、分发提示和 SHA256SUMS。构建任务只读仓库，汇总任务使用 `GITHUB_TOKEN` 的 `contents: write`；仓库/组织策略必须允许该权限和 Actions。相同 tag 的并发执行串行化；重跑可更新已有草稿资源，但拒绝修改已经公开的 Release。某个平台失败时不会创建新 Release；成功任务的 Actions artifacts 保留 14 天供排查。

收集脚本 `scripts/release.py` 要求每目标仅一个新打包目录，校验文件集合及 SHA-256，再重命名同名元数据以避免平台间覆盖。汇总后再次校验四份 SHA256SUMS。CLI 归档保留执行权限；不用 Actions artifact 直接传裸 Unix 可执行文件。

**草稿不会自动公开。** 完成本节下方 GPL 对应源码/应用许可证/第三方 notices 审核和各平台安装验收后，再由维护者检查并发布草稿。GitHub 自动生成的项目源码归档不代替 pngquant 等工具的完整对应源码。预发布 tag 也先生成草稿，公开时按需勾选 prerelease。

本地验证辅助逻辑：

```sh
python -B scripts/test_release.py
python scripts/release.py version v0.1.0
```

本地 Windows 检查不能证明 GitHub runner 上三系统构建成功；首次推送合法 tag 后仍应检查 Actions 的全部四个任务。

## 必需 pngquant 资源

打包默认从 `resources/codecs/<target>/` 读取 pngquant，也可用 `--codecs` / `-Codecs` 指定其他目录。四个目标均已提供官网工具、原始版权声明和来源校验记录：Windows x86_64 为 2.17.0；Linux x86_64 为 3.0.3；macOS Intel / Apple Silicon 均使用官网 3.0.3 Universal（二进制原样保留双架构，不裁切以免破坏上游签名）。缺少工具或许可/来源文件立即失败；原生打包前运行 `pngquant --version` 检查可执行性。内置Unix工具在打包前恢复执行位，显式 `--codecs` 的自定义工具由提供者设置执行权限。

### 恢复或校验 Linux/macOS 资源

资源已纳入仓库，正常打包不下载 pngquant。需要恢复资源时，在任意平台使用 Python 3.12+：

```sh
python scripts/prepare-pngquant.py --target x86_64-unknown-linux-gnu
python scripts/prepare-pngquant.py --target x86_64-apple-darwin
python scripts/prepare-pngquant.py --target aarch64-apple-darwin
# 仅校验现有文件，不写资源；可用 --archive 指定已下载的官方 tar.bz2
python scripts/prepare-pngquant.py --target aarch64-apple-darwin --check
python -B scripts/test_prepare_pngquant.py
node --test scripts/package.test.mjs
```

脚本仅访问 `https://pngquant.org/` 官方下载，固定归档 SHA-256，检查 ELF / Mach-O 架构，只提取指定的三个普通文件；上游同名URL内容变化会失败，不自动接受新hash。已有不同文件不覆盖。SOURCE.txt 记录版本、下载地址、归档/工具hash、GPL声明及未审核边界。准备资源不代表在 Windows 上运行或验收 Linux/macOS 工具。

### 自定义资源目录

准备与目标平台/架构匹配、合法取得的目录：

```text
codecs/
  pngquant.exe  # Linux/macOS 则为 pngquant，需有 executable 权限
  LICENSE.txt   # 必须，原始许可证/版权声明
  SOURCE.txt    # 必须，版本、来源URL、原始校验和、构建信息及源码/商业许可合规说明
  ...           # 其他必要 notices/源码信息一同复制，不允许符号链接
```

```powershell
.\scripts\package-windows.ps1 -Codecs .\.cache\release-codecs\x86_64-pc-windows-msvc
```

```sh
sh scripts/package-linux.sh --codecs .cache/release-codecs/x86_64-unknown-linux-gnu
sh scripts/package-macos.sh --codecs .cache/release-codecs/aarch64-apple-darwin
```

目录内全部文件通过 Tauri resource mapping 放进 GUI 安装资源的 `codecs/`，同时复制到原始 desktop exe 旁和 CLI 包可执行文件旁的 `codecs/`。GUI 使用 Tauri resource_dir 查找，CLI 不依赖 cwd/PATH。单独移动 exe 时必须一同携带 `codecs/`；不要只复制 exe。脚本检查工具、许可/来源文件存在并运行版本探测，不代替架构/版本/许可证审核；不自动下载 pngquant。macOS 嵌入可执行工具的签名也需发布者处理。

### GPLv3 与发布边界

pngquant 附带的许可正文为 **GNU GENERAL PUBLIC LICENSE, Version 3, 29 June 2007**。上游版权声明允许 **GPL v3 or later**（SPDX：`GPL-3.0-or-later`）；该日期是 GPLv3 正文日期，不是 pngquant 版本日期。每个目标包均保留原始 COPYRIGHT 全文为 LICENSE.txt，不删改原有版权/历史许可。本项目按 GPL 路线携带这些工具，不要求购买商业许可；若另行采用商业授权，应有有效授权记录。

GPLv3 允许按条款复制、修改和分发；公开分发二进制仍需满足对应源码、许可和通知等义务。**仓库内来源URL不等于已提供完整对应源码或有效源码要约**。这些官网预编译版本的完整构建选项和依赖源码尚未独立审核，当前仍是本地开发包，不是已完成合规的正式发布。

Imfotrac 原创代码、脚本和文档采用 **GPL-3.0-or-later**，根目录 `LICENSE` 保存 GNU 官方 GPLv3 正文，`NOTICE.txt` 声明本项目的 GPL v3 或更高版本授权和无担保条款。新生成的 CLI 归档根目录包含二者，GUI 安装资源和原始桌面可执行文件旁包含 `legal/LICENSE`、`legal/NOTICE.txt`；不覆盖 `codecs/` 中第三方声明。

`DEPENDENCIES.json` 仅为 Cargo 清单，不是完整 SBOM、前端依赖许可包或授权证明。第三方组件保留原许可，正式分发前仍需审核具体集成方式、完善 Rust/npm/原生库 notices，并落实本项目及工具的对应源码义务；添加 LICENSE 不代表完成这些工作。既有 tag 和安装包不自动更新，本轮未重建或重推 v0.1.0。

## 验收边界

应在各原生系统构建并安装测试，检查配置重启恢复、不同 cwd 的 CLI、无桌面 CLI、Unicode 路径、pngquant 能力、安装/卸载和干净环境依赖。仅通过 dry-run 或 Windows 构建不能证明 Linux/macOS 可用。
