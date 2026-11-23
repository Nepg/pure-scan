<template>
  <ScanOverlay v-if="currentLabel === 'scan'" />
  <SettingPanel v-else />
</template>

<script setup>
import { ref, onMounted } from "vue";
// ✅ 修改为正确模块路径
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import ScanOverlay from "./components/ScanOverlay.vue";
import SettingPanel from "./components/SettingPanel.vue";

const currentLabel = ref("scan");

onMounted(async () => {
  const win = WebviewWindow.getCurrent();
  currentLabel.value = win.label;
});
</script>
