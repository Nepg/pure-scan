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
/* ==========================================================================
   工具栏容器：顶部居中悬浮 (不透明纯白卡片)
   ========================================================================== */
.top-toolbar {
  position: fixed;
  top: 24px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 50;

  display: flex;
  align-items: center;
  gap: var(--space-1);
  padding: var(--space-1);

  /* 使用纯白面板色，不透明 */
  background-color: var(--surface-panel);
  /* 细微的边框勾勒轮廓 */
  border: 1px solid var(--border-default);
  /* 使用全局中号阴影，使其在灰色背景遮罩上清晰悬浮 */
  box-shadow: var(--shadow-md);
  /* 较大的圆角形成胶囊感 */
  border-radius: var(--radius-md);

  cursor: default;
}

/* ==========================================================================
   工具按钮
   ========================================================================== */
.tool-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  /* 使用全局控件尺寸变量 */
  width: var(--control-height-md);
  height: var(--control-height-md);

  background: transparent;
  border: none;
  border-radius: var(--radius-sm);
  /* 默认次级文本色，降低视觉干扰 */
  color: var(--text-secondary);

  cursor: pointer;
  /* 接入全局动效变量 */
  transition: all var(--duration-fast) var(--ease-standard);
}

/* 按钮悬停 */
.tool-btn:hover {
  background-color: var(--surface-hover);
  color: var(--text-primary);
}

/* 按钮按下 */
.tool-btn:active {
  background-color: var(--surface-active);
  transform: scale(0.95);
}

/* SVG 图标 */
.tool-btn svg {
  width: 18px;
  height: 18px;
  fill: none;
  stroke: currentColor;
  stroke-width: 2;
}

/* ==========================================================================
   危险操作按钮 (退出)
   ========================================================================== */
.tool-btn.danger:hover {
  /* 浅色模式下的危险提示：极淡的红底配深红图标 */
  background-color: var(--danger-subtle);
  color: var(--danger);
}

.tool-btn.danger:active {
  background-color: var(--danger-subtle);
  /* 按下时颜色再深一点点 */
  filter: brightness(0.95);
}

/* ==========================================================================
   分割线
   ========================================================================== */
.divider {
  width: 1px;
  height: 16px;
  background-color: var(--border-default);
  margin: 0 var(--space-1);
  pointer-events: none;
}
</style>
