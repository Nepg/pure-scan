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

// 初始化：加载配置 + 监听原生事件
onMounted(async () => {
  store = await Store.load("settings.json");
  autoCloseOnCopy.value = (await store.get("autoCloseOnCopy")) || false;

  await listen("scan:open", initScan);

  overlayRef.value?.focus();

  // 鼠标事件统一放在 onMounted 里绑定，确保DOM已渲染
  overlayRef.value.addEventListener("mousedown", handleMouseDown);
  document.addEventListener("mouseup", handleMouseUp);

  initScan();
});

onUnmounted(() => {
  document.removeEventListener("mouseup", handleMouseUp);
});

// 鼠标按下：开始框选
const handleMouseDown = (e) => {
  if (e.button !== 0) return;
  // 点击面板、工具栏、弹窗内部不触发框选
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
};

// 鼠标抬起：结束框选并识别
const handleMouseUp = async (e) => {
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
};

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

// 右键退出逻辑优化
const handleRightClick = (e) => {
  e.preventDefault();
  // 点击面板、工具栏、弹窗内部不退出
  const clickInside =
    e.target.closest(".result-panel") ||
    e.target.closest(".top-toolbar") ||
    e.target.closest(".settings-modal");
  if (clickInside) return;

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
