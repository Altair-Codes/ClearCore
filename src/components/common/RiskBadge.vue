<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { AlertTriangle, Lock, ShieldAlert, ShieldCheck } from 'lucide-vue-next'
import type { RiskLevel } from '@/types/ipc'

interface Props {
  level: RiskLevel
  compact?: boolean
}

const props = withDefaults(defineProps<Props>(), {
  compact: false,
})

const { t } = useI18n()

const iconComponent = computed(() => {
  switch (props.level) {
    case 'L1':
      return ShieldCheck
    case 'L2':
      return ShieldAlert
    case 'L3':
      return AlertTriangle
    case 'L4':
      return Lock
  }
})

const styleVars = computed(() => {
  const key = props.level.toLowerCase()
  return {
    color: `var(--risk-${key}-ink)`,
    backgroundColor: `var(--risk-${key}-bg)`,
    borderColor: `var(--risk-${key}-border)`,
  }
})
</script>

<template>
  <span
    class="inline-flex items-center gap-1.5 rounded-[var(--radius-sm)] border px-2 py-0.5 text-[12px] font-medium leading-4 whitespace-nowrap"
    :style="styleVars"
    :title="t(`risk.${level}.desc`)"
  >
    <component :is="iconComponent" :size="13" :stroke-width="1.75" aria-hidden="true" />
    <span class="tabular-nums font-semibold">{{ level }}</span>
    <span v-if="!compact">{{ t(`risk.${level}.label`) }}</span>
  </span>
</template>
