<template>
  <div class="settings-wrap">
    <header class="settings-header">
      <div class="header-text">
        <h1>{{ t("settingsGeneral") }}</h1>
        <p class="header-desc">{{ t("settingsDesc") }}</p>
      </div>
    </header>
    <section class="setting-group">
      <div class="setting-item">
        <div class="setting-info">
          <div class="setting-title">{{ t("hotkeyScanTitle") }}</div>
          <div class="setting-desc">{{ t("hotkeyScanDesc") }}</div>
        </div>
        <div class="setting-action">
          <input
            type="text"
            class="hotkey-input"
            :value="
              isRecording ? t('hotkeyRecordingPlaceholder') : currentHotkey
            "
            @focus="startRecording"
            @blur="stopRecording"
            @keydown.prevent="handleKeyDown"
            readonly
          />
          <span v-if="showModifierHint" class="hotkey-tooltip">{{
            t("hotkeyNeedModifier")
          }}</span>
        </div>
      </div>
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
      <span>GitHub: Nepg/pure‑scan</span>
    </div>
  </div>
</template>

<script setup>
import { ref, watch, onMounted, onUnmounted } from "vue";
import { Store } from "@tauri-apps/plugin-store";
import { invoke } from "@tauri-apps/api/core";
import { t } from "../locales/index.js";

let store = null;
let unlistenKey = null;

const autoCloseOnCopy = ref(false);
const currentHotkey = ref("Alt+S");
const isRecording = ref(false);
const showModifierHint = ref(false);
// 修复：定时器提升到顶层作用域
let hintTimer = null;

onMounted(async () => {
  store = await Store.load("settings.json");
  autoCloseOnCopy.value = !!(await store.get("autoCloseOnCopy"));
  const savedHotkey = await store.get("global_shortcut");
  if (savedHotkey) {
    currentHotkey.value = savedHotkey;
  }
  unlistenKey = await store.onKeyChange("autoCloseOnCopy", (newVal) => {
    autoCloseOnCopy.value = !!newVal;
  });
});

watch(autoCloseOnCopy, async (val) => {
  if (!store) return;
  await store.set("autoCloseOnCopy", val);
  await store.save();
});

const startRecording = async () => {
  isRecording.value = true;
  await invoke("temp_unregister_hotkey", { hotkey: currentHotkey.value });
};

const stopRecording = async () => {
  isRecording.value = false;
  showModifierHint.value = false;
  await invoke("restore_hotkey", { hotkey: currentHotkey.value });
};

const handleKeyDown = async (e) => {
  // 守卫：仅录制模式才捕获按键
  if (!isRecording.value) return;

  if (["Control", "Alt", "Shift", "Meta"].includes(e.key)) return;
  const keys = [];
  if (e.ctrlKey) keys.push("Ctrl");
  if (e.altKey) keys.push("Alt");
  if (e.shiftKey) keys.push("Shift");
  if (e.metaKey) keys.push("Super");

  let mainKey = e.key.toUpperCase();
  if (mainKey === " ") mainKey = "Space";

  if (mainKey === "ESCAPE") {
    await stopRecording();
    e.target.blur();
    return;
  }

  if (keys.length === 0) {
    showModifierHint.value = true;
    clearTimeout(hintTimer);
    hintTimer = setTimeout(() => {
      showModifierHint.value = false;
    }, 1500);
    return;
  }

  keys.push(mainKey);
  const combo = keys.join("+");
  try {
    await invoke("update_global_shortcut", {
      oldShortcut: currentHotkey.value,
      newShortcut: combo,
    });
    currentHotkey.value = combo;
    if (store) {
      await store.set("global_shortcut", combo);
      await store.save();
    }
    isRecording.value = false;
    showModifierHint.value = false;
    await invoke("restore_hotkey", { hotkey: currentHotkey.value });
    e.target.blur();
  } catch (error) {
    alert(`设置快捷键失败：${error}`);
    await stopRecording();
    e.target.blur();
  }
};

