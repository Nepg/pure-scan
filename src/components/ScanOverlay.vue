<template>
  <div
    class="scan-overlay"
    :class="{ 'is-ready': screenReady }"
    ref="overlayRef"
    @contextmenu.prevent="handleRightClick"
    tabindex="0"
  >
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
      @copied="onCopied"
      @open="handleOpenUrl"
      @delete="handleDeleteResult"
      @delete-selected="handleDeleteSelected"
      @drag-start="handlePanelDragStart"
    />
    <div v-if="toastMsg" class="scan-toast" :style="toastStyle">
      {{ toastMsg }}
    </div>
  </div>
</template>

<script setup>
import { ref, reactive, computed, onMounted, onBeforeUnmount } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { Store } from "@tauri-apps/plugin-store";
import TopToolbar from "./TopToolbar.vue";
import ResultPanel from "./ResultPanel.vue";
import { scanImageFromCanvas } from "../utils/qrScanner";
import { openUrl } from "@tauri-apps/plugin-opener";
import { t } from "../locales/index.js";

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

let unlistenScanOpen = null;
let unlistenStore = null;

async function exitScanSession() {
  clearTimeout(toastTimer);
  toastMsg.value = "";
  toastStyle.value = {};
  isSelecting.value = false;
  showSelection.value = false;
  Object.assign(selectionBox, { x: 0, y: 0, width: 0, height: 0 });
  screenReady.value = false;
  screenImage.value = "";
  await invoke("hide_scan_window");
}

const handleExit = async () => {
  await exitScanSession();
};

const onCopied = async () => {
  if (
    autoCloseOnCopy.value &&
    resultList.value.filter((i) => !i.isHint).length === 1
  ) {
    await exitScanSession();
  }
};

