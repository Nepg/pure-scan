<p align="left">
<img src="./icon.png" width="64" alt="PureScan logo" style="vertical-align: middle; margin-right:10px;">
<h1 style="display:inline; vertical-align:middle; margin:0;">PureScan</h1>
</p>

基于 Tauri 2 + Vue 3 开发的极简屏幕扫码工具。后台静默运行，按下快捷键框选屏幕即可瞬间识别二维码。

## ✨ 核心特性

- **轻量打包**：采用 Tauri 架构，安装包小巧；托盘后台状态 Rust 主进程资源占用较低。
- **全局快捷键唤起**：默认 `Alt+S`，按下即可进入屏幕框选扫码。
- **批量扫码**：单次会话可以多次框选屏幕，累积多个二维码识别结果。
- **批量结果管理**：识别列表支持全选、批量复制、单条删除。
- **智能链接识别**：区分普通文本与网络链接，链接可一键唤起系统浏览器访问。
- **热键自定义**：可修改全局快捷键（需要 `Alt`/`Ctrl`/`Shift` 修饰键），可选复制完成后自动结束扫码会话。
- **编译期多语言**：中文、英文分独立安装包，语言在编译阶段固化，没有运行时切换逻辑。

## 📦 下载与安装

前往 [Releases](../../releases) 页面下载最新安装包：

> **注意**：建议优先使用 `.exe` NSIS 安装包；`.msi` 在部分 Windows 系统下会因语言标记产生乱码后缀，不推荐使用。

## 📖 快速上手

程序启动后常驻系统托盘，右键托盘图标可进入设置面板或退出程序。

操作流程：
按下 `Alt+S` 冻结屏幕 → 鼠标拖拽框选二维码区域 → 松开鼠标，即可查看并处理识别结果。

## 🛠️ 本地开发与构建

### 前置依赖

- Node.js (v18+)
- pnpm
- Rust (Stable 稳定版)
- Visual Studio Build Tools（勾选「C++ 桌面开发」组件）

```
# 安装前端依赖
pnpm install
```

> 项目采用**编译期静态固化多语言**，需要通过环境变量 + Cargo features 编译对应语言版本，运行时无法切换语言。

```
# 调试运行（中文）
$env:VITE_LANG='zh'; pnpm tauri dev --features lang-zh

# 调试运行（英文）
$env:VITE_LANG='en'; pnpm tauri dev --features lang-en

# 打包构建（中文）
$env:VITE_LANG='zh'; pnpm tauri build --features lang-zh

# 打包构建（英文）
$env:VITE_LANG='en'; pnpm tauri build --features lang-en
```

构建输出产物路径：`src‑tauri/target/release/bundle/nsis/`

## 🏗️ 架构说明 & 内存说明

- **前端**：Vue 3 + Vite；UI 复刻 Windows 11 Fluent 设计风格，支持暗色毛玻璃、细腻微交互。
- **后端**：Rust + Tauri 2；原生接管系统托盘、全局热键、xcap 截屏；二维码解码使用原生 zedbar。

> **内存说明**
> Tauri 依赖 WebView2；唤起界面时会产生较高内存占用。会话结束窗口隐藏后，Windows 11 会自动修剪 WebView2 工作集，但 WebView2 子进程不会退出；Rust 主进程常驻内存通常为十几 MB（受系统环境影响）。
>
> 全程无 WebView2 开销请期待后续 Slint 原生重构版。
>
> 如果你追求全程极低内存占用，可以期待后续 **Slint 纯原生重构版本**。

## ⚠️ 注意事项

1. **语言限制**：不支持运行时切换语言，请直接下载对应语言的安装包。
2. **快捷键冲突**：如默认热键被其他软件占用，请进入设置更换热键组合。

## License

MIT
