<template>
  <div
    class="scan-overlay"
    :class="{ 'is-ready': screenReady, 'ui-locked': isSelecting }"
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

    <!-- 识别成功的四边形框 -->
    <div
      v-for="m in barcodeMarkers"
      :key="m.key"
      class="barcode-marker-box"
      :style="m.style"
    />
    <TopToolbar @manual-select="resetSelection" @exit="handleExit" />
    <Transition name="panel-pop">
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
    </Transition>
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
import { openUrl } from "@tauri-apps/plugin-opener";
import { t } from "../locales/index.js";

const overlayRef = ref(null);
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

const sx = ref(1);
const sy = ref(1);

const barcodeMarkers = computed(() =>
  resultList.value
    .filter((item) => !item.isHint)
    .flatMap((item, i) =>
      (item.markers || []).map((style, j) => ({
        key: `${i}-${j}`,
        style,
      })),
    ),
);

let unlistenScanOpen = null;
let unlistenStore = null;
let unlistenPartial = null;
let unlistenFinished = null;
let toastTimer = null;

// 存储所有的扫描上下文
const scanContexts = new Map();
let scanTaskIdCounter = 0;

const toastMsg = ref("");
const toastStyle = ref({});

async function exitScanSession() {
  clearTimeout(toastTimer);
  toastMsg.value = "";
  toastStyle.value = {};

  isSelecting.value = false;
  showSelection.value = false;
  Object.assign(selectionBox, { x: 0, y: 0, width: 0, height: 0 });

  // 触发淡出，然后等待 CSS 动画执行完毕
  screenReady.value = false;
  await new Promise((resolve) => setTimeout(resolve, 180));

  resultList.value = [];
  isPanelDetached.value = false;
  isDraggingPanel.value = false;
  panelPosition.x = 0;
  panelPosition.y = 0;

  scanContexts.clear(); // 清理所有扫码上下文

  await invoke("clear_session_cache");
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

// 🌟 实时计算，跟随 resultList 的增删
const knownQrRegions = computed(() => {
  const regions = [];
  const margin = 10; // 保持之前的外扩容错
  for (const item of resultList.value) {
    if (item.isHint) continue;
    for (const box of item.markers || []) {
      regions.push({
        x: parseFloat(box.left) - margin,
        y: parseFloat(box.top) - margin,
        w: parseFloat(box.width) + margin * 2,
        h: parseFloat(box.height) + margin * 2,
      });
    }
  }
  return regions;
});
// 🌟 辅助函数：计算矩形差集（减法）
function subtractRect(rect, k) {
  // rect: 用户画的框 {x, y, w, h}
  // k: 已知区域 {x, y, w, h}
  // 如果不相交，直接返回原区域
  if (
    rect.x >= k.x + k.w ||
    rect.x + rect.w <= k.x ||
    rect.y >= k.y + k.h ||
    rect.y + rect.h <= k.y
  ) {
    return [rect];
  }

  const res = [];
  // 上侧切块
  if (rect.y < k.y) {
    res.push({ x: rect.x, y: rect.y, w: rect.w, h: k.y - rect.y });
  }
  // 下侧切块
  const rectBottom = rect.y + rect.h;
  const kBottom = k.y + k.h;
  if (rectBottom > kBottom) {
    res.push({ x: rect.x, y: kBottom, w: rect.w, h: rectBottom - kBottom });
  }

  // 计算中间高度（左右侧切块共享这个高度，避免重叠）
  const intersectY = Math.max(rect.y, k.y);
  const intersectH = Math.min(rectBottom, kBottom) - intersectY;

  if (intersectH > 0) {
    // 左侧切块
    if (rect.x < k.x) {
      res.push({ x: rect.x, y: intersectY, w: k.x - rect.x, h: intersectH });
    }
    // 右侧切块
    const rectRight = rect.x + rect.w;
    const kRight = k.x + k.w;
    if (rectRight > kRight) {
      res.push({
        x: kRight,
        y: intersectY,
        w: rectRight - kRight,
        h: intersectH,
      });
    }
  }
  return res;
}

// 🌟 辅助函数：从单个区域中剔除所有已知区域，返回剩下的可用小区域
function splitRegion(rect, knowns) {
  let currentRegions = [rect];
  for (const k of knowns) {
    let nextRegions = [];
    for (const r of currentRegions) {
      nextRegions.push(...subtractRect(r, k));
    }
    currentRegions = nextRegions;
  }
  // 过滤掉太小的碎片（物理像素宽高需要大于 20 才能被识别，这里在 CSS 阶段直接过滤掉，节省 invoke 开销）
  return currentRegions.filter(
    (r) => r.w * sx.value > 24 && r.h * sy.value > 24,
  );
}

// 子图坐标 → 屏幕 CSS 包围盒
function toCssBox(item, selX, selY) {
  const screenPx = item.points.map((p) => ({
    x: p.x + selX * sx.value,
    y: p.y + selY * sy.value,
  }));
  const xs = screenPx.map((p) => p.x);
  const ys = screenPx.map((p) => p.y);
  const minX = Math.min(...xs);
  const maxX = Math.max(...xs);
  const minY = Math.min(...ys);
  const maxY = Math.max(...ys);
  return {
    left: `${minX / sx.value}px`,
    top: `${minY / sy.value}px`,
    width: `${(maxX - minX) / sx.value}px`,
    height: `${(maxY - minY) / sy.value}px`,
  };
}

function addResultToList(newItem, actualX, actualY) {
  const box = toCssBox(newItem, actualX, actualY);
  const existIndex = resultList.value.findIndex(
    (item) => item.text === newItem.text,
  );

  if (existIndex === -1) {
    if (resultList.value.length >= MAX_RESULT_COUNT) return null;
    resultList.value.push({
      text: newItem.text,
      format: newItem.format,
      isHint: false,
      markers: [box],
    });
  } else {
    // 同一文本不同位置，补框
    const existItem = resultList.value[existIndex];
    const dup = (existItem.markers || []).some(
      (m) =>
        m.left === box.left &&
        m.top === box.top &&
        m.width === box.width &&
        m.height === box.height,
    );
    if (!dup) existItem.markers.push(box);
  }
  return box; // 🌟 返回 box 供调用方使用
}

async function handleMouseUp() {
  if (!isSelecting.value) return;
  isSelecting.value = false;
  const selX = Math.min(selectionBox.x, selectionBox.x + selectionBox.width);
  const selY = Math.min(selectionBox.y, selectionBox.y + selectionBox.height);
  const selW = Math.abs(selectionBox.width);
  const selH = Math.abs(selectionBox.height);
  showSelection.value = false;

  try {
    const scanCtx = await scanSelectionArea();
    if (!scanCtx.success && scanCtx.message) {
      showToast(scanCtx.message, selX, selY, selW, selH);
    }
  } catch (err) {
    console.error("识别出错", err);
    showToast(t("toastScanError"), selX, selY, selW, selH);
  }
}

async function scanSelectionArea() {
  const x = Math.min(selectionBox.x, selectionBox.x + selectionBox.width);
  const y = Math.min(selectionBox.y, selectionBox.y + selectionBox.height);
  const w = Math.abs(selectionBox.width);
  const h = Math.abs(selectionBox.height);
  if (w < 10 || h < 10) {
    return { success: false, message: t("toastNoQrCode") };
  }

  const baseMin = Math.min(w, h);
  const padPx = Math.max(24, baseMin * 0.25);
  const padCssX = padPx / sx.value;
  const padCssY = padPx / sy.value;

  const actualX = Math.max(0, x - padCssX);
  const actualY = Math.max(0, y - padCssY);
  const actualW = Math.min(window.innerWidth, x + w + padCssX) - actualX;
  const actualH = Math.min(window.innerHeight, y + h + padCssY) - actualY;

  // 🌟 核心逻辑：将当前框选区域与已有结果区域求差集，切成碎片
  const originalRect = { x: actualX, y: actualY, w: actualW, h: actualH };
  const regionsToScan = splitRegion(originalRect, knownQrRegions.value);

  // 如果全被挖空了，说明这块区域都被识别过了
  if (regionsToScan.length === 0) {
    return { success: false, message: "该区域内的二维码均已识别" };
  }

  let hasSuccess = false;
  let lastError = "";

  // 对切分出来的每个小碎片并发发起扫描
  for (const r of regionsToScan) {
    const taskId = `scan_${Date.now()}_${scanTaskIdCounter++}`;
    // 🌟 注意：这里存入的是切片后的子区域的左上角坐标
    scanContexts.set(taskId, { actualX: r.x, actualY: r.y });

    try {
      await invoke("scan_region_from_screen", {
        taskId,
        x: Math.round(r.x * sx.value),
        y: Math.round(r.y * sy.value),
        width: Math.round(r.w * sx.value),
        height: Math.round(r.h * sy.value),
      });
      hasSuccess = true;
    } catch (err) {
      scanContexts.delete(taskId);
      lastError = typeof err === "string" ? err : "未识别";
    }
  }

  return hasSuccess
    ? { success: true }
    : { success: false, message: lastError };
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
  scanContexts.clear(); // 每次打开清空上下文

  // 1. 坚决不显示遮罩
  screenReady.value = false;

  // 2. 抢在遮罩出来前，让 Rust 截取纯净原图
  try {
    const screenInfo = await invoke("capture_screen");
    sx.value = screenInfo.width / window.innerWidth;
    sy.value = screenInfo.height / window.innerHeight;
  } catch (err) {
    console.error("截图失败", err);
  }

  // 3. 图存好了，遮罩再优雅淡入
  screenReady.value = true;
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

  unlistenPartial = await listen("qr-partial-result", (event) => {
    const { taskId, item } = event.payload;
    const ctx = scanContexts.get(taskId);
    if (!ctx) return;

    // 🌟 直接添加到 resultList，knownQrRegions 会自动更新
    addResultToList(item, ctx.actualX, ctx.actualY);

    tasksWithResults.add(taskId);
  });

  // 🌟 监听扫描结束
  unlistenFinished = await listen("qr-scan-finished", (event) => {
    const { taskId } = event.payload;
    scanContexts.delete(taskId);

    // 如果彻底扫完了还是没结果，弹提示
    // 注意：这里用 setTimeout 微调一下，防止并发多个框同时报错刷屏
    setTimeout(() => {
      if (resultList.value.length === 0) {
        showToast(
          t("toastNoQrCode"),
          window.innerWidth / 2,
          window.innerHeight / 2,
          0,
          0,
        );
      }
    }, 50);
  });
});

