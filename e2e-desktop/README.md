# Native Desktop E2E Tests (`tauri-driver`)

`e2e-desktop/` holds the WebDriver end-to-end test configuration for driving the compiled **Tauri 2** desktop application binary (`djcs-desktop`) using `tauri-driver` + WebdriverIO.

## Platform Support

- **Linux (`x86_64`)**: Supported via `tauri-driver` + `webkit2gtk-driver` (`xvfb-run` when headless).
- **Windows (`x86_64`)**: Supported via `tauri-driver` + `msedgedriver` matching the installed Microsoft Edge WebView2 version.
- **macOS (`aarch64` / `x86_64`)**: **Not supported by upstream `tauri-driver`** because Apple does not provide a standalone `WKWebView` WebDriver server for third-party macOS apps. On macOS, native end-to-end backend/window command flows are verified directly in Rust via `cargo test -p djcs-desktop --test desktop_workflow_e2e` alongside manual smoke checks of the `.app`/`.dmg` bundle.

## Prerequisites (Linux)

```bash
cargo install tauri-driver --locked
# Ensure WebKitWebDriver / webkit2gtk-driver and xvfb-run are installed via your distro package manager
pnpm --filter @dj-content-studio/desktop exec tauri build --no-bundle
```

## Executing

```bash
pnpm --dir e2e-desktop --ignore-workspace install --frozen-lockfile --ignore-scripts
xvfb-run -a pnpm --dir e2e-desktop --ignore-workspace test
```

WebdriverIO (`@wdio/*`) is pinned in `e2e-desktop/package.json` and `e2e-desktop/pnpm-lock.yaml` (isolated from the root workspace audit), while `tauri-driver` and `webkit2gtk-driver` are installed in the target OS environment. Full backend-to-FFmpeg desktop pipeline assertions (project creation, media import, track titles, artwork rasterization, audio offset synchronization, FFmpeg MP4 render, FFprobe validation, `appmedia://` HTTP 206 streaming, and export) are executed directly in CI on every push/PR by:

```bash
cargo test -p djcs-desktop --test desktop_workflow_e2e
```
