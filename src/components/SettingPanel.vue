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
      <span>GitHub: Nepg/pure-scan</span>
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

// 设置项：复制后自动关闭扫码窗口
const autoCloseOnCopy = ref(false);

// 快捷键配置
const currentHotkey = ref("Alt+S"); // 当前生效全局热键，默认 Alt+S
const isRecording = ref(false); // 是否处于快捷键录制模式
const showModifierHint = ref(false); // 缺少修饰键提示弹窗

onMounted(async () => {
  store = await Store.load("settings.json");
  autoCloseOnCopy.value = !!(await store.get("autoCloseOnCopy"));
  // 读取本地保存的全局热键，无配置使用默认值
  const savedHotkey = await store.get("global_shortcut");
  if (savedHotkey) {
    currentHotkey.value = savedHotkey;
  }
  // 监听store外部变更，同步UI状态
  unlistenKey = await store.onKeyChange("autoCloseOnCopy", (newVal) => {
    autoCloseOnCopy.value = !!newVal;
  });
});

// autoCloseOnCopy双向持久化：UI变更写入store磁盘
watch(autoCloseOnCopy, async (val) => {
  if (!store) return;
  await store.set("autoCloseOnCopy", val);
  await store.save();
});

// —— 快捷键捕获逻辑 ——
/**
 * 进入快捷键录制模式
 * 临时注销当前全局热键，避免录制按键时触发扫码
 */
const startRecording = async () => {
  isRecording.value = true;
  await invoke("temp_unregister_hotkey", { hotkey: currentHotkey.value });
};

/**
 * 退出快捷键录制模式
 * 恢复当前保存的全局热键
 */
const stopRecording = async () => {
  isRecording.value = false;
  showModifierHint.value = false;
  await invoke("restore_hotkey", { hotkey: currentHotkey.value });
};

/**
 * 录制模式下键盘按下回调
 * 规则：必须包含 Ctrl/Alt/Shift/Super 修饰键；ESC 取消录制
 */
const handleKeyDown = async (e) => {
  // 忽略单独按下修饰键（Ctrl/Alt/Shift等）
  if (["Control", "Alt", "Shift", "Meta"].includes(e.key)) return;

  const keys = [];
  if (e.ctrlKey) keys.push("Ctrl");
  if (e.altKey) keys.push("Alt");
  if (e.shiftKey) keys.push("Shift");
  if (e.metaKey) keys.push("Super");

  let mainKey = e.key.toUpperCase();
  if (mainKey === " ") mainKey = "Space";

  // ESC：直接取消录制，恢复旧热键
  if (mainKey === "ESCAPE") {
    await stopRecording();
    e.target.blur();
    return;
  }

  // 未按任何修饰键，弹出提示，1.5s自动消失
  if (keys.length === 0) {
    showModifierHint.value = true;
    setTimeout(() => {
      showModifierHint.value = false;
    }, 1500);
    return;
  }

  keys.push(mainKey);
  const combo = keys.join("+");

  try {
    // 调用后端更新热键：注销旧、注册新
    await invoke("update_global_shortcut", {
      oldShortcut: currentHotkey.value,
      newShortcut: combo,
    });
    // 更新前端状态 + 持久化到本地设置
    currentHotkey.value = combo;
    if (store) {
      await store.set("global_shortcut", combo);
      await store.save();
    }
    isRecording.value = false;
    showModifierHint.value = false;
    // 恢复刚设置完成的新热键
    await invoke("restore_hotkey", { hotkey: currentHotkey.value });
    e.target.blur();
  } catch (error) {
    alert(`设置快捷键失败：${error}`);
    // 设置失败：退出录制，还原旧热键
    await stopRecording();
    e.target.blur();
  }
};

// 组件卸载：销毁store监听回调，防止内存泄漏
onUnmounted(async () => {
  if (unlistenKey) unlistenKey();
});
</script>

<style scoped>
.settings-wrap {
  width: 100%;
  padding: 20px 20px;
  box-sizing: border-box;
  color: var(--win-text-1);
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
  color: var(--win-text-1);
}

.header-desc {
  margin: 0;
  font-size: 13px;
  line-height: 18px;
  color: var(--win-text-3);
}

.setting-group {
  background: var(--win-card);
  border: 1px solid var(--win-stroke);
  border-radius: 8px;
  box-shadow: var(--shadow-soft);
  overflow: hidden;
}

.setting-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 18px;
  padding: 18px 22px;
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
  margin-top: 3px;
  font-size: 12px;
  line-height: 16px;
  color: var(--win-text-3);
}

.setting-action {
  display: flex;
  align-items: center;
  flex-shrink: 0;
  position: relative;
}

/* ========== 热键输入框 ========== */
.hotkey-input {
  width: 150px;
  height: 32px;
  text-align: center;
  font-family: inherit;
  font-size: 13px;
  background: var(--win-bg);
  border: 1px solid var(--win-stroke);
  border-radius: 6px;
  color: var(--win-text-1);
  outline: none;
  cursor: pointer;
  transition: all var(--transition-fast);
  box-shadow: none;
}

.hotkey-input:hover {
  border-color: var(--win-text-2);
}

.hotkey-input:focus {
  border-color: var(--win-accent);
  background: var(--win-card);
  box-shadow: 0 0 0 2px rgba(var(--win-accent-rgb, 0, 120, 212), 0.2);
}

.hotkey-tooltip {
  position: absolute;
  left: 50%;
  top: calc(100% + 8px);
  transform: translateX(-50%);
  font-size: 11px;
  color: var(--danger);
  white-space: nowrap;
  background: rgba(0, 0, 0, 0.78);
  padding: 5px 10px;
  border-radius: 4px;
  z-index: 10;
  animation: fadeIn 0.15s ease-out;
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
</style>
