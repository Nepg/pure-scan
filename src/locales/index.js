import { ref } from "vue";
import { Store } from "@tauri-apps/plugin-store";

let localeReady = null;

export function initLocale() {
  if (localeReady) return localeReady;
  localeReady = (async () => {
    const store = await Store.load("settings.json");
    const lang = await store.get("locale");
    if (lang === "zh" || lang === "en") currentLocale.value = lang;
    await store.onKeyChange("locale", (val) => {
      if (val === "zh" || val === "en") currentLocale.value = val;
    });
  })();
  return localeReady;
}
export const messages = {
  zh: {
    traySettings: "设置",
    trayQuit: "退出",
    settingsGeneral: "通用",
    settingsDesc: "调整应用的基础行为",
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
  },
  en: {
    traySettings: "Settings",
    trayQuit: "Quit",
    settingsGeneral: "General",
    settingsDesc: "Adjust basic app behavior",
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
  },
};

// ✅响应式语言变量
export const currentLocale = ref("en");

export function t(key) {
  const lang = currentLocale.value;
  return messages[lang]?.[key] ?? messages.en[key];
}
