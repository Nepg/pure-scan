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
      <!-- 顶部标题栏 -->
      <div class="content-header">
        <span class="title">{{
          activeTab === "general" ? "通用设置" : "关于"
        }}</span>
        <button class="close-btn" @click="handleClose">×</button>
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
import { ref, onMounted } from "vue";
import { Store } from "@tauri-apps/plugin-store";
import { listen } from "@tauri-apps/api/event";
// ✅ Tauri2 正确导入
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";

const activeTab = ref("general");
const autoCloseOnCopy = ref(false);
let store = null;

onMounted(async () => {
  store = await Store.load("settings.json");
  autoCloseOnCopy.value = (await store.get("autoCloseOnCopy")) || false;

  // SettingPanel.vue script
  await listen("about:open", () => {
    activeTab.value = "about"; // ✅ 收到事件直接切到about，不再停在通用设置
  });
});

const handleClose = () => {
  WebviewWindow.getCurrent().hide();
};
</script>

<style scoped>
.setting-window {
  width: 100vw;
  height: 100vh;
  display: flex;
  /* 调高不透明度，不要太透 */
  background: rgba(24, 24, 24, 0.92);
  backdrop-filter: blur(16px);
  color: #fff;
  font-family: "Segoe UI Variable", "Segoe UI", system-ui, sans-serif;
}

/* 左侧菜单 */
.sidebar {
  width: 120px;
  border-right: 1px solid rgba(255, 255, 255, 0.1);
  padding: 16px 0;
  background: rgba(0, 0, 0, 0.2);
}
.menu-item {
  padding: 10px 20px;
  font-size: 13px;
  cursor: pointer;
  transition: background 0.15s;
  color: rgba(255, 255, 255, 0.7);
}
.menu-item:hover {
  background: rgba(255, 255, 255, 0.06);
}
.menu-item.active {
  background: rgba(0, 120, 212, 0.2);
  color: #fff;
  border-left: 2px solid #0078d4;
}

/* 右侧内容 */
.content-area {
  flex: 1;
  display: flex;
  flex-direction: column;
}
.content-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 16px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
}
.title {
  font-size: 14px;
  font-weight: 600;
}
.close-btn {
  background: transparent;
  border: none;
  color: #fff;
  font-size: 20px;
  cursor: pointer;
  line-height: 1;
  width: 24px;
  height: 24px;
  border-radius: 4px;
  transition: background 0.15s;
}
.close-btn:hover {
  background: rgba(255, 255, 255, 0.1);
}

.content-body {
  flex: 1;
  padding: 20px;
  font-size: 13px;
}
.setting-row {
  display: flex;
  align-items: center;
  gap: 8px;
  color: rgba(255, 255, 255, 0.8);
  cursor: pointer;
}

/* 关于页样式 */
.about {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
}
.app-name {
  font-size: 20px;
  font-weight: 600;
  margin-bottom: 6px;
}
.app-desc {
  font-size: 12px;
  color: rgba(255, 255, 255, 0.5);
  margin-bottom: 24px;
}
.info-list {
  width: 100%;
  max-width: 220px;
}
.info-item {
  display: flex;
  justify-content: space-between;
  padding: 6px 0;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  font-size: 12px;
}
.info-item .label {
  color: rgba(255, 255, 255, 0.5);
}
.info-item .value {
  color: rgba(255, 255, 255, 0.9);
}
</style>
