<template>
  <div class="setting-window">
    <!-- 左侧菜单栏 -->
    <div class="sidebar">
      <div
        class="menu-item"
        :class="{ active: activeTab === 'general' }"
        @click="activeTab = 'general'"
      >
        通用设置
      </div>
      <div
        class="menu-item"
        :class="{ active: activeTab === 'about' }"
        @click="activeTab = 'about'"
      >
        关于
      </div>
    </div>
    <!-- 右侧内容区 -->
    <div class="content-area">
      <!-- 顶部标题栏：使用系统原生标题栏，移除自定义关闭按钮 -->
      <div class="content-header">
        <span class="title">{{
          activeTab === "general" ? "通用设置" : "关于"
        }}</span>
      </div>
      <!-- 通用设置 -->
      <div class="content-body" v-if="activeTab === 'general'">
        <label class="setting-row">
          <input type="checkbox" v-model="autoCloseOnCopy" />
          <span>复制后自动关闭扫码窗口（仅单结果时生效）</span>
        </label>
      </div>
      <!-- 关于 -->
      <div class="content-body about" v-else>
        <div class="app-name">Pure Scan</div>
        <div class="app-desc">纯净轻量的桌面扫码工具</div>
        <div class="info-list">
          <div class="info-item">
            <span class="label">版本</span>
            <span class="value">0.1.0</span>
          </div>
          <div class="info-item">
            <span class="label">技术栈</span>
            <span class="value">Tauri 2 + Vue 3</span>
          </div>
          <div class="info-item">
            <span class="label">快捷键</span>
            <span class="value">Alt + S</span>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted, onUnmounted } from "vue";
import { Store } from "@tauri-apps/plugin-store";
// ❌删掉 listen_any，只用 listen
import { listen } from "@tauri-apps/api/event";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";

const activeTab = ref("general");
const autoCloseOnCopy = ref(false);
let store = null;
let unlistenFn = null;

onMounted(async () => {
  // 先注册监听，保证事件一定能接住
  unlistenFn = await listen(
    "global:open_tab",
    (e) => {
      activeTab.value = e.payload === "about" ? "about" : "general";
    },
    { target: { kind: "Any" } },
  );

  // store 失败只影响这个开关，不影响窗口逻辑
  try {
    store = await Store.load("settings.json");
    autoCloseOnCopy.value = (await store.get("autoCloseOnCopy")) || false;
  } catch (err) {
    console.error("store 加载失败:", err);
  }
});

onUnmounted(() => {
  if (unlistenFn) {
    unlistenFn();
  }
});

const handleClose = () => {
  WebviewWindow.getCurrent().hide();
};
</script>

<style scoped>
.setting-window {
  width: 100%;
  height: 100%;
  display: flex;
  overflow: hidden;
  background: #222222;
  color: #fff;
  font-family: "Segoe UI Variable", "Segoe UI", system-ui, sans-serif;
}

.sidebar {
  width: 130px;
  border-right: 1px solid rgba(255, 255, 255, 0.12);
  padding: 16px 0;
  background: #1e1e1e;
  flex-shrink: 0;
}
.menu-item {
  padding: 10px 20px;
  font-size: 13px;
  cursor: pointer;
  transition: background 0.15s;
  color: rgba(255, 255, 255, 0.7);
}
.menu-item:hover {
  background: rgba(255, 255, 255, 0.07);
}
.menu-item.active {
  background: rgba(0, 120, 212, 0.22);
  color: #fff;
  border-left: 2px solid #0078d4;
}

.content-area {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.content-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 18px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.12);
  flex-shrink: 0;
}
.title {
  font-size: 14px;
  font-weight: 600;
}

.content-body {
  flex: 1;
  padding: 22px;
  font-size: 13px;
  overflow-y: auto;
}
.setting-row {
  display: flex;
  align-items: center;
  gap: 10px;
  color: rgba(255, 255, 255, 0.85);
  cursor: pointer;
}

.about {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  height: 100%;
}
.app-name {
  font-size: 22px;
  font-weight: 600;
  margin-bottom: 8px;
}
.app-desc {
  font-size: 13px;
  color: rgba(255, 255, 255, 0.55);
  margin-bottom: 28px;
}
.info-list {
  width: 100%;
  max-width: 260px;
}
.info-item {
  display: flex;
  justify-content: space-between;
  padding: 7px 0;
  border-bottom: 1px solid rgba(255, 255, 255, 0.09);
  font-size: 13px;
}
.info-item .label {
  color: rgba(255, 255, 255, 0.55);
}
.info-item .value {
  color: rgba(255, 255, 255, 0.92);
}

.content-body::-webkit-scrollbar {
  width: 6px;
}
.content-body::-webkit-scrollbar-thumb {
  background: rgba(255, 255, 255, 0.18);
  border-radius: 3px;
}
.content-body::-webkit-scrollbar-track {
  background: transparent;
}
</style>
