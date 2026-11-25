<template>
  <div class="settings-wrap">
    <header class="settings-header">
      <div class="header-text">
        <h1>{{ t("settingsGeneral") }}</h1>
        <p class="header-desc">{{ t("settingsDesc") }}</p>
      </div>
      <!-- 删除原来header里面hotkey-tag -->
    </header>
    <section class="setting-group">
      <!-- 新增：全局热键设置项，统一setting-item布局 -->
      <div class="setting-item">
        <div class="setting-info">
          <div class="setting-title">唤起扫码快捷键</div>
          <div class="setting-desc">全局快捷键，需要 Alt/Ctrl/Shift + 按键</div>
        </div>

        <div class="setting-action">
          <div class="hotkey-tag">
            <input
              type="text"
              class="hotkey-input"
              :value="
                isRecording ? recordHint || '请按下组合键...' : currentHotkey
              "
              @focus="startRecording"
              @blur="stopRecording"
              @keydown.prevent="handleKeyDown"
              readonly
            />
          </div>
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

// 原有设置
const autoCloseOnCopy = ref(false);

// 新增：快捷键设置
const currentHotkey = ref("Alt+S");
const isRecording = ref(false);
const recordHint = ref(""); // 新增：录制状态提示

onMounted(async () => {
  store = await Store.load("settings.json");
  autoCloseOnCopy.value = !!(await store.get("autoCloseOnCopy"));

  // 读取保存的热键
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

// —— 快捷键捕获逻辑 ——

const startRecording = () => {
  isRecording.value = true;
};

const stopRecording = () => {
  isRecording.value = false;
};

const handleKeyDown = async (e) => {
  // 1. 忽略单独按下的修饰键
  if (["Control", "Alt", "Shift", "Meta"].includes(e.key)) return;
  const keys = [];
  if (e.ctrlKey) keys.push("Ctrl");
  if (e.altKey) keys.push("Alt");
  if (e.shiftKey) keys.push("Shift");
  if (e.metaKey) keys.push("Super");

  let mainKey = e.key.toUpperCase();
  if (mainKey === " ") mainKey = "Space";

  // ESC取消录入
  if (mainKey === "ESCAPE") {
    isRecording.value = false;
    recordHint.value = "";
    e.target.blur();
    return;
  }

  // ===== 重点：没有修饰键，给用户提示 =====
  if (keys.length === 0) {
    recordHint.value = "需要组合键(Alt/Ctrl/Shift+按键)";
    // 1.5秒后清除提示，回到录制提示
    setTimeout(() => {
      recordHint.value = "";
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
    recordHint.value = "";
    e.target.blur();
  } catch (error) {
    alert(`设置快捷键失败：${error}`);
    isRecording.value = false;
    recordHint.value = "";
    e.target.blur();
  }
};

onUnmounted(async () => {
  if (unlistenKey) unlistenKey();
});
</script>

<style scoped>
/* 原有样式保持不变... */
.settings-wrap {
  width: 100%;
  padding: 24px 32px;
  box-sizing: border-box;
  color: var(--win-text-1);
}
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

/* —— 新增：快捷键输入框样式 —— */
.hotkey-tag {
  display: flex;
  align-items: center;
}

.hotkey-input {
  width: 140px;
  text-align: center;
  font-family: inherit;
  font-size: 12px;
  height: 26px;
  background: var(--win-card);
  border: 1px solid var(--win-stroke);
  border-radius: 4px;
  color: var(--win-text-1);
  outline: none;
  cursor: pointer;
  transition: all var(--transition-fast);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.05);
}

.hotkey-input:hover {
  border-color: var(--win-text-3);
}

.hotkey-input:focus {
  border-color: var(--win-accent);
  background: var(--win-bg);
  cursor: text;
  box-shadow: 0 0 0 2px rgba(var(--win-accent-rgb, 0, 120, 212), 0.2);
}
</style>
