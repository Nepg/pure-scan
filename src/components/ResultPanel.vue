<template>
  <div class="result-panel" ref="panelRef" :style="inlineStyle">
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
        >
          <path stroke="none" d="M0 0h24v24H0z" fill="none" />
          <path d="M18 6l-12 12" />
          <path d="M6 6l12 12" />
        </svg>
      </button>
    </header>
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
            <span class="checkbox-dash" />
          </span>
        </label>
        <div v-else class="item-check placeholder-check"></div>
        <span class="item-text" :title="item.text">{{ item.text }}</span>
        <div class="item-actions">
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
              fill="currentColor"
              class="icon icon-tabler icons-tabler-filled icon-tabler-external-link"
            >
              <path stroke="none" d="M0 0h24v24H0z" fill="none" />
              <path
                d="M12 5a1 1 0 0 1 0 2h-6a1 1 0 0 0 -1 1v10a1 1 0 0 0 1 1h10a1 1 0 0 0 1 -1v-6a1 1 0 0 1 2 0v6a3 3 0 0 1 -3 3h-10a3 3 0 0 1 -3 -3v-10a3 3 0 0 1 3 -3zm3 -2h5l.075 .003l.126 .017l.111 .03l.111 .044l.098 .052l.096 .067l.09 .08q .054 .053 .097 .112l.071 .11l.054 .114l.035 .105l.03 .148l.006 .118v5a1 1 0 0 1 -2 0v-2.586l-7.293 7.293a1 1 0 0 1 -1.414 -1.414l7.291 -7.293h-2.584a1 1 0 0 1 0 -2"
              />
            </svg>
          </button>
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
            >{{ t("btnCopySelected") }} (99)</span
          >
        </button>
        <button
          class="danger-btn"
          :disabled="selectedCount === 0"
          @click="handleDeleteSelected"
        >
          <span>{{ deleteSelectedText }}</span>
          <span class="btn-sizer" aria-hidden="true"
            >{{ t("btnDeleteSelected") }} (99)</span
          >
        </button>
      </div>
    </div>
    <!-- 复制操作悬浮toast，面板内部绝对定位，显示在按钮上方 -->
    <transition name="fade-local">
      <div v-if="copyToast.show" class="copy-toast" :style="copyToast.style">
        {{ copyToast.text }}
      </div>
    </transition>
  </div>
</template>

<script setup>
import { ref, computed, watch, onMounted, nextTick } from "vue";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { t } from "../locales/index.js";

const props = defineProps({
  results: { type: Array, default: () => [] },
});

const emit = defineEmits([
  "close",
  "open",
  "delete",
  "drag-start",
  "delete-selected",
  "copied",
]);

const selectedIndexes = ref([]);
const selectedCount = computed(() => selectedIndexes.value.length);

const effectiveSelectedItems = computed(() => {
  return selectedIndexes.value
    .map((i) => props.results[i])
    .filter((it) => !it.isHint);
});
const effectiveSelectedCount = computed(
  () => effectiveSelectedItems.value.length,
);

const isAllSelected = computed(() => {
  const realItems = props.results.filter((it) => !it.isHint);
  return (
    realItems.length > 0 && selectedIndexes.value.length === realItems.length
  );
});

const isPartiallySelected = computed(() => {
  const realItems = props.results.filter((it) => !it.isHint);
  return (
    selectedIndexes.value.length > 0 &&
    selectedIndexes.value.length < realItems.length
  );
});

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

const copyToast = ref({
  show: false,
  text: "",
  style: {},
});
let copyToastTimer = null;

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

const toggleSelectAll = () => {
  if (isAllSelected.value) {
    selectedIndexes.value = [];
  } else {
    selectedIndexes.value = props.results
      .map((_, i) => i)
      .filter((idx) => !props.results[idx].isHint);
  }
};

const copySelected = async (ev) => {
  const textLines = effectiveSelectedItems.value.map((it) => it.text);
  try {
    await writeText(textLines.join("\n"));
    showCopyToast(ev, t("toastCopySuccess"));
    emit("copied");
  } catch (err) {
    console.error("批量复制失败", err);
    showCopyToast(ev, t("toastCopyFail"));
  }
};

const handleItemCopy = async (ev, itemObj) => {
  try {
    await writeText(itemObj.text);
    showCopyToast(ev, t("toastCopySuccess"));
    // 复制成功，抛出copied事件，通知父组件判断是否自动关闭窗口
    emit("copied");
  } catch (err) {
    console.error("单条复制失败", err);
    showCopyToast(ev, t("toastCopyFail"));
  }
};

