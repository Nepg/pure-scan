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
import { t } from "../locales/index.js";

// 全屏遮罩DOM引用
const overlayRef = ref(null);
// 完整屏幕截图base64图像
const screenImage = ref("");
const screenReady = ref(false);

// 框选选区状态
const showSelection = ref(false);
const isSelecting = ref(false);
const selectionBox = reactive({ x: 0, y: 0, width: 0, height: 0 });

// 扫码结果列表
const resultList = ref([]);
// 设置：复制后自动关闭窗口，从store读取
const autoCloseOnCopy = ref(false);

// 结果面板尺寸常量
const PANEL_WIDTH = 520;
const PANEL_BOTTOM_MARGIN = 28;
// 面板拖拽相关状态
const isDraggingPanel = ref(false);
const isPanelDetached = ref(false); // 是否脱离底部默认位置
const dragOffset = reactive({ x: 0, y: 0 });
const panelPosition = reactive({ x: 0, y: 0 });

// 数值限制工具函数
const clamp = (v, min, max) => Math.min(Math.max(v, min), max);

let store = null;
let unlistenScanOpen = null;
let unlistenStore = null;

/**
 * 退出一次扫码会话：清空状态、销毁toast、隐藏扫码窗口
 */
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

/**
 * 复制扫码结果；autoCloseOnCopy开启且仅有1条有效结果则自动关闭窗口
 */
async function handleCopy(itemObj) {
  if (itemObj.isHint) return;
  await writeText(itemObj.text);
  if (
    autoCloseOnCopy.value &&
    resultList.value.filter((i) => !i.isHint).length === 1
  ) {
    await exitScanSession();
  }
}

/**
 * 在浏览器打开http/https链接，打开成功后退出扫码
 */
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

/**
 * 判断鼠标点击是否命中交互组件（结果面板/顶部工具栏）
 * true：不触发框选逻辑
 */
function isInteractiveTarget(target) {
  return (
    target instanceof Element &&
    !!(target.closest(".result-panel") || target.closest(".top-toolbar"))
  );
}

/**
 * 鼠标按下：开始框选；避开面板/工具栏区域
 */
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

// 屏幕中间toast提示
const toastMsg = ref("");
const toastStyle = ref({});
let toastTimer = null;

/**
 * 在选区中心弹出toast，2s自动消失
 */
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

// 结果列表最大条数上限
const MAX_RESULT_COUNT = 100;

/**
 * 鼠标抬起：结束框选，裁剪选区图像执行二维码识别
 */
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
          // 重复识别：闪烁已有条目提示用户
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

/**
 * 根据框选坐标，从完整屏幕截图裁剪局部canvas，交给qrScanner识别
 * 选区过小(w/h<10)直接返回失败
 */
async function scanSelectionArea() {
  if (!screenImage.value) {
    return {
      success: false,
      dataList: [],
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
    };
  }
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  canvas.getContext("2d").drawImage(img, x, y, w, h, 0, 0, w, h);
  return scanImageFromCanvas(canvas);
}

/**
 * 鼠标移动：更新框选尺寸 / 拖拽结果面板
 */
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

/**
 * 全局键盘事件：ESC直接退出扫码会话
 */
function handleGlobalKey(e) {
  if (e.key === "Escape") exitScanSession();
}

/**
 * 右键点击遮罩，退出扫码（避开交互面板）
 */
const handleRightClick = (e) => {
  if (isInteractiveTarget(e.target)) return;
  exitScanSession();
};

/**
 * 初始化扫码会话：清空旧结果，调用后端截取全屏
 * 由 tauri事件 scan:open 触发
 */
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
  // 异步截图，不阻塞UI渲染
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

/**
 * 批量删除结果（接收倒序索引数组）
 */
const handleDeleteSelected = (indexArr) => {
  const sorted = [...indexArr].sort((a, b) => b - a);
  for (const idx of sorted) {
    resultList.value.splice(idx, 1);
  }
};

const handleDeleteResult = (index) => resultList.value.splice(index, 1);

/**
 * 结果面板拖拽开始；注册一次性mouseup结束拖拽
 */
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

// 框选选区CSS样式计算
const selectionStyle = computed(() => ({
  left: `${Math.min(selectionBox.x, selectionBox.x + selectionBox.width)}px`,
  top: `${Math.min(selectionBox.y, selectionBox.y + selectionBox.height)}px`,
  width: `${Math.abs(selectionBox.width)}px`,
  height: `${Math.abs(selectionBox.height)}px`,
}));

// 遮罩四块暗色蒙层：框选区域镂空透明，其余变暗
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

// 结果面板位置：默认底部居中 / 拖拽脱离后使用绝对坐标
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
  // 监听store外部变更同步设置状态
  try {
    unlistenStore = await store.onChange((key, value) => {
      if (key === "autoCloseOnCopy") autoCloseOnCopy.value = !!value;
    });
  } catch (e) {
    console.warn("store.onChange 不可用:", e);
  }
  // 监听后端 scan:open 事件，唤起初始化扫码
  unlistenScanOpen = await listen("scan:open", initScan);
  // 全局鼠标/键盘事件监听
  overlayRef.value?.addEventListener("mousedown", handleMouseDown);
  document.addEventListener("mousemove", handleMouseMove);
  document.addEventListener("mouseup", handleMouseUp);
  window.addEventListener("keydown", handleGlobalKey);
});

// 组件销毁：取消事件监听，防止内存泄漏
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
  animation: toast-in 160ms ease;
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
