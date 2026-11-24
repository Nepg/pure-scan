<template>
  <div class="setting-layout" v-if="ready">
    <!-- 左侧 NavigationView -->
    <aside class="nav-pane">
      <div class="nav-header">首选项</div>
      <nav class="nav-list">
        <button
          class="nav-item"
          :class="{ active: activeTab === 'general' }"
          @click="activeTab = 'general'"
        >
          <span class="nav-pill" />
          <svg
            xmlns="http://www.w3.org/2000/svg"
            width="18"
            height="18"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="1.5"
            stroke-linecap="round"
            stroke-linejoin="round"
            class="icon icon-tabler icons-tabler-outline icon-tabler-settings"
          >
            <path stroke="none" d="M0 0h24v24H0z" fill="none" />
            <path
              d="M10.325 4.317c.426 -1.756 2.924 -1.756 3.35 0a1.724 1.724 0 0 0 2.573 1.066c1.543 -.94 3.31 .826 2.37 2.37a1.724 1.724 0 0 0 1.065 2.572c1.756 .426 1.756 2.924 0 3.35a1.724 1.724 0 0 0 -1.066 2.573c.94 1.543 -.826 3.31 -2.37 2.37a1.724 1.724 0 0 0 -2.572 1.065c-.426 1.756 -2.924 1.756 -3.35 0a1.724 1.724 0 0 0 -2.573 -1.066c-1.543 .94 -3.31 -.826 -2.37 -2.37a1.724 1.724 0 0 0 -1.065 -2.572c-1.756 -.426 -1.756 -2.924 0 -3.35a1.724 1.724 0 0 0 1.066 -2.573c-.94 -1.543 .826 -3.31 2.37 -2.37c1 .608 2.296 .07 2.572 -1.065"
            />
            <path d="M9 12a3 3 0 1 0 6 0a3 3 0 0 0 -6 0" />
          </svg>
          <span class="nav-label">通用</span>
        </button>

        <button
          class="nav-item"
          :class="{ active: activeTab === 'about' }"
          @click="activeTab = 'about'"
        >
          <span class="nav-pill" />
          <svg
            xmlns="http://www.w3.org/2000/svg"
            width="18"
            height="18"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            class="icon icon-tabler icons-tabler-outline icon-tabler-info-circle"
          >
            <path stroke="none" d="M0 0h24v24H0z" fill="none" />
            <path d="M3 12a9 9 0 1 0 18 0a9 9 0 0 0 -18 0" />
            <path d="M12 9h.01" />
            <path d="M11 12h1v4h1" />
          </svg>
          <span class="nav-label">关于</span>
        </button>
      </nav>
    </aside>

    <!-- 右侧内容区 -->
    <main class="content-pane">
      <div class="content-inner">
        <!-- 通用 -->
        <template v-if="activeTab === 'general'">
          <h1 class="page-title">通用</h1>
          <p class="page-desc">调整应用的基础行为。</p>

          <div class="card-group">
            <div class="card">
              <div class="card-text">
                <div class="card-title">复制后自动关闭扫码窗口</div>
                <div class="card-desc">仅在扫描到单个结果时生效</div>
              </div>
              <label class="toggle">
                <input type="checkbox" v-model="autoCloseOnCopy" />
                <span class="toggle-track"><span class="toggle-thumb" /></span>
              </label>
            </div>
          </div>
        </template>

        <!-- 关于 -->
        <template v-else>
          <div class="about-header">
            <div class="app-logo">PS</div>
            <h1 class="app-name">Pure Scan</h1>
            <p class="app-version">版本 0.1.0</p>
            <p class="app-desc">纯粹桌面扫码工具</p>
          </div>

          <div class="card-group">
            <div class="card card-static">
              <div class="card-text">
                <div class="card-title">技术栈</div>
              </div>
              <div class="card-value">Tauri 2 · Vue 3 · xcap</div>
            </div>
            <div class="card card-static">
              <div class="card-text">
                <div class="card-title">全局快捷键</div>
              </div>
              <div class="key-row">
                <kbd>Alt</kbd>
                <span class="key-plus">+</span>
                <kbd>S</kbd>
              </div>
            </div>
          </div>
          <div class="card card-static">
            <div class="card-text">
              <div class="card-title">作者</div>
            </div>
            <a class="link-key" href="https://github.com/Nepg/pure-scan"
              >Nepg/pure-scan</a
            >
          </div>
        </template>
      </div>
    </main>
  </div>