const handleDeleteSelected = () => {
  emit("delete-selected", [...selectedIndexes.value]);
  selectedIndexes.value = [];
};

const isUrl = (str) => /^https?:\/\/.+/i.test(str ?? "");

watch(
  () => props.results.length,
  (len) => {
    selectedIndexes.value = selectedIndexes.value.filter(
      (i) => i < len && !props.results[i].isHint,
    );
  },
);

// 保留原版DOM测量高度逻辑（不使用第二版LAYOUT常量）
const MAX_VISIBLE_ITEMS = 7;
const panelRef = ref(null);
const copySelectedBtnRef = ref(null);
const measuredMaxHeight = ref(null);
const inlineStyle = computed(() =>
  measuredMaxHeight.value ? { maxHeight: `${measuredMaxHeight.value}px` } : {},
);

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
watch(() => props.results.length, measureMaxHeight, { flush: "post" });
</script>

<style scoped>
/* ==========================================================================
   面板根容器
   ========================================================================== */
.result-panel {
  position: absolute;
  width: 520px;
  display: flex;
  flex-direction: column;

  background-color: var(--bg-surface);
  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg);
  box-shadow:
    0 8px 32px rgba(0, 0, 0, 0.4),
    0 2px 8px rgba(0, 0, 0, 0.2);

  /* 防止内部元素溢出圆角 */
  overflow: hidden;
  /* 确保面板自身在扫描遮罩层之上 */
  z-index: 20;
}

/* ==========================================================================
   标题栏 (支持拖拽)
   ========================================================================== */
.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 16px;
  height: 48px;
  border-bottom: 1px solid var(--border-subtle);
  cursor: grab;
  user-select: none;
}

.panel-header:active {
  cursor: grabbing;
}

.title-group {
  display: flex;
  align-items: center;
  gap: 8px;
}

.panel-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
}

.count-chip {
  display: flex;
  align-items: center;
  justify-content: center;
  min-width: 20px;
  height: 20px;
  padding: 0 6px;
  font-size: 12px;
  font-weight: 600;
  color: var(--text-secondary);
  background-color: var(--bg-surface-hover);
  border-radius: 10px;
}

/* 关闭按钮 */
.caption-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  background: transparent;
  border: none;
  border-radius: var(--radius-sm);
  color: var(--text-secondary);
  cursor: pointer;
  transition: all 0.15s ease;
}

.caption-btn:hover {
  background-color: rgba(255, 90, 90, 0.15);
  color: #ff5a5a;
}

.caption-btn svg {
  width: 16px;
  height: 16px;
}

/* ==========================================================================
   结果列表
   ========================================================================== */
.result-list {
  display: flex;
  flex-direction: column;
  padding: 8px 0;
  overflow-y: auto;
  /* 滚动条样式 (细长深色) */
  scrollbar-width: thin;
  scrollbar-color: #4a4a4a transparent;
}

/* 自定义滚动条以保证在各系统下表现一致 */
.result-list::-webkit-scrollbar {
  width: 10px;
}
.result-list::-webkit-scrollbar-track {
  background: transparent;
}
.result-list::-webkit-scrollbar-thumb {
  background-color: #4a4a4a;
  border-radius: 5px;
  border: 2px solid var(--bg-surface);
}
.result-list::-webkit-scrollbar-thumb:hover {
  background-color: #606060;
}

/* ==========================================================================
   列表项
   ========================================================================== */
.result-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 8px 16px;
  min-height: 36px;
  transition: background-color 0.15s ease;
}

.result-item:hover {
  background-color: var(--bg-surface-hover);
}

/* 网址样式 */
.result-item.item-is-url .item-text {
  color: var(--accent-primary);
  cursor: pointer;
}
.result-item.item-is-url .item-text:hover {
  text-decoration: underline;
}

/* 提示项样式 (不可选) */
.result-item.item-hint {
  opacity: 0.6;
}
.result-item.item-hint .item-text {
  font-style: italic;
  color: var(--text-secondary);
}

