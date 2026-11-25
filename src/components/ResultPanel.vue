<template>
  <div class="result-panel" ref="panelRef" :style="inlineStyle" @mousedown.stop>
    <!-- 标题栏 -->
    <header class="panel-header" @mousedown="$emit('drag-start', $event)">
      <div class="title-group">
        <span class="panel-title">{{ t("panelTitleScanResult") }}</span>
        <span class="count-chip">{{ results.length }}</span>
      </div>
      <button
        class="caption-btn"
        :title="t('tooltipClose')"
        @click="$emit('close')"
      >
        <svg
          xmlns="http://www.w3.org/2000/svg"
          width="24"
          height="24"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
          class="icon icon-tabler icons-tabler-outline icon-tabler-x"
        >
          <path stroke="none" d="M0 0h24v24H0z" fill="none" />
          <path d="M18 6l-12 12" />
          <path d="M6 6l12 12" />
        </svg>
      </button>
    </header>
    <!-- 操作条 -->
    <div class="panel-actions">
      <label class="checkbox">
        <input
          type="checkbox"
          :checked="isAllSelected"
          :indeterminate.prop="isPartiallySelected"
          @change="toggleSelectAll"
        />
        <span class="checkbox-box">
          <svg class="checkbox-mark" viewBox="0 0 16 16" aria-hidden="true">
            <path
              d="M3.5 8.5l3 3 6-6"
              fill="none"
              stroke="currentColor"
              stroke-width="1.6"
              stroke-linecap="round"
              stroke-linejoin="round"
            />
          </svg>
          <span class="checkbox-dash" />
        </span>
        <span class="checkbox-label">{{ t("labelSelectAll") }}</span>
      </label>
      <div class="action-btn-group">
        <button
          ref="copySelectedBtnRef"
          class="accent-btn"
          :disabled="effectiveSelectedCount === 0"
          @click="copySelected($event)"
        >
          <span>{{ copySelectedText }}</span>
          <span class="btn-sizer" aria-hidden="true"
            >{{ t("btnCopySelected") }} (999)</span
          >
        </button>
        <button
          class="danger-btn"
          :disabled="selectedCount === 0"
          @click="handleDeleteSelected"
        >
          <span>{{ deleteSelectedText }}</span>
          <span class="btn-sizer" aria-hidden="true"
            >{{ t("btnDeleteSelected") }} (999)</span
          >
        </button>
      </div>
    </div>
    <!-- 结果列表 -->
    <div class="result-list">
      <div
        v-for="(item, index) in results"
        :key="index"
        class="result-item"
        :class="{
          'item-is-url': !item.isHint && isUrl(item.text),
          'item-hint': item.isHint,
          'item-flash-repeat': item._flashRepeat,
        }"
      >
        <label class="checkbox item-check" v-if="!item.isHint">
          <input type="checkbox" v-model="selectedIndexes" :value="index" />
          <span class="checkbox-box">
            <svg class="checkbox-mark" viewBox="0 0 16 16" aria-hidden="true">
              <path
                d="M3.5 8.5l3 3 6-6"
                fill="none"
                stroke="currentColor"
                stroke-width="1.6"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
            </svg>
          </span>
        </label>
        <div v-else class="item-check placeholder-check"></div>
        <span class="item-text" :title="item.text">{{ item.text }}</span>
        <div class="item-actions">
          <button
            v-if="!item.isHint"
            class="icon-btn"
            :title="t('tooltipCopy')"
            @click="handleItemCopy($event, item)"
          >
            <svg
              xmlns="http://www.w3.org/2000/svg"
              width="24"
              height="24"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              stroke-width="2"
              stroke-linecap="round"
              stroke-linejoin="round"
              class="icon icon-tabler icons-tabler-outline icon-tabler-copy"
            >
              <path stroke="none" d="M0 0h24v24H0z" fill="none" />
              <path
                d="M7 9.667a2.667 2.667 0 0 1 2.667 -2.667h8.666a2.667 2.667 0 0 1 2.667 2.667v8.666a2.667 2.667 0 0 1 -2.667 2.667h-8.666a2.667 2.667 0 0 1 -2.667 -2.667l0 -8.666"
              />
              <path
                d="M4.012 16.737a2.005 2.005 0 0 1 -1.012 -1.737v-10c0 -1.1 .9 -2 2 -2h10c.75 0 1.158 .385 1.5 1"
              />
            </svg>
          </button>
          <button
            v-if="!item.isHint && isUrl(item.text)"
            class="icon-btn accent"
            :title="t('tooltipOpenBrowser')"
            @click="$emit('open', item)"
          >
            <svg
              xmlns="http://www.w3.org/2000/svg"
              width="24"
              height="24"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              stroke-width="2"
              stroke-linecap="round"
              stroke-linejoin="round"
              class="icon icon-tabler icons-tabler-outline icon-tabler-external-link"
            >
              <path stroke="none" d="M0 0h24v24H0z" fill="none" />
              <path
                d="M12 6h-6a2 2 0 0 0 -2 2v10a2 2 0 0 0 2 2h10a2 2 0 0 0 2 -2v-6"
              />
              <path d="M11 13l9 -9" />
              <path d="M15 4h5v5" />
            </svg>
          </button>
          <button
            class="icon-btn danger"
            :title="t('tooltipDelete')"
            @click="$emit('delete', index)"
          >
            <svg
              xmlns="http://www.w3.org/2000/svg"
              width="24"
              height="24"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              stroke-width="2"
              stroke-linecap="round"
              stroke-linejoin="round"
              class="icon icon-tabler icons-tabler-outline icon-tabler-trash"
            >
              <path stroke="none" d="M0 0h24v24H0z" fill="none" />
              <path d="M4 7l16 0" />
              <path d="M10 11l0 6" />
              <path d="M14 11l0 6" />
              <path d="M5 7l1 12a2 2 0 0 0 2 2h8a2 2 0 0 0 2 -2l1 -12" />
              <path d="M9 7v-3a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v3" />
            </svg>
          </button>
        </div>
      </div>
    </div>

    <!-- 复制操作悬浮toast，面板内部绝对定位，显示在按钮上方 -->
    <div v-if="copyToast.show" class="copy-toast" :style="copyToast.style">
      {{ copyToast.text }}
    </div>
  </div>
