export const messages = {
  zh: {
    traySettings: "设置",
    trayQuit: "退出",
    settingsGeneral: "通用",
    settingsDesc: "调整应用的基础行为",
    hotkeyScanTitle: "唤起扫码快捷键",
    hotkeyScanDesc: "全局快捷键，需要 Alt/Ctrl/Shift + 按键",
    hotkeyNeedModifier: "必须搭配修饰键",
    hotkeyRecordingPlaceholder: "请按下组合键...",
    autoCloseTitle: "复制后自动关闭扫码窗口",
    autoCloseDesc: "仅在扫描到单个结果时生效",
    tooltipReselect: "重新框选",
    tooltipExitEsc: "退出（ESC）",
    panelTitleScanResult: "扫码结果",
    labelSelectAll: "全选",
    btnCopySelected: "复制已选",
    btnDeleteSelected: "删除已选",
    tooltipClose: "关闭",
    tooltipCopy: "复制",
    tooltipOpenBrowser: "在浏览器打开",
    tooltipDelete: "删除",
    toastCopySuccess: "复制成功",
    toastCopyFail: "复制失败",

    // ===== ScanOverlay Toast =====
    toastResultMax: "结果数量已达上限(100条)",
    toastDuplicateResult: "已重复识别",
    toastNoQrCode: "未识别到二维码",
    toastScanError: "识别发生异常",
    toastScreenNotReady: "屏幕截图尚未就绪",
    toastSelectionTooSmall: "选区过小，请扩大框选区域",
  },
  en: {
    traySettings: "Settings",
    trayQuit: "Quit",
    settingsGeneral: "General",
    settingsDesc: "Adjust basic app behavior",
    hotkeyScanTitle: "Scan Shortcut",
    hotkeyScanDesc: "Global hotkey, requires Alt/Ctrl/Shift + key",
    hotkeyNeedModifier: "Requires modifier key",
    hotkeyRecordingPlaceholder: "Press key combination…",
    autoCloseTitle: "Auto-close scan window after copy",
    autoCloseDesc: "Only works for single scan result",
    tooltipReselect: "Reselect area",
    tooltipExitEsc: "Exit (ESC)",
    panelTitleScanResult: "Scan Results",
    labelSelectAll: "Select all",
    btnCopySelected: "Copy selected",
    btnDeleteSelected: "Delete selected",
    tooltipClose: "Close",
    tooltipCopy: "Copy",
    tooltipOpenBrowser: "Open in browser",
    tooltipDelete: "Delete",
    toastCopySuccess: "Copied",
    toastCopyFail: "Copy failed",

    // ===== ScanOverlay Toast =====
    toastResultMax: "Result count limit reached (100)",
    toastDuplicateResult: "Duplicate result",
    toastNoQrCode: "No QR-code detected",
    toastScanError: "Scan error occurred",
    toastScreenNotReady: "Screenshot not ready",
    toastSelectionTooSmall: "Selection too small, enlarge your area",
  },
};

// ✅构建时Vite静态替换 import.meta.env，打包后是硬编码字符串，运行时不能改
const BUILD_LANG = import.meta.env.VITE_LANG || "en";

export function t(key) {
  return messages[BUILD_LANG]?.[key] ?? messages.en[key];
}
