<template>
  <div
    class="scan-overlay"
    @mousemove="handleMouseMove"
    @contextmenu.prevent="handleRightClick"
    @keydown.esc="handleExit"
    tabindex="0"
    ref="overlayRef"
  >
    <!-- 截图底图 -->
    <div
      class="screenshot-bg"
      :style="{ backgroundImage: `url(${screenImage})` }"
    ></div>
    <!-- 暗色遮罩 -->
    <div class="dark-mask"></div>

    <!-- 手动框选框 -->
    <div
      v-if="isSelecting || selectionBox.width"
      class="selection-box"
      :style="selectionStyle"
    ></div>

    <!-- 顶部工具栏 -->
    <TopToolbar
      @full-scan="handleFullScan"
      @manual-select="resetSelection"
      @exit="handleExit"
    />

    <!-- 结果面板 -->
    <ResultPanel
      v-if="resultList.length > 0"
      :results="resultList"
      :style="panelStyle"
      @close="handleExit"
      @copy="handleCopy"
      @open="handleOpenUrl"
      @delete="handleDeleteResult"
      @drag-start="handlePanelDragStart"
    />

    <!-- 设置弹窗 -->
    <div v-if="showSettings" class="settings-modal fluent-mica">
      <h3>设置</h3>
      <label class="setting-item">
        <input type="checkbox" v-model="autoCloseOnCopy" />
        <span>复制后自动关闭（仅单结果时生效）</span>
      </label>
      <button class="fluent-btn" @click="showSettings = false">关闭</button>
    </div>
  </div>
</template>

