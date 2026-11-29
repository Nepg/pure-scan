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
/* 工具栏容器：外层大圆角 + 阴影 */
.top-toolbar {
  position: fixed;
  top: 12px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 50;

  display: flex;
  align-items: center;
  padding: var(--space-1); /* 上下左右各 4px 留白 */

  background-color: var(--surface-panel);
  border: 1px solid var(--border-default);
  box-shadow: var(--shadow-md);
  border-radius: var(--radius-lg); /* 10px，形成完美外胶囊 */

  cursor: default;
}

/* 工具按钮：48x46 矩形 */
.tool-btn {
  display: flex;
  align-items: center;
  justify-content: center;

  width: 48px;
  height: 46px; /* 保持你原设计的矩形比例 */

  background: transparent;
  border: none;
  border-radius: var(--radius-md); /* 7px，与外层 10px 形成黄金梯度 */
  color: var(--text-secondary);
  cursor: pointer;
  transition: all var(--duration-fast) var(--ease-standard);
}

/* 悬停与按下反馈 */
.tool-btn:hover {
  background-color: var(--surface-hover);
  color: var(--text-primary);
}

.tool-btn:active {
  background-color: var(--surface-active);
  transform: scale(0.96); /* 配合矩形，按下缩小的回弹感更干脆 */
}

/* 图标大小 */
.tool-btn svg {
  width: 22px;
  height: 22px;
  fill: none;
  stroke: currentColor;
  stroke-width: 2;
}

/* 危险操作（退出）的专属颜色 */
.tool-btn.danger:hover {
  background-color: var(--danger-subtle);
  color: var(--danger);
}

.tool-btn.danger:active {
  background-color: var(--danger-subtle);
  filter: brightness(0.95);
}

/* 拉长的分割线 */
.divider {
  width: 1px;
  height: 24px; /* 24px 在 46px 高度里显得非常优雅 */
  background-color: var(--border-default);
  margin: 0 var(--space-1);
  pointer-events: none;
}
</style>
