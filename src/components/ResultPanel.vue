<template>
  <div class="result-panel" ref="panelRef">
    <!-- 标题栏 -->
    <header class="panel-header" @mousedown="$emit('drag-start', $event)">
      <div class="title-group">
        <span class="panel-title">{{ t("panelTitleScanResult") }}</span>
        <span class="count-chip">{{ results.length }}</span>
      </div>
      <button
        class="caption-btn"
        :title="t('tooltipClose')"
        @click="$emit('close')"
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
        >
          <path stroke="none" d="M0 0h24v24H0z" fill="none" />
          <path d="M18 6l-12 12" />
          <path d="M6 6l12 12" />
        </svg>
      </button>
    </header>
    <!-- 结果列表 -->
    <div class="result-list">
      <div
        v-for="(item, index) in resultsWithType"
        :key="index"
        class="result-item"
        :class="[
          {
            'item-hint': item.isHint,
            'item-flash-repeat': item._flashRepeat,
          },
          item.type,
        ]"
      >
        <label class="checkbox item-check" v-if="!item.isHint">
          <input type="checkbox" v-model="selectedIndexes" :value="index" />
          <span class="checkbox-box">
            <svg class="checkbox-mark" viewBox="0 0 16 16" aria-hidden="true">
              <path
                d="M3.5 8.5l3 3 6-6"
                fill="none"
                stroke="currentColor"
                stroke-width="1.6"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
            </svg>
            <span class="checkbox-dash" />
          </span>
        </label>
        <div v-else class="item-check placeholder-check"></div>
        <span class="item-text" :title="item.text">
          <span class="type-dot" :class="item.type"></span>

          {{ item.text }}
        </span>
        <div class="item-actions">
          <button
            v-if="!item.isHint && item.type === 'url'"
            class="icon-btn accent"
            :title="t('tooltipOpenBrowser')"
            @click="$emit('open', item)"
          >
            <svg
              xmlns="http://www.w3.org/2000/svg"
              width="24"
              height="24"
              viewBox="0 0 24 24"
              fill="currentColor"
              class="icon icon-tabler icons-tabler-filled icon-tabler-external-link"
            >
              <path stroke="none" d="M0 0h24v24H0z" fill="none" />
              <path
                d="M12 5a1 1 0 0 1 0 2h-6a1 1 0 0 0 -1 1v10a1 1 0 0 0 1 1h10a1 1 0 0 0 1 -1v-6a1 1 0 0 1 2 0v6a3 3 0 0 1 -3 3h-10a3 3 0 0 1 -3 -3v-10a3 3 0 0 1 3 -3zm3 -2h5l.075 .003l.126 .017l.111 .03l.111 .044l.098 .052l.096 .067l.09 .08q .054 .053 .097 .112l.071 .11l.054 .114l.035 .105l.03 .148l.006 .118v5a1 1 0 0 1 -2 0v-2.586l-7.293 7.293a1 1 0 0 1 -1.414 -1.414l7.291 -7.293h-2.584a1 1 0 0 1 0 -2"
              />
            </svg>
          </button>
          <button
            v-if="!item.isHint"
            class="icon-btn"
            :title="t('tooltipCopy')"
            @click="handleItemCopy($event, item)"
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
              class="icon icon-tabler icons-tabler-outline icon-tabler-copy"
            >
              <path stroke="none" d="M0 0h24v24H0z" fill="none" />
              <path
                d="M7 9.667a2.667 2.667 0 0 1 2.667 -2.667h8.666a2.667 2.667 0 0 1 2.667 2.667v8.666a2.667 2.667 0 0 1 -2.667 2.667h-8.666a2.667 2.667 0 0 1 -2.667 -2.667l0 -8.666"
              />
              <path
                d="M4.012 16.737a2.005 2.005 0 0 1 -1.012 -1.737v-10c0 -1.1 .9 -2 2 -2h10c.75 0 1.158 .385 1.5 1"
              />
            </svg>
          </button>
          <button
            class="icon-btn danger"
            :title="t('tooltipDelete')"
            @click="$emit('delete', index)"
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
              class="icon icon-tabler icons-tabler-outline icon-tabler-trash"
            >
              <path stroke="none" d="M0 0h24v24H0z" fill="none" />
              <path d="M4 7l16 0" />
              <path d="M10 11l0 6" />
              <path d="M14 11l0 6" />
              <path d="M5 7l1 12a2 2 0 0 0 2 2h8a2 2 0 0 0 2 -2l1 -12" />
              <path d="M9 7v-3a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v3" />
            </svg>
          </button>
        </div>
      </div>
    </div>
    <!-- 操作条 -->
    <div class="panel-actions">
      <label class="checkbox">
        <input
          type="checkbox"
          :checked="isAllSelected"
          :indeterminate.prop="isPartiallySelected"
          @change="toggleSelectAll"
        />
        <span class="checkbox-box">
          <svg class="checkbox-mark" viewBox="0 0 16 16" aria-hidden="true">
            <path
              d="M3.5 8.5l3 3 6-6"
              fill="none"
              stroke="currentColor"
              stroke-width="1.6"
              stroke-linecap="round"
              stroke-linejoin="round"
            />
          </svg>
          <span class="checkbox-dash" />
        </span>
        <span class="checkbox-label">{{ t("labelSelectAll") }}</span>
      </label>
      <div class="action-btn-group">
        <button
          ref="copySelectedBtnRef"
          class="accent-btn"
          :disabled="effectiveSelectedCount === 0"
          @click="copySelected($event)"
        >
          <span>{{ copySelectedText }}</span>
          <span class="btn-sizer" aria-hidden="true"
            >{{ t("btnCopySelected") }} (99)</span
          >
        </button>
        <button
          class="danger-btn"
          :disabled="selectedCount === 0"
          @click="handleDeleteSelected"
        >
          <span>{{ deleteSelectedText }}</span>
          <span class="btn-sizer" aria-hidden="true"
            >{{ t("btnDeleteSelected") }} (99)</span
          >
        </button>
      </div>
    </div>
    <!-- 复制操作悬浮toast，面板内部绝对定位，显示在按钮上方 -->
    <transition name="fade-local">
      <div v-if="copyToast.show" class="copy-toast" :style="copyToast.style">
        {{ copyToast.text }}
      </div>
    </transition>
  </div>
