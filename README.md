[中文](README.md) | [English](README_EN.md)

<img src="./icon.png" width="64" alt="PureScan logo">

# PureScan

基于 Tauri 2 + Vue 3 的屏幕二维码识别工具。本地离线运行，无网络请求与数据上传。程序常驻系统托盘，通过全局快捷键唤起屏幕框选进行识别。

## 核心特性

- **安装体积**：基于 Tauri 构建，安装包体积较小，Rust 进程常驻内存通常为十几 MB。
- **快捷键唤起**：默认 `Alt+S`，支持在设置中自定义组合键。
- **多次框选**：单次会话内可进行多次屏幕框选，累加识别结果。
- **结果管理**：结果列表支持全选、批量复制、单条删除。
- **链接识别**：区分纯文本与网络链接，支持调用系统默认浏览器打开。
- **构建期多语言**：提供中文、英文独立安装包，语言在编译阶段固化，无运行时切换逻辑。

## 下载与安装

前往 [Releases](../../releases) 页面下载最新安装包（支持 Windows 10 / 11）。

> **注意**：优先推荐使用 `.exe` (NSIS) 安装包；`.msi` 安装包在部分 Windows 环境下存在语言标记乱码问题。

## 快速上手

程序启动后常驻系统托盘，右键托盘图标可进入设置面板或退出程序。

操作流程：
按下 `Alt+S` 冻结屏幕 → 鼠标拖拽框选区域 → 松开鼠标查看识别结果。

## 本地开发与构建

### 前置依赖

- Node.js (v18+)
- pnpm
- Rust (Stable 稳定版)
- Visual Studio Build Tools（勾选「C++ 桌面开发」组件）

```
# 安装前端依赖
pnpm install
```

多语言通过环境变量 + Cargo features 在编译期静态注入，运行时无法动态切换。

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

构建输出产物路径：`src-tauri/target/release/bundle/nsis/`

### 架构说明 & 内存说明

前端：Vue 3 + Vite；手写原生 CSS，无第三方 UI 组件库依赖。

后端：Rust + Tauri 2；原生接管系统托盘、全局热键、xcap 截屏；二维码解码使用 zedbar（内置灰度预处理与多码识别策略）。

#### 内存说明

Tauri 依赖 WebView2；唤起界面时会产生较高的内存占用（底层为 Chromium 引擎）。会话结束窗口隐藏后，Windows 系统会自动修剪 WebView2 工作集，但 WebView2 子进程不会退出；Rust 主进程常驻内存通常在十几 MB 左右。

## 注意事项

- 语言限制：不支持运行时切换语言，请下载对应语言的安装包。
- 快捷键冲突：如默认热键被其他软件占用，请进入设置更换热键组合。

## License

MIT
