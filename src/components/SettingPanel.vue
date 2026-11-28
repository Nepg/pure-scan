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
/* ==========================================================================
   根容器与布局
   ========================================================================== */
.settings-wrap {
  display: flex;
  flex-direction: column;
  width: 100%;
  max-width: 680px; /* 限制最大宽度，保证阅读体验 */
  margin: 0 auto;
  padding: 32px 24px;
  box-sizing: border-box;
  color: var(--text-primary);
  font-family: var(--font-family-base);
}

/* ==========================================================================
   头部标题区
   ========================================================================== */
.settings-header {
  margin-bottom: 24px;
}

.header-text h1 {
  margin: 0 0 8px 0;
  font-size: 24px;
  font-weight: 600;
  letter-spacing: -0.5px;
}

.header-desc {
  margin: 0;
  font-size: 13px;
  color: var(--text-secondary);
}

/* ==========================================================================
   设置组 (卡片样式)
   ========================================================================== */
.setting-group {
  display: flex;
  flex-direction: column;
  background-color: var(--bg-surface);
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-md);
  overflow: hidden;
}

/* ==========================================================================
   单个设置项
   ========================================================================== */
.setting-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 16px 20px;
  min-height: 72px;
  box-sizing: border-box;
  transition: background-color 0.15s ease;
}

/* 分割线 (除最后一项外) */
.setting-item:not(:last-child) {
  border-bottom: 1px solid var(--border-subtle);
}

/* 鼠标悬停时微微提亮背景 */
.setting-item:hover {
  background-color: var(--bg-surface-hover);
}

/* 信息区 */
.setting-info {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding-right: 24px;
}

.setting-title {
  font-size: 14px;
  font-weight: 500;
  color: var(--text-primary);
}

.setting-desc {
  font-size: 12px;
  color: var(--text-secondary);
}

/* ==========================================================================
   动作区 (输入框、开关)
   ========================================================================== */
.setting-action {
  position: relative;
  flex-shrink: 0;
  display: flex;
  align-items: center;
}

/* 快捷键输入框 */
.hotkey-input {
  width: 140px;
  height: 32px;
  padding: 0 12px;
  background-color: var(--bg-base);
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-sm);
  color: var(--text-primary);
  font-size: 13px;
  font-family:
    ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace; /* 等宽字体展示快捷键 */
  text-align: center;
  outline: none;
  cursor: pointer;
  transition: all 0.2s ease;
}

.hotkey-input:focus {
  border-color: var(--accent-primary);
  box-shadow: 0 0 0 2px rgba(77, 184, 245, 0.2); /* 聚焦时的发光环 */
  cursor: text;
}

/* 提示浮层 (修饰键缺失提示) */
.hotkey-tooltip {
  position: absolute;
  top: 100%;
  right: 0;
  margin-top: 6px;
  padding: 4px 8px;
  font-size: 12px;
  color: #ff5a5a;
  background-color: rgba(255, 90, 90, 0.1);
  border: 1px solid rgba(255, 90, 90, 0.2);
  border-radius: var(--radius-sm);
  white-space: nowrap;
  pointer-events: none;
  animation: tooltip-fade-in 0.2s ease-out;
  z-index: 10;
}

@keyframes tooltip-fade-in {
  from {
    opacity: 0;
    transform: translateY(-4px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

/* ==========================================================================
   开关组件 (Switch)
   ========================================================================== */
.switch {
  position: relative;
  display: inline-block;
  width: 40px;
  height: 20px;
  cursor: pointer;
}

.switch input {
  opacity: 0;
  width: 0;
  height: 0;
}

/* 轨道 */
.track {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background-color: transparent;
  border: 1px solid var(--text-tertiary);
  border-radius: 10px;
  transition: all 0.2s cubic-bezier(0.1, 0.9, 0.2, 1);
}

/* 滑块 */
.thumb {
  position: absolute;
  top: 3px;
  left: 3px;
  width: 12px;
  height: 12px;
  background-color: var(--text-secondary);
  border-radius: 50%;
  transition: all 0.2s cubic-bezier(0.1, 0.9, 0.2, 1);
}

/* 悬停状态 */
.switch:hover .track {
  border-color: var(--text-secondary);
}
.switch:hover .thumb {
  background-color: var(--text-primary);
}

/* 选中状态 */
.switch input:checked + .track {
  background-color: var(--accent-primary);
  border-color: var(--accent-primary);
}

.switch input:checked + .track .thumb {
  background-color: #ffffff;
  transform: translateX(20px);
}

/* 按下时的微小缩放反馈 */
.switch:active .thumb {
  width: 14px; /* 滑块拉长一点效果 */
}
.switch input:checked:active + .track .thumb {
  transform: translateX(18px);
}

/* ==========================================================================
   底部信息
   ========================================================================== */
.setting-footer {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  margin-top: 32px;
  font-size: 12px;
  color: var(--text-tertiary);
  user-select: none;
}

.dot {
  font-size: 14px;
  line-height: 1;
  position: relative;
  top: -1px;
}
</style>
