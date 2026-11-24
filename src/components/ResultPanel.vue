<template>
  <div class="result-panel" ref="panelRef" :style="inlineStyle" @mousedown.stop>
    <!-- 标题栏 -->
    <header class="panel-header" @mousedown="$emit('drag-start', $event)">
      <div class="title-group">
        <span class="panel-title">扫码结果</span>
        <span class="count-chip">{{ results.length }}</span>
      </div>
      <button class="caption-btn" title="关闭" @click="$emit('close')">
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <path
            d="M4.5 4.5l7 7M11.5 4.5l-7 7"
            fill="none"
            stroke="currentColor"
            stroke-width="1.2"
            stroke-linecap="round"
          />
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
        <span class="checkbox-label">全选</span>
      </label>
      <div class="action-btn-group">
        <button
          class="accent-btn"
          :disabled="selectedCount === 0"
          @click="copySelected"
        >
          复制已选{{ selectedCount > 0 ? ` (${selectedCount})` : "" }}
        </button>
        <button
          class="danger-btn"
          :disabled="selectedCount === 0"
          @click="handleDeleteSelected"
        >
          删除已选{{ selectedCount > 0 ? ` (${selectedCount})` : "" }}
        </button>
      </div>
    </div>

    <!-- 结果列表 -->
    <div class="result-list">
      <div
        v-for="(item, index) in results"
        :key="index"
        class="result-item"
        :class="{ 'item-is-url': isUrl(item) }"
      >
        <label class="checkbox item-check">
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

        <span class="item-text" :title="item">{{ item }}</span>

        <div class="item-actions">
          <button class="icon-btn" title="复制" @click="$emit('copy', item)">
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <rect
                x="4.6"
                y="4.6"
                width="8"
                height="8"
                rx="1.2"
                fill="none"
                stroke="currentColor"
                stroke-width="1.2"
              />
              <path
                d="M6 4.6V3.2c0-.4.3-.7.7-.7h6c.4 0 .7.3.7.7v6c0 .4-.3.7-.7.7H11.4"
                fill="none"
                stroke="currentColor"
                stroke-width="1.2"
                stroke-linecap="round"
              />
            </svg>
          </button>

          <button
            v-if="isUrl(item)"
            class="icon-btn accent"
            title="在浏览器打开"
            @click="$emit('open', item)"
          >
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <path
                d="M9.5 3.5h3v3M12.5 3.5L7.3 8.7"
                fill="none"
                stroke="currentColor"
                stroke-width="1.3"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
              <path
                d="M11.5 9.2v2.8c0 .55-.45 1-1 1H4.2c-.55 0-1-.45-1-1V5.7c0-.55.45-1 1-1H7"
                fill="none"
                stroke="currentColor"
                stroke-width="1.3"
                stroke-linecap="round"
              />
            </svg>
          </button>

          <button
            class="icon-btn danger"
            title="删除"
            @click="$emit('delete', index)"
          >
            <svg viewBox="0 0 16 16" aria-hidden="true">
              <path
                d="M3 4.6h10M6.6 4.6V3.3c0-.4.3-.7.7-.7h1.4c.4 0 .7.3.7.7v1.3M5.1 4.6l.55 8.1c.03.47.42.83.89.83h2.92c.47 0 .86-.36.89-.83l.55-8.1"
                fill="none"
                stroke="currentColor"
                stroke-width="1.2"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
            </svg>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, watch, onMounted, nextTick } from "vue";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";

const props = defineProps({ results: { type: Array, default: () => [] } });
const emit = defineEmits([
  "close",
  "copy",
  "open",
  "delete",
  "drag-start",
  "delete-selected",
]);

const selectedIndexes = ref([]);
const selectedCount = computed(() => selectedIndexes.value.length);

const isAllSelected = computed(
  () =>
    props.results.length > 0 &&
    selectedIndexes.value.length === props.results.length,
);

