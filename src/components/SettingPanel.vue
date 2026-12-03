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
    <div class="setting-footer is-selectable">
      <span>version {{ appVersion }}</span>
      <span class="dot">·</span>
      <span>GitHub: Nepg/pure-scan</span>
    </div>
  </div>
</template>

<script setup>
import { ref, watch, onMounted, onUnmounted } from "vue";
import { Store } from "@tauri-apps/plugin-store";
import { invoke } from "@tauri-apps/api/core";
import { t } from "../locales/index.js";

import { version } from "../../package.json";
const appVersion = version;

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
  max-width: 680px;
  min-height: 100vh;
  margin: 0 auto;
  padding: var(--space-6) var(--space-4);
  box-sizing: border-box;
  color: var(--text-primary);
  font-family: var(--font-sans);
}

/* ==========================================================================
   头部标题区
   ========================================================================== */
.settings-header {
  margin-bottom: var(--space-6);
  padding: 0 var(--space-1);
}

.header-text h1 {
  margin: 0 0 var(--space-1) 0;
  font-size: var(--font-size-xl);
  font-weight: var(--font-weight-semibold);
  color: var(--text-primary);
  letter-spacing: -0.2px;
}

.header-desc {
  margin: 0;
  font-size: var(--font-size-sm);
  color: var(--text-secondary);
}

/* ==========================================================================
   设置组 (卡片样式)
   ========================================================================== */
.setting-group {
  display: flex;
  flex-direction: column;
  /* 使用纯白面板色，形成干净的卡片 */
  background-color: var(--surface-panel);
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg);
  /* 裁剪内部溢出，保证圆角完美 */
  overflow: hidden;
  /* 极轻微的阴影增加立体感 */
  box-shadow: var(--shadow-sm);
}

/* ==========================================================================
   单个设置项
   ========================================================================== */
.setting-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--space-4) var(--space-5);
  min-height: 72px;
  box-sizing: border-box;
  transition: background-color var(--duration-fast) var(--ease-standard);
}

/* 分割线 (除最后一项外) */
.setting-item:not(:last-child) {
  border-bottom: 1px solid var(--border-subtle);
}

/* 鼠标悬停时微微提亮背景 */
.setting-item:hover {
  background-color: var(--surface-hover);
}

/* 信息区 */
.setting-info {
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
  padding-right: var(--space-5);
}

.setting-title {
  font-size: var(--font-size-md);
  font-weight: var(--font-weight-medium);
  color: var(--text-primary);
}

.setting-desc {
  font-size: var(--font-size-sm);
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
  height: var(--control-height-md);
  padding: 0 var(--space-3);
  /* 使用略微下沉的底色，强调输入区域 */
  background-color: var(--neutral-50);
  border: 1px solid var(--border-default);
  border-radius: var(--radius-sm);
  color: var(--text-primary);
  font-size: var(--font-size-sm);
  font-family: var(--font-mono); /* 等宽字体展示快捷键 */
  text-align: center;
  outline: none;
  cursor: pointer;
  transition: all var(--duration-base) var(--ease-standard);
}

.hotkey-input:hover {
  border-color: var(--border-strong);
}

.hotkey-input:focus {
  background-color: var(--surface-panel);
  border-color: var(--accent);
  /* 使用全局定义的高亮光圈 */
  box-shadow: var(--shadow-focus);
  cursor: text;
}

/* 提示浮层 (修饰键缺失提示) */
.hotkey-tooltip {
  position: absolute;
  top: 100%;
  right: 0;
  margin-top: var(--space-1);
  padding: var(--space-1) var(--space-2);
  font-size: var(--font-size-xs);
  color: var(--danger);
  background-color: var(--danger-subtle);
  border: 1px solid rgba(195, 42, 30, 0.2); /* 使用极淡的危险色边框 */
  border-radius: var(--radius-xs);
  white-space: nowrap;
  pointer-events: none;
  animation: tooltip-fade-in var(--duration-base) var(--ease-out);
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
   开关组件 (Switch) - 干净的物理质感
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
  /* 浅色模式下未开启状态：灰白底色+清晰的边框 */
  background-color: var(--neutral-200);
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-full);
  transition: all var(--duration-base) var(--ease-standard);
}

/* 滑块 */
.thumb {
  position: absolute;
  top: 3px;
  left: 3px;
  width: 12px;
  height: 12px;
  background-color: var(--surface-panel);
  border-radius: 50%;
  /* 给滑块加一点极小的阴影，增加悬浮感 */
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.15);
  transition: all var(--duration-base) var(--ease-out);
}

/* 悬停状态 */
.switch:hover .track {
  border-color: var(--text-tertiary);
}

/* 选中状态 */
.switch input:checked + .track {
  background-color: var(--accent);
  border-color: var(--accent);
}

.switch input:checked + .track .thumb {
  background-color: var(--neutral-0);
  transform: translateX(20px);
}

/* 聚焦状态 (无障碍键盘导航) */
.switch input:focus-visible + .track {
  box-shadow: var(--shadow-focus);
}

/* 按下时的物理拉伸反馈 */
/* .switch:active .thumb {
  width: 14px;
}
.switch input:checked:active + .track .thumb {
  transform: translateX(18px);
} */

/* ==========================================================================
   底部信息
   ========================================================================== */
.setting-footer {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: var(--space-2);

  margin-top: auto;
  padding-top: var(--space-6);
  font-size: var(--font-size-sm);
  color: var(--text-tertiary);
  cursor: text;
}

.dot {
  font-size: var(--font-size-lg);
  line-height: 1;
  position: relative;
  top: -1px;
}
</style>
