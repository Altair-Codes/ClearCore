import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { backendService } from '@/services/backend'
import type {
  CleanHistoryRecord,
  PurgeResult,
  QuarantineItem,
  RestoreResult,
  WhitelistEntry,
} from '@/types/ipc'
import { useAppStore } from './useAppStore'

export const useHistoryStore = defineStore('history', () => {
  const history = ref<CleanHistoryRecord[]>([])
  const quarantine = ref<QuarantineItem[]>([])
  const whitelist = ref<WhitelistEntry[]>([])
  const loading = ref(false)

  const activeQuarantineBytes = computed(() =>
    quarantine.value
      .filter((item) => item.status === 'quarantined')
      .reduce((acc, item) => acc + item.physicalBytes, 0),
  )

  const activeQuarantineCount = computed(
    () => quarantine.value.filter((item) => item.status === 'quarantined').length,
  )

  async function refreshAll() {
    loading.value = true
    try {
      const [h, q, w] = await Promise.all([
        backendService.listCleanHistory(),
        backendService.listQuarantine(),
        backendService.listWhitelist(),
      ])
      history.value = h
      quarantine.value = q
      whitelist.value = w
    } finally {
      loading.value = false
    }
  }

  async function restoreBatch(batchId: string, itemIds?: string[]): Promise<RestoreResult> {
    const result = await backendService.restoreQuarantine(batchId, itemIds)
    const appStore = useAppStore()
    await Promise.all([refreshAll(), appStore.refreshOverviewAndPermissions()])
    return result
  }

  async function purgeBatch(batchId: string, itemIds?: string[]): Promise<PurgeResult> {
    const result = await backendService.purgeQuarantine(batchId, itemIds)
    const appStore = useAppStore()
    await Promise.all([refreshAll(), appStore.refreshOverviewAndPermissions()])
    return result
  }

  async function addWhitelist(path: string, reason?: string): Promise<WhitelistEntry> {
    const created = await backendService.addWhitelist(path, reason)
    await refreshAll()
    return created
  }

  async function removeWhitelist(id: string): Promise<void> {
    await backendService.removeWhitelist(id)
    await refreshAll()
  }

  return {
    history,
    quarantine,
    whitelist,
    loading,
    activeQuarantineBytes,
    activeQuarantineCount,
    refreshAll,
    restoreBatch,
    purgeBatch,
    addWhitelist,
    removeWhitelist,
  }
})
