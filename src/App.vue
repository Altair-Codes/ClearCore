<script setup lang="ts">
import { onBeforeUnmount, onMounted } from 'vue'
import AppShell from '@/layouts/AppShell.vue'
import { useAppStore } from '@/stores/useAppStore'
import { useHistoryStore } from '@/stores/useHistoryStore'
import { useUpdaterStore } from '@/stores/useUpdaterStore'
import SmartScanView from '@/views/smart-scan/SmartScanView.vue'
import JunkCleanerView from '@/views/junk-cleaner/JunkCleanerView.vue'
import HistoryView from '@/views/history/HistoryView.vue'
import SettingsView from '@/views/settings/SettingsView.vue'
import ModulePlaceholderView from '@/views/roadmap/ModulePlaceholderView.vue'

const appStore = useAppStore()
const historyStore = useHistoryStore()
const updaterStore = useUpdaterStore()

function isTypingOrDialogTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false
  return Boolean(
    target.closest('input, textarea, select, [contenteditable="true"], [role="dialog"], [role="alertdialog"]'),
  )
}

function handleGlobalKeydown(e: KeyboardEvent) {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
    if (isTypingOrDialogTarget(e.target)) return
    e.preventDefault()
    appStore.commandPaletteOpen = !appStore.commandPaletteOpen
    return
  }

  if (e.key === 'Escape' && appStore.inspectedItem && !appStore.commandPaletteOpen && !appStore.confirmDialog) {
    if (isTypingOrDialogTarget(e.target)) return
    appStore.closeInspector()
  }
}

onMounted(async () => {
  window.addEventListener('keydown', handleGlobalKeydown)
  await Promise.all([appStore.bootstrap(), historyStore.refreshAll()])
  if (appStore.runtimeMode === 'tauri' && appStore.settings.autoCheckUpdates) {
    void updaterStore.checkForUpdates(true)
  }
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleGlobalKeydown)
})
</script>

<template>
  <AppShell>
    <SmartScanView v-if="appStore.activeModule === 'smart-scan'" />
    <JunkCleanerView v-else-if="appStore.activeModule === 'junk-cleaner'" />
    <HistoryView v-else-if="appStore.activeModule === 'history'" />
    <SettingsView v-else-if="appStore.activeModule === 'settings'" />
    <ModulePlaceholderView v-else :module-id="appStore.activeModule" />
  </AppShell>
</template>
