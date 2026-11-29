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

  // 交互状态
  isSelecting.value = false;
  showSelection.value = false;
  Object.assign(selectionBox, { x: 0, y: 0, width: 0, height: 0 });

  // 截图状态
  screenReady.value = false;
  screenImage.value = "";

  // ⭐ 会话结果与面板状态（之前漏的）
  resultList.value = [];
  isPanelDetached.value = false;
  isDraggingPanel.value = false;
  panelPosition.x = 0;
  panelPosition.y = 0;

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
      // 这里接收的是对象 newItem
      for (const newItem of scanRet.dataList) {
        // 用 newItem.text 去比对
        const existIndex = resultList.value.findIndex(
          (item) => item.text === newItem.text,
        );

        if (existIndex === -1) {
          if (resultList.value.length >= MAX_RESULT_COUNT) {
            showToast(t("toastResultMax"), selX, selY, selW, selH);
            continue;
          }

          // 存入新对象
          resultList.value.push({
            text: newItem.text,
            format: newItem.format,
            isHint: false,
          });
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

  const x = Math.min(selectionBox.x, selectionBox.x + selectionBox.width);
  const y = Math.min(selectionBox.y, selectionBox.y + selectionBox.height);
  const w = Math.abs(selectionBox.width);
  const h = Math.abs(selectionBox.height);

  if (w < 10 || h < 10) {
    return { success: false, dataList: [] };
  }

  // 计算 DPI 缩放比例（你的原图是物理像素，框选是 CSS 像素）
  const img = new Image();
  img.src = screenImage.value;
  await new Promise((resolve) => (img.onload = resolve));
  const sx = img.naturalWidth / window.innerWidth;
  const sy = img.naturalHeight / window.innerHeight;

  try {
    // 👇 直接把原图和物理坐标扔给 Rust
    const result = await invoke("scan_region_from_screen", {
      imageBase64: screenImage.value,
      x: Math.round(x * sx),
      y: Math.round(y * sy),
      width: Math.round(w * sx),
      height: Math.round(h * sy),
    });

    return {
      success: true,
      dataList: [result],
    };
  } catch (err) {
    console.error("识别失败:", err);
    return {
      success: false,
      dataList: [],
      message: typeof err === "string" ? err : "未识别到内容",
    };
  }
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
  z-index: 9999;
  cursor: crosshair;
  user-select: none;
  outline: none;
  overflow: hidden;
}

/* 悬停在内部交互组件上时，恢复默认指针 */
.scan-overlay :deep(.top-toolbar),
.scan-overlay :deep(.result-panel) {
  cursor: default;
}

/* ==========================================================================
   背景遮罩：未选中区域变暗 (不透明灰阶)
   ========================================================================== */
.dark-mask,
.mask-seg {
  position: absolute;
  /* 使用全局定义的面罩色：浅色主题下是一层淡淡的深灰黑 */
  background-color: var(--surface-scrim);
  /* 移除毛玻璃，保持绝对干净 */
  pointer-events: none;
}

.dark-mask {
  inset: 0;
}

/* ==========================================================================
   框选区域：高亮外框与微弱的内部填充
   ========================================================================== */
.selection-box {
  position: absolute;
  /* 使用全局强调色作为描边 */
  border: 1px solid var(--accent);
  /* 浅色模式下，内部填充一点点强调色的极淡底，让选区更醒目且不刺眼 */
  /* background-color: var(--accent-subtle); */
  pointer-events: none;
  z-index: 10;
}

/* ==========================================================================
   Toast 提示：居中显示识别结果
   ========================================================================== */
.scan-toast {
  position: absolute;
  z-index: 100;
  /* 纯白面板，不透明 */
  background-color: var(--surface-panel);
  color: var(--text-primary);
  font-size: var(--font-size-md);
  font-weight: var(--font-weight-medium);
  padding: var(--space-2) var(--space-4);
  border-radius: var(--radius-md);
  border: 1px solid var(--border-default);
  /* 使用全局大阴影，让白色卡片在灰色遮罩上浮起 */
  box-shadow: var(--shadow-lg);
  white-space: nowrap;
  pointer-events: none;

  /* 使用全局缓动函数和时长，弹出动画更加干脆 */
  animation: toast-fade-in var(--duration-base) var(--ease-out) forwards;
}

@keyframes toast-fade-in {
  from {
    opacity: 0;
    transform: translate(-50%, -40%) scale(0.96);
  }
  to {
    opacity: 1;
    transform: translate(-50%, -50%) scale(1);
  }
}
</style>