onBeforeUnmount(() => {
  unlistenPartial?.();
  unlistenFinished?.();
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
   背景遮罩：未选中区域变暗
   ========================================================================== */
.dark-mask,
.mask-seg {
  position: absolute;
  background-color: var(--surface-scrim);
  pointer-events: none;

  /* 默认透明，并添加透明度过渡动画 */
  opacity: 0;
  transition: opacity 180ms ease-in-out;
}

/* 当添加了 is-ready 类时，遮罩平滑显示 */
.scan-overlay.is-ready .dark-mask,
.scan-overlay.is-ready .mask-seg {
  opacity: 1;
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

/* 条码识别标记框，和selection‑box一样行为，绿色描边 */
.barcode-marker-box {
  position: absolute;
  border: 2px solid var(--success);
  pointer-events: none;
  z-index: 11;
  background-color: color-mix(in srgb, var(--success) 8%, transparent);
}
/* 当正在框选，锁定子组件交互，鼠标可以穿透到下层画布 */
.scan-overlay.ui-locked :deep(.top-toolbar),
.scan-overlay.ui-locked :deep(.result-panel) {
  pointer-events: none !important;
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

/* ==========================================================================
   内部交互组件的入场与退场动画
   ========================================================================== */

/* 1. 顶部工具栏 */
.scan-overlay :deep(.top-toolbar) {
  opacity: 0;
  transform: translate(-50%, -15px);
  transition:
    opacity 200ms var(--ease-out),
    transform 200ms var(--ease-out);
  pointer-events: none;
}

.scan-overlay.is-ready :deep(.top-toolbar) {
  opacity: 1;
  transform: translate(-50%, 0);
  pointer-events: auto;
}

/* 3. 底部结果面板 */
.panel-pop-enter-active {
  transition:
    opacity 200ms var(--ease-out),
    transform 200ms var(--ease-out);
}
.panel-pop-leave-active {
  transition:
    opacity 150ms var(--ease-in-out),
    transform 150ms var(--ease-in-out);
}

/* 进场前的状态：向下偏移 15px，透明 */
.panel-pop-enter-from {
  opacity: 0;
  transform: translateY(15px);
}

/* 离场时的状态：略微缩小并向下偏移，显得很轻盈 */
.panel-pop-leave-to {
  opacity: 0;
  /* transform: translateY(10px) scale(0.98); */
}
</style>
