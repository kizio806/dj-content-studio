# Installation & System Requirements

## Supported Desktop Platforms

| Platform                       | Verification Status                                              | Notes                                                                      |
| ------------------------------ | ---------------------------------------------------------------- | -------------------------------------------------------------------------- |
| **Linux (`x86_64`)**           | Locally built, tested, and verified on real media                | Native WebKitGTK window (`webkit2gtk-4.1`)                                 |
| **Windows (`x86_64`)**         | Automated build & tests via GitHub Actions CI (`windows-latest`) | Edge WebView2 built into Windows 11; safe lock-preserving file replacement |
| **macOS (`ARM64` / `x86_64`)** | Automated build & tests via GitHub Actions CI (`macos-latest`)   | WKWebView + Xcode Command Line Tools                                       |

## System Prerequisites

### FFmpeg & FFprobe (Required at Runtime)

DJ Content Studio executes user-installed `ffmpeg` and `ffprobe` binaries out-of-process rather than bundling GPL codec sidecars inside MIT installers. Lookups check custom binary paths configured in **Settings**, operating-system `PATH`, and platform default directories (`/opt/homebrew/bin`, `/usr/local/bin`, `/opt/local/bin` on macOS; `C:\Program Files\ffmpeg\bin`, `C:\ffmpeg\bin` on Windows).

- **Arch Linux**: `sudo pacman -S ffmpeg`
- **Ubuntu / Debian**: `sudo apt install ffmpeg`
- **macOS**: `brew install ffmpeg`
- **Windows**: `winget install Gyan.FFmpeg` (or `choco install ffmpeg`)

### Building from Source

Install native WebView system toolchains for your OS:

- **Linux (Ubuntu / Debian)**:
  ```bash
  sudo apt install libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf pkg-config
  ```
- **Windows**: Visual Studio C++ Build Tools and Microsoft Edge WebView2 Runtime.
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).

Then build:

```bash
pnpm install --frozen-lockfile
pnpm --filter @dj-content-studio/desktop exec tauri build --no-bundle
```

The standalone release executable is output to `target/release/djcs-desktop` (`djcs-desktop.exe` on Windows). Pass `--bundle` (or `pnpm desktop:build`) when generating native installers (`.AppImage`, `.deb`, `.msi`, `.nsis`, `.dmg`).
