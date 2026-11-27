# 原生编码资源

JPEG（libjpeg-turbo）、WebP（libwebp）和 oxipng 通过 Rust 依赖构建。pngquant 不从 PATH 自动搜索，也不在构建时自动下载。

开发/CLI 使用：将合法取得的 `pngquant.exe`（Windows）或 `pngquant`（Linux/macOS）放入最终可执行文件旁的 `codecs/`；CLI 也可传 `--pngquant <绝对路径>`。macOS/Linux 需有可执行权限。桌面启动时通过能力表展示 PNG 有损模式是否可用。

本目录存放资源说明；尚未内置第三方二进制。发布前应按 OS/架构构建、核对许可证，附带版本、来源、许可声明与校验和，并配置正式安装包资源复制。缺失 pngquant 时 PNG 标准/无损、JPEG、WebP 仍可用，有损模式明确报错。
