<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { CheckCircle2, Info, RotateCcw, X } from 'lucide-vue-next'
import { useAppStore } from '@/stores/useAppStore'

const appStore = useAppStore()
const { t } = useI18n()
const runningUndo = ref(false)

async function triggerAction() {
  const fn = appStore.snackbar?.onAction
  if (!fn || runningUndo.value) return
  runningUndo.value = true
  try {
    await fn()
  } finally {
    runningUndo.value = false
  }
}
</script>

<template>
  <Transition
    enter-active-class="transition duration-200 ease-out"
    enter-from-class="opacity-0 translate-y-2"
    enter-to-class="opacity-100 translate-y-0"
    leave-active-class="transition duration-150 ease-out"
    leave-from-class="opacity-100 translate-y-0"
    leave-to-class="opacity-0 translate-y-2"
  >
    <div
      v-if="appStore.snackbar"
      role="status"
      aria-live="polite"
      class="fixed bottom-4 right-4 z-40 flex max-w-[460px] items-center gap-3 rounded-[var(--radius-lg)] border px-4 py-3"
      style="
        background-color: var(--bg-elevated);
        border-color: var(--border-default);
        box-shadow: var(--shadow-toast);
      "
    >
      <CheckCircle2
        v-if="appStore.snackbar.tone === 'success'"
        :size="18"
        :stroke-width="1.8"
        class="shrink-0"
        style="color: var(--status-success);"
        aria-hidden="true"
      />
      <Info
        v-else
        :size="18"
        :stroke-width="1.8"
        class="shrink-0"
        style="color: var(--brand-accent);"
        aria-hidden="true"
      />

      <span class="text-[13px] leading-snug" style="color: var(--ink-primary);">
        {{ appStore.snackbar.message }}
      </span>

      <button
        v-if="appStore.snackbar.actionLabel && appStore.snackbar.onAction"
        type="button"
        :disabled="runningUndo"
        class="pressable inline-flex h-7 shrink-0 items-center gap-1 rounded-[var(--radius-sm)] px-2.5 text-[12px] font-medium cursor-pointer disabled:opacity-50"
        style="
          background-color: var(--brand-soft-bg);
          border: 1px solid var(--brand-soft-border);
          color: var(--brand-text);
        "
        @click="triggerAction"
      >
        <RotateCcw :size="12" :stroke-width="1.8" aria-hidden="true" />
        <span>{{ appStore.snackbar.actionLabel }}</span>
      </button>

      <button
        type="button"
        class="pressable inline-flex h-7 w-7 shrink-0 items-center justify-center rounded-[var(--radius-sm)] cursor-pointer"
        style="color: var(--ink-muted);"
        :aria-label="t('snackbar.dismiss')"
        @click="appStore.dismissSnackbar()"
      >
        <X :size="14" :stroke-width="1.75" aria-hidden="true" />
      </button>
    </div>
  </Transition>
</template>
