# Context: Platforms & Compatibility Status

| Platform                       | Local Verification                                                     | CI Verification                                                         | Specific Implementation Details                                                                                                  |
| ------------------------------ | ---------------------------------------------------------------------- | ----------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| **Linux (`x86_64`)**           | Executed locally (`cargo test --workspace`, `tauri build --no-bundle`) | `ubuntu-latest` CI + headless `xvfb-run` + `tauri-driver` WebDriver E2E | Uses `appmedia://localhost/...`, requires `webkit2gtk-4.1`, `libappindicator3-dev`, `librsvg2-dev`, `ffmpeg`/`ffprobe` on `PATH` |
| **Windows (`x86_64`)**         | **Not executed locally**                                               | `windows-latest` CI (`cargo test` + `tauri build --no-bundle`)          | Uses `http://appmedia.localhost/...` for WebView2, `CREATE_NO_WINDOW` subprocess flag, checks `C:\Program Files\ffmpeg\bin`      |
| **macOS (`ARM64` / `x86_64`)** | **Not executed locally**                                               | `macos-latest` CI (`cargo test` + `tauri build --no-bundle`)            | Checks `/opt/homebrew/bin`, `/usr/local/bin`, `/opt/local/bin`; upstream `tauri-driver` does not support macOS WKWebView E2E     |

Agents on Linux must NEVER claim Windows or macOS runtime tests or installers passed locally.