/* 文本内容截断 */
.item-text {
  flex: 1;
  font-size: 13px;
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

/* 重复项闪烁动画 */
.item-flash-repeat {
  animation: flash-bg 0.8s ease-out 2;
}

@keyframes flash-bg {
  0% {
    background-color: rgba(77, 184, 245, 0.3);
  }
  100% {
    background-color: transparent;
  }
}

/* ==========================================================================
   复选框 (自定义样式)
   ========================================================================== */
.checkbox {
  display: flex;
  align-items: center;
  cursor: pointer;
  user-select: none;
}

.checkbox input {
  display: none; /* 隐藏原生复选框 */
}

.checkbox-box {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  border: 1px solid var(--text-tertiary);
  border-radius: 4px;
  background-color: transparent;
  transition: all 0.15s ease;
}

/* 悬停状态 */
.checkbox:hover .checkbox-box {
  border-color: var(--text-secondary);
}

/* 选中状态 */
.checkbox input:checked + .checkbox-box {
  background-color: var(--accent-primary);
  border-color: var(--accent-primary);
}

/* 不确定状态 (全选处的横线) */
.checkbox input:indeterminate + .checkbox-box {
  background-color: var(--accent-primary);
  border-color: var(--accent-primary);
}

/* 对号图标 */
.checkbox-mark {
  width: 12px;
  height: 12px;
  color: #ffffff;
  stroke-width: 2;
  opacity: 0;
  transform: scale(0.5);
  transition: all 0.15s cubic-bezier(0.1, 0.9, 0.2, 1);
}

.checkbox input:checked + .checkbox-box .checkbox-mark {
  opacity: 1;
  transform: scale(1);
}

/* 横线图标 */
.checkbox-dash {
  display: none;
  width: 8px;
  height: 2px;
  background-color: #ffffff;
  border-radius: 1px;
}

.checkbox input:indeterminate + .checkbox-box .checkbox-mark {
  display: none;
}
.checkbox input:indeterminate + .checkbox-box .checkbox-dash {
  display: block;
}

/* 占位空白 (用于对齐) */
.placeholder-check {
  width: 16px;
  height: 16px;
  flex-shrink: 0;
}

/* ==========================================================================
   单项操作按钮
   ========================================================================== */
.item-actions {
  display: flex;
  align-items: center;
  gap: 4px;
  opacity: 0; /* 默认隐藏 */
  transition: opacity 0.15s ease;
}

.result-item:hover .item-actions {
  opacity: 1; /* 悬停列表项时显示 */
}

.icon-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  background: transparent;
  border: none;
  border-radius: var(--radius-sm);
  color: var(--text-secondary);
  cursor: pointer;
  transition: all 0.15s ease;
}

.icon-btn svg {
  width: 16px;
  height: 16px;
}

.icon-btn:hover {
  background-color: var(--bg-surface-active);
  color: var(--text-primary);
}

.icon-btn.accent:hover {
  color: var(--accent-primary);
}

.icon-btn.danger:hover {
  background-color: rgba(255, 90, 90, 0.15);
  color: #ff5a5a;
}

/* ==========================================================================
   底部操作条
   ========================================================================== */
.panel-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 16px;
  border-top: 1px solid var(--border-subtle);
  background-color: rgba(0, 0, 0, 0.1); /* 微微下沉的视觉感 */
}

.checkbox-label {
  font-size: 13px;
  color: var(--text-secondary);
  margin-left: 8px;
}

.action-btn-group {
  display: flex;
  gap: 8px;
}

/* 通用操作按钮 */
.accent-btn,
.danger-btn {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 32px;
  padding: 0 16px;
  border-radius: var(--radius-sm);
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.15s ease;
  border: 1px solid transparent;
}

.accent-btn:disabled,
.danger-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

/* 强调按钮 (复制) */
.accent-btn {
  background-color: var(--accent-primary);
  color: var(--text-on-accent);
}
.accent-btn:not(:disabled):hover {
  background-color: var(--accent-hover);
}
.accent-btn:not(:disabled):active {
  transform: scale(0.96);
}

/* 危险按钮 (删除) */
.danger-btn {
  background-color: transparent;
  color: var(--text-primary);
  border-color: var(--border-subtle);
}
.danger-btn:not(:disabled):hover {
  background-color: rgba(255, 90, 90, 0.15);
  border-color: transparent;
  color: #ff5a5a;
}
.danger-btn:not(:disabled):active {
  transform: scale(0.96);
}

/* 使用绝对定位和 visibility 隐藏用于撑开宽度的幽灵文本 */
.btn-sizer {
  visibility: hidden;
  height: 0;
  overflow: hidden;
  display: block;
}

/* 真实文本覆盖在上面 */
.accent-btn span:first-child,
.danger-btn span:first-child {
  position: absolute;
}

/* ==========================================================================
   局部 Toast
   ========================================================================== */