</template>

<script setup>
import { ref, computed, watch, onMounted, nextTick } from "vue";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { t } from "../locales/index.js";
const panelRef = ref(null);
const copySelectedBtnRef = ref(null);
const props = defineProps({
  results: { type: Array, default: () => [] },
});
const emit = defineEmits([
  "close",
  "open",
  "delete",
  "drag-start",
  "delete-selected",
  "copied",
]);

// 预计算每条type，模板不再调用getTypeClass
const resultsWithType = computed(() => {
  return props.results.map((item) => {
    return {
      ...item,
      type: item.isHint ? "" : getTypeClass(item),
    };
  });
});

const selectedIndexes = ref([]);
const selectedCount = computed(() => selectedIndexes.value.length);
const effectiveSelectedItems = computed(() => {
  return selectedIndexes.value
    .map((i) => props.results[i])
    .filter((it) => !it.isHint);
});
const effectiveSelectedCount = computed(
  () => effectiveSelectedItems.value.length,
);
const isAllSelected = computed(() => {
  const realItems = props.results.filter((it) => !it.isHint);
  return (
    realItems.length > 0 && selectedIndexes.value.length === realItems.length
  );
});
const isPartiallySelected = computed(() => {
  const realItems = props.results.filter((it) => !it.isHint);
  return (
    selectedIndexes.value.length > 0 &&
    selectedIndexes.value.length < realItems.length
  );
});
const copySelectedText = computed(() => {
  return effectiveSelectedCount.value > 0
    ? `${t("btnCopySelected")} (${effectiveSelectedCount.value})`
    : t("btnCopySelected");
});
const deleteSelectedText = computed(() => {
  return selectedCount.value > 0
    ? `${t("btnDeleteSelected")} (${selectedCount.value})`
    : t("btnDeleteSelected");
});
const copyToast = ref({
  show: false,
  text: "",
  style: {},
});
let copyToastTimer = null;

