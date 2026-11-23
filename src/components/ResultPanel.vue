<template>
  <div class="result-panel" @mousedown.stop>
    <!-- 标题行 -->
    <div class="panel-header" @mousedown="$emit('drag-start', $event)">
      <span class="panel-title">扫码结果 ({{ results.length }})</span>
      <button class="btn-close" @click="$emit('close')" title="关闭面板">
        ×
      </button>
    </div>

    <!-- 操作行 -->
    <div class="panel-actions">
      <label class="select-all">
        <input
          type="checkbox"
          :checked="isAllSelected"
          @change="toggleSelectAll"
        />
        <span>全选</span>
      </label>
      <div class="selected-info">
        <span v-if="selectedCount > 0">已选 ({{ selectedCount }})</span>
        <button
          class="btn-primary"
          :disabled="selectedCount === 0"
          @click="copySelected"
        >
          复制已选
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
        <input
          type="checkbox"
          v-model="selectedIndexes"
          :value="index"
          class="item-checkbox"
        />
        <span class="item-text" :title="item">{{ item }}</span>
        <div class="item-actions">
          <button class="item-btn" @click="$emit('copy', item)">复制</button>
          <button
            v-if="isUrl(item)"
            class="item-btn accent"
            @click="$emit('open', item)"
          >
            打开
          </button>
          <button class="item-btn danger" @click="$emit('delete', index)">
            删除
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed } from "vue";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";

const props = defineProps({ results: { type: Array, default: () => [] } });
const emit = defineEmits(["close", "copy", "open", "delete", "drag-start"]);

const selectedIndexes = ref([]);
const selectedCount = computed(() => selectedIndexes.value.length);

const isAllSelected = computed(
  () =>
    props.results.length > 0 &&
    selectedIndexes.value.length === props.results.length,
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

const isUrl = (text) => /^https?:\/\/.+/i.test(text);
</script>

<style scoped>
.result-panel {
  position: absolute;
  width: 440px;
  max-height: 540px;
  display: flex;
  flex-direction: column;
  z-index: 20;
  overflow: hidden;

  background: var(--flyout-bg);
  backdrop-filter: blur(var(--flyout-blur));
  -webkit-backdrop-filter: blur(var(--flyout-blur));
  border: 1px solid var(--flyout-border);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-flyout);

  animation: panel-enter 220ms cubic-bezier(0.2, 0, 0.2, 1);
}

@keyframes panel-enter {
  from {
    opacity: 0;
    transform: scale(0.96);
  }
  to {
    opacity: 1;
    transform: scale(1);
  }
}

.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 16px;
  cursor: move;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}
.panel-title {
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
}

.btn-close {
  background: transparent;
  border: none;
  width: 26px;
  height: 26px;
  border-radius: var(--radius-sm);
  color: var(--text-secondary);
  font-size: 18px;
  line-height: 1;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: background var(--transition-fast);
}
.btn-close:hover {
  background: rgba(255, 255, 255, 0.1);
  color: var(--text-primary);
}

.panel-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 16px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
  font-size: 13px;
  color: var(--text-secondary);
}

.select-all {
  display: flex;
  align-items: center;
  gap: 6px;
  cursor: pointer;
}

.selected-info {
  display: flex;
  gap: 8px;
  align-items: center;
}

.btn-primary {
  background: var(--accent);
  color: #fff;
  border: none;
  padding: 5px 11px;
  border-radius: var(--radius-sm);
  cursor: pointer;
  font-size: 12px;
  transition: opacity var(--transition-fast);
}
.btn-primary:disabled {
  opacity: 0.35;
  cursor: not-allowed;
}

.result-list {
  flex: 1;
  overflow-y: auto;
  padding: 4px 0;
}

.result-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 11px 16px;
  transition: background var(--transition-fast);
}
.result-item:hover {
  background: rgba(255, 255, 255, 0.06);
}

.item-text {
  flex: 1;
  font-size: 13px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text-secondary);
}
/* URL链接条目文字高亮 */
.item-is-url .item-text {
  color: #73b8ff;
}

.item-actions {
  display: flex;
  gap: 6px;
  flex-shrink: 0;
}

.item-btn {
  padding: 4px 10px;
  font-size: 12px;
  border: 1px solid rgba(255, 255, 255, 0.14);
  background: transparent;
  color: var(--text-secondary);
  cursor: pointer;
  border-radius: var(--radius-sm);
  transition: all var(--transition-fast);
}
.item-btn:hover {
  background: rgba(255, 255, 255, 0.08);
  color: var(--text-primary);
}
.item-btn.accent {
  border-color: rgba(0, 132, 255, 0.35);
  color: #73b8ff;
}
.item-btn.danger {
  border-color: rgba(255, 69, 69, 0.3);
  color: #ff7878;
}

/* 滚动条美化 */
.result-list::-webkit-scrollbar {
  width: 6px;
}
.result-list::-webkit-scrollbar-thumb {
  background: rgba(255, 255, 255, 0.16);
  border-radius: 3px;
}
.result-list::-webkit-scrollbar-track {
  background: transparent;
}
</style>