.copy-toast {
  position: absolute;
  z-index: 100;
  padding: 6px 12px;
  font-size: 12px;
  font-weight: 500;
  color: var(--text-primary);
  background-color: var(--bg-surface-active);
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
  pointer-events: none;
  white-space: nowrap;
}

/* 局部 Toast 动画 */
.fade-local-enter-active,
.fade-local-leave-active {
  transition:
    opacity 0.2s ease,
    transform 0.2s ease;
}
.fade-local-enter-from,
.fade-local-leave-to {
  opacity: 0;
  transform: translate(-50%, 4px); /* 向下微移 */
}
</style>

<style scoped>
/* ==========================================================================
   面板根容器
   ========================================================================== */
.result-panel {
  position: absolute;
  width: 520px;
  display: flex;
  flex-direction: column;

  /* 纯白面板底色 */
  background-color: var(--surface-panel);
  border: 1px solid var(--border-default);
  border-radius: var(--radius-lg);
  /* 使用全局大阴影，在灰色遮罩上干净地浮起 */
  box-shadow: var(--shadow-lg);

  overflow: hidden;
  z-index: var(--z-panel);
}

/* ==========================================================================
   标题栏 (支持拖拽)
   ========================================================================== */
.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 var(--space-4);
  height: 48px;
  border-bottom: 1px solid var(--border-subtle);
  cursor: grab;
  user-select: none;
}

.panel-header:active {
  cursor: grabbing;
}

.title-group {
  display: flex;
  align-items: center;
  gap: var(--space-2);
}

.panel-title {
  font-size: var(--font-size-lg);
  font-weight: var(--font-weight-semibold);
  color: var(--text-primary);
}

/* 数量标签 */
.count-chip {
  display: flex;
  align-items: center;
  justify-content: center;
  min-width: 20px;
  height: 20px;
  padding: 0 var(--space-2);
  font-size: var(--font-size-xs);
  font-weight: var(--font-weight-medium);
  color: var(--text-secondary);
  background-color: var(--neutral-100);
  border-radius: var(--radius-full);
}

/* 关闭按钮 */
.caption-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  background: transparent;
  border: none;
  border-radius: var(--radius-sm);
  color: var(--text-secondary);
  cursor: pointer;
  transition: all var(--duration-fast) var(--ease-standard);
}

.caption-btn:hover {
  background-color: var(--danger-subtle);
  color: var(--danger);
}

.caption-btn svg {
  width: 16px;
  height: 16px;
}

/* ==========================================================================
   结果列表
   ========================================================================== */
.result-list {
  display: flex;
  flex-direction: column;
  padding: var(--space-2) 0;
  /* 滚动条复用全局统一样式 */
  overflow-y: auto;
}

/* ==========================================================================
   列表项
   ========================================================================== */
.result-item {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  padding: var(--space-2) var(--space-4);
  min-height: 36px;
  transition: background-color var(--duration-fast) var(--ease-standard);
}

.result-item:hover {
  background-color: var(--surface-hover);
}

/* 网址样式 */
.result-item.item-is-url .item-text {
  color: var(--accent);
  cursor: pointer;
}
.result-item.item-is-url .item-text:hover {
  text-decoration: underline;
}

/* 提示项样式 (不可选) */
.result-item.item-hint {
  opacity: 0.7;
}
.result-item.item-hint .item-text {
  font-style: italic;
  color: var(--text-tertiary);
}

/* 文本内容截断 */
.item-text {
  flex: 1;
  font-size: var(--font-size-md);
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

/* 重复项闪烁动画 */
.item-flash-repeat {
  animation: flash-bg 0.8s ease-out 2;
}

@keyframes flash-bg {
  0% {
    background-color: var(--accent-subtle);
  }
  100% {
    background-color: transparent;
  }
}

/* ==========================================================================
   复选框 (自定义浅色样式)
   ========================================================================== */
.checkbox {
  display: flex;
  align-items: center;
  cursor: pointer;
  user-select: none;
}

.checkbox input {
  display: none;
}

.checkbox-box {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  /* 浅色模式下边框需要相对清晰 */
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-xs);
  background-color: var(--surface-panel);
  transition: all var(--duration-fast) var(--ease-standard);
}

/* 悬停状态 */
.checkbox:hover .checkbox-box {
  border-color: var(--text-secondary);
}

/* 选中/半选状态 */
.checkbox input:checked + .checkbox-box,
.checkbox input:indeterminate + .checkbox-box {
  background-color: var(--accent);
  border-color: var(--accent);
}

