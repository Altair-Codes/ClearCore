<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import {
  HardDrive,
  ListFilter,
  Pause,
  Play,
  Radar,
  RotateCcw,
  ShieldCheck,
  Square,
} from 'lucide-vue-next'
import ScanArcGauge from '@/components/common/ScanArcGauge.vue'
import SpaceLedgerBar from '@/components/common/SpaceLedgerBar.vue'
import { useAppStore } from '@/stores/useAppStore'
import { useScannerStore } from '@/stores/useScannerStore'
import { formatBytes, formatCount, formatDurationMs, formatSmartDate, truncateMiddlePath } from '@/utils/format'

const appStore = useAppStore()
const scannerStore = useScannerStore()
const { t } = useI18n()

const usedPercent = computed(() => {
  const total = appStore.diskOverview.totalBytes
  if (total <= 0) return 0
  return Math.min(100, Math.round((appStore.diskOverview.usedBytes / total) * 100))
})

const statusLabel = computed(() => {
  switch (scannerStore.status) {
    case 'scanning':
      return t('smartScan.statusScanning')
    case 'paused':
      return t('smartScan.statusPaused')
    case 'completed':
      return t('smartScan.statusCompleted')
    case 'cancelled':
      return t('smartScan.statusCancelled')
    case 'error':
      return t('smartScan.statusError')
    default:
      return t('smartScan.statusIdle')
  }
})

const isRunning = computed(
  () => scannerStore.status === 'scanning' || scannerStore.status === 'paused',
)

const l1SelectedItems = computed(() =>
  scannerStore.selectedItems.filter((i) => i.riskLevel === 'L1' && !i.isSymlink),
)

const l1SelectedBytes = computed(() =>
  l1SelectedItems.value.reduce((acc, i) => acc + i.physicalBytes, 0),
)

async function handleQuarantineL1() {
  if (l1SelectedItems.value.length === 0 || scannerStore.isCleaning) return
  await scannerStore.executeCleanIds(
    l1SelectedItems.value.map((i) => i.id),
    'quarantine',
  )
}
</script>

