pnpm tauri dev
pnpm tauri build

# Pure‑Scan

纯粹桌面扫码工具。

基于 Tauri 2，原生打包约 3.2 MB，不使用 UPX。
仿照截图工具交互，框选屏幕区域识别二维码。

## Features

- 复制结果、直接打开网页链接
- 全局快捷键唤起，托盘后台驻留
- 复制后自动关闭可配置
- 单实例限制，防止重复启动
- Fluent 亚克力深色界面

## Tech Stack

Tauri 2 · Vue 3 · xcap
