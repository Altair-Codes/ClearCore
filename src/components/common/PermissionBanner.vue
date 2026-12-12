<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { AlertTriangle, ExternalLink, RefreshCw } from 'lucide-vue-next'

interface Props {
  visible: boolean
}

defineProps<Props>()

const emit = defineEmits<{
  (e: 'open-settings'): void
  (e: 'recheck'): void
}>()

const { t } = useI18n()
</script>

<template>
  <div
    v-if="visible"
    role="status"
    class="flex flex-wrap items-center justify-between gap-2.5 rounded-[var(--radius-lg)] border px-3.5 py-2"
    style="
      background-color: var(--risk-l3-bg);
      border-color: var(--risk-l3-border);
      color: var(--ink-primary);
    "
  >
    <div class="flex items-start gap-3 min-w-0">
      <AlertTriangle
        :size="18"
        :stroke-width="1.75"
        class="mt-0.5 shrink-0"
        style="color: var(--risk-l3-ink);"
        aria-hidden="true"
      />
      <div class="min-w-0">
        <div class="text-[13px] font-semibold" style="color: var(--ink-primary);">
          {{ t('permission.missingFdaTitle') }}
        </div>
        <p class="text-[12px] mt-0.5" style="color: var(--ink-secondary);">
          {{ t('permission.missingFdaDesc') }}
        </p>
      </div>
    </div>

    <div class="flex items-center gap-2 shrink-0">
      <button
        type="button"
        class="pressable inline-flex h-8 items-center gap-1.5 rounded-[var(--radius-sm)] border px-3 text-[12px] font-medium cursor-pointer"
        style="
          background-color: var(--bg-surface);
          border-color: var(--border-default);
          color: var(--ink-primary);
        "
        @click="emit('recheck')"
      >
        <RefreshCw :size="13" :stroke-width="1.75" aria-hidden="true" />
        <span>{{ t('permission.recheck') }}</span>
      </button>
      <button
        type="button"
        class="pressable inline-flex h-8 items-center gap-1.5 rounded-[var(--radius-sm)] px-3 text-[12px] font-medium cursor-pointer"
        style="
          background-color: var(--brand-primary);
          color: var(--brand-on-primary);
        "
        @click="emit('open-settings')"
      >
        <ExternalLink :size="13" :stroke-width="1.75" aria-hidden="true" />
        <span>{{ t('permission.openSettings') }}</span>
      </button>
    </div>
  </div>
</template>
