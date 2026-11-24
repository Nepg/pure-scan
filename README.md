# Pure-Scan

像截图一样框选屏幕，识别其中的二维码。

![Pure-Scan](docs/screenshot.png)

## 功能

- 全局快捷键 `Alt+S` 唤起框选遮罩
- 拖拽框选屏幕任意区域，识别区域内二维码
- 结果面板展示识别内容，不弹独立窗口
- 复制结果到剪贴板
- 识别内容为 URL 时可直接调用系统默认浏览器打开
- 结果条目可单条删除或批量删除
- 托盘后台驻留，关闭窗口不退出进程
- 单实例限制，重复启动时激活已有实例
- 界面支持中文 / English 切换

## 交互

沿用截图工具的操作习惯：唤起遮罩、拖拽框选、松开即识别。

| 操作     | 方式                         |
| -------- | ---------------------------- |
| 唤起框选 | 全局快捷键 `Alt+S`           |
| 框选区域 | 按住鼠标左键拖拽             |
| 退出     | `Esc`                        |
| 退出     | 在遮罩非 UI 区域点击鼠标右键 |
| 重新框选 | 顶部工具栏「重选」按钮       |

遮罩覆盖全屏，框选区域以外部分挖空，只露出待识别部分。结果在底部面板内展示，不创建额外窗口。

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

```
xcap 截取屏幕 → image 编码为 PNG → base64
→ 前端绘制到 Canvas → getImageData → jsQR 解码 → 结果回填面板
```

解码完全在前端进行，不依赖 Rust 侧解码库。

## 系统要求

- Windows 10 / 11（x64）
- WebView2 Runtime，Windows 11 已内置；Windows 10 若缺失可从 [微软官网](https://developer.microsoft.com/microsoft-edge/webview2/) 安装

## 下载

从 [Releases](https://github.com/Nepg/pure-scan/releases) 下载 `.msi` 或 `.exe` 安装包。

## 从源码构建

### 环境要求

- Node.js 20.19+ 或 22.12+
- Rust 1.85+（`edition = 2024` 要求）
- [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)

### 开发

```bash
pnpm install
pnpm run tauri dev
```

### 构建

```bash
pnpm run tauri build
```

产物位于 `src-tauri/target/release/bundle/`。当前仅配置 Windows 打包。

## 项目结构

```
.
├── src/
│   ├── components/
│   │   ├── ScanOverlay.vue     # 遮罩、框选、结果面板容器
│   │   ├── TopToolbar.vue      # 顶部操作栏
│   │   ├── ResultPanel.vue     # 识别结果面板
│   │   └── SettingPanel.vue    # 设置面板
│   ├── locales/                # 中英文案与语言状态
│   ├── utils/                  # jsQR 封装
│   ├── App.vue                 # 窗口入口，按 label 分发组件
│   └── main.ts
├── src-tauri/
│   ├── src/                    # 截屏、窗口管理、托盘、快捷键
│   ├── capabilities/
│   ├── icons/
│   └── tauri.conf.json
├── package.json
└── vite.config.ts
```

## 已知限制

- 仅支持二维码，不支持一维条形码（jsQR 的能力边界）。
- 单次框选返回一个二维码结果。
- 切换语言后，已打开的扫码遮罩可能仍显示切换前的语言，重启应用后恢复。
- 仅支持 Windows，macOS / Linux 尚未验证。

## 反馈

提 issue 请附：

- Windows 版本（如 Windows 11 23H2）
- 应用版本（设置面板底部可见）
- 截图或录屏，标出框选区域
- 二维码原图或来源

不符合上述信息的 issue 可能不回复。

## 许可证

[MIT](LICENSE)
