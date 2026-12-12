<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { TabsContent, TabsList, TabsRoot, TabsTrigger } from 'reka-ui'
import { ArchiveRestore, Plus, RotateCcw, Shield, Trash2 } from 'lucide-vue-next'
import RiskBadge from '@/components/common/RiskBadge.vue'
import { useAppStore } from '@/stores/useAppStore'
import { useHistoryStore } from '@/stores/useHistoryStore'
import type { QuarantineItem } from '@/types/ipc'
import { formatBytes, formatSmartDate, truncateMiddlePath } from '@/utils/format'

const appStore = useAppStore()
const historyStore = useHistoryStore()
const { t } = useI18n()

const activeTab = ref<'batches' | 'quarantine' | 'whitelist'>('batches')
const newWhitelistPath = ref('')
const newWhitelistReason = ref('')

onMounted(() => {
  void historyStore.refreshAll()
})

async function handleRestoreItem(item: QuarantineItem) {
  const res = await historyStore.restoreBatch(item.batchId, [item.id])
  appStore.showSnackbar({
    tone: 'success',
    message: t('snackbar.restoreSuccess', {
      count: res.restoredCount,
      size: formatBytes(res.restoredBytes),
    }),
  })
}

function confirmPurgeItem(item: QuarantineItem) {
  const size = formatBytes(item.physicalBytes)
  appStore.requestConfirmation({
    title: t('confirm.purgeTitle'),
    description: t('confirm.purgeDesc', { count: 1, size }),
    confirmLabel: t('confirm.purgeConfirmBtn', { size }),
    tone: 'danger',
    onConfirm: async () => {
      const res = await historyStore.purgeBatch(item.batchId, [item.id])
      appStore.showSnackbar({
        tone: 'success',
        message: t('snackbar.purgeSuccess', {
          count: res.purgedCount,
          size: formatBytes(res.freedBytes),
        }),
      })
    },
  })
}

function confirmPurgeAll() {
  if (historyStore.activeQuarantineCount === 0) return
  const size = formatBytes(historyStore.activeQuarantineBytes)
  appStore.requestConfirmation({
    title: t('confirm.purgeTitle'),
    description: t('confirm.purgeDesc', {
      count: historyStore.activeQuarantineCount,
      size,
    }),
    confirmLabel: t('confirm.purgeConfirmBtn', { size }),
    tone: 'danger',
    onConfirm: async () => {
      const res = await historyStore.purgeBatch('__ALL__')
      appStore.showSnackbar({
        tone: 'success',
        message: t('snackbar.purgeSuccess', {
          count: res.purgedCount,
          size: formatBytes(res.freedBytes),
        }),
      })
    },
  })
}

async function submitWhitelist() {
  const p = newWhitelistPath.value.trim()
  if (!p) return
  await historyStore.addWhitelist(p, newWhitelistReason.value.trim())
  newWhitelistPath.value = ''
  newWhitelistReason.value = ''
}
</script>

