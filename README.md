# Imfotrac

**Trigger`s Image Form Transformer Client**

本地批量图片转换与压缩应用，采用 **Tauri 2 + Vue 3 + TypeScript + Rust**。提供桌面 GUI 与不依赖图形环境的独立 CLI，目标平台为 Windows、Linux、macOS。

对外产品名为 Imfotrac，CLI 命令为 `imfotrac`，桌面可执行文件为 `imfotrac-desktop`。内部 Rust crate/目录沿用 `imgconv-*`；为兼容已有安装和转换配置，应用标识 `com.triggercn.imgconv`、配置路径及 `IMGCONV_DATA_DIR` 环境变量保持不变。

> **当前状态：开发中的功能原型，不是正式发布版。** 已有模块化代码与构建入口；完整目标见 [DESIGN.md](DESIGN.md)。当前实现边界见下文，不应将设计中的全部能力视为已完成。

## 界面预览

![Imfotrac 主界面：批量图片列表、原图与转换结果并排预览及转换设置](img/Snipaste_2026-11-30_19-36-27.png)

## 当前功能

- 文件/文件夹导入、默认递归扫描（可关闭）、重复路径去重、虚拟列表与批量选择。
- 静态 PNG / JPEG / WebP 转换，JPEG 背景合成，可选等比缩小。
- oxipng 库级 PNG 无损优化；pngquant 有损量化适配（需另外提供工具）。
- 快速/精确编码预览：左原图、右转换结果，各自独立缩放/拖动；精确模式显示真实编码大小。小于 100 KB（102400 字节）的图片直接复用原编码字节展示，快速转换也不为这类源图生成缩小代理；100 KB 及以上源图使用最长 1200px 的当前源代理缓存。快速模式跳过无视觉变化的 PNG 无损优化，通过二进制 IPC 传输显示图并携带实际格式；转换结果仍由当前参数生成。
- 批量任务、有界并发、取消、逐项结果、源文件指纹检查与无覆盖提交。
- CLI 参数校验、预演、JSON Lines 输出、退出码与 Ctrl+C 取消。
- 图片不上传；源图不修改；默认写入 `converted/` 并自动重命名冲突文件。
- 桌面转换配置自动保存恢复（含尺寸、JPEG 背景、冲突策略、输出目录、递归扫描和精确预览偏好）；输入列表和任务不持久化。

## 模块目录

```text
crates/
  imgconv-codecs/src/
    decode.rs           # 探测、解码、方向与支持边界检查
    encoders/           # PNG / JPEG / WebP 独立适配
    options.rs          # 格式参数
    tools.rs            # 外部工具定位与能力表
  imgconv-core/src/
    discovery.rs        # 文件发现
    plan.rs             # 输出映射和预检
    output.rs           # 路径检查和原子提交
    runner.rs           # 并发、取消、转换流水线
    preview.rs          # 共用编码预览
    model.rs            # 跨入口领域模型
  imgconv-cli/src/
    args.rs             # 命令参数
    report.rs           # 文本/JSON 报告
apps/desktop/
  src/components/       # 列表、对比预览、转换设置
  src/composables/      # 工作区状态及桌面事件
  src/styles/           # 主题与布局
  src-tauri/src/
    commands/           # 导入、批次、预览接口
    state.rs            # 桌面会话状态
resources/codecs/       # 原生资源布置和许可证说明
scripts/                # 开发入口
```

GUI 与 CLI 复用 Rust 核心；CLI 不链接 Tauri/WebView，也不是隐藏的桌面窗口。

## 开发环境

- Rust 1.88+、Node.js 20（前端依赖以 lockfile 为准）、npm。
- 原生 C/C++ 编译工具链和 CMake；建议安装 NASM 以启用 libjpeg-turbo SIMD。
- Windows：Visual Studio C++ 工具链、WebView2。CMake 需支持已安装的 Visual Studio 版本。
- Linux/macOS：还需 Tauri 对应平台开发依赖，参见 [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)。CLI 本身不要求 WebKitGTK、X11 或 Wayland。
- 锁文件 `Cargo.lock`、`apps/desktop/package-lock.json` 纳入版本管理。

### 构建与测试

```sh
# 仓库根目录；默认成员不包含桌面端
cargo test --workspace --exclude imgconv-desktop
cargo build -p imgconv-cli
cargo run -p imgconv-cli -- --help

