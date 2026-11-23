<template>
  <div
    class="scan-overlay"
    ref="overlayRef"
    @contextmenu.prevent="handleRightClick"
    tabindex="0"
  >
    <div class="dark-mask"></div>
    <div
      v-if="isSelecting || selectionBox.width || selectionBox.height"
      class="selection-box"
      :style="selectionStyle"
    ></div>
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
  try {
    const results = await scanSelectionArea();
    if (results.length > 0) {
      // ✅ 追加，不是覆盖！把新结果push进数组，保留历史
      resultList.value.push(...results);
      // 面板位置不变，不跳动；如果你想面板跟随新框，可以保留原来赋值
    }
  } catch (err) {
    console.error("识别出错", err);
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
  document.addEventListener("mousemove", handleMouseMove);
  document.addEventListener("mouseup", handleMouseUp);
  window.addEventListener("keydown", handleGlobalKey);

  overlayRef.value?.focus();
  initScan();
});

// ✅ 组件销毁，移除监听，防止内存泄漏
onUnmounted(() => {
  overlayRef.value?.removeEventListener("mousedown", handleMouseDown);
  document.removeEventListener("mousemove", handleMouseMove);
  document.removeEventListener("mouseup", handleMouseUp);
  window.removeEventListener("keydown", handleGlobalKey);
});

// 初始化扫码：重新截图 + 重置状态
// initScan依然调用capture_screen拿图片，只是不做背景渲染
const initScan = async () => {
  resultList.value = [];
  Object.assign(selectionBox, { x: 0, y: 0, width: 0, height: 0 });
  // 拿到截图base64，js内部用于二维码识别，不渲染页面背景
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
async function scanSelectionArea() {
  const img = new Image();
  img.src = screenImage.value;
  await new Promise((resolve) => (img.onload = resolve));

  const x = Math.min(selectionBox.x, selectionBox.x + selectionBox.width);
  const y = Math.min(selectionBox.y, selectionBox.y + selectionBox.height);
  const w = Math.abs(selectionBox.width);
  const h = Math.abs(selectionBox.height);

  // ✅ 核心保护：宽高太小直接return，不进canvas逻辑，避免0宽报错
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

// 全屏识别
const handleFullScan = async () => {
  if (!screenImage.value) return;
  const img = new Image();
  img.src = screenImage.value;
  await new Promise((resolve) => (img.onload = resolve));
  const canvas = document.createElement("canvas");
  canvas.width = img.width;
  canvas.height = img.height;
  const ctx = canvas.getContext("2d");
  ctx.drawImage(img, 0, 0);
  const res = await scanImageFromCanvas(canvas);
  if (res.length > 0) {
    // ✅ 全屏识别同样追加，不覆盖旧列表
    resultList.value.push(...res);
    panelPosition.x = 200;
    panelPosition.y = 200;
  } else {
    console.log("全屏识别：没有找到二维码");
  }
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

// const handleOpenUrl = async (url) => {
//   await open(url);
// };
const handleOpenUrl = async (url) => {
  console.log("准备打开链接：", url);
  // 后续装好插件再恢复 await openUrl(url)
};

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
