<template>
  <div class="top-toolbar fluent-mica">
    <button class="fluent-btn" @click="$emit('manual-select')">手动框选</button>
    <button class="fluent-btn fluent-btn-primary" @click="$emit('full-scan')">
      全屏识别
    </button>
    <button class="fluent-btn" @click="$emit('exit')">退出</button>
  </div>
</template>

<script setup>
defineEmits(["manual-select", "full-scan", "exit"]);
</script>

<style scoped>
.top-toolbar {
  position: fixed;
  top: 24px;
  left: 50%;
  transform: translateX(-50%);
  display: flex;
  gap: 8px;
  padding: 8px 12px;
  z-index: 10;
}
</style>
