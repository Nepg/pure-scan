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
.result-panel {
  position: absolute;
  width: 520px;
  display: flex;
  flex-direction: column;
  z-index: 20;
  overflow: hidden;
  background: var(--panel-background);
  backdrop-filter: blur(var(--panel-blur));
  -webkit-backdrop-filter: blur(var(--panel-blur));
  border: 1px solid var(--panel-border-color);
  border-radius: var(--radius-md);
  box-shadow: var(--shadow-panel);
  animation: panel-enter var(--duration-normal) var(--ease-standard) both;
  color: var(--text-primary);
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

.copy-toast {
  position: absolute;
  z-index: 99;
  font-size: 12px;
  white-space: nowrap;
  padding: 4px 10px;
  border-radius: var(--radius-xs);
  background: rgba(0, 0, 0, 0.82);
  color: var(--text-primary);
  pointer-events: none;
}

.fade-local-enter-active,
.fade-local-leave-active {
  transition: opacity var(--duration-fast) var(--ease-standard);
}
.fade-local-enter-from,
.fade-local-leave-to {
  opacity: 0;
}

.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 12px 10px 18px;
  cursor: move;
  border-bottom: 1px solid var(--stroke-normal);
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
  color: var(--text-primary);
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
  color: var(--text-secondary);
  background-color: var(--bg-hover-subtle);
  border-radius: var(--radius-pill);
  line-height: 1;
}

.caption-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  border: none;
  border-radius: var(--radius-xs);
  background: transparent;
  color: var(--text-secondary);
  cursor: default;
  outline: none;
  transition:
    background-color var(--duration-fast) var(--ease-standard),
    color var(--duration-fast) var(--ease-standard);
}
.caption-btn svg {
  width: 14px;
  height: 14px;
}
.caption-btn:hover {
  background-color: rgba(255, 69, 69, 0.22);
  color: var(--text-primary);
}
.caption-btn:active {
  background-color: var(--bg-pressed-subtle);
}

.panel-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 18px;
  border-top: 1px solid var(--stroke-normal);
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
  background-color: var(--color-accent);
  border: 1px solid transparent;
  border-bottom-color: rgba(0, 0, 0, 0.15);
  border-radius: var(--radius-xs);
  cursor: default;
  outline: none;
  transition:
    background-color var(--duration-fast) var(--ease-standard),
    opacity var(--duration-fast) var(--ease-standard);
}
.accent-btn:hover {
  filter: brightness(1.15);
}
.accent-btn:active {
  filter: brightness(0.88);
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
  background-color: var(--color-danger);
  border: 1px solid transparent;
  border-bottom-color: rgba(0, 0, 0, 0.15);
  border-radius: var(--radius-xs);
  cursor: default;
  outline: none;
  transition:
    background-color var(--duration-fast) var(--ease-standard),
    opacity var(--duration-fast) var(--ease-standard);
}
.danger-btn:hover {
  filter: brightness(1.15);
}
.danger-btn:active {
  filter: brightness(0.88);
}
.danger-btn:disabled {
  opacity: 0.35;
  pointer-events: none;
}

.accent-btn > span,
.danger-btn > span {
  grid-area: 1 / 1;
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
  border-radius: var(--radius-xs);
  border: 1px solid var(--text-secondary);
  background-color: rgba(0, 0, 0, 0.28);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: #000;
  transition:
    background-color var(--duration-fast) var(--ease-standard),
    border-color var(--duration-fast) var(--ease-standard),
    transform var(--duration-fast) var(--ease-standard);
}
.checkbox-mark {
  width: 14px;
  height: 14px;
  opacity: 0;
  transform: scale(0.8);
  transition:
    opacity var(--duration-fast) var(--ease-standard),
    transform var(--duration-fast) var(--ease-standard);
}
.checkbox-dash {
  position: absolute;
  width: 8px;
  height: 2px;
  border-radius: var(--radius-xs);
  background-color: #000;
  opacity: 0;
}
.checkbox:hover .checkbox-box {
  background-color: var(--bg-hover-subtle);
}
.checkbox:hover input:checked + .checkbox-box,
.checkbox:hover input:indeterminate + .checkbox-box {
  background-color: var(--color-accent);
}
.checkbox input:checked + .checkbox-box,
.checkbox input:indeterminate + .checkbox-box {
  background-color: var(--color-accent);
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
  outline: 2px solid var(--text-primary);
  outline-offset: 2px;
}
.checkbox-label {
  font-size: 14px;
  line-height: 20px;
  color: var(--text-primary);
}

.result-list {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
}

.result-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 8px 18px;
  min-height: 52px;
  transition: background-color var(--duration-fast) var(--ease-standard);
}
.result-item:hover {
  background-color: var(--bg-hover-subtle);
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
  color: var(--text-secondary);
}
.item-is-url .item-text {
  color: #7cd1ff;
}
.item-hint .item-text {
  color: var(--text-tertiary);
  font-style: italic;
}

.item-flash-repeat {
  animation: flashRepeat 2000ms ease-out;
}
@keyframes flashRepeat {
  0% {
    background-color: color-mix(in srgb, var(--color-accent) 30%, transparent);
  }
  25% {
    background-color: color-mix(in srgb, var(--color-accent) 12%, transparent);
  }
  50% {
    background-color: color-mix(in srgb, var(--color-accent) 24%, transparent);
  }
  75% {
    background-color: color-mix(in srgb, var(--color-accent) 8%, transparent);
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
  border-radius: var(--radius-xs);
  background: transparent;
  color: var(--text-secondary);
  cursor: default;
  outline: none;
  transition:
    background-color var(--duration-fast) var(--ease-standard),
    color var(--duration-fast) var(--ease-standard);
}
.icon-btn svg {
  width: 17px;
  height: 17px;
  color: var(--text-primary);
}
.icon-btn:hover {
  background-color: var(--bg-hover-subtle);
}
.icon-btn:active {
  background-color: var(--bg-pressed-subtle);
}
.icon-btn:focus-visible {
  outline: 2px solid var(--text-primary);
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
  border-radius: var(--radius-md);
}
.result-list::-webkit-scrollbar-thumb:hover {
  background-color: rgba(255, 255, 255, 0.28);
  background-clip: content-box;
}
</style>