</template>

<script setup>
import { ref, computed, watch, onMounted, nextTick } from "vue";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { t } from "../locales/index.js";

/**
 * 组件入参
 * results: 扫码结果数组，内部可能包含 isHint 标记的提示占位条目
 */
const props = defineProps({
  results: { type: Array, default: () => [] },
});

/**
 * 向外抛出事件给父组件 ScanOverlay.vue
 * close：关闭面板
 * copy：单条复制
 * open：打开链接
 * delete：删除单条
 * drag-start：面板开始拖拽
 * delete-selected：批量删除选中项
 */
const emit = defineEmits([
  "close",
  "copy",
  "open",
  "delete",
  "drag-start",
  "delete-selected",
]);

// 保存选中条目的下标索引集合
const selectedIndexes = ref([]);
const selectedCount = computed(() => selectedIndexes.value.length);

/**
 * 过滤掉 isHint 提示占位，只拿真实有效扫码结果
 */
const effectiveSelectedItems = computed(() => {
  return selectedIndexes.value
    .map((i) => props.results[i])
    .filter((it) => !it.isHint);
});
const effectiveSelectedCount = computed(
  () => effectiveSelectedItems.value.length,
);

// 全选状态：全部真实条目都被选中
const isAllSelected = computed(() => {
  const realItems = props.results.filter((it) => !it.isHint);
  return (
    realItems.length > 0 && selectedIndexes.value.length === realItems.length
  );
});

// 部分选中：有选中，但没选满全部真实条目
const isPartiallySelected = computed(() => {
  const realItems = props.results.filter((it) => !it.isHint);
  return (
    selectedIndexes.value.length > 0 &&
    selectedIndexes.value.length < realItems.length
  );
});

// 按钮文案：带上选中数量角标
const copySelectedText = computed(() => {
  return effectiveSelectedCount.value > 0
    ? `${t("btnCopySelected")} (${effectiveSelectedCount.value})`
    : t("btnCopySelected");
});
const deleteSelectedText = computed(() => {
  return selectedCount.value > 0
    ? `${t("btnDeleteSelected")} (${selectedCount.value})`
    : t("btnDeleteSelected");
});

// ========== 复制成功/失败 Toast 状态（面板内部悬浮提示） =========
const copyToast = ref({
  show: false,
  text: "",
  style: {},
});
let copyToastTimer = null;

/**
 * 复制操作toast，定位在触发按钮上方，相对panel容器做坐标换算
 * @param {Event} clickEvent 按钮点击event
 * @param {string} text 提示文案
 */
