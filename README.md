# PureScan

基于 Tauri 2 + Vue 3 开发的极简屏幕扫码工具。后台静默运行，按下快捷键框选屏幕即可瞬间识别二维码。

💡 极简轻量、纯本地运行，无多余后台进程，无任何云端请求。

## ✨ 核心特性

- **极简轻量**：原生编译，内存占用极低。
- **一键唤醒**：默认全局快捷键 `Alt+S`，瞬间冻结屏幕进入框选。
- **批量处理**：支持连续框选追加结果，支持单条/批量复制与删除。
- **智能识别**：自动区分普通文本与网络链接，链接支持一键调用浏览器打开。
- **高度可配**：支持自定义热键（需含 Alt/Ctrl/Shift），可设置单结果复制后自动关闭。
- **多语言**：提供中/英独立安装包，编译期固化，零运行时开销。

## 📦 下载与安装

前往 Releases 页面下载最新安装包：

- `PureScan-zh-setup.exe` / `PureScan-zh-setup.msi`：中文版
- `PureScan-en-setup.exe` / `PureScan-en-setup.msi`：英文版

## 📖 快速上手

程序启动后常驻系统托盘（右键托盘图标可进入设置或退出程序）。

按下 `Alt+S` 冻结屏幕 -> 鼠标拖拽框选二维码 -> 松开鼠标即可查看/处理结果。

## 🛠️ 本地开发与构建

前置依赖：Node.js (v18+) + pnpm + Rust (Stable) + VS Build Tools（勾选「C++ 桌面开发」）

```powershell
pnpm install
```

> ⚠️ 项目采用编译期静态固化多语言，需通过环境变量和 features 编译对应语言：

```
# 调试（中文）
$env:VITE_LANG='zh'; pnpm tauri dev --features lang-zh

# 调试（英文）
$env:VITE_LANG='en'; pnpm tauri dev --features lang-en

# 打包（中文）
$env:VITE_LANG='zh'; pnpm tauri build --features lang-zh

# 打包（英文）
$env:VITE_LANG='en'; pnpm tauri build --features lang-en
```

构建产物输出目录：

- NSIS 安装包：`src-tauri/target/release/bundle/nsis/`
- MSI 安装包：`src-tauri/target/release/bundle/msi/`

## 🏗️ 架构说明

- 前端：Vue 3 + Vite；暗色 UI，文案通过 `VITE_LANG` 编译时注入。
- 后端：Rust + Tauri 2；负责系统托盘、全局热键、截屏与通知。
- 国际化：Cargo features 编译期嵌入，语言在编译阶段固化。

## ⚠️ 注意事项

- 语言限制：运行时不支持切换语言，请下载对应安装包。
- 快捷键冲突：若热键被占用，请进入设置更换组合。

## License

MIT
