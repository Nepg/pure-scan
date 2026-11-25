# PureScan

基于 Tauri 2 + Vue 3 开发的极简跨平台屏幕扫码工具。
常驻内存约 10.5MB，后台静默运行，通过全局快捷键框选屏幕即可瞬间识别二维码。

## ✨ 核心特性

- **极简轻量**：原生编译，无多余后台进程，资源占用极低。
- **快捷唤醒**：系统级全局快捷键（默认 `Alt+S`），一键冻结屏幕进入框选模式。
- **多结果处理**：支持单次会话连续扫码，识别结果追加列表；支持单条复制、全选批量复制、批量删除。
- **智能识别**：自动区分普通文本与网络链接，链接可一键调用默认浏览器打开。
- **灵活配置**：可自定义全局热键；支持开启“单结果复制后自动关闭窗口”选项。
- **多语言**：编译产出中文 / 英文独立安装包，运行时不可切换语言。

## 📦 下载与安装

前往 [Releases](../../releases) 页面下载最新安装包：

- `PureScan‑zh‑setup.exe`：中文版本
- `PureScan‑en‑setup.exe`：英文版本

> 注：Windows 安装包基于 NSIS 构建。

## 📖 使用说明

程序启动后常驻系统托盘。**右键托盘图标可唤起扫码、打开设置面板或者退出程序**。

1. 按下全局快捷键（默认 `Alt+S`），屏幕冻结并进入框选模式。
2. 鼠标拖拽框选二维码区域，松开鼠标后底部面板展示识别结果。
3. 可多次框选，识别结果会持续追加到列表。
4. 在设置页面可修改全局热键（热键必须包含 `Alt` / `Ctrl` / `Shift` 修饰键）。

## 🛠️ 本地开发与构建

### 前置依赖

- Node.js（推荐 v18+）+ pnpm
- Rust（最新 Stable 版本）
- Windows：安装 **VS Build Tools**，勾选「C++ 桌面开发」组件

### 安装依赖

```powershell
pnpm install

```

### 本地调试 & 打包

⚠️ 项目采用**编译期静态固化多语言**，dev / build 时必须指定对应的语言 feature。

**Windows PowerShell**

```powershell
# 中文版本调试
$env:VITE_LANG='zh'; pnpm tauri dev --features lang-zh

# 英文版本调试
$env:VITE_LANG='en'; pnpm tauri dev --features lang-en

# 打包中文 NSIS 安装包
$env:VITE_LANG='zh'; pnpm tauri build --features lang-zh

# 打包英文 NSIS 安装包
$env:VITE_LANG='en'; pnpm tauri build --features lang-en
```

构建产物输出目录：
`src‑tauri/target/release/bundle/nsis/`

## 🏗️ 架构说明

- **前端**：Vue 3 + Vite；UI 采用暗色磨砂玻璃弹窗样式；文案由 JSON 文件维护，编译时通过环境变量注入目标语言。
- **后端**：Rust + Tauri 2；负责系统托盘菜单、全局热键监听、屏幕截屏、原生通知。Rust 侧仅维护托盘菜单、启动通知少量文案，通过 Cargo feature + `include_str!` 编译期嵌入，不引入多余运行时开销。
- **国际化 (i18n)**：前端 Vite 通过 `VITE_LANG` 环境变量注入语言；Rust 使用 Cargo features 嵌入对应语言文本。**语言在编译阶段固化，程序运行时无法切换**。

## ⚠️ 注意事项

1. **语言限制**：运行时不支持切换语言，需要其他语言请下载对应安装包或自行编译。
2. **快捷键冲突**：如果全局热键被其他软件抢占，请进入设置更换热键组合。
3. **系统权限**
   - Windows：截屏无需额外授权；
   - macOS：首次运行需要在「系统设置‑隐私与安全性」授予**屏幕录制权限**，否则无法截屏识别。

## License

MIT
