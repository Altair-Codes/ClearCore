<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { formatBytes } from '@/utils/format'

interface Props {
  reclaimableBytes: number
  quarantinedBytes: number
  actualFreedBytes: number
  showHint?: boolean
}

const props = withDefaults(defineProps<Props>(), {
  showHint: true,
})

const { t } = useI18n()

const totalSum = computed(() =>
  Math.max(1, props.reclaimableBytes + props.quarantinedBytes + props.actualFreedBytes),
)

const reclaimablePct = computed(() =>
  Math.round((props.reclaimableBytes / totalSum.value) * 100),
)
const quarantinedPct = computed(() =>
  Math.round((props.quarantinedBytes / totalSum.value) * 100),
)
const freedPct = computed(() =>
  Math.max(0, 100 - reclaimablePct.value - quarantinedPct.value),
)
</script>

<template>
  <section
    class="rounded-[var(--radius-lg)] border p-4"
    style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
  >
    <div class="flex flex-wrap items-center justify-between gap-2 mb-3">
      <h2 class="text-[14px] font-semibold" style="color: var(--ink-primary);">
        {{ t('smartScan.ledgerTitle') }}
      </h2>
      <span class="text-[12px]" style="color: var(--ink-muted);">
        {{ t('app.localGuarantee') }}
      </span>
    </div>

    <!-- Segmented Ratio Bar (#05) using scaleX compositor transforms -->
    <div
      class="flex h-2 w-full overflow-hidden rounded-[var(--radius-pill)] gap-0.5"
      style="background-color: var(--bg-inset);"
      role="img"
      :aria-label="t('smartScan.ledgerTitle')"
    >
      <div
        v-if="reclaimableBytes > 0"
        class="h-full rounded-[var(--radius-pill)]"
        :style="{
          width: `${Math.max(4, reclaimablePct)}%`,
          backgroundColor: 'var(--brand-accent)',
        }"
      />
      <div
        v-if="quarantinedBytes > 0"
        class="h-full rounded-[var(--radius-pill)]"
        :style="{
          width: `${Math.max(4, quarantinedPct)}%`,
          backgroundColor: 'var(--risk-l3-ink)',
        }"
      />
      <div
        v-if="actualFreedBytes > 0"
        class="h-full rounded-[var(--radius-pill)]"
        :style="{
          width: `${Math.max(4, freedPct)}%`,
          backgroundColor: 'var(--status-success)',
        }"
      />
    </div>

    <div class="mt-3.5 grid grid-cols-1 gap-3 sm:grid-cols-3">
      <div class="flex items-start gap-2.5">
        <span
          class="mt-1.5 h-2 w-2 shrink-0 rounded-full"
          style="background-color: var(--brand-accent);"
          aria-hidden="true"
        />
        <div class="min-w-0">
          <div class="text-[12px]" style="color: var(--ink-muted);">
            {{ t('smartScan.ledgerReclaimable') }}
          </div>
          <div class="tabular-nums text-[18px] font-semibold leading-snug" style="color: var(--ink-primary);">
            {{ formatBytes(reclaimableBytes) }}
          </div>
        </div>
      </div>

      <div class="flex items-start gap-2.5">
        <span
          class="mt-1.5 h-2 w-2 shrink-0 rounded-full"
          style="background-color: var(--risk-l3-ink);"
          aria-hidden="true"
        />
        <div class="min-w-0">
          <div class="text-[12px]" style="color: var(--ink-muted);">
            {{ t('smartScan.ledgerQuarantined') }}
          </div>
          <div class="tabular-nums text-[18px] font-semibold leading-snug" style="color: var(--ink-primary);">
            {{ formatBytes(quarantinedBytes) }}
          </div>
        </div>
      </div>

      <div class="flex items-start gap-2.5">
        <span
          class="mt-1.5 h-2 w-2 shrink-0 rounded-full"
          style="background-color: var(--status-success);"
          aria-hidden="true"
        />
        <div class="min-w-0">
          <div class="text-[12px]" style="color: var(--ink-muted);">
            {{ t('smartScan.ledgerActualFreed') }}
          </div>
          <div class="tabular-nums text-[18px] font-semibold leading-snug" style="color: var(--status-success);">
            {{ formatBytes(actualFreedBytes) }}
          </div>
        </div>
      </div>
    </div>

    <p v-if="showHint" class="mt-3 text-[12px] leading-relaxed" style="color: var(--ink-muted);">
      {{ t('smartScan.ledgerTruthHint') }}
    </p>
  </section>
</template>
