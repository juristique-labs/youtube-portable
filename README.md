# YouTube Portable

[Lire en français](README.fr.md) · [Español](README.es.md) · [简体中文](README.zh-CN.md) · [Contributing](CONTRIBUTING.md) · [Third-party components](licences/COMPOSANTS.md)

YouTube Portable 1.0.5 is a Windows x64 desktop application for saving individual YouTube videos you are authorized to download. The interface is available in French, English, Spanish and Simplified Chinese. Published under the [Juristique®](https://www.juristique.org) brand and developed within [Juristique Labs](https://github.com/juristique-labs).

This is an independent, unofficial project with no affiliation with or endorsement by YouTube or Google. Download content only when permitted by the [YouTube Terms of Service](https://www.youtube.com/static?template=terms), applicable law and the rights you hold or have obtained. Public access to a video alone does not grant permission to download it.

## Download for Windows 10 and 11 · 64-bit

**[Open available releases on GitHub](https://github.com/juristique-labs/youtube-portable/releases)**

When the following two downloads are offered, pick one. Both Windows packages exclude yt-dlp, FFmpeg, FFprobe and Deno. **Code → Download ZIP** gives you the source code.

- **Recommended installer** — run `YouTube-Portable-1.0.5-Setup-x64.exe`. Pick your language and optionally create a desktop shortcut. Open **YouTube Portable** from Start. To upgrade, close the app and run the new installer. It keeps your settings. To uninstall, use Windows Settings → Apps.
- **Portable ZIP** — right-click `YouTube-Portable-1.0.5-Portable-x64.zip`, choose **Extract All** and open `YouTube-Portable.exe`. Keep the entire folder together, including `outils`, when moving it.

## First launch

Choose **Download and install components** to obtain the missing or rejected tools from GitHub. Cancel and retry if interrupted. **Manual install…** accepts a local folder containing the four executables listed below or the original yt-dlp.exe and both ZIPs listed in [components.json](components.json). Use the exact versions shown. Keep the application folder writable. Close other copies before repair.

To update yt-dlp, open the tool check and import a folder with yt-dlp.exe, SHA2-256SUMS and SHA2-256SUMS.sig from the same [official release](https://github.com/yt-dlp/yt-dlp/releases). The application verifies the signature and hash. Other versions of Deno or FFmpeg require a revised application manifest.

## Features

- Paste a video URL, inspect the title, thumbnail and duration, then select an available resolution from 480p to 4K.
- Save MP4 or WebM, extract MP3 audio, or encode H.264 and AAC for DaVinci Resolve Studio.
- Follow download speed, progress and remaining time for the current stream. Cancel a running job and keep previously saved files.
- Choose a destination, save preferences locally and import signed yt-dlp updates.

## Build from source on Windows

These steps are for developers building from the source ZIP. The application runs on 64-bit Windows 10 and 11 with an OpenGL-capable graphics driver. It needs a writable folder and a network connection for online operations.

1. Install [Rust using rustup](https://rustup.rs/) and the [LLVM-MinGW UCRT x86_64 toolchain](https://github.com/mstorsjo/llvm-mingw/releases/tag/20261202). Extract LLVM-MinGW to an ASCII-only path and put its `bin` directory on the current session’s `PATH`.
2. Open PowerShell at the repository root, alongside `Cargo.toml`. The pinned toolchain file selects Rust 1.100.1 and the Windows GNU LLVM target. Cargo downloads dependencies on the first build.
3. Build and run the offline tests.

```powershell
$target = 'x86_64-pc-windows-gnullvm'
rustup target add $target
$env:CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER = (Get-Command x86_64-w64-mingw32-clang.exe).Source
cargo build --release --locked --target $target
cargo test --locked --target $target
```

4. Launch the executable from the release directory and follow the first-launch instructions. After installation:

```text
telechargeur-youtube.exe
outils/
    yt-dlp.exe
    ffmpeg.exe
    ffprobe.exe
    deno.exe
```

Keep the executable and `outils` together when moving the application. The Rust GUI starts the tools directly. The standalone yt-dlp executable includes its own Python interpreter. Deno supplies the JavaScript runtime. Running the application requires no administrator privileges or system-wide Python installation.

## Use

1. Open `YouTube-Portable.exe`. Select **English** in the top-right menu. Press **Ctrl+V**, right-click the address field and choose **Paste**, or click **Paste**. Click **Analyze**.
2. Keep **MP4** to save the original video without re-encoding. Pick a resolution or leave the best available one selected. The enabled buttons reflect the streams returned for this video. For vertical videos the shorter side determines the resolution. The **Format** menu also offers **WebM**, which preserves the original video stream. The **MP4 · DaVinci Resolve** profile re-encodes to 8-bit H.264 4:2:0 and AAC. **MP3** extracts audio only.
3. The destination defaults to the Windows desktop. Use **Browse…** to select another folder, then **Download MP4** to start. Existing names receive a numeric suffix. **Cancel** stops processing and cleans up the temporary workspace.

The application stores your language, destination and resolution in `preferences.json` beside the executable. Each launch starts in standard MP4, regardless of the previous session’s format. It sends the video ID to YouTube for analysis and thumbnail retrieval.  Playlists, active live streams and videos requiring sign-in are outside the supported scope.

See the [Windows packaging recipe](CONTRIBUTING.md#windows-packages--distribution-windows) for installer and portable builds.

## Tests and contributions

The default suite runs locally. Optional integration tests require external tools or network access. The [contribution guide](CONTRIBUTING.md#tests) describes the environment variables, authorized media and commands for each one. It also covers bug reports, formatting, security checks and pull requests.

## License

```text
Copyright (c) 2026 Pascal FROMAGER
Published under the Juristique® brand
Developed within Juristique Labs
Licensed under the Apache License, Version 2.0
```

Pascal FROMAGER personally holds the rights to the original project code, published under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE) for attribution. Third-party components retain their own licenses. The [Rust notices](licences/RUST-DEPENDENCIES.txt) and [component guide](licences/COMPOSANTS.md) describe their terms and provenance.
