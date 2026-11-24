# Pure-Scan

纯粹桌面扫码工具

## 功能

- 全局快捷键 `Alt+S` 唤起框选遮罩
- 框选屏幕任意区域，识别区域内二维码
- 结果面板展示识别内容
- 复制结果到剪贴板
- 识别内容为 URL 时可直接调用系统默认浏览器打开
- 结果条目可批量复制、批量删除
- 托盘后台驻留，关闭窗口不退出进程
- 单实例限制，重复启动时激活已有实例
- 界面支持中文 / English 切换

## 技术栈

| 层         | 技术                                  |
| ---------- | ------------------------------------- |
| 应用框架   | Tauri 2                               |
| 前端       | Vue 3（`<script setup>`）+ TypeScript |
| 屏幕截取   | xcap                                  |
| 图像编码   | `image`（PNG）+ `base64`              |
| 二维码解码 | jsQR（WebView 前端解码）              |
| 持久化     | `tauri-plugin-store`                  |
| 全局快捷键 | `tauri-plugin-global-shortcut`        |
| 剪贴板     | `tauri-plugin-clipboard-manager`      |
| 系统托盘   | Tauri `tray-icon` feature             |
| 单实例     | `tauri-plugin-single-instance`        |
| 外部链接   | `tauri-plugin-opener`                 |

发布构建已启用 `lto`、`opt-level = "s"`、`strip`、`panic = "abort"`，用于压缩安装包体积。

### 识别流程

xcap 截取屏幕 → image 编码为 PNG → base64 → 前端绘制到 Canvas
→ getImageData → jsQR 解码 → 结果回填面板
解码完全在前端进行，不依赖 Rust 侧解码库。

## 平台支持

- Windows 10 / 11：已验证
- macOS / Linux：未测试

## 下载

从 [Releases](https://github.com/Nepg/pure-scan/releases) 下载对应平台的安装包。

| 平台    | 文件                 |
| ------- | -------------------- |
| Windows | `.msi` / `.exe`      |
| macOS   | `.dmg`               |
| Linux   | `.AppImage` / `.deb` |

## 使用

1. 启动应用，进程驻留系统托盘。
2. 按下 `Alt+S`，屏幕出现框选遮罩。
3. 按住鼠标左键拖拽，框选包含二维码的区域。
4. 松开后开始识别，结果显示在底部面板。
5. 使用面板按钮复制、打开链接或删除结果。

### 快捷键

| 操作            | 快捷键                 |
| --------------- | ---------------------- |
| 唤起框选        | `Alt+S`                |
| 退出 / 关闭遮罩 | `Esc`                  |
| 重新框选        | 顶部工具栏「重选」按钮 |

## 从源码运行

### 环境要求

- Node.js 20.19+ 或 22.12+
- Rust 1.85+（`edition = 2024` 要求）
- 对应平台的 Tauri 系统依赖

Windows 需安装 [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) 与 WebView2 Runtime（Windows 11 已内置）。

Linux 需安装：
bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev

### 开发

bash
pnpm install
pnpm run tauri dev

### 构建

bash
pnpm run tauri build
产物位于 `src-tauri/target/release/bundle/`。

## 项目结构

.
├── src/
│ ├── assets/
│ ├── components/
│ │ ├── ResultPanel.vue
│ │ ├── ScanOverlay.vue
│ │ ├── SettingPanel.vue
│ │ └── TopToolbar.vue
│ ├── locales/
│ │ └── index.js
│ ├── utils/
│ │ └── qrScanner.js # jsQR 封装，Canvas → 识别结果
│ ├── App.vue # 窗口入口
│ ├── main.ts # 前端入口
│ └── style.css
├── src-tauri/
│ ├── src/
│ │ ├── lib.rs # Rust 核心逻辑
│ │ └── main.rs # Rust 入口
│ ├── capabilities/ # Tauri 2 权限配置
│ ├── gen/ # Tauri 2 生成代码
│ ├── icons/
│ ├── Cargo.toml
│ ├── tauri.conf.json
│ └── build.rs
├── package.json
├── pnpm-lock.yaml
└── vite.config.ts

## 已知限制

- 仅支持二维码，不支持一维条形码（jsQR 的能力边界）。
- 单次框选只返回一个二维码结果。
- 切换语言后，已打开的扫码遮罩可能仍显示切换前的语言，重启应用后恢复。

## 许可证

[MIT](LICENSE)
