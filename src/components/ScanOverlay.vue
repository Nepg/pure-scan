<template>
  <div
    class="scan-overlay"
    ref="overlayRef"
    @contextmenu.prevent="handleRightClick"
    tabindex="0"
  >
    <div class="dark-mask"></div>
    <div
      v-if="
        (isSelecting || selectionBox.width || selectionBox.height) &&
        showSelection
      "
      class="selection-box"
      :style="selectionStyle"
    ></div>

    <TopToolbar @manual-select="resetSelection" @exit="handleExit" />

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
    <div v-if="showSettings" class="settings-modal">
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
import { openUrl } from "@tauri-apps/plugin-opener";

// -------------- 变量定义 --------------
const overlayRef = ref(null);
const screenImage = ref("");
const showSelection = ref(false);
const isSelecting = ref(false);
const selectionBox = reactive({ x: 0, y: 0, width: 0, height: 0 });
const resultList = ref([]);
const isDraggingPanel = ref(false);
const dragOffset = reactive({ x: 0, y: 0 });
const showSettings = ref(false);
const autoCloseOnCopy = ref(false);

// ResultPanel 固定宽度，面板底边距离屏幕底部边距
const PANEL_WIDTH = 440;
const PANEL_BOTTOM_MARGIN = 28;
// 面板最大高度 540px（css写死max‑height:540）
const PANEL_MAX_HEIGHT = 540;

const panelPosition = reactive({
  x: 0,
  y: 0,
});

// 默认位置：水平居中，面板底边距离屏幕底部 PANEL_BOTTOM_MARGIN
function getBottomCenterPos() {
  const w = window.innerWidth;
  const h = window.innerHeight;
  return {
    x: (w - PANEL_WIDTH) / 2,
    // top = 屏幕高度 − 面板最大高度 − 底边边距
    y: h - PANEL_MAX_HEIGHT - PANEL_BOTTOM_MARGIN,
  };
}

let store = null;
let unlistenScanOpen = null;
let unlistenSettingsOpen = null;

// -------------- 工具函数 --------------
/** 关闭扫码会话，隐藏窗口 */
async function exitScanSession() {
  await invoke("hide_scan_window");
}

const handleExit = async () => {
  await exitScanSession();
};

/** 复制单条结果 */
async function handleCopy(text) {
  await writeText(text);
  // 使用内存store实例，不再每次重新load磁盘
  const flag = store ? (await store.get("autoCloseOnCopy")) || false : false;
  if (flag && resultList.value.length === 1) {
    await exitScanSession();
  }
}

/** 打开网页链接 */
const handleOpenUrl = async (rawText) => {
  const url = rawText.trim();
  if (!url.startsWith("http://") && !url.startsWith("https://")) {
    console.log("非网页链接，跳过打开");
    return;
  }
  try {
    await openUrl(url);
    await exitScanSession();
  } catch (err) {
    console.error("打开链接失败：", err);
  }
};

// -------------- 鼠标交互 --------------
function handleMouseDown(e) {
  if (e.button !== 0) return;
  if (
    e.target.closest(".result-panel") ||
    e.target.closest(".top-toolbar") ||
    e.target.closest(".settings-modal")
  )
    return;

  isSelecting.value = true;
  showSelection.value = true;
  selectionBox.x = e.clientX;
  selectionBox.y = e.clientY;
  selectionBox.width = 0;
  selectionBox.height = 0;
}

async function handleMouseUp() {
  if (!isSelecting.value) return;
  isSelecting.value = false;
  showSelection.value = false;

  try {
    const results = await scanSelectionArea();
    if (results.length > 0) {
      resultList.value.push(...results);
    }
  } catch (err) {
    console.error("识别出错", err);
  }
}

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

/** 键盘ESC退出 */
function handleGlobalKey(e) {
  if (e.key === "Escape") {
    exitScanSession();
  }
}

/** 右键点击遮罩退出 */
const handleRightClick = (e) => {
  if (
    e.target.closest(".result-panel") ||
    e.target.closest(".top-toolbar") ||
    e.target.closest(".settings-modal")
  ) {
    return;
  }
  exitScanSession();
};

