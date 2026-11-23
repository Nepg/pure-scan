<template>
  <div class="setting-layout">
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
          <p class="app-desc">纯净轻量的桌面扫码工具</p>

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
</template>

<script setup>
import { ref, onMounted, onUnmounted, watch } from "vue";
import { listen } from "@tauri-apps/api/event";
import { Store } from "@tauri-apps/plugin-store";

const activeTab = ref("general");
const autoCloseOnCopy = ref(false);
let store = null;
let unlistenFn = null;

onMounted(async () => {
  // 先注册监听，保证 Rust 事件能接住
  unlistenFn = await listen(
    "global:open_tab",
    (e) => {
      activeTab.value = e.payload === "about" ? "about" : "general";
    },
    { target: { kind: "Any" } },
  );

  // 加载配置（用 try/catch 防止权限报错再次阻断 UI）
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

onUnmounted(() => {
  if (unlistenFn) unlistenFn();
});
</script>

<style scoped>
/* 整体布局：撑满窗口，深色背景 */
.setting-layout {
  display: flex;
  width: 100%;
  height: 100vh; /* 改成 vh，不依赖父级 */
  background-color: #202020;
  color: var(--color-text-primary);
  overflow: hidden;
}

/* 左侧侧边栏：固定宽度，深黑背景 */
.sidebar {
  width: 140px;
  background-color: #181818;
  display: flex;
  flex-direction: column;
  padding-top: 20px;
  flex-shrink: 0;
}

/* 导航项 */
.nav-item {
  padding: 12px 20px;
  cursor: pointer;
  font-size: 14px;
  color: #cccccc;
  transition: all 0.2s;
}

.nav-item:hover {
  background-color: #2a2a2a;
  color: #ffffff;
}

.nav-item.active {
  background-color: #0e639c;
  color: #ffffff;
}

/* 右侧内容区：flex 占满剩余空间 */
.content {
  flex: 1;
  padding: 30px 40px;
  overflow-y: auto;
  background-color: #1e1e1e;
}

/* 设置行 */
.setting-row {
  margin-top: 10px;
}

.checkbox-label {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 14px;
  cursor: pointer;
}

/* 关于页居中排版 */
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
}

.app-name {
  font-size: 24px;
  margin-bottom: 8px;
  font-weight: bold;
}

.app-desc {
  color: #888888;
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
  border-bottom: 1px solid #333333;
  font-size: 14px;
}

.info-row .label {
  color: #888888;
}

.info-row .value {
  color: #ffffff;
}
</style>
