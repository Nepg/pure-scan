<template>
  <div
    class="scan-overlay"
    :class="{ 'is-ready': screenReady }"
    ref="overlayRef"
    @contextmenu.prevent="handleRightClick"
    tabindex="0"
  >
    <!-- 有选区时遮罩拆 4 块，中间挖空 -->
    <template v-if="maskSegments">
      <div class="mask-seg" :style="maskSegments.top" />
      <div class="mask-seg" :style="maskSegments.bottom" />
      <div class="mask-seg" :style="maskSegments.left" />
      <div class="mask-seg" :style="maskSegments.right" />
    </template>
    <div v-else class="dark-mask" />

    <div
      v-if="showSelection && (selectionBox.width || selectionBox.height)"
      class="selection-box"
      :style="selectionStyle"
    />

    <TopToolbar @manual-select="resetSelection" @exit="handleExit" />

    <ResultPanel
      v-if="resultList.length > 0"
      :results="resultList"
      :style="panelStyle"
      @close="handleExit"
      @copy="handleCopy"
      @open="handleOpenUrl"
      @delete="handleDeleteResult"
      @delete-selected="handleDeleteSelected"
      @drag-start="handlePanelDragStart"
    />
  </div>
</template>

<script setup>
import { ref, reactive, computed, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { Store } from "@tauri-apps/plugin-store";
import TopToolbar from "./TopToolbar.vue";
import ResultPanel from "./ResultPanel.vue";
import { scanImageFromCanvas } from "../utils/qrScanner";
import { openUrl } from "@tauri-apps/plugin-opener";

const overlayRef = ref(null);
const screenImage = ref("");
const screenReady = ref(false);
const showSelection = ref(false);
const isSelecting = ref(false);
const selectionBox = reactive({ x: 0, y: 0, width: 0, height: 0 });
const resultList = ref([]);
const autoCloseOnCopy = ref(false);

const PANEL_WIDTH = 520;
const PANEL_BOTTOM_MARGIN = 28;

const isDraggingPanel = ref(false);
const isPanelDetached = ref(false);
const dragOffset = reactive({ x: 0, y: 0 });
const panelPosition = reactive({ x: 0, y: 0 });

const clamp = (v, min, max) => Math.min(Math.max(v, min), max);

let store = null;
let unlistenScanOpen = null;
let unlistenStore = null;

async function exitScanSession() {
  screenReady.value = false;
  screenImage.value = ""; // 清空截图缓存
  await invoke("hide_scan_window");
}

const handleExit = async () => {
  await exitScanSession();
};

async function handleCopy(text) {
  await writeText(text);
  if (autoCloseOnCopy.value && resultList.value.length === 1) {
    await exitScanSession();
  }
}

const handleOpenUrl = async (rawText) => {
  const url = rawText.trim();
  if (!url.startsWith("http://") && !url.startsWith("https://")) return;
  try {
    await openUrl(url);
    await exitScanSession();
  } catch (err) {
    console.error("打开链接失败：", err);
  }
};

function isInteractiveTarget(target) {
  return (
    target instanceof Element &&
    !!(target.closest(".result-panel") || target.closest(".top-toolbar"))
  );
}

function handleMouseDown(e) {
  if (e.button !== 0) return;
  if (isInteractiveTarget(e.target)) return;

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
    if (results.length > 0) resultList.value.push(...results);
  } catch (err) {
    console.error("识别出错", err);
  }
}

const handleMouseMove = (e) => {
  if (isDraggingPanel.value) {
    const panelEl = document.querySelector(".result-panel");
    if (!panelEl) return;
    const rect = panelEl.getBoundingClientRect();
    const maxX = Math.max(0, window.innerWidth - rect.width);
    const maxY = Math.max(0, window.innerHeight - rect.height);
    panelPosition.x = clamp(e.clientX - dragOffset.x, 0, maxX);
    panelPosition.y = clamp(e.clientY - dragOffset.y, 0, maxY);
    return;
  }
  if (!isSelecting.value) return;
  selectionBox.width = e.clientX - selectionBox.x;
  selectionBox.height = e.clientY - selectionBox.y;
};

function handleGlobalKey(e) {
  if (e.key === "Escape") exitScanSession();
}

const handleRightClick = (e) => {
  if (isInteractiveTarget(e.target)) return;
  exitScanSession();
};
const initScan = async () => {
  console.log("initScan");
  resultList.value = [];
  Object.assign(selectionBox, { x: 0, y: 0, width: 0, height: 0 });
  showSelection.value = false;
  isPanelDetached.value = false;
  isDraggingPanel.value = false;
  panelPosition.x = 0;
  panelPosition.y = 0;

  // ✅关键点：立刻打开遮罩，不要等截图，消除感知延迟
  screenReady.value = true;

  // 后台异步截图，不阻塞UI渲染
  (async () => {
    try {
      screenImage.value = await invoke("capture_screen");
    } catch (err) {
      console.error("截图失败", err);
    }
  })();

  overlayRef.value?.focus();
};

