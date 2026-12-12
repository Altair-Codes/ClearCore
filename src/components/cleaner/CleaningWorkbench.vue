<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useVirtualizer } from '@tanstack/vue-virtual'
import {
  Check,
  FileText,
  Folder,
  Lock,
  Radar,
  Search,
  ShieldCheck,
  Trash2,
} from 'lucide-vue-next'
import RiskBadge from '@/components/common/RiskBadge.vue'
import { useAppStore } from '@/stores/useAppStore'
import { useScannerStore } from '@/stores/useScannerStore'
import type { CleanupMethod, RiskLevel, ScanCategory, ScanItem } from '@/types/ipc'
import { formatBytes, truncateMiddlePath } from '@/utils/format'

type SortKey = 'size' | 'age' | 'risk'

const appStore = useAppStore()
const scannerStore = useScannerStore()
const { t } = useI18n()

const selectedCategory = ref<ScanCategory | 'all'>('all')
const searchQuery = ref('')
const activeRisks = ref<Set<RiskLevel>>(new Set(['L1', 'L2', 'L3', 'L4']))
const sortBy = ref<SortKey>('size')
const listParentRef = ref<HTMLElement | null>(null)

const RISK_ORDER: Record<RiskLevel, number> = { L1: 1, L2: 2, L3: 3, L4: 4 }

const filteredItems = computed<ScanItem[]>(() => {
  const q = searchQuery.value.trim().toLowerCase()
  const list = scannerStore.items.filter((item) => {
    if (selectedCategory.value !== 'all' && item.category !== selectedCategory.value) return false
    if (!activeRisks.value.has(item.riskLevel)) return false
    if (
      q &&
      !item.name.toLowerCase().includes(q) &&
      !item.path.toLowerCase().includes(q) &&
      !item.ruleName.toLowerCase().includes(q)
    ) {
      return false
    }
    return true
  })

  return [...list].sort((a, b) => {
    if (sortBy.value === 'size') return b.physicalBytes - a.physicalBytes
    if (sortBy.value === 'age') return b.ageDays - a.ageDays
    return RISK_ORDER[a.riskLevel] - RISK_ORDER[b.riskLevel]
  })
})

const rowVirtualizer = useVirtualizer(
  computed(() => ({
    count: filteredItems.value.length,
    getScrollElement: () => listParentRef.value,
    estimateSize: () => 58,
    overscan: 8,
  })),
)

const virtualRows = computed(() => rowVirtualizer.value.getVirtualItems())
const totalVirtualHeight = computed(() => rowVirtualizer.value.getTotalSize())

function toggleRiskFilter(level: RiskLevel) {
  const next = new Set(activeRisks.value)
  if (next.has(level) && next.size > 1) {
    next.delete(level)
  } else {
    next.add(level)
  }
  activeRisks.value = next
}

function categorySelectedState(cat: ScanCategory): 'all' | 'partial' | 'none' {
  const eligible = scannerStore.items.filter(
    (i) => i.category === cat && i.riskLevel !== 'L4' && !i.isSymlink,
  )
  if (eligible.length === 0) return 'none'
  const checkedCount = eligible.filter((i) => scannerStore.selectedIds.has(i.id)).length
  if (checkedCount === 0) return 'none'
  if (checkedCount === eligible.length) return 'all'
  return 'partial'
}

function setMethod(method: CleanupMethod) {
  scannerStore.cleanupMethod = method
}

async function handleExecuteCleanup() {
  if (scannerStore.selectedCount === 0 || scannerStore.isCleaning) return
  const ids = scannerStore.selectedItems.map((i) => i.id)
  const preview = await scannerStore.previewSelectedPlan()
  const formattedSize = formatBytes(preview.totalPhysicalBytes)

  if (preview.method === 'permanent') {
    appStore.requestConfirmation({
      title: t('confirm.permanentTitle'),
      description: t('confirm.permanentDesc', {
        count: preview.totalCount,
        size: formattedSize,
      }),
      confirmLabel: t('confirm.permanentConfirmBtn', { size: formattedSize }),
      tone: 'danger',
      onConfirm: async () => {
        await scannerStore.executeCleanIds(preview.eligibleIds, 'permanent')
      },
    })
    return
  }

  if (preview.highRiskCount > 0) {
    appStore.requestConfirmation({
      title: t('confirm.quarantineHighRiskTitle'),
      description: t('confirm.quarantineHighRiskDesc', {
        count: preview.totalCount,
        highRisk: preview.highRiskCount,
        size: formattedSize,
      }),
      confirmLabel: t('confirm.quarantineConfirmBtn'),
      tone: 'warning',
      onConfirm: async () => {
        await scannerStore.executeCleanIds(preview.eligibleIds, 'quarantine')
      },
    })
    return
  }

  await scannerStore.executeCleanIds(ids, 'quarantine')
}

