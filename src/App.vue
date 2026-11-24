<template>
  <ScanOverlay v-if="ready && currentLabel === 'scan'" />
  <SettingPanel v-else-if="ready" />
</template>

<script setup>
import { ref, onMounted } from "vue";
import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import ScanOverlay from "./components/ScanOverlay.vue";
import SettingPanel from "./components/SettingPanel.vue";
import { initLocale } from "./locales/index.js";

const currentLabel = ref("");
const ready = ref(false);

onMounted(async () => {
  const win = WebviewWindow.getCurrent();
  try {
    await initLocale();
  } finally {
    currentLabel.value = win.label;
    ready.value = true;
  }
});
</script>
