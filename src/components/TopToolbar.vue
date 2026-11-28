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
   工具栏容器：顶部居中悬浮胶囊
   ========================================================================== */
.top-toolbar {
  position: fixed;
  top: 24px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 50; /* 确保在遮罩之上 */

  display: flex;
  align-items: center;
  gap: 4px;
  padding: 6px;

  background-color: var(--bg-surface);
  /* 增加轻微的毛玻璃和透明度，让背景有一点透出，更显轻盈 */
  background-color: rgba(40, 40, 40, 0.85);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);

  border: 1px solid var(--border-subtle);
  border-radius: var(--radius-lg); /* 大圆角形成胶囊形状 */
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.25);

  /* 防止拖拽选区的行为干扰到工具栏 */
  cursor: default;
}

/* ==========================================================================
   工具按钮
   ========================================================================== */
.tool-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;

  background: transparent;
  border: none;
  border-radius: var(--radius-sm);
  color: var(--text-secondary); /* 默认次级文本色，弱化视觉重量 */

  cursor: pointer;
  transition: all 0.15s ease;
}

/* 按钮悬停 */
.tool-btn:hover {
  background-color: var(--bg-surface-hover);
  color: var(--text-primary);
}

/* 按钮按下 */
.tool-btn:active {
  background-color: var(--bg-surface-active);
  transform: scale(0.95);
}

/* SVG 图标尺寸自适应 */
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
  /* 使用低透明度的柔和红色，契合深色模式，避免过于刺眼 */
  background-color: rgba(255, 90, 90, 0.15);
  color: #ff5a5a;
}

.tool-btn.danger:active {
  background-color: rgba(255, 90, 90, 0.25);
}

/* ==========================================================================
   分割线
   ========================================================================== */
.divider {
  width: 1px;
  height: 16px;
  background-color: var(--border-strong);
  margin: 0 4px;
  /* 分割线同样不响应鼠标事件 */
  pointer-events: none;
}
</style>