<template>
  <div class="mx-auto flex w-full max-w-[1160px] flex-col gap-5">
    <!-- Hero Stat-Led Workbench Panel -->
    <section
      class="flex flex-col gap-5 rounded-[var(--radius-xl)] border p-5 sm:flex-row sm:items-center"
      style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
    >
      <ScanArcGauge
        :status="scannerStore.status"
        :physical-bytes="scannerStore.totalPhysicalBytes"
        :scanned-files="scannerStore.scannedFiles"
        :status-label="statusLabel"
      />

      <div class="min-w-0 flex-1 space-y-3">
        <div class="space-y-1.5">
          <h1 class="text-[22px] font-semibold tracking-tight" style="color: var(--ink-primary);">
            {{ t('smartScan.title') }}
          </h1>
          <p class="max-w-[65ch] text-[13.5px] leading-relaxed" style="color: var(--ink-secondary);">
            {{ t('smartScan.subtitle') }}
          </p>

          <!-- Live Scanning Path or L1 Safety Guarantee -->
          <div
            v-if="isRunning && scannerStore.currentPath"
            class="font-mono-path truncate rounded-[var(--radius-sm)] border px-2.5 py-1 text-[12px]"
            style="
              background-color: var(--bg-inset);
              border-color: var(--border-subtle);
              color: var(--ink-secondary);
            "
          >
            {{ truncateMiddlePath(scannerStore.currentPath, 68) }}
          </div>
          <div v-else class="flex items-start gap-2 text-[12px]" style="color: var(--ink-muted);">
            <ShieldCheck
              :size="14"
              :stroke-width="1.75"
              class="mt-0.5 shrink-0"
              style="color: var(--risk-l1-ink);"
              aria-hidden="true"
            />
            <span>{{ t('smartScan.l1AutoHint') }}</span>
          </div>
        </div>

        <!-- Primary Action Buttons -->
        <div class="flex flex-wrap items-center gap-2.5 pt-0.5">
          <button
            v-if="!isRunning"
            type="button"
            class="pressable inline-flex h-9 items-center gap-2 rounded-[var(--radius-md)] px-4 text-[13.5px] font-semibold cursor-pointer"
            style="background-color: var(--brand-primary); color: var(--brand-on-primary);"
            @click="scannerStore.startScan('smart')"
          >
            <Radar v-if="scannerStore.status === 'idle'" :size="16" :stroke-width="1.8" aria-hidden="true" />
            <RotateCcw v-else :size="16" :stroke-width="1.8" aria-hidden="true" />
            <span>
              {{
                scannerStore.status === 'idle' ? t('smartScan.startBtn') : t('smartScan.rescanBtn')
              }}
            </span>
          </button>

          <template v-else>
            <button
              v-if="scannerStore.status === 'scanning'"
              type="button"
              class="pressable inline-flex h-9 items-center gap-1.5 rounded-[var(--radius-md)] border px-3.5 text-[13px] font-medium cursor-pointer"
              style="
                background-color: var(--bg-inset);
                border-color: var(--border-default);
                color: var(--ink-primary);
              "
              @click="scannerStore.pauseScan()"
            >
              <Pause :size="15" :stroke-width="1.8" aria-hidden="true" />
              <span>{{ t('smartScan.pauseBtn') }}</span>
            </button>

            <button
              v-else
              type="button"
              class="pressable inline-flex h-9 items-center gap-1.5 rounded-[var(--radius-md)] px-3.5 text-[13px] font-medium cursor-pointer"
              style="background-color: var(--brand-primary); color: var(--brand-on-primary);"
              @click="scannerStore.resumeScan()"
            >
              <Play :size="15" :stroke-width="1.8" aria-hidden="true" />
              <span>{{ t('smartScan.resumeBtn') }}</span>
            </button>

            <button
              type="button"
              class="pressable inline-flex h-9 items-center gap-1.5 rounded-[var(--radius-md)] border px-3.5 text-[13px] font-medium cursor-pointer"
              style="
                background-color: var(--risk-l4-bg);
                border-color: var(--risk-l4-border);
                color: var(--risk-l4-ink);
              "
              @click="scannerStore.cancelScan()"
            >
              <Square :size="14" :stroke-width="1.8" aria-hidden="true" />
              <span>{{ t('smartScan.cancelBtn') }}</span>
            </button>
          </template>

          <button
            v-if="scannerStore.items.length > 0 && !isRunning"
            type="button"
            class="pressable inline-flex h-9 items-center gap-1.5 rounded-[var(--radius-md)] border px-3.5 text-[13px] font-medium cursor-pointer"
            style="
              background-color: var(--bg-inset);
              border-color: var(--border-default);
              color: var(--ink-primary);
            "
            @click="appStore.navigateTo('junk-cleaner')"
          >
            <ListFilter :size="15" :stroke-width="1.75" aria-hidden="true" />
            <span>{{ t('smartScan.inspectDetails') }}</span>
          </button>

          <button
            v-if="scannerStore.status === 'completed' && l1SelectedItems.length > 0"
            type="button"
            :disabled="scannerStore.isCleaning"
            class="pressable inline-flex h-9 items-center gap-1.5 rounded-[var(--radius-md)] border px-3.5 text-[13px] font-medium cursor-pointer disabled:opacity-50"
            style="
              background-color: var(--risk-l1-bg);
              border-color: var(--risk-l1-border);
              color: var(--risk-l1-ink);
            "
            @click="handleQuarantineL1"
          >
            <ShieldCheck :size="15" :stroke-width="1.8" aria-hidden="true" />
            <span>{{ t('smartScan.quarantineL1Btn') }} ({{ formatBytes(l1SelectedBytes) }})</span>
          </button>
        </div>
      </div>
    </section>

    <!-- 4 Live Telemetry KPIs -->
    <section class="grid grid-cols-2 gap-3 lg:grid-cols-4">
      <div
        class="rounded-[var(--radius-lg)] border p-4"
        style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
      >
        <div class="text-[12px]" style="color: var(--ink-muted);">
          {{ t('smartScan.scannedFiles') }}
        </div>
        <div class="tabular-nums mt-1 text-[22px] font-semibold" style="color: var(--ink-primary);">
          {{ formatCount(scannerStore.scannedFiles, appStore.locale) }}
        </div>
      </div>

      <div
        class="rounded-[var(--radius-lg)] border p-4"
        style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
      >
        <div class="text-[12px]" style="color: var(--ink-muted);">
          {{ t('smartScan.matchedItems') }}
        </div>
        <div class="tabular-nums mt-1 text-[22px] font-semibold" style="color: var(--ink-primary);">
          {{ formatCount(scannerStore.matchedItems, appStore.locale) }}
        </div>
      </div>

      <div
        class="rounded-[var(--radius-lg)] border p-4"
        style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
      >
        <div class="text-[12px]" style="color: var(--ink-muted);">
          {{ t('smartScan.reclaimableSelected') }}
        </div>
        <div class="tabular-nums mt-1 text-[22px] font-semibold" style="color: var(--brand-text);">
          {{ formatBytes(scannerStore.selectedPhysicalBytes) }}
        </div>
      </div>

      <div
        class="rounded-[var(--radius-lg)] border p-4"
        style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
      >
        <div class="text-[12px]" style="color: var(--ink-muted);">
          {{ t('smartScan.elapsedTime') }}
        </div>
        <div class="tabular-nums mt-1 text-[22px] font-semibold" style="color: var(--ink-primary);">
          {{ formatDurationMs(scannerStore.elapsedMs) }}
        </div>
      </div>
    </section>

    <!-- Truthful Dual-Track Space Ledger -->
    <SpaceLedgerBar
      :reclaimable-bytes="scannerStore.totalPhysicalBytes"
      :quarantined-bytes="appStore.diskOverview.totalQuarantinedBytes"
      :actual-freed-bytes="appStore.diskOverview.totalActualFreedBytes"
    />

    <!-- Category Discovery Breakdown (if scan has results) -->
    <section
      v-if="scannerStore.categoryTotals.length > 0"
      class="rounded-[var(--radius-lg)] border p-4"
      style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
    >
      <div class="mb-3 flex items-center justify-between">
        <h2 class="text-[14px] font-semibold" style="color: var(--ink-primary);">
          {{ t('cleaner.allCategories') }}
        </h2>
        <button
          type="button"
          class="text-[12.5px] font-medium cursor-pointer"
          style="color: var(--brand-text);"
          @click="appStore.navigateTo('junk-cleaner')"
        >
          {{ t('smartScan.inspectDetails') }}
        </button>
      </div>

      <div class="grid grid-cols-1 gap-2.5 sm:grid-cols-2 lg:grid-cols-3">
        <button
          v-for="cat in scannerStore.categoryTotals"
          :key="cat.category"
          type="button"
          class="pressable flex items-center justify-between rounded-[var(--radius-md)] border px-3.5 py-2.5 text-left cursor-pointer"
          style="background-color: var(--bg-inset); border-color: var(--border-subtle);"
          @click="appStore.navigateTo('junk-cleaner')"
        >
          <div class="min-w-0">
            <div class="truncate text-[13px] font-medium" style="color: var(--ink-primary);">
              {{ t(`categories.${cat.category}`) }}
            </div>
            <div class="tabular-nums mt-0.5 text-[11.5px]" style="color: var(--ink-muted);">
              {{ formatCount(cat.itemCount, appStore.locale) }}
            </div>
          </div>
          <span class="tabular-nums text-[14px] font-semibold" style="color: var(--ink-primary);">
            {{ formatBytes(cat.physicalBytes) }}
          </span>
        </button>
      </div>
    </section>

    <!-- Primary Volume Overview + Last Cleanup Batch -->
    <section class="grid grid-cols-1 gap-4 lg:grid-cols-2">
      <div
        class="rounded-[var(--radius-lg)] border p-4"
        style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
      >
        <div class="flex items-center justify-between">
          <div class="flex items-center gap-2">
            <HardDrive :size="16" :stroke-width="1.75" style="color: var(--brand-accent);" aria-hidden="true" />
            <h2 class="text-[14px] font-semibold" style="color: var(--ink-primary);">
              {{ t('smartScan.diskCapacity') }}
            </h2>
          </div>
          <span class="font-mono-path text-[12px]" style="color: var(--ink-muted);">
            {{ appStore.diskOverview.volumeName }}
          </span>
        </div>

        <div
          class="mt-3 h-2 w-full overflow-hidden rounded-[var(--radius-pill)]"
          style="background-color: var(--bg-inset);"
        >
          <div
            class="h-full rounded-[var(--radius-pill)]"
            :style="{
              width: `${usedPercent}%`,
              backgroundColor: usedPercent > 88 ? 'var(--risk-l3-ink)' : 'var(--brand-accent)',
            }"
          />
        </div>

        <div class="mt-3 flex items-center justify-between text-[12.5px]">
          <span style="color: var(--ink-secondary);">
            {{ t('smartScan.usedSpace') }}
            <strong class="tabular-nums ml-1" style="color: var(--ink-primary);">
              {{ formatBytes(appStore.diskOverview.usedBytes) }}
            </strong>
            / {{ formatBytes(appStore.diskOverview.totalBytes) }}
          </span>
          <span style="color: var(--ink-secondary);">
            {{ t('smartScan.freeSpace') }}
            <strong class="tabular-nums ml-1" style="color: var(--status-success);">
              {{ formatBytes(appStore.diskOverview.availableBytes) }}
            </strong>
          </span>
        </div>
      </div>

      <div
        class="rounded-[var(--radius-lg)] border p-4"
        style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
      >
        <div class="flex items-center justify-between">
          <h2 class="text-[14px] font-semibold" style="color: var(--ink-primary);">
            {{ t('smartScan.lastCleanup') }}
          </h2>
          <button
            type="button"
            class="text-[12px] font-medium cursor-pointer"
            style="color: var(--brand-text);"
            @click="appStore.navigateTo('history')"
          >
            {{ t('nav.items.history') }}
          </button>
        </div>

        <div v-if="appStore.diskOverview.lastBatch" class="mt-3 space-y-1.5">
          <p class="text-[13px]" style="color: var(--ink-secondary);">
            {{ appStore.diskOverview.lastBatch.summary }}
          </p>
          <div class="flex flex-wrap items-center gap-4 text-[12px]" style="color: var(--ink-muted);">
            <span class="tabular-nums">
              {{ formatSmartDate(appStore.diskOverview.lastBatch.executedAt, appStore.locale) }}
            </span>
            <span class="tabular-nums">
              {{ t('history.batchCols.quarantined') }}:
              {{ formatBytes(appStore.diskOverview.lastBatch.quarantinedBytes) }}
            </span>
            <span class="tabular-nums">
              {{ t('history.batchCols.freed') }}:
              {{ formatBytes(appStore.diskOverview.lastBatch.freedBytes) }}
            </span>
          </div>
        </div>
        <p v-else class="mt-3 text-[13px]" style="color: var(--ink-muted);">
          {{ t('smartScan.noHistoryYet') }}
        </p>
      </div>
    </section>
  </div>
</template>