async function quickStartScan() {
  appStore.navigateTo('smart-scan')
  await scannerStore.startScan('smart')
}
</script>

<template>
  <div class="flex h-full min-h-0 flex-col gap-2.5">
    <!-- Header -->
    <header class="flex flex-wrap items-end justify-between gap-3">
      <div class="min-w-0">
        <h1 class="text-[20px] font-semibold tracking-tight" style="color: var(--ink-primary);">
          {{ t('cleaner.title') }}
        </h1>
        <p class="mt-0.5 text-[13px]" style="color: var(--ink-secondary);">
          {{ t('cleaner.subtitle') }}
        </p>
      </div>

      <div class="flex items-center gap-2">
        <button
          type="button"
          class="pressable inline-flex h-8 items-center gap-1.5 rounded-[var(--radius-md)] border px-3 text-[12px] font-medium cursor-pointer"
          style="
            background-color: var(--bg-surface);
            border-color: var(--border-default);
            color: var(--ink-primary);
          "
          @click="scannerStore.selectOnlyL1()"
        >
          <ShieldCheck :size="14" :stroke-width="1.75" style="color: var(--risk-l1-ink);" aria-hidden="true" />
          <span>{{ t('cleaner.selectL1Only') }}</span>
        </button>
        <button
          type="button"
          class="pressable inline-flex h-8 items-center rounded-[var(--radius-md)] border px-3 text-[12px] font-medium cursor-pointer"
          style="
            background-color: var(--bg-surface);
            border-color: var(--border-default);
            color: var(--ink-secondary);
          "
          @click="scannerStore.clearSelection()"
        >
          {{ t('cleaner.clearSelection') }}
        </button>
      </div>
    </header>

    <!-- Main Master-Detail Split -->
    <div
      class="flex min-h-0 flex-1 overflow-hidden rounded-[var(--radius-lg)] border"
      style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
    >
      <!-- Left Category Rail -->
      <div
        role="region"
        :aria-label="t('cleaner.allCategories')"
        class="cc-bg-inset hidden w-[196px] shrink-0 flex-col border-r p-2.5 md:flex lg:w-[220px]"
        style="background-color: var(--bg-inset); border-color: var(--border-subtle);"
      >
        <button
          type="button"
          class="flex w-full items-center justify-between rounded-[var(--radius-sm)] px-2.5 py-2 text-[13px] font-medium cursor-pointer"
          :style="{
            backgroundColor: selectedCategory === 'all' ? 'var(--bg-active)' : 'transparent',
            color: selectedCategory === 'all' ? 'var(--ink-primary)' : 'var(--ink-secondary)',
          }"
          @click="selectedCategory = 'all'"
        >
          <span>{{ t('cleaner.allCategories') }}</span>
          <span class="tabular-nums text-[12px]" style="color: var(--ink-muted);">
            {{ scannerStore.items.length }}
          </span>
        </button>

        <div class="mt-2 space-y-1 overflow-y-auto pr-0.5">
          <div
            v-for="cat in scannerStore.categoryTotals"
            :key="cat.category"
            class="flex items-center gap-2 rounded-[var(--radius-sm)] px-2 py-1.5"
            :style="{
              backgroundColor: selectedCategory === cat.category ? 'var(--bg-active)' : 'transparent',
            }"
          >
            <button
              type="button"
              class="flex h-4 w-4 shrink-0 items-center justify-center rounded-[4px] border cursor-pointer"
              :style="{
                backgroundColor:
                  categorySelectedState(cat.category) !== 'none'
                    ? 'var(--brand-primary)'
                    : 'var(--bg-surface)',
                borderColor:
                  categorySelectedState(cat.category) !== 'none'
                    ? 'var(--brand-primary)'
                    : 'var(--border-default)',
                color: 'var(--brand-on-primary)',
              }"
              :aria-label="t(`categories.${cat.category}`)"
              @click="
                scannerStore.toggleCategory(
                  cat.category,
                  categorySelectedState(cat.category) !== 'all',
                )
              "
            >
              <Check
                v-if="categorySelectedState(cat.category) === 'all'"
                :size="11"
                :stroke-width="2.5"
                aria-hidden="true"
              />
              <span
                v-else-if="categorySelectedState(cat.category) === 'partial'"
                class="h-0.5 w-2 rounded-full"
                style="background-color: var(--brand-on-primary);"
              />
            </button>

            <button
              type="button"
              class="flex min-w-0 flex-1 items-center justify-between gap-2 text-left cursor-pointer"
              @click="selectedCategory = cat.category"
            >
              <span
                class="truncate text-[12.5px] font-medium"
                :style="{
                  color:
                    selectedCategory === cat.category
                      ? 'var(--ink-primary)'
                      : 'var(--ink-secondary)',
                }"
              >
                {{ t(`categories.${cat.category}`) }}
              </span>
              <span class="tabular-nums shrink-0 text-[11px]" style="color: var(--ink-muted);">
                {{ formatBytes(cat.physicalBytes) }}
              </span>
            </button>
          </div>
        </div>
      </div>

      <!-- Right Filter Bar + Virtualized List -->
      <div class="flex min-w-0 flex-1 flex-col">
        <!-- Toolbar -->
        <div
          class="flex flex-wrap items-center justify-between gap-2.5 border-b px-3.5 py-2.5"
          style="border-color: var(--border-subtle);"
        >
          <div
            class="flex h-8 min-w-[200px] flex-1 items-center gap-2 rounded-[var(--radius-sm)] border px-2.5"
            style="background-color: var(--bg-inset); border-color: var(--border-default);"
          >
            <Search :size="14" :stroke-width="1.75" style="color: var(--ink-muted);" aria-hidden="true" />
            <input
              v-model="searchQuery"
              type="text"
              :placeholder="t('cleaner.searchPlaceholder')"
              class="w-full bg-transparent text-[13px] outline-none"
              style="color: var(--ink-primary);"
            />
          </div>

          <div class="flex flex-wrap items-center gap-1.5">
            <button
              v-for="lvl in (['L1', 'L2', 'L3', 'L4'] as RiskLevel[])"
              :key="lvl"
              type="button"
              class="pressable h-7 rounded-[var(--radius-sm)] border px-2 text-[12px] font-medium cursor-pointer"
              :style="{
                backgroundColor: activeRisks.has(lvl)
                  ? `var(--risk-${lvl.toLowerCase()}-bg)`
                  : 'transparent',
                borderColor: activeRisks.has(lvl)
                  ? `var(--risk-${lvl.toLowerCase()}-border)`
                  : 'var(--border-subtle)',
                color: activeRisks.has(lvl)
                  ? `var(--risk-${lvl.toLowerCase()}-ink)`
                  : 'var(--ink-muted)',
              }"
              :aria-pressed="activeRisks.has(lvl)"
              @click="toggleRiskFilter(lvl)"
            >
              {{ lvl }}
            </button>

            <select
              v-model="sortBy"
              class="h-7 rounded-[var(--radius-sm)] border px-2 text-[12px] outline-none cursor-pointer"
              style="
                background-color: var(--bg-inset);
                border-color: var(--border-default);
                color: var(--ink-primary);
              "
            >
              <option value="size">{{ t('cleaner.sortBySize') }}</option>
              <option value="age">{{ t('cleaner.sortByAge') }}</option>
              <option value="risk">{{ t('cleaner.sortByRisk') }}</option>
            </select>
          </div>
        </div>

        <!-- Column Headers -->
        <div
          class="grid grid-cols-[24px_minmax(0,1fr)_76px_84px] items-center gap-2.5 border-b px-3.5 py-2 text-[12px] font-medium"
          style="
            background-color: var(--bg-inset);
            border-color: var(--border-subtle);
            color: var(--ink-muted);
          "
        >
          <span class="block h-4 w-4" aria-hidden="true"><span class="sr-only">选择</span></span>
          <span class="truncate">{{ t('cleaner.colItem') }}</span>
          <span class="whitespace-nowrap">{{ t('cleaner.colRisk') }}</span>
          <span class="whitespace-nowrap text-right">{{ t('cleaner.colSize') }}</span>
        </div>

        <!-- Empty State -->
        <div
          v-if="filteredItems.length === 0"
          class="flex flex-1 flex-col items-center justify-center p-8 text-center"
        >
          <Radar :size="30" :stroke-width="1.5" style="color: var(--ink-muted);" aria-hidden="true" />
          <div class="mt-3 text-[14px] font-semibold" style="color: var(--ink-primary);">
            {{ t('cleaner.emptyTitle') }}
          </div>
          <p class="mt-1 max-w-[360px] text-[13px]" style="color: var(--ink-muted);">
            {{ t('cleaner.emptyDesc') }}
          </p>
          <button
            v-if="scannerStore.items.length === 0"
            type="button"
            class="pressable mt-4 inline-flex h-8 items-center gap-1.5 rounded-[var(--radius-md)] px-4 text-[13px] font-medium cursor-pointer"
            style="background-color: var(--brand-primary); color: var(--brand-on-primary);"
            @click="quickStartScan"
          >
            {{ t('cleaner.runScanNow') }}
          </button>
        </div>

        <!-- Virtualized Item Rows -->
        <div
          v-else
          ref="listParentRef"
          class="min-h-[180px] flex-1 overflow-y-auto"
          style="overscroll-behavior: contain;"
        >
          <div class="relative w-full" :style="{ height: `${totalVirtualHeight}px` }">
            <div
              v-for="vRow in virtualRows"
              :key="filteredItems[vRow.index]!.id"
              class="absolute left-0 top-0 grid w-full grid-cols-[24px_minmax(0,1fr)_76px_84px] items-center gap-2.5 border-b px-3.5 cursor-pointer"
              :style="{
                height: `${vRow.size}px`,
                transform: `translateY(${vRow.start}px)`,
                borderColor: 'var(--border-subtle)',
                backgroundColor:
                  appStore.inspectedItem?.id === filteredItems[vRow.index]!.id
                    ? 'var(--bg-active)'
                    : 'transparent',
              }"
              @click="appStore.openInspector(filteredItems[vRow.index]!)"
            >
              <!-- Checkbox (Locked for L4/Symlink) -->
              <div class="flex items-center justify-center" @click.stop>
                <span
                  v-if="
                    filteredItems[vRow.index]!.riskLevel === 'L4' ||
                    filteredItems[vRow.index]!.isSymlink
                  "
                  class="flex h-4 w-4 items-center justify-center"
                  style="color: var(--risk-l4-ink);"
                  :title="t('drawer.protectedLock')"
                >
                  <Lock :size="13" :stroke-width="1.8" aria-hidden="true" />
                </span>
                <button
                  v-else
                  type="button"
                  role="checkbox"
                  :aria-checked="scannerStore.selectedIds.has(filteredItems[vRow.index]!.id)"
                  :aria-label="filteredItems[vRow.index]!.name"
                  class="flex h-4 w-4 items-center justify-center rounded-[4px] border cursor-pointer"
                  :style="{
                    backgroundColor: scannerStore.selectedIds.has(filteredItems[vRow.index]!.id)
                      ? 'var(--brand-primary)'
                      : 'var(--bg-inset)',
                    borderColor: scannerStore.selectedIds.has(filteredItems[vRow.index]!.id)
                      ? 'var(--brand-primary)'
                      : 'var(--border-default)',
                    color: 'var(--brand-on-primary)',
                  }"
                  @click="scannerStore.toggleItem(filteredItems[vRow.index]!.id)"
                >
                  <Check
                    v-if="scannerStore.selectedIds.has(filteredItems[vRow.index]!.id)"
                    :size="11"
                    :stroke-width="2.5"
                    aria-hidden="true"
                  />
                </button>
              </div>

              <!-- Name + Monospace Path -->
              <div class="flex min-w-0 items-center gap-2.5">
                <Folder
                  v-if="filteredItems[vRow.index]!.isDir"
                  :size="16"
                  :stroke-width="1.7"
                  class="shrink-0"
                  style="color: var(--brand-accent);"
                  aria-hidden="true"
                />
                <FileText
                  v-else
                  :size="16"
                  :stroke-width="1.7"
                  class="shrink-0"
                  style="color: var(--ink-muted);"
                  aria-hidden="true"
                />
                <div class="min-w-0">
                  <div class="truncate text-[13px] font-medium" style="color: var(--ink-primary);">
                    {{ filteredItems[vRow.index]!.name }}
                  </div>
                  <div
                    class="font-mono-path truncate text-[11.5px]"
                    style="color: var(--ink-muted);"
                  >
                    {{ truncateMiddlePath(filteredItems[vRow.index]!.path, 72) }}
                  </div>
                </div>
              </div>

              <!-- Risk Badge -->
              <div>
                <RiskBadge :level="filteredItems[vRow.index]!.riskLevel" compact />
              </div>

              <!-- Physical Bytes -->
              <div
                class="tabular-nums text-right text-[13px] font-medium"
                style="color: var(--ink-primary);"
              >
                {{ formatBytes(filteredItems[vRow.index]!.physicalBytes) }}
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Sticky Bottom Dual-Track Settlement Bar -->
    <footer
      class="sticky bottom-0 flex flex-wrap items-center justify-between gap-2.5 rounded-[var(--radius-lg)] border px-3.5 py-2.5"
      style="background-color: var(--bg-surface); border-color: var(--border-default);"
    >
      <div class="min-w-0 space-y-1">
        <div class="flex flex-wrap items-center gap-2.5">
          <span class="tabular-nums text-[14px] font-semibold" style="color: var(--ink-primary);">
            {{ t('cleaner.selectedCount', { count: scannerStore.selectedCount }) }}
          </span>
          <span
            class="tabular-nums text-[15px] font-semibold"
            style="color: var(--brand-text);"
          >
            {{ formatBytes(scannerStore.selectedPhysicalBytes) }}
          </span>
          <span
            v-if="scannerStore.selectedHighRiskCount > 0"
            class="rounded-[var(--radius-sm)] border px-2 py-0.5 text-[11.5px] font-medium"
            style="
              background-color: var(--risk-l3-bg);
              border-color: var(--risk-l3-border);
              color: var(--risk-l3-ink);
            "
          >
            {{ t('cleaner.l3WarningTag', { count: scannerStore.selectedHighRiskCount }) }}
          </span>
        </div>
        <p class="text-[12px]" style="color: var(--ink-muted);">
          {{
            scannerStore.cleanupMethod === 'quarantine'
              ? t('cleaner.sameDiskNote')
              : t('cleaner.permanentNote')
          }}
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-2.5">
        <div
          class="inline-flex rounded-[var(--radius-md)] border p-0.5"
          style="background-color: var(--bg-inset); border-color: var(--border-subtle);"
          role="group"
        >
          <button
            type="button"
            class="rounded-[var(--radius-sm)] px-2.5 py-1 text-[12px] font-medium cursor-pointer"
            :style="{
              backgroundColor:
                scannerStore.cleanupMethod === 'quarantine' ? 'var(--bg-active)' : 'transparent',
              color:
                scannerStore.cleanupMethod === 'quarantine'
                  ? 'var(--ink-primary)'
                  : 'var(--ink-muted)',
            }"
            @click="setMethod('quarantine')"
          >
            {{ t('cleaner.methodQuarantine') }}
          </button>
          <button
            type="button"
            class="rounded-[var(--radius-sm)] px-2.5 py-1 text-[12px] font-medium cursor-pointer"
            :style="{
              backgroundColor:
                scannerStore.cleanupMethod === 'permanent' ? 'var(--risk-l4-bg)' : 'transparent',
              color:
                scannerStore.cleanupMethod === 'permanent'
                  ? 'var(--risk-l4-ink)'
                  : 'var(--ink-muted)',
            }"
            @click="setMethod('permanent')"
          >
            {{ t('cleaner.methodPermanent') }}
          </button>
        </div>

        <button
          type="button"
          :disabled="scannerStore.selectedCount === 0 || scannerStore.isCleaning"
          class="pressable inline-flex h-9 items-center gap-2 rounded-[var(--radius-md)] px-4 text-[13px] font-semibold cursor-pointer disabled:cursor-not-allowed disabled:opacity-45"
          :style="{
            backgroundColor:
              scannerStore.cleanupMethod === 'permanent'
                ? 'var(--status-danger)'
                : 'var(--brand-primary)',
            color: 'var(--brand-on-primary)',
          }"
          @click="handleExecuteCleanup"
        >
          <Trash2 :size="15" :stroke-width="1.8" aria-hidden="true" />
          <span>
            {{
              scannerStore.cleanupMethod === 'quarantine'
                ? t('cleaner.executeQuarantine')
                : t('cleaner.executePermanent')
            }}
          </span>
        </button>
      </div>
    </footer>
  </div>
</template>
