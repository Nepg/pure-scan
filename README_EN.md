[中文](README.md) | [English](README_EN.md)

<img src="./icon.png" width="64" alt="PureScan logo" >

# PureScan

A screen QR code scanner built with Tauri 2 + Vue 3. **Runs 100% offline with zero network requests or data uploads.** Runs silently in the background; press the shortcut, select an area on screen, and instantly scan the QR code.

## ✨ Features

- **Lightweight Packaging**: Built with Tauri; small installer size, low resource usage of the Rust main process in the system tray.
- **Global Hotkey**: Default `Alt+S` to trigger the screen selection overlay.
- **Batch Scanning**: Select multiple areas within one session to accumulate multiple QR code results.
- **Batch Result Management**: The list supports Select All, Batch Copy, and Delete Single Item.
- **Smart Link Detection**: Distinguishes plain text from URLs; URLs can be opened in the default browser.
- **Custom Hotkey**: Modify the global shortcut (requires `Alt`/`Ctrl`/`Shift`). Optional auto‑close session after copy.
- **Compile‑time i18n**: Separate Chinese and English installers. Language is fixed at compile time with zero runtime switching overhead.

## 📦 Download & Installation

Go to the [Releases](../../releases) page to download the latest installer (**Windows 10/11**):

> **Note**: It is highly recommended to use the `.exe` (NSIS) installer. The `.msi` installer may produce garbled language suffixes on some Windows systems.

## 📖 Quick Start

After launch, the app stays in the system tray. Right‑click the tray icon to open Settings or Exit.

Workflow:
Press `Alt+S` to freeze the screen → Drag to select the QR code area → Release mouse to view and process the results.

## 🛠️ Local Development & Build

### Prerequisites

- Node.js (v18+)
- pnpm
- Rust (Stable)
- Visual Studio Build Tools (Check "Desktop development with C++")

Install frontend dependencies

```powershell
pnpm install
```

> This project uses **compile‑time static i18n**. You must use environment variables + Cargo features to build the respective language. Runtime language switching is not supported.

Dev (Chinese)

```
$env:VITE_LANG='zh'; pnpm tauri dev --features lang-zh
```

Dev (English)

```
$env:VITE_LANG='en'; pnpm tauri dev --features lang-en
```

Build (Chinese)

```
$env:VITE_LANG='zh'; pnpm tauri build --features lang-zh
```

Build (English)

```
$env:VITE_LANG='en'; pnpm tauri build --features lang-en
```

Build output path: `src‑tauri/target/release/bundle/nsis/`

## 🏗️ Architecture & Memory Notes

- **Frontend**: Vue 3 + Vite; Hand-crafted raw CSS for a minimalist dark UI with basic acrylic (blur) and hover states. **Zero bloated third-party UI component libraries.**
- **Backend**: Rust + Tauri 2; Natively handles the system tray, global hotkeys, and screen capture via `xcap`; Native QR decoding via `zedbar` (includes custom grayscale preprocessing and multi-code detection strategies).

> **Memory Notes (The Truth)**
> Tauri relies on WebView2. Invoking the interface incurs a significant memory footprint (hundreds of MBs due to the underlying Chromium engine). After the session ends and the window is hidden, Windows systems automatically trim the WebView2 working set, but the subprocesses remain active. The Rust main process typically idles at just ~10+ MB (depending on the system environment).

## ⚠️ Notes

1. **Language Restriction**: Runtime language switching is not supported. Please download the installer for your language.
2. **Hotkey Conflict**: If the default hotkey is occupied by another app, please change it in Settings.

## License

MIT