function showCopyToast(clickEvent, text) {
  clearTimeout(copyToastTimer);
  // 防御判空
  if (!panelRef.value) return;
  const btnRect = clickEvent.target.getBoundingClientRect();
  const panelRect = panelRef.value.getBoundingClientRect();
  copyToast.value = {
    show: true,
    text,
    style: {
      left: `${btnRect.left - panelRect.left + btnRect.width / 2}px`,
      bottom: `${panelRect.bottom - btnRect.top + 8}px`,
      transform: "translateX(-50%)",
    },
  };
  copyToastTimer = setTimeout(() => {
    copyToast.value.show = false;
  }, 1500);
}

const toggleSelectAll = () => {
  if (isAllSelected.value) {
    selectedIndexes.value = [];
  } else {
    selectedIndexes.value = props.results
      .map((_, i) => i)
      .filter((idx) => !props.results[idx].isHint);
  }
};
const copySelected = async (ev) => {
  const textLines = effectiveSelectedItems.value.map((it) => it.text);
  try {
    await writeText(textLines.join("\n"));
    showCopyToast(ev, t("toastCopySuccess"));
    emit("copied");
  } catch (err) {
    console.error("批量复制失败", err);
    showCopyToast(ev, t("toastCopyFail"));
  }
};
const handleItemCopy = async (ev, itemObj) => {
  try {
    await writeText(itemObj.text);
    showCopyToast(ev, t("toastCopySuccess"));
    emit("copied");
  } catch (err) {
    console.error("单条复制失败", err);
    showCopyToast(ev, t("toastCopyFail"));
  }
};
const handleDeleteSelected = () => {
  emit("delete-selected", [...selectedIndexes.value]);
  selectedIndexes.value = [];
};

