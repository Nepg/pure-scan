<template>
  <div class="setting-layout" v-if="ready">
    <!-- 左侧导航 -->
    <aside class="sidebar">
      <div
        class="nav-item"
        :class="{ active: activeTab === 'general' }"
        @click="activeTab = 'general'"
      >
        通用设置
      </div>
      <div
        class="nav-item"
        :class="{ active: activeTab === 'about' }"
        @click="activeTab = 'about'"
      >
        关于
      </div>
    </aside>
    <!-- 右侧内容区 -->
    <main class="content">
      <!-- 通用设置 -->
      <div v-if="activeTab === 'general'" class="tab-pane">
        <div class="setting-row">
          <label class="checkbox-label">
            <input type="checkbox" v-model="autoCloseOnCopy" />
            复制后自动关闭扫码窗口（仅单结果时生效）
          </label>
        </div>
      </div>
      <!-- 关于页 -->
      <div v-else class="tab-pane about-pane">
        <div class="about-card">
          <h1 class="app-name">Pure Scan</h1>
          <p class="app-desc">纯粹桌面扫码工具</p>
          <div class="info-list">
            <div class="info-row">
              <span class="label">版本</span>
              <span class="value">0.1.0</span>
            </div>
            <div class="info-row">
              <span class="label">技术栈</span>
              <span class="value">Tauri 2 + Vue 3</span>
            </div>
            <div class="info-row">
              <span class="label">快捷键</span>
              <span class="value">Alt + S</span>
            </div>
          </div>
        </div>
      </div>
    </main>
  </div>
  <!-- 没ready的时候整个页面不渲染，空白，避免闪现默认tab -->
</template>
<script setup>
import { ref, onMounted, onUnmounted, watch, nextTick } from "vue";
import { listen } from "@tauri-apps/api/event";
import { Store } from "@tauri-apps/plugin-store";
import { invoke } from "@tauri-apps/api/core";
// 不再写死activeTab="general"！！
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
      ready.value = true; // 收到事件之后，才允许渲染页面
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
.setting-layout {
  display: flex;
  width: 100%;
  height: 100vh;
  background-color: #141416;
  color: var(--text-primary);
  overflow: hidden;
}

.sidebar {
  width: 140px;
  background: var(--flyout-bg);
  backdrop-filter: blur(var(--flyout-blur));
  -webkit-backdrop-filter: blur(var(--flyout-blur));
  border-right: 1px solid var(--flyout-border);
  display: flex;
  flex-direction: column;
  padding-top: 20px;
  flex-shrink: 0;
}

.nav-item {
  padding: 12px 20px;
  cursor: pointer;
  font-size: 14px;
  color: var(--text-secondary);
  transition:
    background var(--transition-fast),
    color var(--transition-fast);
}

.nav-item:hover {
  background: var(--flyout-bg-hover);
  color: var(--text-primary);
}

.nav-item.active {
  background: rgba(0, 132, 255, 0.22);
  color: #ffffff;
  border-right: 2px solid var(--accent);
}

.content {
  flex: 1;
  padding: 30px 40px;
  overflow-y: auto;
  background-color: transparent;
}

.setting-row {
  margin-top: 10px;
}

.checkbox-label {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
  cursor: pointer;
  color: var(--text-secondary);
}

.about-pane {
  display: flex;
  justify-content: center;
  align-items: flex-start;
  padding-top: 40px;
}

.about-card {
  width: 100%;
  max-width: 400px;
  text-align: center;
  background: var(--flyout-bg);
  backdrop-filter: blur(var(--flyout-blur));
  -webkit-backdrop-filter: blur(var(--flyout-blur));
  border: 1px solid var(--flyout-border);
  border-radius: var(--radius-lg);
  padding: 32px 24px;
  box-shadow: var(--shadow-flyout);
}

.app-name {
  font-size: 24px;
  margin-bottom: 8px;
  font-weight: bold;
  color: var(--text-primary);
}

.app-desc {
  color: var(--text-hint);
  font-size: 13px;
  margin-bottom: 30px;
}

.info-list {
  width: 100%;
}

.info-row {
  display: flex;
  justify-content: space-between;
  padding: 12px 0;
  border-bottom: 1px solid var(--flyout-border);
  font-size: 14px;
}

.info-row:last-child {
  border-bottom: none;
}

.info-row .label {
  color: var(--text-secondary);
}

.info-row .value {
  color: var(--text-primary);
}
</style>
