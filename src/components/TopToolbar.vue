<template>
  <div class="top-toolbar">
    <button class="tool-btn" @click="$emit('full-scan')">全屏识别</button>
    <button class="tool-btn" @click="$emit('manual-select')">重新框选</button>
    <div class="spacer"></div>
    <button class="tool-btn danger" @click="$emit('exit')">退出(ESC)</button>
  </div>
</template>

<script setup>
defineEmits(["full-scan", "manual-select", "exit"]);
</script>

<style scoped>
.top-toolbar {
  position: fixed;
  top: 24px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 10;
  display: flex;
  gap: 8px;
  padding: 8px 12px;
  background: rgba(22, 22, 22, 0.88);
  backdrop-filter: blur(14px);
  border: 1px solid rgba(255, 255, 255, 0.14);
  border-radius: 10px;
  box-shadow: 0 6px 24px rgba(0, 0, 0, 0.4);
}
.tool-btn {
  border: none;
  background: transparent;
  color: #fff;
  font-size: 13px;
  padding: 7px 14px;
  border-radius: 6px;
  cursor: pointer;
}
.tool-btn:hover {
  background: rgba(255, 255, 255, 0.1);
}
.tool-btn.danger:hover {
  background: rgba(232, 17, 35, 0.35);
}
.spacer {
  width: 1px;
  background: rgba(255, 255, 255, 0.15);
  margin: 0 4px;
}
</style>