</template>

<script setup>
import { ref, onMounted, onUnmounted, watch, nextTick } from "vue";
import { listen } from "@tauri-apps/api/event";
import { Store } from "@tauri-apps/plugin-store";
import { invoke } from "@tauri-apps/api/core";

const activeTab = ref(null);
const ready = ref(false);
const autoCloseOnCopy = ref(false);

let store = null;
let unlistenFn = null;

onMounted(async () => {
  unlistenFn = await listen(
    "global:open_tab",
    (e) => {
      activeTab.value = e.payload === "about" ? "about" : "general";
      ready.value = true;
    },
    { target: { kind: "Any" } },
  );

  try {
    store = await Store.load("settings.json");
    autoCloseOnCopy.value = (await store.get("autoCloseOnCopy")) || false;
  } catch (err) {
    console.error("store 加载失败:", err);
  }
});

watch(autoCloseOnCopy, async (newVal) => {
  if (store) {
    await store.set("autoCloseOnCopy", newVal);
    await store.save();
  }
});

watch(ready, async (isReady) => {
  if (isReady) {
    await nextTick();
    await invoke("show_window", { label: "setting" });
  }
});

onUnmounted(() => {
  if (unlistenFn) unlistenFn();
});
</script>

<style scoped>
/* ============ 整体布局 ============ */
.setting-layout {
  display: flex;
  width: 100%;
  height: 100vh;
  background-color: var(--win-bg);
  color: var(--win-text-1);
  overflow: hidden;
}

/* ============ 左侧导航 ============ */
.nav-pane {
  width: 220px;
  flex-shrink: 0;
  background-color: var(--win-bg-nav);
  border-right: 1px solid var(--win-stroke);
  display: flex;
  flex-direction: column;
  padding: 20px 0 0;
}

.nav-header {
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.04em;
  color: var(--win-text-3);
  padding: 0 20px 12px;
  text-transform: uppercase;
}

.nav-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 4px 8px;
}

.nav-item {
  position: relative;
  display: flex;
  align-items: center;
  gap: 12px;
  height: 36px;
  padding: 0 10px;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: var(--win-text-1);
  font-family: inherit;
  font-size: 14px;
  text-align: left;
  cursor: default;
  transition: background-color 80ms ease;
  outline: none;
}

.nav-item:hover {
  background-color: var(--win-subtle-hover);
}

.nav-item:active {
  background-color: var(--win-subtle-pressed);
}

.nav-item.active {
  background-color: rgba(255, 255, 255, 0.08);
}

.nav-item.active:hover {
  background-color: rgba(255, 255, 255, 0.11);
}

/* 左侧 pill 指示条：贴住侧栏最左沿 */
.nav-pill {
  position: absolute;
  left: -8px;
  top: 50%;
  width: 3px;
  height: 16px;
  border-radius: 2px;
  background-color: var(--win-accent);
  transform: translateY(-50%) scaleY(0);
  transition: transform 150ms cubic-bezier(0.2, 0, 0, 1);
}

.nav-item.active .nav-pill {
  transform: translateY(-50%) scaleY(1);
}

.nav-icon {
  width: 16px;
  height: 16px;
  flex-shrink: 0;
  color: var(--win-text-2);
}

.nav-item.active .nav-icon {
  color: var(--win-text-1);
}

.nav-label {
  flex: 1;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

/* ============ 内容区 ============ */
.content-pane {
  flex: 1;
  overflow-y: auto;
  overflow-x: hidden;
}

.content-inner {
  max-width: 720px;
  padding: 32px 40px 48px;
}

.page-title {
  font-size: 28px;
  line-height: 36px;
  font-weight: 600;
  color: var(--win-text-1);
}

.page-desc {
  margin-top: 4px;
  font-size: 13px;
  color: var(--win-text-2);
}

/* ============ 卡片 ============ */
.card-group {
  display: flex;
  flex-direction: column;
  gap: 4px;
  margin-top: 20px;
}

.card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  min-height: 68px;
  padding: 16px 20px;
  background-color: var(--win-card);
  border: 1px solid var(--win-stroke);
  border-radius: 4px;
  transition: background-color 100ms ease;
}

.card-static {
  cursor: default;
}