onUnmounted(async () => {
  // 组件销毁时，如果还处于录制状态，恢复热键，避免全局快捷键永久失效
  if (isRecording.value) {
    await invoke("restore_hotkey", { hotkey: currentHotkey.value });
    isRecording.value = false;
  }
  if (unlistenKey) {
    unlistenKey();
    unlistenKey = null;
  }
});
</script>

<style scoped>
.settings-wrap {
  width: 100%;
  padding: 20px 20px;
  box-sizing: border-box;
  color: var(--text-primary);
}

.settings-header {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 20px;
}

.settings-header h1 {
  margin: 0 0 4px;
  font-size: 22px;
  font-weight: 600;
  line-height: 1.3;
  color: var(--text-primary);
}

.header-desc {
  margin: 0;
  font-size: 13px;
  line-height: 18px;
  color: var(--text-tertiary);
}

.setting-group {
  background: var(--bg-card);
  border: 1px solid var(--stroke-normal);
  border-radius: var(--radius-md);
  box-shadow: var(--shadow-soft);
  overflow: hidden;
}

.setting-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 18px;
  padding: 18px 22px;
  transition: background-color var(--duration-fast) var(--ease-standard);
}

.setting-item:hover {
  background: var(--bg-hover-subtle);
}

.setting-item + .setting-item {
  border-top: 1px solid var(--stroke-normal);
}

.setting-info {
  flex: 1;
  min-width: 0;
}

.setting-title {
  font-size: 14px;
  line-height: 20px;
  color: var(--text-primary);
}

.setting-desc {
  margin-top: 3px;
  font-size: 12px;
  line-height: 16px;
  color: var(--text-tertiary);
}

.setting-action {
  display: flex;
  align-items: center;
  flex-shrink: 0;
  position: relative;
}

.hotkey-input {
  width: 150px;
  height: 32px;
  text-align: center;
  font-family: inherit;
  font-size: 13px;
  background: var(--bg-base);
  border: 1px solid var(--stroke-normal);
  border-radius: var(--radius-sm);
  color: var(--text-primary);
  outline: none;
  cursor: pointer;
  transition: all var(--duration-fast) var(--ease-standard);
  box-shadow: none;
}

.hotkey-input:hover {
  border-color: var(--text-secondary);
}

.hotkey-input:focus {
  border-color: var(--color-accent);
  background: var(--bg-card);
  box-shadow: 0 0 0 2px rgba(0, 134, 255, 0.2);
}

.hotkey-tooltip {
  position: absolute;
  left: 50%;
  top: calc(100% + 8px);
  transform: translateX(-50%);
  font-size: 11px;
  color: var(--color-danger);
  white-space: nowrap;
  background: rgba(0, 0, 0, 0.78);
  padding: 5px 10px;
  border-radius: var(--radius-xs);
  z-index: 10;
  animation: fadeIn var(--duration-fast) var(--ease-standard);
}

@keyframes fadeIn {
  from {
    opacity: 0;
    transform: translateX(-50%) translateY(-3px);
  }
  to {
    opacity: 1;
    transform: translateX(-50%) translateY(0);
  }
}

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
  border-radius: var(--radius-pill);
  border: 1px solid var(--text-secondary);
  background: transparent;
  transition:
    background-color var(--duration-fast) var(--ease-standard),
    border-color var(--duration-fast) var(--ease-standard);
}

.thumb {
  position: absolute;
  top: 50%;
  left: 3px;
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background: var(--text-secondary);
  transform: translateY(-50%);
  transition:
    left var(--duration-fast) var(--ease-standard),
    width var(--duration-fast) var(--ease-standard),
    height var(--duration-fast) var(--ease-standard),
    background-color var(--duration-fast) var(--ease-standard);
}

.switch:hover .thumb {
  background: var(--text-primary);
}

input:checked + .track {
  background: var(--color-accent);
  border-color: var(--color-accent);
}

input:checked + .track .thumb {
  left: 21px;
  width: 14px;
  height: 14px;
  background: var(--bg-base);
}

input:focus-visible + .track {
  outline: 2px solid var(--text-primary);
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
  color: var(--text-disabled);
  pointer-events: none;
  user-select: none;
}

.setting-footer .dot {
  opacity: 0.25;
}
</style>
