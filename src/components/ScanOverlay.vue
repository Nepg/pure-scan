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
import { openUrl } from "@tauri-apps/plugin-opener";

// =========全部变量声明放在最前面（setup顶层，禁止await在这里）=========
const overlayRef = ref(null);
const screenImage = ref("");
const showSelection = ref(false);

const isSelecting = ref(false);
const selectionBox = reactive({ x: 0, y: 0, width: 0, height: 0 });
const resultList = ref([]);
const panelPosition = reactive({ x: 0, y: 0 });
const isDraggingPanel = ref(false);
const dragOffset = reactive({ x: 0, y: 0 });
const showSettings = ref(false);
const autoCloseOnCopy = ref(false);
let store = null;
const decodedScreenImg = ref(null);
const handleExit = async () => {
  await exitScanSession();
};

// 关闭扫码会话
async function exitScanSession() {
  await invoke("hide_scan_window");
}

// 复制单条，每次实时读磁盘配置
async function handleCopy(text) {
  await writeText(text);
  const s = await Store.load("settings.json");
  const flag = (await s.get("autoCloseOnCopy")) || false;
  if (flag && resultList.value.length === 1) {
    await exitScanSession();
  }
}

// 打开链接
const handleOpenUrl = async (rawText) => {
  let url = rawText.trim();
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

function handleMouseDown(e) {
  if (e.button !== 0) return;
  if (
    e.target.closest(".result-panel") ||
    e.target.closest(".top-toolbar") ||
    e.target.closest(".settings-modal")
  )
    return;
  isSelecting.value = true;
  // ✅真正拖拽开始，才允许渲染选框
  showSelection.value = true;
  selectionBox.x = e.clientX;
  selectionBox.y = e.clientY;
  selectionBox.width = 0;
  selectionBox.height = 0;
}

async function handleMouseUp(e) {
  if (!isSelecting.value) return;
  isSelecting.value = false;
  // 拖拽结束，隐藏选框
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

function handleGlobalKey(e) {
  if (e.key === "Escape") {
    exitScanSession();
  }
}

const initScan = async () => {
  resultList.value = [];
  Object.assign(selectionBox, { x: 0, y: 0, width: 0, height: 0 });
  // 新会话：先屏蔽选框DOM渲染，防止旧状态闪烁
  showSelection.value = false;
  screenImage.value = await invoke("capture_screen");
  overlayRef.value?.focus();
};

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

const resetSelection = () => {
  resultList.value = [];
  Object.assign(selectionBox, { width: 0, height: 0 });
};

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

const handleDeleteResult = (index) => resultList.value.splice(index, 1);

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

// =========生命周期钩子全部写在这里，setup顶层，没有await在前面=========
onMounted(async () => {
  // 所有await全部放到onMounted内部！！！！
  store = await Store.load("settings.json");
  autoCloseOnCopy.value = (await store.get("autoCloseOnCopy")) || false;

  await listen("scan:open", initScan);
  await listen("settings:open", () => (showSettings.value = true));

  overlayRef.value?.addEventListener("mousedown", handleMouseDown);
  document.addEventListener("mousemove", handleMouseMove);
  document.addEventListener("mouseup", handleMouseUp);
  window.addEventListener("keydown", handleGlobalKey);
  overlayRef.value?.focus();
});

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
  cursor: crosshair; /* 十字选框光标，Snipaste同款 */
  user-select: none; /* 禁止选中文本 */
}

.dark-mask {
  position: absolute;
  inset: 0;
  background: rgba(0, 0, 0, 0.62);
  z-index: 1;
}

.selection-box {
  position: absolute;
  border: 2px solid #0078d4;
  box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.35);
  background: rgba(0, 120, 212, 0.08);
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
  background: rgba(26, 26, 26, 0.9);
  backdrop-filter: blur(16px);
  border: 1px solid rgba(255, 255, 255, 0.14);
  border-radius: 10px;
  color: #fff;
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
  color: rgba(255, 255, 255, 0.8);
  cursor: pointer;
}
.fluent-btn {
  background-color: #0078d4;
  color: #fff;
  border: none;
  padding: 6px 14px;
  border-radius: 6px;
  cursor: pointer;
}
.fluent-btn:hover {
  background-color: #0086ec;
}
</style>