function showCopyToast(clickEvent, text) {
  clearTimeout(copyToastTimer);
  const btnRect = clickEvent.target.getBoundingClientRect();
  const panelRect = panelRef.value.getBoundingClientRect();
  copyToast.value = {
    show: true,
    text,
    style: {
      left: `${btnRect.left - panelRect.left + btnRect.width / 2}px`,
      bottom: `${panelRect.bottom - btnRect.top + 8}px`,
      transform: "translateX(-50%)",
    },
  };
  copyToastTimer = setTimeout(() => {
    copyToast.value.show = false;
  }, 1500);
}

/**
 * 全选 / 取消全选；忽略 isHint 占位条目，只操作真实结果
 */
const toggleSelectAll = () => {
  if (isAllSelected.value) {
    selectedIndexes.value = [];
  } else {
    selectedIndexes.value = props.results
      .map((_, i) => i)
      .filter((idx) => !props.results[idx].isHint);
  }
};

/**
 * 批量复制选中条目，多条用换行符拼接文本
 */
const copySelected = async (ev) => {
  const textLines = effectiveSelectedItems.value.map((it) => it.text);
  try {
    await writeText(textLines.join("\n"));
    showCopyToast(ev, t("toastCopySuccess"));
  } catch (err) {
    console.error("批量复制失败", err);
    showCopyToast(ev, t("toastCopyFail"));
  }
};

/**
 * 单条结果复制
 */
const handleItemCopy = async (ev, itemObj) => {
  try {
    await writeText(itemObj.text);
    showCopyToast(ev, t("toastCopySuccess"));
  } catch (err) {
    console.error("单条复制失败", err);
    showCopyToast(ev, t("toastCopyFail"));
  }
};

/**
 * 批量删除：抛出事件交给父组件处理，清空本地选中集合
 */
const handleDeleteSelected = () => {
  emit("delete-selected", [...selectedIndexes.value]);
  selectedIndexes.value = [];
};

/**
 * 简单判断字符串是否 http/https 链接
 */
const isUrl = (str) => /^https?:\/\/.+/i.test(str ?? "");

/**
 * 监听结果数组变化，自动清理已经失效的选中下标
 * 例如父组件删除某条后，部分index不再存在，过滤掉已删除、hint条目
 */
watch(
  () => props.results.length,
  (len) => {
    selectedIndexes.value = selectedIndexes.value.filter(
      (i) => i < len && !props.results[i].isHint,
    );
  },
);

// 列表最多同时可见条目数量，用来计算面板最大高度
const MAX_VISIBLE_ITEMS = 7;

const panelRef = ref(null);
const copySelectedBtnRef = ref(null);
// 运行时动态计算出来的面板最大高度
const measuredMaxHeight = ref(null);
const inlineStyle = computed(() =>
  measuredMaxHeight.value ? { maxHeight: `${measuredMaxHeight.value}px` } : {},
);

/**
 * 动态测量DOM：头部+操作栏+最多N条item高度，设置列表最大高度，超出滚动
 * nextTick保证DOM渲染完成后再读取offsetHeight
 */
const measureMaxHeight = () => {
  nextTick(() => {
    const root = panelRef.value;
    if (!root) return;
    const header = root.querySelector(".panel-header");
    const actions = root.querySelector(".panel-actions");
    const item = root.querySelector(".result-item");
    if (!header || !actions || !item) return;
    const list = root.querySelector(".result-list");
    const cs = getComputedStyle(list);
    const listPadding =
      parseFloat(cs.paddingTop) + parseFloat(cs.paddingBottom);

    measuredMaxHeight.value =
      header.offsetHeight +
      actions.offsetHeight +
      item.offsetHeight * MAX_VISIBLE_ITEMS +
      listPadding;
  });
};

onMounted(measureMaxHeight);
// 结果列表变更后，重新测量面板高度；flush:post等待DOM更新完毕
watch(() => props.results.length, measureMaxHeight, { flush: "post" });
</script>

