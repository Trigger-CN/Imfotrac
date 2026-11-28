# 原生平台打包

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
- 目前无签名、公证、自动发布配置。不注入或读取签名凭据。macOS/Windows 对未签名开发产物可能显示系统警告；正式发布需另行配置并验证签名/公证。

## 必需 pngquant 资源

打包默认从 `resources/codecs/<target>/` 读取 pngquant，也可用 `--codecs` / `-Codecs` 指定其他目录。缺少工具或许可/来源文件立即失败，不再静默生成无 PNG 有损能力的包；原生打包前运行 `pngquant --version` 检查可执行性。Windows 目录已提供官方 2.17.0 工具；Linux/macOS 需要准备各自目标平台/架构的工具，不会复用 Windows 二进制。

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

`DEPENDENCIES.json` 仅为 Cargo 依赖清单，不是完整 SBOM、前端依赖许可包或授权证明。项目许可证尚未确定；正式分发前还需补齐本项目许可证、Rust/npm/原生库 notices、必要源码与 pngquant GPL/商业许可义务。生成本地开发安装包不等于完成发布合规。

## 验收边界

应在各原生系统构建并安装测试，检查配置重启恢复、不同 cwd 的 CLI、无桌面 CLI、Unicode 路径、pngquant 能力、安装/卸载和干净环境依赖。仅通过 dry-run 或 Windows 构建不能证明 Linux/macOS 可用。