# 前端与桌面
cd apps/desktop
npm ci
npm run build
npm run tauri dev
```

`npm run tauri ...` 通过 `scripts/tauri.mjs` 启动，默认将 Cargo/npm/应用数据放入仓库 `.cache/`（保留显式设置的路径）。Windows 下只对其子进程设置原生构建参数 `/Z7 /FS`、单任务构建，并优先检测 Visual Studio 自带 CMake，避免直接调用 CLI 时遗漏开发环境设置；不修改系统环境、全局 Cargo 缓存或依赖源码。已有 `CMAKE`、`CFLAGS` 等显式设置会保留。

Windows 可使用 `./scripts/dev.ps1 -Mode test`、`-Mode cli` 或 `-Mode desktop`。脚本将缓存/临时文件放在仓库 `.cache/` 下，并在检测到本机 VS 2026 自带 CMake 时使用它；不会修改全局环境。首次桌面运行前仍需执行 `npm ci`。

仅执行 `npm run dev` 会打开用于界面开发的 Web 页面，文件与编码操作必须在 Tauri 桌面环境中使用。

## 配置持久化

桌面端在启动时读取应用配置目录下的 `settings.json`（schema version 1），修改后自动串行写入，普通关闭会等待最后一次保存。输出目录同时恢复到 Rust 后端，不只是恢复界面文字；覆盖策略仍需逐批确认。尺寸和背景控件直接绑定恢复后的参数。CLI 仍由显式参数控制，不读取 GUI 设置。

开发入口默认数据位于 `.cache/app-data` 下；安装后的应用使用 Tauri 平台配置目录（Windows 通常 `%APPDATA%/com.triggercn.imgconv/`，Linux `$XDG_CONFIG_HOME/com.triggercn.imgconv/` 或 `~/.config/...`，macOS `~/Library/Application Support/com.triggercn.imgconv/`）。可用 `IMGCONV_DATA_DIR` 指定数据根目录。文件缺失采用默认值；损坏、未知版本或参数无效时显示错误、使用默认值且不自动覆盖原文件，需要备份并修复/移走该文件后重启。写入采用同目录临时文件及原子替换；强制杀进程/断电不保证未完成的设置变动已保存。

## 三平台打包

```powershell
.\scripts\package-windows.ps1 -DryRun
.\scripts\package-windows.ps1
```

```sh
sh scripts/package-linux.sh
sh scripts/package-macos.sh --target aarch64-apple-darwin
sh scripts/package-macos.sh --target x86_64-apple-darwin
```

分别在对应原生系统执行。Windows 生成 NSIS 安装包和 CLI zip，Linux 生成 AppImage/deb 和 CLI tar.gz，macOS 生成 DMG 和 CLI tar.gz；产物放 `dist/packages/<version>/<target>/build-*/`。四个目标已提供 `resources/codecs/<target>/` 的官网 pngquant、原始许可和来源记录：Windows 2.17.0、Linux x86_64 / macOS 双架构 3.0.3。缺失即停止打包，可用 `--codecs` 覆盖目录。资源恢复脚本、固定hash、前置依赖和 GPL 发布边界见 [打包说明](scripts/PACKAGING.md)。

推送与项目版本一致的 `v*` tag（如 `v0.1.0`）会触发 [GitHub Actions](.github/workflows/release.yml)，在 Windows x64、Linux x64、macOS Intel/Apple Silicon 原生构建，全部成功后上传至同一个 **Draft Release**。包含安装包、独立 CLI、pngquant 和分目标校验和；不自动公开、不签名。版本更新、触发命令和发布前许可证/源码审核要求见 [自动构建说明](scripts/PACKAGING.md#github-tag-自动构建)。

## CLI 示例

构建后执行 `target/debug/imfotrac`（Windows 为 `imfotrac.exe`），或使用 `cargo run -p imgconv-cli --` 前缀：

```sh
imfotrac convert ./photos --to webp --quality 82 --output ./export
imfotrac convert ./logo.png --to jpeg --quality 90 --background '#FFFFFF'
imfotrac convert ./screenshots --to png --png-mode lossless --input-format png --only-if-smaller
imfotrac convert ./photos --to webp --no-recursive --dry-run
imfotrac convert ./photos --to webp --output ./export --json > result.jsonl
imfotrac capabilities --json
```

PNG 有损压缩需要将合法取得的 pngquant 放入可执行文件旁的 `codecs/`，或显式指定：

```sh
imfotrac convert ./photos --to png --png-mode lossy --png-quality 65-85 --pngquant /absolute/path/to/pngquant
```

Windows 将路径替换为对应 `.exe`。未安装 pngquant 时，有损模式明确不可用，不影响 PNG 无损、JPEG、WebP。详见 [资源说明](resources/codecs/README.md)。

CLI 退出码：0 完成（可含策略跳过）；1 部分失败/扫描遗漏；2 输入或参数错误；3 全局环境错误；130 取消。详细参数以 `--help` 和 `args.rs` 为当前实现依据。

## 当前限制与后续工作

- 这是第一轮实现，尚未完成 DESIGN.md 全部验收项，暂未制作签名安装包或验证 Linux/macOS。
- 四个目标的 pngquant 二进制已备齐，但版本不同：Windows 2.17.0，Linux/macOS 3.0.3；不保证各平台输出逐字节一致。非Windows仅完成资源结构/校验，尚未原生运行验收。正式分发前需落实 GPLv3 对应源码、许可及通知义务。
- ICC→sRGB 颜色管理尚未接入：重编码时显式拒绝 ICC 图片和非标准 PNG gamma，不静默丢弃 profile；PNG 原文件无损路径可保留色彩信息。更复杂色彩声明、CMYK 等仍需完善测试。
- 首版只处理静态、通用路径 8-bit SDR 图片；不支持 AVIF、HEIC、RAW、动画和 PDF/SVG。
- 列表当前使用格式图标，缩略图服务、格式/状态筛选、移除与失败项快捷重试待补充。
- 精确模式编码完整尺寸，但显示图最长边为 2400 px；放大不是全分辨率像素检查。预览目前通过受控 ID 返回有限显示图字节，尚未实现资源协议、LRU 缓存和精确结果导出复用。
- 扫描目前逐项事件；批次快照恢复、分批事件和全量 JSON schema 校验待完善。
- 内存预算采用保守估算和 100 MP 上限，不是硬隔离；预览资源预算和大图峰值需进一步基准验证。
- 原生库不可中断部分在安全检查点响应取消。运行任务时关闭窗口会请求取消并保持窗口，任务结束后再次关闭。
- overwrite 的目录竞态和跨平台文件系统细节仍需发布前加固；首版推荐默认 rename。

## 文档与许可

[DESIGN.md](DESIGN.md) 保留完整目标架构与验收标准；它与本节当前状态分别描述“目标”和“已实现范围”。

Imfotrac 的原创代码、脚本和文档采用 **GNU GPL v3 或更高版本（SPDX：`GPL-3.0-or-later`）**。完整 GPLv3 正文见 [LICENSE](LICENSE)，本项目授权与免责声明见 [NOTICE.txt](NOTICE.txt)。你可以按条款使用、修改和再分发；软件不提供担保。第三方组件保留各自原有版权与许可证，不因本项目选择 GPL 而改写。

随附 pngquant 的正文为 **GNU GENERAL PUBLIC LICENSE, Version 3, 29 June 2007**；上游版权声明为 **GPL v3 or later（GPL-3.0-or-later）**，每个目标保留完整原文。GPL 不要求购买商业许可，但公开分发仍须落实对应源码和通知等条款；子进程调用不自动免除义务。oxipng、libjpeg-turbo、libwebp 和所有绑定及传递依赖亦需附必要声明与来源记录。加入本项目许可证不代表已完成正式分发合规审核或完整 SBOM。新生成的 CLI 包包含 LICENSE/NOTICE.txt，桌面包携带于 legal/ 资源目录；已有 v0.1.0 tag 和历史产物不随工作区变更而更新。

## 本轮验证记录

- Windows：共享核心 10 项工作流测试、6 项预览测试（含 100 KB 严格边界、三种小图直显与 MIME）、CLI 3 项进程测试通过；Tauri Rust `cargo check` 通过。二进制预览解包的 JPEG/WebP MIME、非法格式拒绝与截断响应检查通过。
- 本机 debug 基准（2400×1600 合成图，连续 3 次快速预览，含首次代理生成）：WebP 从 40.70 s 降至 7.83 s，PNG 无损从 48.26 s 降至 4.60 s。新版含当前源缓存且代理由 1600px 调整为 1200px；数据不含 IPC/UI，不代表所有图片或发布构建性能。
- 本轮配置持久化：3 项设置存储测试通过（默认/往返及输出目录保持、坏文件保留、非法参数不覆盖），核心/CLI 19 项回归测试通过，Tauri `cargo check --locked` 通过。前端类型检查通过；模拟 IPC 的配置加载不覆盖、保存合并、关闭刷新及坏配置写保护检查通过，真实 GUI 重启恢复尚待验收。
- Node 曾将若干 Vue 文件读为 `%TSD-Header-###%` 数据。本轮 `ConversionSettings.vue` 也出现该读取异常；按用户授权删除重建后，Node 已恢复读取 4745 字节正常源码，完整 `npm run build`（vue-tsc + Vite，28 modules）通过。读取差异的根因仍未确认，未修改安全软件设置。
- 打包脚本 4 项 Node 测试通过（默认资源、许可/来源文件必需、三种非Windows目标资源选择、错误路径/参数）。Windows release 和含 pngquant 2.17.0 的 NSIS 安装包生成成功（约 3.02 MiB），CLI zip 同时含工具及许可/来源文件；SHA256、解压后不同 cwd 的 png-lossy 能力和实际 PNG 有损转换检查通过。生成的 NSIS 指令确认安装 `codecs/pngquant.exe`，原始 desktop exe 旁也复制 codecs；未执行安装器、未验收安装后 GUI，未签名。首次 NSIS 工具解压曾报拒绝访问，保留原缓存重试成功，未修改权限或安全设置。
- Linux/macOS 官网 pngquant 3.0.3 已加入，Linux ELF x86_64、macOS Universal x86_64+arm64 结构及固定归档hash检查通过；未原生构建/运行或安装验收。未执行本轮真实桌面预览/导出验收；当前 JPEG 原生库在本机缺 NASM 的情况下未启用 SIMD，不代表正式发布性能。
