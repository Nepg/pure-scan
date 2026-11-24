<template>
  <div class="settings-wrap">
    <header class="settings-header">
      <div class="header-text">
        <h1>{{ t("settingsGeneral") }}</h1>
        <p class="header-desc">{{ t("settingsDesc") }}</p>
      </div>
      <div class="hotkey-tag" aria-hidden="true">
        <kbd>Alt</kbd><span class="plus">+</span><kbd>S</kbd>
      </div>
    </header>
    <section class="setting-group">
      <div class="setting-item">
        <div class="setting-info">
          <div class="setting-title">{{ t("autoCloseTitle") }}</div>
          <div class="setting-desc">{{ t("autoCloseDesc") }}</div>
        </div>
        <label class="switch">
          <input type="checkbox" v-model="autoCloseOnCopy" />
          <span class="track"><span class="thumb"></span></span>
        </label>
      </div>
    </section>
    <div class="setting-footer">
      <span>version 0.1.0</span>
      <span class="dot">·</span>
      <span>GitHub: Nepg/pure-scan</span>
    </div>
  </div>
</template>
<script setup>
import { ref, watch, onMounted, onUnmounted } from "vue";
import { Store } from "@tauri-apps/plugin-store";
// 引入t函数
import { t } from "../locales/index.js";

let store = null;
let unlistenKey = null;
const autoCloseOnCopy = ref(false);
onMounted(async () => {
  store = await Store.load("settings.json");
  autoCloseOnCopy.value = !!(await store.get("autoCloseOnCopy"));
  unlistenKey = await store.onKeyChange("autoCloseOnCopy", (newVal) => {
    autoCloseOnCopy.value = !!newVal;
  });
});
watch(autoCloseOnCopy, async (val) => {
  if (!store) return;
  await store.set("autoCloseOnCopy", val);
  await store.save();
});
onUnmounted(async () => {
  if (unlistenKey) unlistenKey();
});
</script>
<style scoped>
/* 你的原有css保持不动 */
.settings-wrap {
  width: 100%;
  padding: 24px 32px;
  box-sizing: border-box;
  color: var(--win-text-1);
}
/* —— 页头 —— */
.settings-header {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 24px;
}
.settings-header h1 {
  margin: 0 0 2px;
  font-size: 28px;
  font-weight: 600;
  line-height: 1.25;
  color: var(--win-text-1);
}
.header-desc {
  margin: 0;
  font-size: 14px;
  line-height: 20px;
  color: var(--win-text-3);
}
/* —— 快捷键 chip：低对比，无立体感 —— */
.hotkey-tag {
  display: flex;
  align-items: center;
  gap: 4px;
  color: var(--win-text-3);
  font-size: 12px;
}
.hotkey-tag kbd {
  font-family: inherit;
  font-size: 12px;
  line-height: 1;
  min-width: 24px;
  height: 22px;
  padding: 0 6px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: var(--win-card);
  border: 1px solid var(--win-stroke);
  border-radius: 4px;
  color: var(--win-text-2);
}
.hotkey-tag .plus {
  color: var(--win-text-3);
}
/* —— 设置卡片 —— */
.setting-group {
  background: var(--win-card);
  border: 1px solid var(--win-stroke);
  border-radius: 8px;
  overflow: hidden;
}
.setting-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 14px 20px;
  transition: background-color var(--transition-fast);
}
.setting-item:hover {
  background: var(--win-subtle-hover);
}
.setting-item + .setting-item {
  border-top: 1px solid var(--win-stroke);
}
.setting-info {
  flex: 1;
  min-width: 0;
}
.setting-title {
  font-size: 14px;
  line-height: 20px;
  color: var(--win-text-1);
}
.setting-desc {
  margin-top: 2px;
  font-size: 12px;
  line-height: 16px;
  color: var(--win-text-3);
}
/* —— ToggleSwitch（WinUI3 形态） —— */
.switch {
  position: relative;
  flex-shrink: 0;
  width: 40px;
  height: 20px;
  cursor: pointer;
}
.switch input {
  position: absolute;
  opacity: 0;
  width: 0;
  height: 0;
}
.track {
  position: absolute;
  inset: 0;
  border-radius: 999px;
  border: 1px solid var(--win-text-2);
  background: transparent;
  transition:
    background-color var(--transition-fast),
    border-color var(--transition-fast);
}
.thumb {
  position: absolute;
  top: 50%;
  left: 3px;
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background: var(--win-text-2);
  transform: translateY(-50%);
  transition:
    left var(--transition-fast),
    width var(--transition-fast),
    height var(--transition-fast),
    background-color var(--transition-fast);
}
.switch:hover .track {
  border-color: var(--win-text-1);
}
.switch:hover .thumb {
  background: var(--win-text-1);
}
/* 选中态：accent 轨道 + 深色拇指 */
input:checked + .track {
  background: var(--win-accent);
  border-color: var(--win-accent);
}
input:checked + .track .thumb {
  left: 21px;
  width: 14px;
  height: 14px;
  background: var(--win-bg);
}
/* 键盘焦点 */
input:focus-visible + .track {
  outline: 2px solid var(--win-text-1);
  outline-offset: 2px;
}
.setting-footer {
  position: fixed;
  left: 0;
  right: 0;
  bottom: 16px;
  display: flex;
  justify-content: center;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  line-height: 1;
  color: rgba(255, 255, 255, 0.35);
  pointer-events: none;
  user-select: none;
}
.setting-footer .dot {
  opacity: 0.25;
}
</style>
