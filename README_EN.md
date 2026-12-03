[中文](README.md) | [English](README_EN.md)

<img src="./icon.png" width="64" alt="PureScan logo">

# PureScan

A screen QR code scanner built with Tauri 2 + Vue 3. Runs entirely offline with no network requests or data uploads. Runs in the system tray and is triggered by a global shortcut to scan a selected screen region.

## Features

- **Install Size**: Built with Tauri, resulting in a small installer footprint. The Rust process typically consumes around 10+ MB of resident memory.
- **Shortcut Trigger**: Defaults to `Alt+S`. The key combination can be customized in settings.
- **Multi‑selection**: Supports multiple screen selections within a single session, accumulating the scan results.
- **Result Management**: The result list supports select‑all, batch copy, and single‑item deletion.
- **URL Detection**: Distinguishes between plain text and URLs, allowing URLs to be opened directly in the default system browser.
- **Compile‑time i18n**: Provides separate Chinese and English installers. The language is hardcoded during the build phase; there is no runtime language switching logic.

## Download & Install

Download the latest installer from the [Releases](../../releases) page (supports Windows 10 / 11).

> **Note**: The `.exe` (NSIS) installer is recommended. The `.msi` installer may have language tag rendering issues on certain Windows environments.

## Quick Start

The application runs in the system tray after launch. Right‑click the tray icon to open the settings panel or exit the program.

Workflow:
Press `Alt+S` to freeze the screen → Drag the mouse to select a region → Release the mouse to view the scan results.

## Local Development & Build

### Prerequisites

- Node.js (v18+)
- pnpm
- Rust (Stable)
- Visual Studio Build Tools (with "Desktop development with C++" component)

```
# Install frontend dependencies
pnpm install
```

i18n is statically injected at compile time via environment variables + Cargo features. Runtime dynamic switching is not supported.

```
# Dev run (Chinese)
$env:VITE_LANG='zh'; pnpm tauri dev --features lang-zh

# Dev run (English)
$env:VITE_LANG='en'; pnpm tauri dev --features lang-en

# Production build (Chinese)
$env:VITE_LANG='zh'; pnpm tauri build --features lang-zh

# Production build (English)
$env:VITE_LANG='en'; pnpm tauri build --features lang-en
```

Build output path: `src-tauri/target/release/bundle/nsis/`

### Architecture & Memory Usage

Frontend: Vue 3 + Vite; handwritten native CSS, zero third‑party UI library dependencies.

Backend: Rust + Tauri 2; natively handles system tray, global hotkeys, and xcap screen capture; QR code decoding uses zedbar (with built‑in grayscale preprocessing and multi‑code detection strategies).

#### Memory Usage

Tauri relies on WebView2, which consumes significant memory when the interface is active (Chromium engine under the hood). After the session ends and the window is hidden, Windows automatically trims the WebView2 working set, but the WebView2 subprocess does not exit. The Rust main process typically resides at around 10+ MB of memory.

## Notes

- Language limitation: Runtime language switching is not supported. Please download the installer for your preferred language.
- Shortcut conflict: If the default hotkey is occupied by another application, please change it in the settings.

## License

MIT