<style scoped>
.result-panel {
  position: absolute;
  width: 520px;
  display: flex;
  flex-direction: column;
  z-index: 20;
  overflow: hidden;
  background: var(--flyout-bg);
  backdrop-filter: blur(var(--flyout-blur));
  -webkit-backdrop-filter: blur(var(--flyout-blur));
  border: 1px solid var(--flyout-border);
  border-radius: 8px;
  box-shadow: var(--shadow-flyout);
  animation: panel-enter 200ms cubic-bezier(0.2, 0, 0, 1);
  color: var(--win-text-1, var(--text-primary));
}
@keyframes panel-enter {
  from {
    opacity: 0;
    transform: scale(0.97);
  }
  to {
    opacity: 1;
    transform: scale(1);
  }
}

/* =========复制toast样式，面板内绝对定位，按钮上方弹出========= */
.copy-toast {
  position: absolute;
  z-index: 99;
  font-size: 12px;
  white-space: nowrap;
  padding: 4px 10px;
  border-radius: 4px;
  background: rgba(0, 0, 0, 0.82);
  color: #ffffff;
  animation: toastFadeIn 120ms ease-out;
  pointer-events: none;
}
@keyframes toastFadeIn {
  from {
    opacity: 0;
    transform: translateX(-50%) translateY(4px);
  }
  to {
    opacity: 1;
    transform: translateX(-50%) translateY(0);
  }
}

