<template>
  <div class="top-toolbar">
    <button class="tool-btn" title="重新框选" @click="$emit('manual-select')">
      <!-- <svg class="icon" viewBox="0 0 16 16" aria-hidden="true">
        <path
          d="M2.5 5.5V3.8c0-.72.58-1.3 1.3-1.3h1.7M13.5 5.5V3.8c0-.72-.58-1.3-1.3-1.3h-1.7M2.5 10.5v1.7c0 .72.58 1.3 1.3 1.3h1.7M13.5 10.5v1.7c0 .72-.58 1.3-1.3 1.3h-1.7"
          fill="none"
          stroke="currentColor"
          stroke-width="1.3"
          stroke-linecap="round"
        />
      </svg> -->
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
        class="icon icon-tabler icons-tabler-outline icon-tabler-border-corners"
      >
        <path stroke="none" d="M0 0h24v24H0z" fill="none" />
        <path d="M16 4h2a2 2 0 0 1 2 2v2" />
        <path d="M20 16v2a2 2 0 0 1 -2 2h-2" />
        <path d="M8 20h-2a2 2 0 0 1 -2 -2v-2" />
        <path d="M4 8v-2a2 2 0 0 1 2 -2h2" />
      </svg>
      <span>重新框选</span>
    </button>

    <div class="divider" />

    <button class="tool-btn danger" title="退出（ESC）" @click="$emit('exit')">
      <!-- <svg class="icon" viewBox="0 0 16 16" aria-hidden="true">
        <path
          d="M4 4l8 8M12 4l-8 8"
          fill="none"
          stroke="currentColor"
          stroke-width="1.4"
          stroke-linecap="round"
        />
      </svg> -->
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
      <span>退出</span>
      <kbd class="kbd">ESC</kbd>
    </button>
  </div>
</template>

<script setup>
defineEmits(["manual-select", "exit"]);
</script>

<style scoped>
.top-toolbar {
  position: fixed;
  top: 24px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 15;

  display: flex;
  align-items: center;
  gap: 2px;
  padding: 4px;
  border-radius: 8px;

  background: var(--flyout-bg);
  backdrop-filter: blur(var(--flyout-blur));
  -webkit-backdrop-filter: blur(var(--flyout-blur));
  border: 1px solid var(--flyout-border);
  box-shadow: var(--shadow-soft);

  animation: toolbar-enter 200ms cubic-bezier(0.2, 0, 0, 1);
}

@keyframes toolbar-enter {
  from {
    opacity: 0;
    transform: translate(-50%, -10px);
  }
  to {
    opacity: 1;
    transform: translate(-50%, 0);
  }
}

.tool-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 32px;
  padding: 0 10px;
  border: none;
  border-radius: 5px;
  background: transparent;
  color: var(--win-text-1, var(--text-primary));
  font-family: inherit;
  font-size: 13px;
  line-height: 1;
  cursor: default;
  outline: none;
  transition: background-color 80ms ease;
}

.tool-btn:hover {
  background-color: rgba(255, 255, 255, 0.09);
}
.tool-btn:active {
  background-color: rgba(255, 255, 255, 0.05);
}
.tool-btn:focus-visible {
  outline: 2px solid var(--win-text-1, #fff);
  outline-offset: 1px;
}

.tool-btn.danger:hover {
  background-color: rgba(255, 69, 69, 0.22);
}
.tool-btn.danger:active {
  background-color: rgba(255, 69, 69, 0.14);
}

.icon {
  width: 14px;
  height: 14px;
  flex-shrink: 0;
  color: var(--win-text-2, var(--text-secondary));
}
.tool-btn:hover .icon {
  color: var(--win-text-1, var(--text-primary));
}
.tool-btn.danger:hover .icon {
  color: #ff8a8a;
}

.divider {
  width: 1px;
  height: 16px;
  margin: 0 2px;
  background: rgba(255, 255, 255, 0.14);
}

/* ESC 键帽 */
.kbd {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 18px;
  padding: 0 5px;
  margin-left: 2px;
  font-family: inherit;
  font-size: 10px;
  letter-spacing: 0.02em;
  color: var(--win-text-3, var(--text-hint));
  background-color: rgba(255, 255, 255, 0.06);
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-bottom-width: 2px;
  border-radius: 4px;
}
</style>