// -------------- 扫码业务逻辑 --------------
/** 初始化扫码会话：重新截图，重置状态 */
const initScan = async () => {
  resultList.value = [];
  Object.assign(selectionBox, { x: 0, y: 0, width: 0, height: 0 });
  showSelection.value = false;

  // 重置：底部水平居中
  const pos = getBottomCenterPos();
  panelPosition.x = pos.x;
  panelPosition.y = pos.y;

  screenImage.value = await invoke("capture_screen");
  overlayRef.value?.focus();
};

/** 根据选框坐标，裁剪截图识别二维码 */
async function scanSelectionArea() {
  const img = new Image();
  img.src = screenImage.value;
  await new Promise((resolve) => (img.onload = resolve));

  const x = Math.min(selectionBox.x, selectionBox.x + selectionBox.width);
  const y = Math.min(selectionBox.y, selectionBox.y + selectionBox.height);
  const w = Math.abs(selectionBox.width);
  const h = Math.abs(selectionBox.height);

  if (w < 10 || h < 10) {
    console.log("选区太小，跳过识别");
    return [];
  }

  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext("2d");
  ctx.drawImage(img, x, y, w, h, 0, 0, w, h);

  const result = await scanImageFromCanvas(canvas);
  return result;
}

/** 清空选框与结果列表 */
const resetSelection = () => {
  resultList.value = [];
  Object.assign(selectionBox, { width: 0, height: 0 });
};

/** 删除单条结果 */
const handleDeleteResult = (index) => resultList.value.splice(index, 1);

/** 拖拽结果面板 */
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

// -------------- computed --------------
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

// -------------- 生命周期 --------------
onMounted(async () => {
  const pos = getBottomCenterPos();
  panelPosition.x = pos.x;
  panelPosition.y = pos.y;

  store = await Store.load("settings.json");
  autoCloseOnCopy.value = (await store.get("autoCloseOnCopy")) || false;

  unlistenScanOpen = await listen("scan:open", initScan);
  unlistenSettingsOpen = await listen(
    "settings:open",
    () => (showSettings.value = true),
  );

  overlayRef.value?.addEventListener("mousedown", handleMouseDown);
  document.addEventListener("mousemove", handleMouseMove);
  document.addEventListener("mouseup", handleMouseUp);
  window.addEventListener("keydown", handleGlobalKey);

  overlayRef.value?.focus();
});

// 设置弹窗内勾选变更，持久化保存
watch(autoCloseOnCopy, async (newVal) => {
  if (!store) return;
  try {
    await store.set("autoCloseOnCopy", newVal);
    await store.save();
    console.log("已保存配置 autoCloseOnCopy =", newVal);
  } catch (e) {
    console.error("保存设置失败", e);
  }
});

onUnmounted(() => {
  // 解绑tauri事件监听
  unlistenScanOpen?.();
  unlistenSettingsOpen?.();

  // 解绑DOM原生事件
  overlayRef.value?.removeEventListener("mousedown", handleMouseDown);
  document.removeEventListener("mousemove", handleMouseMove);
  document.removeEventListener("mouseup", handleMouseUp);
  window.removeEventListener("keydown", handleGlobalKey);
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
  cursor: crosshair;
  user-select: none;
}

.dark-mask {
  position: absolute;
  inset: 0;
  background: var(--mask-bg);
  z-index: 1;
}

.selection-box {
  position: absolute;
  border: 2px solid var(--accent);
  box-shadow:
    0 0 0 1px rgba(0, 0, 0, 0.6),
    inset 0 0 0 9999px rgba(0, 132, 255, 0.07);
  z-index: 2;
  pointer-events: none;
  border-radius: 2px;
}

.settings-modal {
  position: fixed;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  padding: 24px;
  z-index: 100;
  width: 340px;

  background: var(--flyout-bg);
  backdrop-filter: blur(var(--flyout-blur));
  -webkit-backdrop-filter: blur(var(--flyout-blur));
  border: 1px solid var(--flyout-border);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-flyout);
  color: var(--text-primary);
}

.settings-modal h3 {
  margin: 0 0 18px 0;
  font-weight: 600;
  font-size: 16px;
}

.setting-item {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 22px;
  font-size: 14px;
  color: var(--text-secondary);
  cursor: pointer;
}

.fluent-btn {
  background-color: var(--accent);
  color: #fff;
  border: none;
  padding: 6px 14px;
  border-radius: var(--radius-sm);
  cursor: pointer;
  transition: background var(--transition-fast);
}
.fluent-btn:hover {
  background-color: #0086ec;
}
</style>
