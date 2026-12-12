<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import {
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogOverlay,
  AlertDialogPortal,
  AlertDialogRoot,
  AlertDialogTitle,
} from 'reka-ui'
import { AlertTriangle } from 'lucide-vue-next'
import { useAppStore } from '@/stores/useAppStore'

const appStore = useAppStore()
const { t } = useI18n()

async function handleConfirm() {
  const req = appStore.confirmDialog
  if (!req) return
  appStore.closeConfirmation()
  await req.onConfirm()
}
</script>

<template>
  <AlertDialogRoot
    :open="Boolean(appStore.confirmDialog)"
    @update:open="(val) => { if (!val) appStore.closeConfirmation() }"
  >
    <AlertDialogPortal>
      <AlertDialogOverlay
        class="fixed inset-0 z-50"
        style="background-color: var(--bg-scrim);"
      />
      <AlertDialogContent
        v-if="appStore.confirmDialog"
        class="fixed left-1/2 top-1/2 z-50 w-[min(460px,calc(100vw-32px))] -translate-x-1/2 -translate-y-1/2 rounded-[var(--radius-xl)] border p-5"
        style="
          background-color: var(--bg-elevated);
          border-color: var(--border-default);
          box-shadow: var(--shadow-elevated);
        "
      >
        <div class="flex items-start gap-3">
          <div
            class="flex h-9 w-9 shrink-0 items-center justify-center rounded-[var(--radius-md)] border"
            :style="{
              backgroundColor:
                appStore.confirmDialog.tone === 'danger' ? 'var(--risk-l4-bg)' : 'var(--risk-l3-bg)',
              borderColor:
                appStore.confirmDialog.tone === 'danger'
                  ? 'var(--risk-l4-border)'
                  : 'var(--risk-l3-border)',
              color:
                appStore.confirmDialog.tone === 'danger'
                  ? 'var(--risk-l4-ink)'
                  : 'var(--risk-l3-ink)',
            }"
          >
            <AlertTriangle :size="18" :stroke-width="1.8" aria-hidden="true" />
          </div>
          <div class="min-w-0 flex-1">
            <AlertDialogTitle
              class="text-[15px] font-semibold leading-snug"
              style="color: var(--ink-primary);"
            >
              {{ appStore.confirmDialog.title }}
            </AlertDialogTitle>
            <AlertDialogDescription
              class="mt-2 text-[13px] leading-relaxed"
              style="color: var(--ink-secondary);"
            >
              {{ appStore.confirmDialog.description }}
            </AlertDialogDescription>
          </div>
        </div>

        <div class="mt-5 flex items-center justify-end gap-2.5">
          <AlertDialogCancel
            class="pressable inline-flex h-8 items-center justify-center rounded-[var(--radius-md)] border px-3.5 text-[13px] font-medium cursor-pointer"
            style="
              background-color: var(--bg-surface);
              border-color: var(--border-default);
              color: var(--ink-primary);
            "
          >
            {{ t('confirm.cancel') }}
          </AlertDialogCancel>
          <AlertDialogAction
            class="pressable inline-flex h-8 items-center justify-center rounded-[var(--radius-md)] px-4 text-[13px] font-medium cursor-pointer"
            :style="{
              backgroundColor:
                appStore.confirmDialog.tone === 'danger'
                  ? 'var(--status-danger)'
                  : 'var(--brand-primary)',
              color: 'var(--brand-on-primary)',
            }"
            @click="handleConfirm"
          >
            {{ appStore.confirmDialog.confirmLabel }}
          </AlertDialogAction>
        </div>
      </AlertDialogContent>
    </AlertDialogPortal>
  </AlertDialogRoot>
</template>
