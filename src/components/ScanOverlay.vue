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
    <!-- Toast 瞬时提示 -->
    <div v-if="toastMsg" class="scan-toast" :style="toastStyle">
      {{ toastMsg }}
    </div>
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
  // 清除toast相关，防止后台倒计时乱弹
  clearTimeout(toastTimer);
  toastMsg.value = "";
  toastStyle.value = {};

  // 重置框选交互状态，防止下一次打开框选异常
  isSelecting.value = false;
  showSelection.value = false;
  Object.assign(selectionBox, { x: 0, y: 0, width: 0, height: 0 });

  screenReady.value = false;
  screenImage.value = ""; // 清空截图缓存
  await invoke("hide_scan_window");
}

const handleExit = async () => {
  await exitScanSession();
};

async function handleCopy(itemObj) {
  // 提示项禁止复制
  if (itemObj.isHint) return;
  await writeText(itemObj.text);
  if (
    autoCloseOnCopy.value &&
    resultList.value.filter((i) => !i.isHint).length === 1
  ) {
    await exitScanSession();
  }
}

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

// toast相关
const toastMsg = ref("");
const toastStyle = ref({});
let toastTimer = null;

/**
 * 在选区中心弹出toast；新toast出现会直接销毁旧的
 */
function showToast(msg, x, y, w, h) {
  // 重点：新提示到来，立刻干掉上一个toast，不要让旧DOM瞬移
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
          // ✅ 先判断总数上限
          if (resultList.value.length >= MAX_RESULT_COUNT) {
            showToast("结果数量已达上限(100条)", selX, selY, selW, selH);
            continue;
          }
          // 没重复、没超限，正常加入
          resultList.value.push({ text: newText, isHint: false });
        } else {
          // 重复，闪烁高亮
          showToast("已重复识别", selX, selY, selW, selH);
          const existItem = resultList.value[existIndex];
          existItem._flashRepeat = true;
          setTimeout(() => {
            existItem._flashRepeat = false;
          }, 2000);
        }
      }
    } else {
      showToast(scanRet.message ?? "未识别到二维码", selX, selY, selW, selH);
    }
  } catch (err) {
    console.error("识别出错", err);
    showToast("识别发生异常", selX, selY, selW, selH);
  }
}

async function scanSelectionArea() {
  // 截图还没完成直接返回空，不做识别
  if (!screenImage.value) {
    return {
      success: false,
      dataList: [],
      message: "屏幕截图尚未就绪",
    };
  }
  const img = new Image();
  img.src = screenImage.value;
  await new Promise((resolve) => (img.onload = resolve));
  const x = Math.min(selectionBox.x, selectionBox.x + selectionBox.width);
  const y = Math.min(selectionBox.y, selectionBox.y + selectionBox.height);
  const w = Math.abs(selectionBox.width);
  const h = Math.abs(selectionBox.height);
  if (w < 10 || h < 10) {
    return {
      success: false,
      dataList: [],
      message: "选区过小，请扩大框选区域",
    };
  }
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  canvas.getContext("2d").drawImage(img, x, y, w, h, 0, 0, w, h);
  // 现在 scanImageFromCanvas 返回对象
  return scanImageFromCanvas(canvas);
}

const handleMouseMove = (e) => {
  if (isDraggingPanel.value) {
    const panelEl = document.querySelector(".result-panel");
    if (!panelEl) return;
    // 完全不做边界限制，直接赋值，允许拖出屏幕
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
  // 旧：resultList.value = [] 已经清空数组，所以不需要遍历清除，这里保留原样即可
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
.scan-toast {
  position: absolute;
  padding: 8px 14px;
  background: rgba(0, 0, 0, 0.85);
  color: #fff;
  border-radius: 6px;
  font-size: 13px;
  pointer-events: none;
  z-index: 50;
  white-space: nowrap;
  animation: toast‑in 160ms ease;
}
@keyframes toast-in {
  from {
    opacity: 0;
    transform: translate(-50%, -40%);
  }
  to {
    opacity: 1;
    transform: translate(-50%, -50%);
  }
}
</style>
