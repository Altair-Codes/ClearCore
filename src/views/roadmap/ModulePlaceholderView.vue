<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { ArrowLeft, CheckCircle2, ShieldAlert } from 'lucide-vue-next'
import { useAppStore } from '@/stores/useAppStore'
import type { NavModuleId } from '@/types/ipc'

interface Props {
  moduleId: Exclude<NavModuleId, 'smart-scan' | 'junk-cleaner' | 'history' | 'settings'>
}

const props = defineProps<Props>()
const appStore = useAppStore()
const { t, tm } = useI18n()

const scopes = computed(() => tm(`roadmap.modules.${props.moduleId}.scopes`) as string[])
const guardrails = computed(() => tm(`roadmap.modules.${props.moduleId}.guardrails`) as string[])
</script>

<template>
  <div class="mx-auto flex w-full max-w-[820px] flex-col gap-5">
    <section
      class="rounded-[var(--radius-xl)] border p-6 space-y-4"
      style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
    >
      <div class="flex flex-wrap items-center justify-between gap-2">
        <h1 class="text-[20px] font-semibold tracking-tight" style="color: var(--ink-primary);">
          {{ t(`roadmap.modules.${moduleId}.title`) }}
        </h1>
        <span
          class="rounded-[var(--radius-sm)] border px-2.5 py-0.5 text-[12px] font-medium"
          style="
            background-color: var(--brand-soft-bg);
            border-color: var(--brand-soft-border);
            color: var(--brand-text);
          "
        >
          {{ t('roadmap.phaseBadge') }}
        </span>
      </div>

      <p class="max-w-[65ch] text-[13.5px] leading-relaxed" style="color: var(--ink-secondary);">
        {{ t(`roadmap.modules.${moduleId}.desc`) }}
      </p>

      <div class="grid grid-cols-1 gap-4 pt-2 md:grid-cols-2">
        <div
          class="rounded-[var(--radius-md)] border p-4 space-y-2.5"
          style="background-color: var(--bg-inset); border-color: var(--border-subtle);"
        >
          <div class="text-[13px] font-semibold" style="color: var(--ink-primary);">
            {{ t('roadmap.plannedScope') }}
          </div>
          <ul class="space-y-2 text-[12.5px]" style="color: var(--ink-secondary);">
            <li v-for="line in scopes" :key="line" class="flex items-start gap-2">
              <CheckCircle2
                :size="14"
                :stroke-width="1.8"
                class="mt-0.5 shrink-0"
                style="color: var(--brand-accent);"
                aria-hidden="true"
              />
              <span>{{ line }}</span>
            </li>
          </ul>
        </div>

        <div
          class="rounded-[var(--radius-md)] border p-4 space-y-2.5"
          style="background-color: var(--bg-inset); border-color: var(--border-subtle);"
        >
          <div class="text-[13px] font-semibold" style="color: var(--ink-primary);">
            {{ t('roadmap.safetyBoundary') }}
          </div>
          <ul class="space-y-2 text-[12.5px]" style="color: var(--ink-secondary);">
            <li v-for="line in guardrails" :key="line" class="flex items-start gap-2">
              <ShieldAlert
                :size="14"
                :stroke-width="1.8"
                class="mt-0.5 shrink-0"
                style="color: var(--risk-l3-ink);"
                aria-hidden="true"
              />
              <span>{{ line }}</span>
            </li>
          </ul>
        </div>
      </div>

      <div class="pt-2">
        <button
          type="button"
          class="pressable inline-flex h-8 items-center gap-1.5 rounded-[var(--radius-md)] border px-3.5 text-[12.5px] font-medium cursor-pointer"
          style="
            background-color: var(--bg-inset);
            border-color: var(--border-default);
            color: var(--ink-primary);
          "
          @click="appStore.navigateTo('smart-scan')"
        >
          <ArrowLeft :size="14" :stroke-width="1.75" aria-hidden="true" />
          <span>{{ t('roadmap.goSmartScan') }}</span>
        </button>
      </div>
    </section>
  </div>
</template>
