<template>
  <div class="result-panel fluent-mica" @mousedown.stop>
    <!-- 标题行 -->
    <div class="panel-header" @mousedown="$emit('drag-start', $event)">
      <span class="panel-title">扫码结果 ({{ results.length }})</span>
      <button class="fluent-btn fluent-btn-danger" @click="$emit('close')">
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
        <span v-if="selectedCount > 0">已选 ({{ selectedCount }}) 个</span>
        <button
          class="fluent-btn"
          :disabled="selectedCount === 0"
          @click="copySelected"
        >
          复制已选
        </button>
      </div>
    </div>

    <!-- 结果列表 -->
    <div class="result-list">
      <div v-for="(item, index) in results" :key="index" class="result-item">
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
            class="item-btn"
            @click="$emit('open', item)"
          >
            打开
          </button>
          <button
            class="item-btn item-btn-delete"
            @click="$emit('delete', index)"
          >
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
  width: 420px;
  max-height: 520px;
  display: flex;
  flex-direction: column;
  z-index: 20;
  overflow: hidden;
  background: rgba(26, 26, 26, 0.9);
  backdrop-filter: blur(16px);
  border: 1px solid rgba(255, 255, 255, 0.14);
  border-radius: 10px;
  color: #ffffff;
  box-shadow: 0 8px 30px rgba(0, 0, 0, 0.45);
}

.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 12px 16px;
  cursor: move;
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
}
.panel-title {
  font-size: 14px;
  font-weight: 600;
  color: #fff;
}
.fluent-btn-danger {
  background: transparent;
  color: rgba(255, 255, 255, 0.75);
  border: none;
  width: 24px;
  height: 24px;
  border-radius: 4px;
  font-size: 18px;
  line-height: 1;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
}
.fluent-btn-danger:hover {
  background: rgba(255, 255, 255, 0.12);
  color: #fff;
}

.panel-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 16px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  font-size: 13px;
  color: rgba(255, 255, 255, 0.7);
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
.selected-info button {
  background: #0078d4;
  color: #fff;
  border: none;
  padding: 4px 10px;
  border-radius: 5px;
  cursor: pointer;
  font-size: 12px;
}
.selected-info button:disabled {
  opacity: 0.35;
  cursor: not-allowed;
}

.result-list {
  flex: 1;
  overflow‑y: auto;
  padding: 4px 0;
}
.result-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 16px;
  transition: background 0.15s;
}
.result-item:hover {
  background: rgba(255, 255, 255, 0.06);
}
.item-text {
  flex: 1;
  font-size: 13px;
  overflow: hidden;
  text‑overflow: ellipsis;
  white‑space: nowrap;
  color: rgba(255, 255, 255, 0.88);
}
.item‑actions {
  display: flex;
  gap: 6px;
  flex‑shrink: 0;
}
.item‑btn {
  padding: 3px 9px;
  font‑size: 12px;
  border: 1px solid rgba(255, 255, 255, 0.15);
  background: transparent;
  color: #54a8ff;
  cursor: pointer;
  border‑radius: 5px;
}
.item‑btn:hover {
  background: rgba(255, 255, 255, 0.08);
}
.item‑btn‑delete {
  color: #ff6464;
}

/* 滚动条美化 windows风格 */
.result‑list::-webkit‑scrollbar {
  width: 6px;
}
.result‑list::-webkit‑scrollbar‑thumb {
  background: rgba(255, 255, 255, 0.18);
  border‑radius: 3px;
}
.result‑list::-webkit‑scrollbar‑track {
  background: transparent;
}
</style>
