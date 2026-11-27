# imgConv

面向 Windows、Linux、macOS 的本地批量图片转换与压缩应用，计划同时提供桌面 GUI 和独立的纯命令行工具。

> **当前状态：设计阶段。** 仓库尚未包含应用代码、可执行程序或安装包；下文功能和命令均为设计目标，不代表已经实现。

## 计划功能

- **批量转换**：首版覆盖静态 PNG、JPEG、WebP，后续按需加入 AVIF。
- **文件与文件夹导入**：打开单图、多图或文件夹，支持拖放、递归扫描、缩略图列表与批量选择。
- **转换前后对比**：同步缩放和平移、分屏和滑杆对比；快速预览用于交互，精确编码预览用于检查真实细节和文件大小。
- **PNG 压缩**：pngquant 有损量化与 oxipng 无损优化。
- **安全导出**：默认不修改源图、不覆盖已有文件，保留相对目录结构，提供冲突预检、取消与逐项结果。
- **无界面运行**：独立 Rust CLI 与桌面版共用转换核心，不依赖 Tauri、WebView 或图形会话。
- **本地处理**：不上传图片，不引入云处理或账号系统。

首版不支持动画转码、RAW、HEIC、PDF/SVG 渲染和专业图像编辑。详细支持边界、色彩管理与元数据策略见 [设计文档](DESIGN.md)。

## 技术方案

| 层次 | 方案 |
| --- | --- |
| 桌面外壳 | Tauri 2 |
| 界面 | Vue 3 + TypeScript |
| 共享处理核心 | Rust：文件发现、参数校验、任务调度、转换、缓存和安全输出 |
| PNG 有损压缩 | pngquant，初版通过随包可执行文件调用 |
| PNG 无损优化 | oxipng，优先库级集成 |
| JPEG / WebP | libjpeg-turbo / libwebp 适配器，具体绑定待实现阶段验证 |
| 命令行 | 独立 Rust 可执行程序，使用 clap 解析参数 |

GUI 与 CLI 共用处理逻辑，而不是启动桌面程序后隐藏窗口。原生编解码依赖需要针对各操作系统和 CPU 架构分别构建。

## CLI 使用示意（尚未实现）

以下命令用于说明计划中的接口，目前不能在本仓库直接运行：

```sh
# 递归批量转换为 WebP
imgconv convert ./photos --to webp --quality 82 --output ./export

# 单图转 JPEG
imgconv convert ./logo.png --to jpeg --quality 90 --background '#FFFFFF'

# PNG 无损优化，仅保存更小的结果
imgconv convert ./screenshots --to png --png-mode lossless --input-format png --only-if-smaller

# 预演输出计划，不生成转换文件
imgconv convert ./photos --to webp --dry-run

# 为脚本输出 JSON Lines 结果
imgconv convert ./photos --to webp --output ./export --json > result.jsonl
```

完整参数、退出码和输出规则见 [DESIGN.md 第 7 节](DESIGN.md#7-纯命令行模式)。

## 文档与开发路线

- [DESIGN.md](DESIGN.md)：需求、交互、架构、数据模型、预览机制、CLI 契约、性能、安全、分发及验收标准。
- 当前尚无构建入口或测试工程，依赖版本与平台最低要求待实施阶段确定。

计划按以下顺序推进：

1. 共享 Rust 核心与 CLI 骨架，优先完成扫描和输出预检。
2. PNG / JPEG / WebP 编码流水线及核心集成测试。
3. 桌面文件导入、图片列表和批量任务界面。
4. 快速/精确预览、同步对比与缓存。
5. 三平台性能验证、干净环境安装测试和正式分发。
6. 按实际需求增加 AVIF 等能力。

## 许可证与第三方依赖

本项目的许可证尚未确定，当前仓库不作开源授权声明。

pngquant / libimagequant 的 GPL 或商业许可路线需要在分发前明确；通过命令行调用并不自动免除合规义务。其他编解码库、绑定及传递依赖也需逐项核对许可证，并随发布包提供必要声明。

## 参考

- [Tauri](https://v2.tauri.app/)
- [Vue](https://vuejs.org/)
- [pngquant](https://pngquant.org/)
- [oxipng](https://github.com/oxipng/oxipng)
