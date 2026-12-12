<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { Check, Copy, FolderOpen, Lock, ShieldPlus, X } from 'lucide-vue-next'
import RiskBadge from '@/components/common/RiskBadge.vue'
import { backendService } from '@/services/backend'
import { useAppStore } from '@/stores/useAppStore'
import { useHistoryStore } from '@/stores/useHistoryStore'
import { useScannerStore } from '@/stores/useScannerStore'
import { formatBytes, formatSmartDate } from '@/utils/format'

const appStore = useAppStore()
const historyStore = useHistoryStore()
const scannerStore = useScannerStore()
const { t } = useI18n()

const copied = ref(false)
const whitelisting = ref(false)

const item = computed(() => appStore.inspectedItem)

const isAlreadyWhitelisted = computed(() => {
  if (!item.value) return false
  return historyStore.whitelist.some((w) => item.value!.path.startsWith(w.path))
})

async function copyPath() {
  if (!item.value) return
  try {
    await navigator.clipboard.writeText(item.value.path)
    copied.value = true
    setTimeout(() => {
      copied.value = false
    }, 1800)
  } catch {
    copied.value = false
  }
}

async function revealPath() {
  if (!item.value) return
  await backendService.revealInFileManager(item.value.path)
}

async function addWhitelist() {
  if (!item.value || isAlreadyWhitelisted.value || whitelisting.value) return
  whitelisting.value = true
  try {
    const targetPath = item.value.path
    await historyStore.addWhitelist(targetPath, `来自详情审查（${item.value.ruleName}）`)
    scannerStore.removePathByWhitelist(targetPath)
    appStore.closeInspector()
  } finally {
    whitelisting.value = false
  }
}
</script>

