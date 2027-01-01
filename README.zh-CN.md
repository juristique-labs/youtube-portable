# YouTube Portable 1.0.7

[English](README.md) · [Français](README.fr.md) · [Español](README.es.md)

本软件是独立的非官方项目，与 YouTube 或 Google 无关联，也未获其背书。请仅在符合 [YouTube 服务条款](https://www.youtube.com/static?template=terms)、适用法律和权利人许可的情况下下载单个视频。

**Windows 发行包 · 打包修订版 r1。** [源代码及构建说明](licences/SOURCES.md) · [第三方许可](licences/COMPOSANTS.md)。

1. 在 Windows 10 或 11 x64 上运行安装程序，或完整解压便携 ZIP 后打开 YouTube-Portable.exe。在右上角选择简体中文。
2. 两个软件包均含 yt-dlp、FFmpeg、FFprobe 和 Deno。启动后即可粘贴链接。本地校验无需联网。请将 outils 文件夹与程序保存在一起。若验证失败，可选择另一份完整的 outils 文件夹或授权下载修复。验证失败时，安装程序会还原受管理的文件。若恢复中断，请保留 .ytp-transaction 文件夹。
3. 粘贴链接，点击“分析”，选择分辨率和保存位置（默认为桌面），点击“下载 MP4”。也可选择 WebM、MP3 或适用于 DaVinci Resolve 的 MP4。
4. 更新 yt-dlp 时，使用导入已签名更新功能，选择包含同一官方版本的 yt-dlp.exe、SHA2-256SUMS 和 SHA2-256SUMS.sig 的文件夹。

Copyright (c) 2026 Pascal FROMAGER。以 Juristique® 品牌发布，由 Juristique Labs 开发。原创代码采用 [Apache 2.0](LICENSE) 许可。[第三方组件](licences/COMPOSANTS.md)。