const getTypeClass = (item) => {
  const rawText = item.text;
  if (!rawText) return "text";

  //  优先判断：只要格式不是二维码，全部当条形码处理！
  if (item.format && !["QR_CODE", "QrCode", "QRCode"].includes(item.format)) {
    return "barcode";
  }

  const text = String(rawText).trim();
  const str = text.toUpperCase();

  // 0. 危险协议优先拦截，不能当 text 放行
  if (/^(JAVASCRIPT|DATA|BLOB|VBSCRIPT):/i.test(str)) return "danger";

  // 1. 网址（含裸域名 / 协议相对）
  if (/^(HTTPS?|FTP|SFTP|FILE):\/\//i.test(str)) return "url";
  if (/^WWW\./i.test(text) || /^\/\//.test(text)) return "url";

  // 2. 邮件
  if (/^(MAILTO|SMTP):/i.test(str)) return "mail";

  // 3. 电话
  if (/^(TEL|CALLTO|SIP|SIPS|SKYPE|FAX):/i.test(str)) return "tel";

  // 4. 短信 / 彩信
  if (/^(SMS|SMSTO|MMS|MMSTO):/i.test(str)) return "sms";

  // 5. 名片（注意 BEGIN:VCARD 没有尾冒号）
  if (/^MECARD:/i.test(str) || /^BEGIN:VCARD/i.test(str)) return "vcard";

  // 6. 日历（VCALENDAR / VEVENT / VTODO / VJOURNAL）
  if (/^BEGIN:(VCALENDAR|VEVENT|VTODO|VJOURNAL)/i.test(str)) return "calendar";

  // 7. 地理位置
  if (/^GEO:/i.test(str)) return "geo";

  // 8. Wi-Fi
  if (/^WIFI:/i.test(str)) return "wifi";

  // 9. 应用市场
  if (/^(MARKET|ITMS|ITMS-APPS):\/\//i.test(str)) return "market";

  // 10. 2FA
  if (/^OTPAUTH:\/\//i.test(str)) return "otp";

  // 11. 加密货币
  if (/^(BITCOIN|ETHEREUM|LITECOIN|DOGECOIN|MONERO):/i.test(str))
    return "crypto";

  // 12. 支付
  if (/^(UPI|PAYTO|WECHAT|WEIXIN|ALIPAY|ALIPAYS):/i.test(str)) return "pay";

  // 13. 社交 / App 深链
  if (/^(WHATSAPP|TG|TELEGRAM|LINE|SPOTIFY|YOUTUBE):/i.test(str)) return "app";

  // 14. 裸邮箱兜底
  if (/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(text)) return "mail";

  return "text";
};

watch(
  () => props.results.length,
  (len) => {
    selectedIndexes.value = selectedIndexes.value.filter(
      (i) => i < len && !props.results[i].isHint,
    );
  },
);
</script>

<style scoped>
/* ==========================================================================
   面板根容器
   ========================================================================== */
.result-panel {
  position: absolute;
  width: 520px;
  display: flex;
  flex-direction: column;

  /* 纯白面板底色 */
  background-color: var(--surface-panel);
  border: 1px solid var(--border-default);
  border-radius: var(--radius-lg);
  /* 使用全局大阴影，在灰色遮罩上干净地浮起 */
  box-shadow: var(--shadow-lg);

  overflow: hidden;
  z-index: var(--z-panel);
}

/* ==========================================================================
   标题栏 (支持拖拽)
   ========================================================================== */
.panel-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 var(--space-4);
  height: 52px;
  border-bottom: 1px solid var(--border-subtle);
  cursor: grab;
  user-select: none;
}

.panel-header:active {
  cursor: grabbing;
}

.title-group {
  display: flex;
  align-items: center;
  gap: var(--space-2);
}

.panel-title {
  font-size: var(--font-size-lg);
  font-weight: var(--font-weight-semibold);
  color: var(--text-primary);
}

/* 数量标签 */
.count-chip {
  display: flex;
  align-items: center;
  justify-content: center;
  min-width: 20px;
  height: 20px;
  padding: 0 var(--space-2);
  font-size: var(--font-size-xs);
  font-weight: var(--font-weight-medium);
  color: var(--text-secondary);
  background-color: var(--neutral-100);
  border-radius: var(--radius-full);
}

/* 关闭按钮 */
.caption-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 36px;
  background: transparent;
  border: none;
  border-radius: var(--radius-sm);
  color: var(--text-secondary);
  cursor: pointer;
  transition: all var(--duration-fast) var(--ease-standard);
}

.caption-btn:hover {
  background-color: var(--danger-subtle);
  color: var(--danger);
}

.caption-btn svg {
  width: 18px;
  height: 18px;
}

/* ==========================================================================
   结果列表
   ========================================================================== */
.result-list {
  display: flex;
  flex-direction: column;
  /* padding: var(--space-2) 0; */
  overflow-y: auto;
  scrollbar-gutter: stable;
  max-height: calc(52px * 8 + 2px);
}

/* ==========================================================================
   列表项
   ========================================================================== */
.result-item {
  display: flex;
  align-items: center;
  gap: var(--space-3);
  padding: var(--space-2) var(--space-4);
  min-height: 52px;
  flex-shrink: 0;
  transition: background-color var(--duration-fast) var(--ease-standard);
}

.result-item:hover {
  background-color: var(--surface-hover);
}

.result-item.url .item-text {
  color: var(--accent);
}

/* 提示项样式 (不可选) */
.result-item.item-hint {
  opacity: 0.7;
}
.result-item.item-hint .item-text {
  font-style: italic;
  color: var(--text-tertiary);
}

/* 文本内容截断 */
.item-text {
  flex: 1;
  font-size: var(--font-size-md);
  color: var(--text-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.type-dot {
  display: inline-block;
  width: 7px;
  height: 7px;
  border-radius: 50%;
  margin-right: 6px;
  vertical-align: middle;
  flex-shrink: 0;
}

/* 条形码专属（长方形） */
.type-dot.barcode {
  background-color: #facc15;
  border-radius: 0;
  width: 7px; /* 拉长一点，像个微缩版的条形码 */
  height: 5px; /* 和圆点保持等高，视觉上更加平衡 */
}

/* 网址 - 品牌蓝 */
.type-dot.url {
  background-color: #3b82f6;
}

/* 邮箱 - 紫罗兰 */
.type-dot.mail {
  background-color: #a855f7;
}

/* 电话 - 警告橙 */
.type-dot.tel {
  background-color: #f59e0b;
}

/* 名片 - 危险红 */
.type-dot.vcard {
  background-color: #ef4444;
}

/* 短信/彩信 - 青色 */
.type-dot.sms {
  background-color: #06b6d4;
}

/* 地理位置 - 成功绿 */
.type-dot.geo {
  background-color: #22c55e;
}

/* Wi-Fi - 蓝绿 */
.type-dot.wifi {
  background-color: #14b8a6;
}

/* 应用市场 - 亮粉 */
.type-dot.market {
  background-color: #ec4899;
}

/* 纯文本 - 次级灰 */
.type-dot.text {
  background-color: #94a3b8;
}

/* ===== 以下为补充类型 ===== */

/* 危险协议 - 正红 */
.type-dot.danger {
  background-color: #dc2626;
}

/* 日历事件 - 橙红 */
.type-dot.calendar {
  background-color: #f97316;
}

/* 2FA 验证码 - 深蓝 */
.type-dot.otp {
  background-color: #1d4ed8;
}

/* 加密货币 - 金黄 */
.type-dot.crypto {
  background-color: #eab308;
}

/* 支付 - 翠绿 */
.type-dot.pay {
  background-color: #f43f5e;
}

/* App 深链 - 灰蓝 */
.type-dot.app {
  background-color: #64748b;
}
/* 重复项闪烁动画 */
.item-flash-repeat {
  animation: flash-bg 0.8s ease-out 2;
}

@keyframes flash-bg {
  0% {
    background-color: var(--accent-subtle);
  }
  100% {
    background-color: transparent;
  }
}

/* ==========================================================================
   复选框 (自定义浅色样式)
   ========================================================================== */
.checkbox {
  display: flex;
  align-items: center;
  cursor: pointer;
  user-select: none;
}

.checkbox input {
  display: none;
}

.checkbox-box {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 18px;
  height: 18px;
  /* 浅色模式下边框需要相对清晰 */
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-xs);
  background-color: var(--surface-panel);
  transition: all var(--duration-fast) var(--ease-standard);
}

/* 悬停状态 */
.checkbox:hover .checkbox-box {
  border-color: var(--text-secondary);
}

/* 选中/半选状态 */
.checkbox input:checked + .checkbox-box,
.checkbox input:indeterminate + .checkbox-box {
  background-color: var(--accent);
  border-color: var(--accent);
}

/* 对号图标 */
.checkbox-mark {
  width: 12px;
  height: 12px;
  color: var(--neutral-0);
  stroke-width: 2.5;
  opacity: 0;
  transform: scale(0.5);
  transition: all var(--duration-fast) var(--ease-standard);
}

.checkbox input:checked + .checkbox-box .checkbox-mark {
  opacity: 1;
  transform: scale(1);
}

/* 半选横线 */
.checkbox-dash {
  display: none;
  width: 8px;
  height: 2px;
  background-color: var(--neutral-0);
  border-radius: 1px;
}

.checkbox input:indeterminate + .checkbox-box .checkbox-mark {
  display: none;
}
.checkbox input:indeterminate + .checkbox-box .checkbox-dash {
  display: block;
}

/* 占位空白 */
.placeholder-check {
  width: 18px;
  height: 18px;
  flex-shrink: 0;
}

/* ==========================================================================
   单项操作按钮
   ========================================================================== */
.item-actions {
  display: flex;
  align-items: center;
  gap: var(--space-1);
  transition: opacity var(--duration-fast) var(--ease-standard);
}

.icon-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  background: transparent;
  border: none;
  border-radius: var(--radius-md);
  color: var(--text-secondary);
  cursor: pointer;
  transition: all var(--duration-fast) var(--ease-standard);
}

.icon-btn svg {
  width: 16px;
  height: 16px;
  opacity: 0.6;
  transition: opacity var(--duration-fast);
}

.result-item:hover .icon-btn svg {
  opacity: 1;
}

.icon-btn:hover {
  background-color: var(--surface-active);
  color: var(--text-primary);
}

.icon-btn.accent:hover {
  color: var(--accent);
  background-color: var(--accent-subtle);
}

.icon-btn.danger:hover {
  background-color: var(--danger-subtle);
  color: var(--danger);
}

/* ==========================================================================
   底部操作条
   ========================================================================== */
.panel-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--space-3) var(--space-4);
  border-top: 1px solid var(--border-subtle);
  background-color: var(--neutral-25); /* 极浅灰底，与列表区微做区分 */
}