<template>
  <div v-if="item" class="absolute inset-0 z-30 flex justify-end">
    <div
      class="flex-1"
      style="background-color: var(--bg-scrim);"
      aria-hidden="true"
      @click="appStore.closeInspector()"
    />
    <section
      role="complementary"
      class="cc-bg-surface flex h-full w-[min(388px,calc(100vw-48px))] shrink-0 flex-col border-l"
      style="
        background-color: var(--bg-surface);
        border-color: var(--border-default);
        box-shadow: var(--shadow-elevated);
        overscroll-behavior: contain;
      "
      :aria-label="t('drawer.title')"
    >
      <header
        class="flex items-center justify-between border-b px-4 py-3"
        style="border-color: var(--border-subtle);"
      >
        <h2 class="text-[14px] font-semibold" style="color: var(--ink-primary);">
          {{ t('drawer.title') }}
        </h2>
        <button
          type="button"
          class="pressable inline-flex h-7 w-7 items-center justify-center rounded-[var(--radius-sm)] cursor-pointer"
          style="color: var(--ink-muted);"
          :aria-label="t('drawer.close')"
          @click="appStore.closeInspector()"
        >
          <X :size="16" :stroke-width="1.75" aria-hidden="true" />
        </button>
      </header>

      <div class="flex-1 overflow-y-auto p-4 space-y-5" style="overscroll-behavior: contain;">
        <!-- Title & Risk Badge -->
        <div class="space-y-2.5">
          <div class="flex items-start justify-between gap-2">
            <h3 class="text-[15px] font-semibold break-all" style="color: var(--ink-primary);">
              {{ item.name }}
            </h3>
            <RiskBadge :level="item.riskLevel" />
          </div>

          <div
            v-if="item.riskLevel === 'L4'"
            class="flex items-start gap-2 rounded-[var(--radius-md)] border px-3 py-2 text-[12px]"
            style="
              background-color: var(--risk-l4-bg);
              border-color: var(--risk-l4-border);
              color: var(--risk-l4-ink);
            "
          >
            <Lock :size="14" :stroke-width="1.8" class="mt-0.5 shrink-0" aria-hidden="true" />
            <span>{{ item.protectedReason ?? t('drawer.protectedLock') }}</span>
          </div>

          <div
            v-else-if="item.requiresAppClosed"
            class="rounded-[var(--radius-md)] border px-3 py-2 text-[12px]"
            style="
              background-color: var(--risk-l3-bg);
              border-color: var(--risk-l3-border);
              color: var(--ink-primary);
            "
          >
            {{ t('drawer.appClosedRequired') }}
          </div>
        </div>

        <!-- Monospace Full Path -->
        <div>
          <div class="mb-1.5 flex items-center justify-between">
            <span class="text-[12px] font-medium" style="color: var(--ink-muted);">
              {{ t('cleaner.colItem') }}
            </span>
            <button
              type="button"
              class="pressable inline-flex items-center gap-1 rounded-[var(--radius-sm)] px-2 py-0.5 text-[12px] cursor-pointer"
              style="color: var(--brand-text);"
              @click="copyPath"
            >
              <Check v-if="copied" :size="12" :stroke-width="2" aria-hidden="true" />
              <Copy v-else :size="12" :stroke-width="1.75" aria-hidden="true" />
              <span>{{ copied ? t('drawer.copied') : t('drawer.copyPath') }}</span>
            </button>
          </div>
          <div
            class="font-mono-path rounded-[var(--radius-md)] border p-2.5 text-[12px] leading-relaxed break-all"
            style="
              background-color: var(--bg-inset);
              border-color: var(--border-subtle);
              color: var(--ink-secondary);
            "
          >
            {{ item.path }}
          </div>
        </div>

        <!-- Metrics Grid -->
        <dl
          class="grid grid-cols-2 gap-3 rounded-[var(--radius-md)] border p-3"
          style="background-color: var(--bg-inset); border-color: var(--border-subtle);"
        >
          <div>
            <dt class="text-[11px]" style="color: var(--ink-muted);">
              {{ t('drawer.physicalSize') }}
            </dt>
            <dd class="tabular-nums mt-0.5 text-[14px] font-semibold" style="color: var(--ink-primary);">
              {{ formatBytes(item.physicalBytes) }}
            </dd>
          </div>
          <div>
            <dt class="text-[11px]" style="color: var(--ink-muted);">
              {{ t('drawer.logicalSize') }}
            </dt>
            <dd class="tabular-nums mt-0.5 text-[14px] font-semibold" style="color: var(--ink-secondary);">
              {{ formatBytes(item.logicalBytes) }}
            </dd>
          </div>
          <div>
            <dt class="text-[11px]" style="color: var(--ink-muted);">
              {{ t('drawer.ageDays') }}
            </dt>
            <dd class="tabular-nums mt-0.5 text-[13px] font-medium" style="color: var(--ink-primary);">
              {{ item.ageDays }}
            </dd>
          </div>
          <div>
            <dt class="text-[11px]" style="color: var(--ink-muted);">
              {{ t('drawer.modifiedAt') }}
            </dt>
            <dd class="tabular-nums mt-0.5 text-[12px]" style="color: var(--ink-secondary);">
              {{ formatSmartDate(item.modifiedAt, appStore.locale) }}
            </dd>
          </div>
        </dl>

        <!-- Rule & Risk Rationale -->
        <div class="space-y-3 border-t pt-4" style="border-color: var(--border-subtle);">
          <div>
            <div class="text-[12px] font-medium" style="color: var(--ink-muted);">
              {{ t('drawer.ruleSource') }}
            </div>
            <div class="mt-1 flex flex-wrap items-center gap-2">
              <span class="text-[13px] font-medium" style="color: var(--ink-primary);">
                {{ item.ruleName }}
              </span>
              <code
                class="font-mono-path rounded-[var(--radius-sm)] border px-1.5 py-0.5 text-[11px]"
                style="
                  background-color: var(--bg-inset);
                  border-color: var(--border-subtle);
                  color: var(--ink-muted);
                "
              >
                {{ item.ruleId }}
              </code>
            </div>
          </div>

          <div>
            <div class="text-[12px] font-medium" style="color: var(--ink-muted);">
              {{ t('drawer.riskRationale') }}
            </div>
            <p class="mt-1 text-[13px] leading-relaxed" style="color: var(--ink-secondary);">
              {{ item.riskReason }}
            </p>
          </div>

          <div>
            <div class="text-[12px] font-medium" style="color: var(--ink-muted);">
              {{ t('drawer.attributes') }}
            </div>
            <div class="mt-1.5 flex flex-wrap gap-1.5">
              <span
                class="rounded-[var(--radius-sm)] border px-2 py-0.5 text-[11px]"
                style="
                  background-color: var(--bg-inset);
                  border-color: var(--border-subtle);
                  color: var(--ink-secondary);
                "
              >
                {{ item.isDir ? t('drawer.attrDir') : t('drawer.attrFile') }}
              </span>
              <span
                v-if="item.isSymlink"
                class="rounded-[var(--radius-sm)] border px-2 py-0.5 text-[11px]"
                style="
                  background-color: var(--risk-l4-bg);
                  border-color: var(--risk-l4-border);
                  color: var(--risk-l4-ink);
                "
              >
                {{ t('drawer.attrSymlink') }}
              </span>
              <span
                v-if="item.isHardlink"
                class="rounded-[var(--radius-sm)] border px-2 py-0.5 text-[11px]"
                style="
                  background-color: var(--risk-l3-bg);
                  border-color: var(--risk-l3-border);
                  color: var(--risk-l3-ink);
                "
              >
                {{ t('drawer.attrHardlink') }}
              </span>
              <span
                v-if="item.isSparse"
                class="rounded-[var(--radius-sm)] border px-2 py-0.5 text-[11px]"
                style="
                  background-color: var(--bg-inset);
                  border-color: var(--border-subtle);
                  color: var(--ink-secondary);
                "
              >
                {{ t('drawer.attrSparse') }}
              </span>
              <span
                v-if="item.isCloudPlaceholder"
                class="rounded-[var(--radius-sm)] border px-2 py-0.5 text-[11px]"
                style="
                  background-color: var(--bg-inset);
                  border-color: var(--border-subtle);
                  color: var(--ink-secondary);
                "
              >
                {{ t('drawer.attrCloud') }}
              </span>
            </div>
          </div>
        </div>
      </div>

      <!-- Footer Actions -->
      <footer
        class="flex flex-col gap-2 border-t p-4"
        style="border-color: var(--border-subtle);"
      >
        <button
          type="button"
          class="pressable inline-flex h-8 w-full items-center justify-center gap-1.5 rounded-[var(--radius-md)] border px-3 text-[13px] font-medium cursor-pointer"
          style="
            background-color: var(--bg-inset);
            border-color: var(--border-default);
            color: var(--ink-primary);
          "
          @click="revealPath"
        >
          <FolderOpen :size="14" :stroke-width="1.75" aria-hidden="true" />
          <span>{{ appStore.isMac ? t('drawer.revealInFinder') : t('drawer.revealInExplorer') }}</span>
        </button>

        <button
          type="button"
          :disabled="isAlreadyWhitelisted || whitelisting || item.riskLevel === 'L4'"
          class="pressable inline-flex h-8 w-full items-center justify-center gap-1.5 rounded-[var(--radius-md)] border px-3 text-[13px] font-medium cursor-pointer disabled:cursor-not-allowed disabled:opacity-50"
          style="
            background-color: var(--bg-surface);
            border-color: var(--border-default);
            color: var(--ink-primary);
          "
          @click="addWhitelist"
        >
          <ShieldPlus :size="14" :stroke-width="1.75" aria-hidden="true" />
          <span>{{ isAlreadyWhitelisted ? t('drawer.whitelisted') : t('drawer.addToWhitelist') }}</span>
        </button>
      </footer>
    </section>
  </div>
</template>
