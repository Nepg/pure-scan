<template>
  <div class="top-toolbar">
    <button
      class="tool-btn"
      :title="t('tooltipReselect')"
      @click="$emit('manual-select')"
    >
      <svg
        xmlns="http://www.w3.org/2000/svg"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="1.75"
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
    </button>
    <div class="divider" />
    <button
      class="tool-btn danger"
      :title="t('tooltipExitEsc')"
      @click="$emit('exit')"
    >
      <svg
        xmlns="http://www.w3.org/2000/svg"
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        stroke-width="1.75"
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
  justify-content: center;
  width: 50px;
  height: 45px;
  padding: 0;
  border: none;
  border-radius: 5px;
  background: transparent;
  color: var(--win-text-1, var(--text-primary));
  font-family: inherit;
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
  display: block;
  width: 18px;
  height: 18px;
  flex-shrink: 0;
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
</style>
