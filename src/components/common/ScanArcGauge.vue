<script setup lang="ts">
import { computed } from 'vue'
import type { ScanStatus } from '@/types/ipc'
import { formatBytes } from '@/utils/format'

interface Props {
  status: ScanStatus
  physicalBytes: number
  scannedFiles: number
  statusLabel: string
}

const props = defineProps<Props>()

const RADIUS = 54
const CIRCUMFERENCE = 2 * Math.PI * RADIUS

const progressFraction = computed(() => {
  if (props.status === 'completed') return 1
  if (props.status === 'idle' || props.status === 'cancelled') return 0
  // Bounded progressive visual sweep while scanning
  return Math.min(0.92, 0.16 + (props.scannedFiles % 5000) / 5600)
})

const strokeDashoffset = computed(() => CIRCUMFERENCE * (1 - progressFraction.value))

const strokeColor = computed(() => {
  if (props.status === 'completed') return 'var(--status-success)'
  if (props.status === 'paused') return 'var(--status-warning)'
  if (props.status === 'error') return 'var(--status-danger)'
  return 'var(--brand-accent)'
})
</script>

<template>
  <div class="relative flex h-[140px] w-[140px] shrink-0 items-center justify-center">
    <svg class="h-full w-full -rotate-90" viewBox="0 0 128 128" aria-hidden="true">
      <circle
        cx="64"
        cy="64"
        :r="RADIUS"
        fill="none"
        stroke="var(--border-subtle)"
        stroke-width="7"
      />
      <circle
        cx="64"
        cy="64"
        :r="RADIUS"
        fill="none"
        :stroke="strokeColor"
        stroke-width="7"
        stroke-linecap="round"
        :stroke-dasharray="CIRCUMFERENCE"
        :stroke-dashoffset="strokeDashoffset"
        style="transition: stroke-dashoffset 220ms ease-out, stroke 200ms ease-out;"
      />
    </svg>
    <div class="absolute inset-0 flex flex-col items-center justify-center text-center px-2">
      <span class="text-[11px] font-medium" style="color: var(--ink-muted);">
        {{ statusLabel }}
      </span>
      <span class="tabular-nums mt-0.5 text-[17px] font-semibold tracking-tight" style="color: var(--ink-primary);">
        {{ formatBytes(physicalBytes) }}
      </span>
    </div>
  </div>
</template>