async function scanSelectionArea() {
  // 截图还没完成直接返回空，不做识别
  if (!screenImage.value) return [];

  const img = new Image();
  img.src = screenImage.value;
  await new Promise((resolve) => (img.onload = resolve));
  const x = Math.min(selectionBox.x, selectionBox.x + selectionBox.width);
  const y = Math.min(selectionBox.y, selectionBox.y + selectionBox.height);
  const w = Math.abs(selectionBox.width);
  const h = Math.abs(selectionBox.height);
  if (w < 10 || h < 10) return [];
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  canvas.getContext("2d").drawImage(img, x, y, w, h, 0, 0, w, h);
  return scanImageFromCanvas(canvas);
}

const resetSelection = () => {
  resultList.value = [];
  Object.assign(selectionBox, { width: 0, height: 0 });
};
/** 删除多条选中结果 */
const handleDeleteSelected = (indexArr) => {
  // 降序排序，先删大下标，防止数组下标偏移
  const sorted = [...indexArr].sort((a, b) => b - a);
  for (const idx of sorted) {
    resultList.value.splice(idx, 1);
  }
};
/** 删除单条结果*/
const handleDeleteResult = (index) => resultList.value.splice(index, 1);

const handlePanelDragStart = (e) => {
  const panelEl =
    e.target instanceof Element ? e.target.closest(".result-panel") : null;
  if (!panelEl) return;
  const rect = panelEl.getBoundingClientRect();
  if (!isPanelDetached.value) {
    panelPosition.x = rect.left;
    panelPosition.y = rect.top;
    isPanelDetached.value = true;
  }
  isDraggingPanel.value = true;
  dragOffset.x = e.clientX - panelPosition.x;
  dragOffset.y = e.clientY - panelPosition.y;
  const handleUp = () => {
    isDraggingPanel.value = false;
    document.removeEventListener("mouseup", handleUp);
  };
  document.addEventListener("mouseup", handleUp);
};

const selectionStyle = computed(() => ({
  left: `${Math.min(selectionBox.x, selectionBox.x + selectionBox.width)}px`,
  top: `${Math.min(selectionBox.y, selectionBox.y + selectionBox.height)}px`,
  width: `${Math.abs(selectionBox.width)}px`,
  height: `${Math.abs(selectionBox.height)}px`,
}));

// 4 块遮罩：选区中间保持原屏幕亮度
const maskSegments = computed(() => {
  if (!showSelection.value) return null;
  const w = Math.abs(selectionBox.width);
  const h = Math.abs(selectionBox.height);
  if (w < 2 && h < 2) return null;

  const x = Math.min(selectionBox.x, selectionBox.x + selectionBox.width);
  const y = Math.min(selectionBox.y, selectionBox.y + selectionBox.height);
  return {
    top: { left: "0", top: "0", width: "100%", height: `${y}px` },
    bottom: {
      left: "0",
      top: `${y + h}px`,
      width: "100%",
      height: `calc(100% - ${y + h}px)`,
    },
    left: { left: "0", top: `${y}px`, width: `${x}px`, height: `${h}px` },
    right: {
      left: `${x + w}px`,
      top: `${y}px`,
      width: `calc(100% - ${x + w}px)`,
      height: `${h}px`,
    },
  };
});

const panelStyle = computed(() => {
  if (isPanelDetached.value) {
    return {
      left: `${panelPosition.x}px`,
      top: `${panelPosition.y}px`,
      bottom: "auto",
    };
  }
  return {
    left: `calc(50% - ${PANEL_WIDTH / 2}px)`,
    bottom: `${PANEL_BOTTOM_MARGIN}px`,
    top: "auto",
  };
});

onMounted(async () => {
  store = await Store.load("settings.json");
  autoCloseOnCopy.value = (await store.get("autoCloseOnCopy")) || false;

  try {
    unlistenStore = await store.onChange((key, value) => {
      if (key === "autoCloseOnCopy") autoCloseOnCopy.value = !!value;
    });
  } catch (e) {
    console.warn("store.onChange 不可用:", e);
  }

  unlistenScanOpen = await listen("scan:open", initScan);

  overlayRef.value?.addEventListener("mousedown", handleMouseDown);
  document.addEventListener("mousemove", handleMouseMove);
  document.addEventListener("mouseup", handleMouseUp);
  window.addEventListener("keydown", handleGlobalKey);
});

onUnmounted(() => {
  unlistenScanOpen?.();
  unlistenStore?.();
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
  opacity: 0;
  visibility: hidden;
  transition: opacity 90ms linear;
}
.scan-overlay.is-ready {
  opacity: 1;
  visibility: visible;
}

.dark-mask,
.mask-seg {
  position: absolute;
  background: var(--mask-bg);
  z-index: 1;
  pointer-events: none;
}
.dark-mask {
  inset: 0;
}

.selection-box {
  position: absolute;
  border: 1.5px solid var(--win-accent, var(--accent));
  border-radius: 4px;
  box-shadow:
    0 0 0 1px rgba(0, 0, 0, 0.5),
    0 0 12px rgba(96, 205, 255, 0.25);
  z-index: 2;
  pointer-events: none;
}
</style>
