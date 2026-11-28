# 原生编码资源

JPEG（libjpeg-turbo）、WebP（libwebp）和 oxipng 通过 Rust 依赖构建。pngquant 不从 PATH 自动搜索，也不在构建时自动下载。

开发/CLI 使用：将合法取得的 `pngquant.exe`（Windows）或 `pngquant`（Linux/macOS）放入最终可执行文件旁的 `codecs/`；CLI 也可传 `--pngquant <绝对路径>`。macOS/Linux 需有可执行权限。桌面启动时通过能力表展示 PNG 有损模式是否可用。

发布工具按 `resources/codecs/<target>/` 放置，四个目标均已提供官网原始二进制、LICENSE.txt、原始 README 和 SOURCE.txt：

| 目标 | pngquant | 二进制 |
| --- | --- | --- |
| x86_64-pc-windows-msvc | 2.17.0 | Windows PE |
| x86_64-unknown-linux-gnu | 3.0.3 | Linux x86_64 ELF |
| x86_64-apple-darwin | 3.0.3 | macOS Universal x86_64 + arm64 |
| aarch64-apple-darwin | 3.0.3 | 同一未修改 Universal 二进制 |

Linux/macOS 资源由 `python scripts/prepare-pngquant.py --target <target>` 从固定SHA256的官方归档准备，可用 `--check` 验证已有内容；上游同名链接变化会拒绝。正常打包不下载工具。打包默认要求资源完整，也支持 `--codecs` 覆盖；将全部文件复制到 GUI 资源、原始桌面exe旁和 CLI 包。版本不同可能产生不同编码结果。Linux/macOS 尚未原生运行验收。

许可正文为 **GNU GENERAL PUBLIC LICENSE, Version 3, 29 June 2007**，原上游声明允许 **GPL v3 or later（GPL-3.0-or-later）**。每个目录保留完整原始版权/许可全文。按 GPL 使用不要求购买商业许可，正式对外分发仍须落实完整对应源码与必要声明等条款；SOURCE.txt 的URL不是合规源码要约。详见 [打包说明](../../scripts/PACKAGING.md)。