.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 12px 10px 18px;
  cursor: move;
  border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  flex-shrink: 0;
  height: 48px;
}
.title-group {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}
.panel-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--win-text-1, var(--text-primary));
}
.count-chip {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 20px;
  height: 18px;
  padding: 0 5px;
  font-size: 12px;
  font-weight: 600;
  color: var(--win-text-2, var(--text-secondary));
  background-color: rgba(255, 255, 255, 0.08);
  border-radius: 8px;
  line-height: 1;
}
.caption-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: var(--win-text-2, var(--text-secondary));
  cursor: default;
  outline: none;
  transition:
    background-color 80ms ease,
    color 80ms ease;
}
.caption-btn svg {
  width: 14px;
  height: 14px;
}
.caption-btn:hover {
  background-color: rgba(255, 69, 69, 0.22);
  color: var(--win-text-1, var(--text-primary));
}
.caption-btn:active {
  background-color: rgba(255, 255, 255, 0.04);
}
.panel-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 18px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  flex-shrink: 0;
  height: 52px;
}
.action-btn-group {
  display: flex;
  gap: 10px;
}
.accent-btn {
  display: inline-grid;
  place-items: center;
  height: 34px;
  padding: 0 10px;
  font-family: inherit;
  font-size: 13px;
  font-weight: 600;
  color: #000;
  background-color: var(--win-accent, var(--accent));
  border: 1px solid transparent;
  border-bottom-color: rgba(0, 0, 0, 0.15);
  border-radius: 4px;
  cursor: default;
  outline: none;
  transition:
    background-color 80ms ease,
    opacity 80ms ease;
}
.accent-btn:hover {
  background-color: #7ad7ff;
}
.accent-btn:active {
  background-color: #4fbce8;
}
.accent-btn:disabled {
  opacity: 0.35;
  pointer-events: none;
}
.danger-btn {
  display: inline-grid;
  place-items: center;
  height: 34px;
  padding: 0 10px;
  font-family: inherit;
  font-size: 13px;
  font-weight: 600;
  color: #fff;
  background-color: #c43838;
  border: 1px solid transparent;
  border-bottom-color: rgba(0, 0, 0, 0.15);
  border-radius: 4px;
  cursor: default;
  outline: none;
  transition:
    background-color 80ms ease,
    opacity 80ms ease;
}
.danger-btn:hover {
  background-color: #dd4444;
}
.danger-btn:active {
  background-color: #b02f2f;
}
.danger-btn:disabled {
  opacity: 0.35;
  pointer-events: none;
}
.accent-btn > span,
.danger-btn > span {
  grid-area: 1 / 1; /* 全部叠在第一格 */
  white-space: nowrap;
}
.btn-sizer {
  visibility: hidden;
  pointer-events: none;
  user-select: none;
}
.checkbox {
  display: inline-flex;
  align-items: center;
  gap: 12px;
  position: relative;
  cursor: default;
  outline: none;
}
.checkbox input {
  position: absolute;
  inset: 0;
  margin: 0;
  opacity: 0;
  cursor: inherit;
}
.checkbox-box {
  position: relative;
  width: 22px;
  height: 22px;
  border-radius: 4px;
  border: 1px solid rgba(255, 255, 255, 0.54);
  background-color: rgba(0, 0, 0, 0.28);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: #000;
  transition:
    background-color 80ms ease,
    border-color 80ms ease,
    transform 80ms ease;
}
.checkbox-mark {
  width: 14px;
  height: 14px;
  opacity: 0;
  transform: scale(0.8);
  transition:
    opacity 80ms ease,
    transform 80ms ease;
}
.checkbox-dash {
  position: absolute;
  width: 8px;
  height: 2px;
  border-radius: 1px;
  background-color: #000;
  opacity: 0;
}
.checkbox:hover .checkbox-box {
  background-color: rgba(255, 255, 255, 0.06);
}
.checkbox:hover input:checked + .checkbox-box,
.checkbox:hover input:indeterminate + .checkbox-box {
  background-color: #7ad7ff;
}
.checkbox input:checked + .checkbox-box,
.checkbox input:indeterminate + .checkbox-box {
  background-color: var(--win-accent, var(--accent));
  border-color: transparent;
}
.checkbox input:checked + .checkbox-box .checkbox-mark {
  opacity: 1;
  transform: scale(1);
}
.checkbox input:indeterminate + .checkbox-box .checkbox-dash {
  opacity: 1;
}
.checkbox input:active + .checkbox-box {
  transform: scale(0.92);
}
.checkbox input:focus-visible + .checkbox-box {
  outline: 2px solid var(--win-text-1, #fff);
  outline-offset: 2px;
}
.checkbox-label {
  font-size: 14px;
  line-height: 20px;
  color: var(--win-text-1, var(--text-primary));
}
.result-list {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  /* scrollbar-gutter: stable; */
}
.result-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 8px 18px;
  min-height: 52px;
  transition: background-color 80ms ease;
}
.result-item:hover {
  background-color: rgba(255, 255, 255, 0.04);
}
.item-check {
  flex-shrink: 0;
}
.placeholder-check {
  width: 22px;
  flex-shrink: 0;
}
.item-text {
  flex: 1;
  min-width: 0;
  font-size: 14px;
  line-height: 20px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--win-text-2, var(--text-secondary));
}
.item-is-url .item-text {
  color: #7cd1ff;
}
.item-hint .item-text {
  color: #999;
  font-style: italic;
}
/* 重复识别闪烁高亮 */
/* 重复识别闪烁高亮，使用系统accent蓝色，适配Fluent深色 */
.item-flash-repeat {
  animation: flashRepeat 2000ms ease-out;
}
@keyframes flashRepeat {
  0% {
    background-color: color-mix(in srgb, var(--win-accent) 30%, transparent);
  }
  25% {
    background-color: color-mix(in srgb, var(--win-accent) 12%, transparent);
  }
  50% {
    background-color: color-mix(in srgb, var(--win-accent) 24%, transparent);
  }
  75% {
    background-color: color-mix(in srgb, var(--win-accent) 8%, transparent);
  }
  100% {
    background-color: transparent;
  }
}
.item-actions {
  display: flex;
  gap: 2px;
  flex-shrink: 0;
}
.icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  padding: 0;
  border: none;
  border-radius: 4px;
  background: transparent;
  color: var(--win-text-2, var(--text-secondary));
  cursor: default;
  outline: none;
  transition:
    background-color 80ms ease,
    color 80ms ease;
}
.icon-btn svg {
  width: 17px;
  height: 17px;
  color: var(--win-text-1);
}
.icon-btn:hover {
  background-color: rgba(255, 255, 255, 0.08);
}
.icon-btn:active {
  background-color: rgba(255, 255, 255, 0.04);
}
.icon-btn:focus-visible {
  outline: 2px solid var(--win-text-1, #fff);
  outline-offset: 1px;
}
.icon-btn.accent:hover {
  background-color: rgba(96, 205, 255, 0.16);
  color: #7cd1ff;
}
.icon-btn.danger:hover {
  background-color: rgba(255, 99, 71, 0.16);
  color: #ff8a8a;
}
.result-list::-webkit-scrollbar {
  width: 12px;
}
.result-list::-webkit-scrollbar-track {
  background: transparent;
}
.result-list::-webkit-scrollbar-thumb {
  background-color: rgba(255, 255, 255, 0.14);
  border: 4px solid transparent;
  background-clip: content-box;
  border-radius: 6px;
}
.result-list::-webkit-scrollbar-thumb:hover {
  background-color: rgba(255, 255, 255, 0.28);
  background-clip: content-box;
}
</style>