<script setup>
import { ref, reactive, computed, watch, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { Store } from "@tauri-apps/plugin-store";
import TopToolbar from "./TopToolbar.vue";
import ResultPanel from "./ResultPanel.vue";
import { scanImageFromCanvas } from "../utils/qrScanner";

const overlayRef = ref(null);
const screenImage = ref("");
const isSelecting = ref(false);
const selectionBox = reactive({ x: 0, y: 0, width: 0, height: 0 });
const resultList = ref([]);
const panelPosition = reactive({ x: 0, y: 0 });
const isDraggingPanel = ref(false);
const dragOffset = reactive({ x: 0, y: 0 });
const showSettings = ref(false);
const autoCloseOnCopy = ref(false);
let store = null;

// 处理鼠标按下
function handleMouseDown(e) {
  if (e.button !== 0) return;
  if (
    e.target.closest(".result-panel") ||
    e.target.closest(".top-toolbar") ||
    e.target.closest(".settings-modal")
  )
    return;
  isSelecting.value = true;
  selectionBox.x = e.clientX;
  selectionBox.y = e.clientY;
  selectionBox.width = 0;
  selectionBox.height = 0;
}

// 鼠标抬起，识别二维码
async function handleMouseUp(e) {
  if (!isSelecting.value) return;
  isSelecting.value = false;
  if (Math.abs(selectionBox.width) < 10 || Math.abs(selectionBox.height) < 10)
    return;

  const results = await scanSelectionArea();
  if (results.length > 0) {
    resultList.value = results;
    panelPosition.x = e.clientX;
    panelPosition.y = e.clientY + 10;
  }
}

// 全局键盘Esc
function handleGlobalKey(e) {
  if (e.key === "Escape") {
    handleExit();
  }
}

// 初始化：加载配置 + 监听原生事件
onMounted(async () => {
  store = await Store.load("settings.json");
  autoCloseOnCopy.value = (await store.get("autoCloseOnCopy")) || false;
  await listen("scan:open", initScan);
  await listen("settings:open", () => (showSettings.value = true));

  // ✅ 全部放到onMounted，此时DOM已经存在
  overlayRef.value?.addEventListener("mousedown", handleMouseDown);
  document.addEventListener("mouseup", handleMouseUp);
  window.addEventListener("keydown", handleGlobalKey);

  overlayRef.value?.focus();
  initScan();
});

// ✅ 组件销毁，移除监听，防止内存泄漏
onUnmounted(() => {
  overlayRef.value?.removeEventListener("mousedown", handleMouseDown);
  document.removeEventListener("mouseup", handleMouseUp);
  window.removeEventListener("keydown", handleGlobalKey);
});

// 初始化扫码：重新截图 + 重置状态
const initScan = async () => {
  resultList.value = [];
  Object.assign(selectionBox, { x: 0, y: 0, width: 0, height: 0 });
  screenImage.value = await invoke("capture_screen");
  overlayRef.value?.focus();
};

// 选框样式计算（支持反向拖拽）
const selectionStyle = computed(() => ({
  left: `${Math.min(selectionBox.x, selectionBox.x + selectionBox.width)}px`,
  top: `${Math.min(selectionBox.y, selectionBox.y + selectionBox.height)}px`,
  width: `${Math.abs(selectionBox.width)}px`,
  height: `${Math.abs(selectionBox.height)}px`,
}));

const panelStyle = computed(() => ({
  left: `${panelPosition.x}px`,
  top: `${panelPosition.y}px`,
}));

// 鼠标移动：更新选框/拖拽面板
const handleMouseMove = (e) => {
  if (isDraggingPanel.value) {
    panelPosition.x = e.clientX - dragOffset.x;
    panelPosition.y = e.clientY - dragOffset.y;
    return;
  }
  if (!isSelecting.value) return;
  selectionBox.width = e.clientX - selectionBox.x;
  selectionBox.height = e.clientY - selectionBox.y;
};

// 识别框选区域
const scanSelectionArea = async () => {
  const img = new Image();
  img.src = screenImage.value;
  await new Promise((resolve) => (img.onload = resolve));
  const canvas = document.createElement("canvas");
  const ctx = canvas.getContext("2d");
  const x = Math.min(selectionBox.x, selectionBox.x + selectionBox.width);
  const y = Math.min(selectionBox.y, selectionBox.y + selectionBox.height);
  const w = Math.abs(selectionBox.width);
  const h = Math.abs(selectionBox.height);
  canvas.width = w;
  canvas.height = h;
  ctx.drawImage(img, x, y, w, h, 0, 0, w, h);
  return scanImageFromCanvas(canvas);
};

// 全屏识别
const handleFullScan = async () => {
  const img = new Image();
  img.src = screenImage.value;
  await new Promise((resolve) => (img.onload = resolve));
  const canvas = document.createElement("canvas");
  const ctx = canvas.getContext("2d");
  canvas.width = img.width;
  canvas.height = img.height;
  ctx.drawImage(img, 0, 0);
  resultList.value = scanImageFromCanvas(canvas);
  panelPosition.x = window.innerWidth / 2 - 200;
  panelPosition.y = window.innerHeight / 2 - 150;
};

const resetSelection = () => {
  resultList.value = [];
  Object.assign(selectionBox, { width: 0, height: 0 });
};

// 右键退出逻辑：面板内不退出，遮罩空白处退出
const handleRightClick = (e) => {
  if (
    e.target.closest(".result-panel") ||
    e.target.closest(".top-toolbar") ||
    e.target.closest(".settings-modal")
  ) {
    return;
  }
  handleExit();
};

// 全局退出
const handleExit = async () => {
  await invoke("hide_scan_window");
};

// 复制结果 + 自动关闭逻辑
const handleCopy = async (text) => {
  await writeText(text);
  if (autoCloseOnCopy.value && resultList.value.length === 1) {
    handleExit();
  }
};

const handleOpenUrl = (url) => window.open(url, "_blank");
const handleDeleteResult = (index) => resultList.value.splice(index, 1);

// 面板拖拽
const handlePanelDragStart = (e) => {
  isDraggingPanel.value = true;
  dragOffset.x = e.clientX - panelPosition.x;
  dragOffset.y = e.clientY - panelPosition.y;
  const handleUp = () => {
    isDraggingPanel.value = false;
    document.removeEventListener("mouseup", handleUp);
  };
  document.addEventListener("mouseup", handleUp);
};

// 持久化设置
watch(autoCloseOnCopy, async (val) => {
  if (store) {
    await store.set("autoCloseOnCopy", val);
    await store.save();
  }
});
</script>

<style scoped>
.scan-overlay {
  position: fixed;
  inset: 0;
  width: 100vw;
  height: 100vh;
  outline: none;
  overflow: hidden;
}

.screenshot-bg {
  position: absolute;
  inset: 0;
  background-size: cover;
  background-position: center;
  z-index: 0;
}

.dark-mask {
  position: absolute;
  inset: 0;
  background: var(--color-bg-mask);
  z-index: 1;
}

.selection-box {
  position: absolute;
  border: 2px solid var(--color-accent);
  background: rgba(0, 120, 212, 0.1);
  z-index: 2;
  pointer-events: none;
}

.settings-modal {
  position: fixed;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  padding: 24px;
  z-index: 100;
  width: 320px;
}
.settings-modal h3 {
  margin-bottom: 16px;
  font-weight: 600;
  font-size: 16px;
}
.setting-item {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 20px;
  font-size: 14px;
  color: var(--color-text-secondary);
  cursor: pointer;
}
</style>