<template>
  <div class="mx-auto flex w-full max-w-[1160px] flex-col gap-4">
    <header class="flex flex-wrap items-end justify-between gap-3">
      <div>
        <h1 class="text-[20px] font-semibold tracking-tight" style="color: var(--ink-primary);">
          {{ t('history.title') }}
        </h1>
        <p class="mt-0.5 text-[13px]" style="color: var(--ink-secondary);">
          {{ t('history.subtitle') }}
        </p>
      </div>

      <button
        v-if="activeTab === 'quarantine' && historyStore.activeQuarantineCount > 0"
        type="button"
        class="pressable inline-flex h-8 items-center gap-1.5 rounded-[var(--radius-md)] px-3.5 text-[12.5px] font-medium cursor-pointer"
        style="background-color: var(--status-danger); color: var(--brand-on-primary);"
        @click="confirmPurgeAll"
      >
        <Trash2 :size="14" :stroke-width="1.8" aria-hidden="true" />
        <span>{{ t('history.purgeAllBtn') }}</span>
      </button>
    </header>

    <TabsRoot v-model="activeTab" class="flex flex-col gap-4">
      <TabsList
        class="inline-flex w-fit rounded-[var(--radius-md)] border p-1"
        style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
      >
        <TabsTrigger
          value="batches"
          class="rounded-[var(--radius-sm)] px-3.5 py-1.5 text-[13px] font-medium cursor-pointer data-[state=active]:font-semibold"
          :style="{
            backgroundColor: activeTab === 'batches' ? 'var(--bg-active)' : 'transparent',
            color: activeTab === 'batches' ? 'var(--ink-primary)' : 'var(--ink-secondary)',
          }"
        >
          {{ t('history.tabs.batches') }}
        </TabsTrigger>
        <TabsTrigger
          value="quarantine"
          class="inline-flex items-center gap-1.5 rounded-[var(--radius-sm)] px-3.5 py-1.5 text-[13px] font-medium cursor-pointer data-[state=active]:font-semibold"
          :style="{
            backgroundColor: activeTab === 'quarantine' ? 'var(--bg-active)' : 'transparent',
            color: activeTab === 'quarantine' ? 'var(--ink-primary)' : 'var(--ink-secondary)',
          }"
        >
          <span>{{ t('history.tabs.quarantine') }}</span>
          <span
            v-if="historyStore.activeQuarantineCount > 0"
            class="tabular-nums rounded-[var(--radius-pill)] px-1.5 py-0.2 text-[11px]"
            style="background-color: var(--brand-soft-bg); color: var(--brand-text);"
          >
            {{ historyStore.activeQuarantineCount }}
          </span>
        </TabsTrigger>
        <TabsTrigger
          value="whitelist"
          class="rounded-[var(--radius-sm)] px-3.5 py-1.5 text-[13px] font-medium cursor-pointer data-[state=active]:font-semibold"
          :style="{
            backgroundColor: activeTab === 'whitelist' ? 'var(--bg-active)' : 'transparent',
            color: activeTab === 'whitelist' ? 'var(--ink-primary)' : 'var(--ink-secondary)',
          }"
        >
          {{ t('history.tabs.whitelist') }}
        </TabsTrigger>
      </TabsList>

      <!-- Tab 1: Batch Ledger -->
      <TabsContent value="batches">
        <div
          class="overflow-hidden rounded-[var(--radius-lg)] border"
          style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
        >
          <div
            v-if="historyStore.history.length === 0"
            class="p-10 text-center text-[13px]"
            style="color: var(--ink-muted);"
          >
            {{ t('history.emptyHistory') }}
          </div>
          <div v-else class="overflow-x-auto">
            <table class="w-full border-collapse text-left text-[13px]">
              <thead>
                <tr
                  class="border-b text-[12px]"
                  style="
                    background-color: var(--bg-inset);
                    border-color: var(--border-subtle);
                    color: var(--ink-muted);
                  "
                >
                  <th class="px-4 py-2.5 font-medium">{{ t('history.batchCols.time') }}</th>
                  <th class="px-4 py-2.5 font-medium">{{ t('history.batchCols.method') }}</th>
                  <th class="px-4 py-2.5 font-medium">{{ t('history.batchCols.count') }}</th>
                  <th class="px-4 py-2.5 font-medium">{{ t('history.batchCols.quarantined') }}</th>
                  <th class="px-4 py-2.5 font-medium">{{ t('history.batchCols.freed') }}</th>
                  <th class="px-4 py-2.5 font-medium">{{ t('history.batchCols.status') }}</th>
                </tr>
              </thead>
              <tbody>
                <tr
                  v-for="row in historyStore.history"
                  :key="row.batchId"
                  class="border-b last:border-b-0"
                  style="border-color: var(--border-subtle);"
                >
                  <td class="tabular-nums px-4 py-3 whitespace-nowrap" style="color: var(--ink-secondary);">
                    {{ formatSmartDate(row.executedAt, appStore.locale) }}
                  </td>
                  <td class="px-4 py-3 whitespace-nowrap" style="color: var(--ink-primary);">
                    {{ t(`history.methodLabels.${row.method}`) }}
                  </td>
                  <td class="tabular-nums px-4 py-3 whitespace-nowrap" style="color: var(--ink-secondary);">
                    {{ row.itemCount }}
                  </td>
                  <td class="tabular-nums px-4 py-3 whitespace-nowrap font-medium" style="color: var(--risk-l3-ink);">
                    {{ formatBytes(row.quarantinedBytes) }}
                  </td>
                  <td class="tabular-nums px-4 py-3 whitespace-nowrap font-semibold" style="color: var(--status-success);">
                    {{ formatBytes(row.freedBytes) }}
                  </td>
                  <td class="px-4 py-3 whitespace-nowrap">
                    <span
                      class="rounded-[var(--radius-sm)] border px-2 py-0.5 text-[11.5px]"
                      style="
                        background-color: var(--bg-inset);
                        border-color: var(--border-subtle);
                        color: var(--ink-secondary);
                      "
                    >
                      {{ t(`history.statusLabels.${row.status}`) }}
                    </span>
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      </TabsContent>

      <!-- Tab 2: Quarantine Restore Center -->
      <TabsContent value="quarantine">
        <div
          class="overflow-hidden rounded-[var(--radius-lg)] border"
          style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
        >
          <div
            v-if="historyStore.quarantine.length === 0"
            class="flex flex-col items-center justify-center p-10 text-center"
          >
            <ArchiveRestore :size="28" :stroke-width="1.5" style="color: var(--ink-muted);" aria-hidden="true" />
            <p class="mt-2.5 text-[13px]" style="color: var(--ink-muted);">
              {{ t('history.emptyQuarantine') }}
            </p>
          </div>

          <div v-else class="divide-y" style="border-color: var(--border-subtle);">
            <div
              v-for="q in historyStore.quarantine"
              :key="q.id"
              class="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
              style="border-color: var(--border-subtle);"
            >
              <div class="min-w-0 flex-1 space-y-1">
                <div class="flex items-center gap-2">
                  <span class="truncate text-[13.5px] font-medium" style="color: var(--ink-primary);">
                    {{ q.name }}
                  </span>
                  <RiskBadge :level="q.riskLevel" compact />
                  <span class="tabular-nums text-[12px] font-semibold" style="color: var(--ink-secondary);">
                    {{ formatBytes(q.physicalBytes) }}
                  </span>
                </div>
                <div class="font-mono-path truncate text-[12px]" style="color: var(--ink-muted);">
                  {{ truncateMiddlePath(q.originalPath, 88) }}
                </div>
              </div>

              <div class="flex items-center gap-2 shrink-0">
                <button
                  type="button"
                  class="pressable inline-flex h-8 items-center gap-1.5 rounded-[var(--radius-sm)] border px-3 text-[12px] font-medium cursor-pointer"
                  style="
                    background-color: var(--bg-inset);
                    border-color: var(--border-default);
                    color: var(--ink-primary);
                  "
                  @click="handleRestoreItem(q)"
                >
                  <RotateCcw :size="13" :stroke-width="1.8" aria-hidden="true" />
                  <span>{{ t('history.restoreBtn') }}</span>
                </button>
                <button
                  type="button"
                  class="pressable inline-flex h-8 items-center gap-1.5 rounded-[var(--radius-sm)] border px-3 text-[12px] font-medium cursor-pointer"
                  style="
                    background-color: var(--risk-l4-bg);
                    border-color: var(--risk-l4-border);
                    color: var(--risk-l4-ink);
                  "
                  @click="confirmPurgeItem(q)"
                >
                  <Trash2 :size="13" :stroke-width="1.8" aria-hidden="true" />
                  <span>{{ t('history.purgeBtn') }}</span>
                </button>
              </div>
            </div>
          </div>
        </div>
      </TabsContent>

      <!-- Tab 3: Whitelist -->
      <TabsContent value="whitelist" class="space-y-4">
        <form
          class="flex flex-wrap items-center gap-2.5 rounded-[var(--radius-lg)] border p-3.5"
          style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
          @submit.prevent="submitWhitelist"
        >
          <input
            v-model="newWhitelistPath"
            type="text"
            :placeholder="t('history.whitelistPlaceholder')"
            class="font-mono-path h-8 min-w-[260px] flex-1 rounded-[var(--radius-sm)] border px-3 text-[12.5px] outline-none"
            style="
              background-color: var(--bg-inset);
              border-color: var(--border-default);
              color: var(--ink-primary);
            "
          />
          <input
            v-model="newWhitelistReason"
            type="text"
            :placeholder="t('history.whitelistReasonPlaceholder')"
            class="h-8 min-w-[180px] rounded-[var(--radius-sm)] border px-3 text-[12.5px] outline-none"
            style="
              background-color: var(--bg-inset);
              border-color: var(--border-default);
              color: var(--ink-primary);
            "
          />
          <button
            type="submit"
            :disabled="!newWhitelistPath.trim()"
            class="pressable inline-flex h-8 items-center gap-1.5 rounded-[var(--radius-sm)] px-3.5 text-[12.5px] font-medium cursor-pointer disabled:opacity-45"
            style="background-color: var(--brand-primary); color: var(--brand-on-primary);"
          >
            <Plus :size="14" :stroke-width="2" aria-hidden="true" />
            <span>{{ t('history.addWhitelistBtn') }}</span>
          </button>
        </form>

        <div
          class="overflow-hidden rounded-[var(--radius-lg)] border"
          style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
        >
          <div
            v-if="historyStore.whitelist.length === 0"
            class="p-8 text-center text-[13px]"
            style="color: var(--ink-muted);"
          >
            {{ t('history.emptyWhitelist') }}
          </div>
          <div v-else class="divide-y" style="border-color: var(--border-subtle);">
            <div
              v-for="w in historyStore.whitelist"
              :key="w.id"
              class="flex flex-wrap items-center justify-between gap-3 px-4 py-3"
              style="border-color: var(--border-subtle);"
            >
              <div class="flex min-w-0 items-start gap-2.5">
                <Shield :size="16" :stroke-width="1.75" class="mt-0.5 shrink-0" style="color: var(--risk-l1-ink);" aria-hidden="true" />
                <div class="min-w-0">
                  <div class="font-mono-path truncate text-[13px] font-medium" style="color: var(--ink-primary);">
                    {{ w.path }}
                  </div>
                  <div class="text-[12px]" style="color: var(--ink-muted);">
                    {{ w.reason }}
                  </div>
                </div>
              </div>
              <button
                type="button"
                class="pressable h-7 rounded-[var(--radius-sm)] border px-2.5 text-[12px] cursor-pointer"
                style="
                  background-color: var(--bg-inset);
                  border-color: var(--border-default);
                  color: var(--ink-secondary);
                "
                @click="historyStore.removeWhitelist(w.id)"
              >
                {{ t('history.removeWhitelistBtn') }}
              </button>
            </div>
          </div>
        </div>
      </TabsContent>
    </TabsRoot>
  </div>
</template>