const isPartiallySelected = computed(
  () =>
    selectedIndexes.value.length > 0 &&
    selectedIndexes.value.length < props.results.length,
);

const toggleSelectAll = () => {
  selectedIndexes.value = isAllSelected.value
    ? []
    : props.results.map((_, i) => i);
};

const copySelected = async () => {
  const text = selectedIndexes.value.map((i) => props.results[i]).join("\n");
  await writeText(text);
};
// 新增：删除已选
const handleDeleteSelected = () => {
  // 把选中索引数组抛给父组件
  emit("delete-selected", [...selectedIndexes.value]);
  // 清空选中状态
  selectedIndexes.value = [];
};
const isUrl = (text) => /^https?:\/\/.+/i.test(text);

// 结果被删/变更时，剔除越界索引，避免 selectedCount 与复制内容不同步
watch(
  () => props.results.length,
  (len) => {
    selectedIndexes.value = selectedIndexes.value.filter((i) => i < len);
  },
);

const MAX_VISIBLE_ITEMS = 7;

const panelRef = ref(null);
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
  width: 440px;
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

/* ============ 标题栏 ============ */
.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 8px 8px 16px;
  cursor: move;
  border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  flex-shrink: 0;
  height: 40px;
}

.title-group {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.panel-title {
  font-size: 13px;
  font-weight: 600;
  color: var(--win-text-1, var(--text-primary));
}

.count-chip {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 18px;
  height: 16px;
  padding: 0 5px;
  font-size: 11px;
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
  width: 32px;
  height: 32px;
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
  width: 12px;
  height: 12px;
}
.caption-btn:hover {
  background-color: rgba(255, 255, 255, 0.06);
  color: var(--win-text-1, var(--text-primary));
}
.caption-btn:active {
  background-color: rgba(255, 255, 255, 0.04);
}

/* ============ 操作条 ============ */
.panel-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 16px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  flex-shrink: 0;
  height: 44px;
}

.accent-btn {
  height: 28px;
  padding: 0 12px;
  font-family: inherit;
  font-size: 12px;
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
  cursor: default;
  pointer-events: none;
}
.panel-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 16px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  flex-shrink: 0;
  height: 44px;
}
.action-btn-group {
  display: flex;
  gap: 8px;
}
.accent-btn {
  height: 28px;
  padding: 0 12px;
  font-family: inherit;
  font-size: 12px;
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
  cursor: default;
  pointer-events: none;
}
.danger-btn {
  height: 28px;
  padding: 0 12px;
  font-family: inherit;
  font-size: 12px;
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
  cursor: default;
  pointer-events: none;
}

/* ============ WinUI3 CheckBox ============ */
.checkbox {
  display: inline-flex;
  align-items: center;
  gap: 8px;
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
  width: 20px;
  height: 20px;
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
  width: 12px;
  height: 12px;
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
  font-size: 13px;
  color: var(--win-text-1, var(--text-primary));
}

/* ============ 结果列表 ============ */
.result-list {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 4px 0;
  scrollbar-gutter: stable;
}

.result-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 16px;
  min-height: 44px;
  transition: background-color 80ms ease;
}
.result-item:hover {
  background-color: rgba(255, 255, 255, 0.04);
}

.item-check {
  flex-shrink: 0;
}

.item-text {
  flex: 1;
  min-width: 0;
  font-size: 13px;
  line-height: 20px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--win-text-2, var(--text-secondary));
}
.item-is-url .item-text {
  color: #7cd1ff;
}

.item-actions {
  display: flex;
  gap: 2px;
  flex-shrink: 0;
}

/* WinUI3 图标按钮 */
.icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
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
  width: 15px;
  height: 15px;
}
.icon-btn:hover {
  background-color: rgba(255, 255, 255, 0.08);
  color: var(--win-text-1, var(--text-primary));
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

/* ============ 滚动条 ============ */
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