.card-text {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.card-title {
  font-size: 14px;
  line-height: 20px;
  color: var(--win-text-1);
}

.card-desc {
  font-size: 12px;
  line-height: 16px;
  color: var(--win-text-2);
}

.card-value {
  font-size: 13px;
  color: var(--win-text-2);
  display: flex;
  align-items: center;
  gap: 4px;
  flex-shrink: 0;
}

/* ============ ToggleSwitch（WinUI3 风格） ============ */
.toggle {
  position: relative;
  display: inline-flex;
  width: 40px;
  height: 20px;
  flex-shrink: 0;
  cursor: pointer;
}

.toggle input {
  position: absolute;
  inset: 0;
  margin: 0;
  opacity: 0;
  cursor: pointer;
}

.toggle-track {
  position: relative;
  width: 40px;
  height: 20px;
  border-radius: 10px;
  border: 1px solid rgba(255, 255, 255, 0.093);
  background-color: rgba(0, 0, 0, 0.4);
  transition:
    background-color 150ms ease,
    border-color 150ms ease;
  pointer-events: none;
}

.toggle-thumb {
  position: absolute;
  top: 50%;
  left: 3px;
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background-color: rgba(255, 255, 255, 0.68);
  transform: translate(0, -50%);
  transition:
    transform 150ms cubic-bezier(0.2, 0, 0, 1),
    background-color 150ms ease;
}

.toggle:hover .toggle-thumb {
  transform: translate(0, -50%) scale(1.15);
  background-color: rgba(255, 255, 255, 0.85);
}

.toggle input:checked + .toggle-track {
  background-color: var(--win-accent);
  border-color: transparent;
}

.toggle input:checked + .toggle-track .toggle-thumb {
  background-color: #000;
  transform: translate(20px, -50%);
}

.toggle:hover input:checked + .toggle-track .toggle-thumb {
  transform: translate(20px, -50%) scale(1.15);
}

.toggle input:focus-visible + .toggle-track {
  outline: 2px solid var(--win-text-1);
  outline-offset: 2px;
}

/* ============ 关于页 ============ */
.about-header {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  padding: 16px 0 8px;
}

.app-logo {
  width: 64px;
  height: 64px;
  border-radius: 14px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 22px;
  font-weight: 700;
  letter-spacing: 0.5px;
  color: #0a0a0a;
  background: linear-gradient(135deg, #7ee0ff 0%, #60cdff 55%, #4bb5e6 100%);
  box-shadow:
    0 6px 18px rgba(96, 205, 255, 0.22),
    inset 0 1px 0 rgba(255, 255, 255, 0.5);
  margin-bottom: 16px;
}

.app-name {
  font-size: 28px;
  line-height: 36px;
  font-weight: 600;
  color: var(--win-text-1);
}

.app-version {
  margin-top: 2px;
  font-size: 12px;
  color: var(--win-text-3);
}

.app-desc {
  margin-top: 8px;
  font-size: 13px;
  color: var(--win-text-2);
}

/* ============ 快捷键 kbd ============ */
.key-row {
  display: flex;
  align-items: center;
  gap: 8px;
}
kbd {
  font-family: "Segoe UI", system-ui, sans-serif;
  font-size: 14px;
  min-width: 36px;
  height: 28px;
  padding: 0 10px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: #333333;
  border: 1px solid #444;
  border-radius: 5px;
  box-shadow: 0 1px 0 rgba(0, 0, 0, 0.45);
  color: #fff;
}
.key-plus {
  color: #aaa;
  font-size: 14px;
}

/* ============ 滚动条 ============ */
.content-pane::-webkit-scrollbar {
  width: 14px;
}
.content-pane::-webkit-scrollbar-track {
  background: transparent;
}
.content-pane::-webkit-scrollbar-thumb {
  background-color: rgba(255, 255, 255, 0.1);
  border: 4px solid transparent;
  background-clip: content-box;
  border-radius: 7px;
}
.content-pane::-webkit-scrollbar-thumb:hover {
  background-color: rgba(255, 255, 255, 0.22);
  background-clip: content-box;
}

.link-key {
  color: #7cd1ff;
  font-size: 14px;
  text-decoration: none;
  transition: 0.12s;
}
.link-key:hover {
  color: #a7e2ff;
  text-decoration: underline;
}
</style>