.checkbox-label {
  font-size: var(--font-size-sm);
  color: var(--text-secondary);
  margin-left: var(--space-3);
}

.action-btn-group {
  display: flex;
  gap: var(--space-2);
}

/* 通用操作按钮 */
.accent-btn,
.danger-btn {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 32px;
  padding: 0 var(--space-4);
  border-radius: var(--radius-sm);
  font-size: var(--font-size-md);
  font-weight: var(--font-weight-medium);
  cursor: pointer;
  transition: all var(--duration-fast) var(--ease-standard);
  border: 1px solid transparent;
}

.accent-btn:disabled,
.danger-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
.accent-btn:not(:disabled) {
  box-shadow: 0 4px 12px rgba(77, 184, 245, 0.2); /* 蓝色的发光阴影 */
}
/* 强调按钮 (复制) */
.accent-btn {
  background-color: var(--accent);
  color: var(--neutral-0);
}
.accent-btn:not(:disabled):hover {
  background-color: var(--accent-hover);
}
.accent-btn:not(:disabled):active {
  background-color: var(--accent-active);
  transform: scale(0.97);
}

/* 危险按钮 (删除) - 浅色模式下使用描边样式更干净 */
.danger-btn {
  background-color: transparent;
  color: var(--text-primary);
  border-color: var(--border-default);
}
.danger-btn:not(:disabled):hover {
  background-color: var(--danger-subtle);
  border-color: transparent;
  color: var(--danger);
}
.danger-btn:not(:disabled):active {
  transform: scale(0.97);
}

/* 防抖动幽灵文本 */
.btn-sizer {
  visibility: hidden;
  height: 0;
  overflow: hidden;
  display: block;
}

.accent-btn span:first-child,
.danger-btn span:first-child {
  position: absolute;
}

/* ==========================================================================
   局部 Toast
   ========================================================================== */
.copy-toast {
  position: absolute;
  z-index: var(--z-toast);
  padding: var(--space-2) var(--space-3);
  font-size: var(--font-size-sm);
  font-weight: var(--font-weight-medium);
  color: var(--text-primary);
  background-color: var(--surface-panel);
  border: 1px solid var(--border-default);
  border-radius: var(--radius-sm);
  box-shadow: var(--shadow-md);
  pointer-events: none;
  white-space: nowrap;
}

.fade-local-enter-active,
.fade-local-leave-active {
  transition:
    opacity var(--duration-fast) var(--ease-standard),
    transform var(--duration-fast) var(--ease-standard);
}
.fade-local-enter-from,
.fade-local-leave-to {
  opacity: 0;
  transform: translate(-50%, 4px);
}
</style>
