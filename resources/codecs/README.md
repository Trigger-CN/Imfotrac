# 原生编码资源

JPEG（libjpeg-turbo）、WebP（libwebp）和 oxipng 通过 Rust 依赖构建。pngquant 不从 PATH 自动搜索，也不在构建时自动下载。

开发/CLI 使用：将合法取得的 `pngquant.exe`（Windows）或 `pngquant`（Linux/macOS）放入最终可执行文件旁的 `codecs/`；CLI 也可传 `--pngquant <绝对路径>`。macOS/Linux 需有可执行权限。桌面启动时通过能力表展示 PNG 有损模式是否可用。

发布工具按 `resources/codecs/<target>/` 放置。当前 `x86_64-pc-windows-msvc/` 含官方 Windows pngquant 2.17.0 原始二进制、LICENSE.txt、原始 README 和 SOURCE.txt（来源/校验/合规边界）；其他平台需提供匹配工具。打包默认要求该目录完整，也支持显式 `--codecs` 覆盖，将全部文件复制到 GUI 资源、原始桌面exe旁和独立 CLI 包；缺失即失败。详见 [打包说明](../../scripts/PACKAGING.md)。正式对外分发前仍须落实 GPL/商业授权及完整对应源码等义务，不应将来源URL或本地开发包视为合规发布。
