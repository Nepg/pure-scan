<template>
  <div class="top-toolbar">
    <button
      class="tool-btn"
      :title="t('tooltipReselect')"
      @click="$emit('manual-select')"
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
        class="icon icon-tabler icons-tabler-outline icon-tabler-refresh"
      >
        <path stroke="none" d="M0 0h24v24H0z" fill="none" />
        <path d="M20 11a8.1 8.1 0 0 0 -15.5 -2m-.5 -4v4h4" />
        <path d="M4 13a8.1 8.1 0 0 0 15.5 2m.5 4v-4h-4" />
      </svg>
    </button>
    <div class="divider" />
    <button
      class="tool-btn danger"
      :title="t('tooltipExitEsc')"
      @click="$emit('exit')"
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
  </div>
</template>

<script setup>
import { t } from "../locales/index.js";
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
  border-radius: var(--radius-md);
  background: var(--panel-background);
  backdrop-filter: blur(var(--panel-blur));
  -webkit-backdrop-filter: blur(var(--panel-blur));
  border: 1px solid var(--panel-border-color);
  box-shadow: var(--shadow-soft);
  animation: toolbar-enter var(--duration-normal) var(--ease-standard) both;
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
  justify-content: center;
  width: 50px;
  height: 48px;
  padding: 0;
  border: none;
  border-radius: var(--radius-xs);
  background: transparent;
  color: var(--text-primary);
  font-family: inherit;
  cursor: default;
  outline: none;
  transition: background-color var(--duration-fast) var(--ease-standard);
}

.tool-btn:hover {
  background-color: var(--bg-hover-subtle);
}

.tool-btn:active {
  background-color: var(--bg-pressed-subtle);
}

.tool-btn:focus-visible {
  outline: 2px solid var(--text-primary);
  outline-offset: 1px;
}

.tool-btn.danger:hover {
  background-color: rgba(255, 69, 69, 0.22);
}

.tool-btn.danger:active {
  background-color: rgba(255, 69, 69, 0.14);
}

.icon {
  display: block;
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  color: var(--text-primary);
}

.divider {
  width: 1px;
  height: 16px;
  margin: 0 2px;
  background: var(--stroke-normal);
}
</style>