/* 对号图标 */
.checkbox-mark {
  width: 12px;
  height: 12px;
  color: var(--neutral-0);
  stroke-width: 2.5;
  opacity: 0;
  transform: scale(0.5);
  transition: all var(--duration-fast) var(--ease-standard);
}

.checkbox input:checked + .checkbox-box .checkbox-mark {
  opacity: 1;
  transform: scale(1);
}

/* 半选横线 */
.checkbox-dash {
  display: none;
  width: 8px;
  height: 2px;
  background-color: var(--neutral-0);
  border-radius: 1px;
}

.checkbox input:indeterminate + .checkbox-box .checkbox-mark {
  display: none;
}
.checkbox input:indeterminate + .checkbox-box .checkbox-dash {
  display: block;
}

/* 占位空白 */
.placeholder-check {
  width: 16px;
  height: 16px;
  flex-shrink: 0;
}

/* ==========================================================================
   单项操作按钮
   ========================================================================== */
.item-actions {
  display: flex;
  align-items: center;
  gap: var(--space-1);
  opacity: 0;
  transition: opacity var(--duration-fast) var(--ease-standard);
}

.result-item:hover .item-actions {
  opacity: 1;
}

.icon-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  background: transparent;
  border: none;
  border-radius: var(--radius-sm);
  color: var(--text-secondary);
  cursor: pointer;
  transition: all var(--duration-fast) var(--ease-standard);
}

.icon-btn svg {
  width: 16px;
  height: 16px;
}

.icon-btn:hover {
  background-color: var(--surface-active);
  color: var(--text-primary);
}

.icon-btn.accent:hover {
  color: var(--accent);
  background-color: var(--accent-subtle);
}

.icon-btn.danger:hover {
  background-color: var(--danger-subtle);
  color: var(--danger);
}

/* ==========================================================================
   底部操作条
   ========================================================================== */
.panel-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--space-3) var(--space-4);
  border-top: 1px solid var(--border-subtle);
  background-color: var(--neutral-25); /* 极浅灰底，与列表区微做区分 */
}

.checkbox-label {
  font-size: var(--font-size-sm);
  color: var(--text-secondary);
  margin-left: var(--space-2);
}

.action-btn-group {
  display: flex;
  gap: var(--space-2);
}

/* 通用操作按钮 */
.accent-btn,
.danger-btn {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: var(--control-height-md);
  padding: 0 var(--space-4);
  border-radius: var(--radius-sm);
  font-size: var(--font-size-md);
  font-weight: var(--font-weight-medium);
  cursor: pointer;
  transition: all var(--duration-fast) var(--ease-standard);
  border: 1px solid transparent;
}

.accent-btn:disabled,
.danger-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

/* 强调按钮 (复制) */
.accent-btn {
  background-color: var(--accent);
  color: var(--neutral-0);
}
.accent-btn:not(:disabled):hover {
  background-color: var(--accent-hover);
}
.accent-btn:not(:disabled):active {
  background-color: var(--accent-active);
  transform: scale(0.97);
}

/* 危险按钮 (删除) - 浅色模式下使用描边样式更干净 */
.danger-btn {
  background-color: transparent;
  color: var(--text-primary);
  border-color: var(--border-default);
}
.danger-btn:not(:disabled):hover {
  background-color: var(--danger-subtle);
  border-color: transparent;
  color: var(--danger);
}
.danger-btn:not(:disabled):active {
  transform: scale(0.97);
}

/* 防抖动幽灵文本 */
.btn-sizer {
  visibility: hidden;
  height: 0;
  overflow: hidden;
  display: block;
}

.accent-btn span:first-child,
.danger-btn span:first-child {
  position: absolute;
}

/* ==========================================================================
   局部 Toast
   ========================================================================== */
.copy-toast {
  position: absolute;
  z-index: var(--z-toast);
  padding: var(--space-2) var(--space-3);
  font-size: var(--font-size-sm);
  font-weight: var(--font-weight-medium);
  color: var(--text-primary);
  background-color: var(--surface-panel);
  border: 1px solid var(--border-default);
  border-radius: var(--radius-sm);
  box-shadow: var(--shadow-md);
  pointer-events: none;
  white-space: nowrap;
}

.fade-local-enter-active,
.fade-local-leave-active {
  transition:
    opacity var(--duration-fast) var(--ease-standard),
    transform var(--duration-fast) var(--ease-standard);
}
.fade-local-enter-from,
.fade-local-leave-to {
  opacity: 0;
  transform: translate(-50%, 4px);
}
</style>
