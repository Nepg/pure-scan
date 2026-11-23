<template>
  <div class="top-toolbar">
    <button class="tool-btn" @click="$emit('manual-select')">重新框选</button>
    <div class="divider"></div>
    <button class="tool-btn danger" @click="$emit('exit')">退出(ESC)</button>
  </div>
</template>

<script setup>
defineEmits(["full-scan", "manual-select", "exit"]);
</script>

<style scoped>
.top-toolbar {
  position: fixed;
  top: 28px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 15;

  display: flex;
  gap: 4px;
  padding: 6px;
  border-radius: var(--radius-lg);

  background: var(--flyout-bg);
  backdrop-filter: blur(var(--flyout-blur));
  -webkit-backdrop-filter: blur(var(--flyout-blur));
  border: 1px solid var(--flyout-border);
  box-shadow: var(--shadow-soft);

  /* 入场动画：从上淡入滑入 */
  animation: toolbar-enter 220ms cubic-bezier(0.2, 0, 0.2, 1);
}

@keyframes toolbar-enter {
  from {
    opacity: 0;
    transform: translate(-50%, -12px);
  }
  to {
    opacity: 1;
    transform: translate(-50%, 0);
  }
}

.tool-btn {
  border: none;
  background: transparent;
  color: var(--text-primary);
  font-size: 13px;
  padding: 8px 16px;
  border-radius: var(--radius-sm);
  cursor: pointer;
  transition: background var(--transition-fast);
}

.tool-btn:hover {
  background: rgba(255, 255, 255, 0.09);
}
.tool-btn:active {
  background: rgba(255, 255, 255, 0.14);
}

.tool-btn.danger:hover {
  background: rgba(255, 69, 69, 0.22);
}
.tool-btn.danger:active {
  background: rgba(255, 69, 69, 0.3);
}

.divider {
  width: 1px;
  margin: 4px 2px;
  background: rgba(255, 255, 255, 0.14);
}
</style>