const handleOpenUrl = async (itemObj) => {
  if (itemObj.isHint) return;
  const url = itemObj.text.trim();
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

const toastMsg = ref("");
const toastStyle = ref({});
let toastTimer = null;

function showToast(msg, x, y, w, h) {
  clearTimeout(toastTimer);
  toastMsg.value = msg;
  toastStyle.value = {
    left: `${x + w / 2}px`,
    top: `${y + h / 2}px`,
    transform: "translate(-50%, -50%)",
  };
  toastTimer = setTimeout(() => {
    toastMsg.value = "";
  }, 2000);
}

const MAX_RESULT_COUNT = 100;

async function handleMouseUp() {
  if (!isSelecting.value) return;
  isSelecting.value = false;
  const selX = Math.min(selectionBox.x, selectionBox.x + selectionBox.width);
  const selY = Math.min(selectionBox.y, selectionBox.y + selectionBox.height);
  const selW = Math.abs(selectionBox.width);
  const selH = Math.abs(selectionBox.height);
  showSelection.value = false;
  try {
    const scanRet = await scanSelectionArea();
    if (scanRet.success && scanRet.dataList.length > 0) {
      for (const newText of scanRet.dataList) {
        const existIndex = resultList.value.findIndex(
          (item) => item.text === newText,
        );
        if (existIndex === -1) {
          if (resultList.value.length >= MAX_RESULT_COUNT) {
            showToast(t("toastResultMax"), selX, selY, selW, selH);
            continue;
          }
          resultList.value.push({ text: newText, isHint: false });
        } else {
          showToast(t("toastDuplicateResult"), selX, selY, selW, selH);
          const existItem = resultList.value[existIndex];
          existItem._flashRepeat = true;
          setTimeout(() => {
            existItem._flashRepeat = false;
          }, 2000);
        }
      }
    } else {
      showToast(t("toastNoQrCode"), selX, selY, selW, selH);
    }
  } catch (err) {
    console.error("识别出错", err);
    showToast(t("toastScanError"), selX, selY, selW, selH);
  }
}

async function scanSelectionArea() {
  if (!screenImage.value) {
    return { success: false, dataList: [] };
  }

  const img = new Image();
  img.src = screenImage.value;
  await new Promise((resolve) => (img.onload = resolve));

  const x = Math.min(selectionBox.x, selectionBox.x + selectionBox.width);
  const y = Math.min(selectionBox.y, selectionBox.y + selectionBox.height);
  const w = Math.abs(selectionBox.width);
  const h = Math.abs(selectionBox.height);

  if (w < 10 || h < 10) {
    return { success: false, dataList: [] };
  }

  // 【新版优点】DPI 物理像素与 CSS 像素换算
  const sx = img.naturalWidth / window.innerWidth;
  const sy = img.naturalHeight / window.innerHeight;

  const canvas = document.createElement("canvas");
  canvas.width = Math.round(w * sx);
  canvas.height = Math.round(h * sy);

  canvas
    .getContext("2d")
    .drawImage(
      img,
      x * sx,
      y * sy,
      w * sx,
      h * sy,
      0,
      0,
      canvas.width,
      canvas.height,
    );

  return scanImageFromCanvas(canvas);
}

const handleMouseMove = (e) => {
  if (isDraggingPanel.value) {
    const panelEl = document.querySelector(".result-panel");
    if (!panelEl) return;
    panelPosition.x = e.clientX - dragOffset.x;
    panelPosition.y = e.clientY - dragOffset.y;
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
  screenReady.value = true;
  (async () => {
    try {
      screenImage.value = await invoke("capture_screen");
    } catch (err) {
      console.error("截图失败", err);
    }
  })();
  overlayRef.value?.focus();
};

const resetSelection = () => {
  resultList.value = [];
  Object.assign(selectionBox, { width: 0, height: 0 });
  clearTimeout(toastTimer);
  toastMsg.value = "";
};

const handleDeleteSelected = (indexArr) => {
  const sorted = [...indexArr].sort((a, b) => b - a);
  for (const idx of sorted) {
    resultList.value.splice(idx, 1);
  }
};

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
  const store = await Store.load("settings.json");
  autoCloseOnCopy.value = !!(await store.get("autoCloseOnCopy"));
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

onBeforeUnmount(() => {
  unlistenScanOpen?.();
  unlistenStore?.();
  overlayRef.value?.removeEventListener("mousedown", handleMouseDown);
  document.removeEventListener("mousemove", handleMouseMove);
  document.removeEventListener("mouseup", handleMouseUp);
  window.removeEventListener("keydown", handleGlobalKey);
});
</script>

<style scoped>
/* ==========================================================================
   根容器：全屏覆盖，处理鼠标指针状态
   ========================================================================== */
.scan-overlay {
  position: fixed;
  inset: 0;
  z-index: 9999; /* 确保盖住所有内容 */
  cursor: crosshair; /* 默认十字准星，提示可以框选 */
  user-select: none; /* 防止框选时意外选中文本 */
  outline: none; /* 移除 tabindex="0" 带来的默认焦点框 */
  overflow: hidden;
}

/* 当鼠标悬停在内部交互组件（工具栏、面板）上时，恢复默认指针 */
.scan-overlay :deep(.top-toolbar),
.scan-overlay :deep(.result-panel) {
  cursor: default;
}

/* ==========================================================================
   背景遮罩：未选中区域变暗
   ========================================================================== */
.dark-mask,
.mask-seg {
  position: absolute;
  background-color: var(--bg-overlay); /* 全局变量：rgba(0, 0, 0, 0.6) */
  /* 略微增加一点模糊效果，提升质感 (可选) */
  backdrop-filter: blur(1px);
  /* 极其重要：让鼠标事件穿透遮罩，以便在遮罩上也能开始拖拽框选 */
  pointer-events: none;
}

/* 针对四块遮罩的过渡动画，让调整框选时更平滑 */
.mask-seg {
  transition: all 0.05s linear;
}

/* 未框选时的全屏暗色遮罩 */
.dark-mask {
  inset: 0;
}

/* ==========================================================================
   框选区域：高亮外框
   ========================================================================== */
.selection-box {
  position: absolute;
  border: 1px solid var(--accent-primary); /* 使用全局强调色 */
  /* 内部微微发光，增加立体感 */
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.2);
  /* 允许事件穿透，不影响拖拽 */
  pointer-events: none;
  /* 确保在遮罩层之上 */
  z-index: 10;
}

/* 如果希望框选区域内部也有亮色蒙版，可以加上这个（当前模板暂时只用边框）*/
/* 
.selection-box {
  background-color: rgba(255, 255, 255, 0.05);
}
*/

/* ==========================================================================
   Toast 提示：居中显示识别结果
   ========================================================================== */
.scan-toast {
  position: absolute;
  /* 层级需高于面板和框选区域 */
  z-index: 100;
  background-color: var(--bg-surface);
  color: var(--text-primary);
  font-size: 14px;
  font-weight: 500;
  padding: 8px 16px;
  border-radius: var(--radius-sm);
  border: 1px solid var(--border-subtle);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
  white-space: nowrap;
  pointer-events: none;

  /* 弹出动画 */
  animation: toast-fade-in 0.2s cubic-bezier(0.1, 0.9, 0.2, 1) forwards;
}

@keyframes toast-fade-in {
  from {
    opacity: 0;
    transform: translate(-50%, -40%) scale(0.95); /* 从下往上微弹 */
  }
  to {
    opacity: 1;
    transform: translate(-50%, -50%) scale(1);
  }
}
</style>
