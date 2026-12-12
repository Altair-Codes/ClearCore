import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import type { UnlistenFn } from '@tauri-apps/api/event'
import { backendService } from '@/services/backend'
import type {
  CategoryTotal,
  CleanBatchResult,
  CleanPlanPreview,
  CleanupMethod,
  ScanCategory,
  ScanItem,
  ScanProgressEvent,
  ScanStatus,
} from '@/types/ipc'
import { formatBytes } from '@/utils/format'
import { i18n } from '@/i18n'
import { useAppStore } from './useAppStore'
import { useHistoryStore } from './useHistoryStore'

export const useScannerStore = defineStore('scanner', () => {
  const status = ref<ScanStatus>('idle')
  const taskId = ref<string | null>(null)
  const scannedFiles = ref(0)
  const matchedItems = ref(0)
  const totalLogicalBytes = ref(0)
  const totalPhysicalBytes = ref(0)
  const currentPath = ref('')
  const elapsedMs = ref(0)
  const errorMessage = ref<string | null>(null)

  const items = ref<ScanItem[]>([])
  const categoryTotals = ref<CategoryTotal[]>([])
  const selectedIds = ref<Set<string>>(new Set())
  const cleanupMethod = ref<CleanupMethod>('quarantine')
  const isCleaning = ref(false)

  let unlistenProgress: UnlistenFn | null = null
  let unlistenBatch: UnlistenFn | null = null

  const selectedItems = computed(() =>
    items.value.filter((item) => selectedIds.value.has(item.id) && item.riskLevel !== 'L4'),
  )

  const selectedCount = computed(() => selectedItems.value.length)

  const selectedPhysicalBytes = computed(() =>
    selectedItems.value.reduce((acc, item) => acc + item.physicalBytes, 0),
  )

  const selectedHighRiskCount = computed(
    () => selectedItems.value.filter((item) => item.riskLevel === 'L3').length,
  )

  const l1SelectableCount = computed(
    () => items.value.filter((item) => item.riskLevel === 'L1').length,
  )

  function recomputeCategoryTotals() {
    const map = new Map<ScanCategory, CategoryTotal>()
    for (const item of items.value) {
      const prev = map.get(item.category) ?? {
        category: item.category,
        itemCount: 0,
        logicalBytes: 0,
        physicalBytes: 0,
      }
      prev.itemCount += 1
      prev.logicalBytes += item.logicalBytes
      prev.physicalBytes += item.physicalBytes
      map.set(item.category, prev)
    }
    categoryTotals.value = Array.from(map.values())
    matchedItems.value = items.value.length
    totalLogicalBytes.value = items.value.reduce((s, i) => s + i.logicalBytes, 0)
    totalPhysicalBytes.value = items.value.reduce((s, i) => s + i.physicalBytes, 0)
  }

  async function ensureListeners() {
    if (!unlistenProgress) {
      unlistenProgress = await backendService.onScanProgress((ev: ScanProgressEvent) => {
        if (taskId.value && ev.taskId !== taskId.value) return
        status.value = ev.status
        scannedFiles.value = ev.scannedFiles
        matchedItems.value = ev.matchedItems
        totalLogicalBytes.value = ev.totalLogicalBytes
        totalPhysicalBytes.value = ev.totalPhysicalBytes
        currentPath.value = ev.currentPath
        elapsedMs.value = ev.elapsedMs
        categoryTotals.value = ev.categoryTotals
        errorMessage.value = ev.errorMessage ?? null
      })
    }
    if (!unlistenBatch) {
      unlistenBatch = await backendService.onScanItemsBatch((ev) => {
        if (taskId.value && ev.taskId !== taskId.value) return
        const nextSelection = new Set(selectedIds.value)
        for (const item of ev.items) {
          items.value.push(item)
          // Strict invariant: ONLY L1 safe items with defaultSelected may be auto-checked
          if (item.riskLevel === 'L1' && item.defaultSelected && !item.isSymlink) {
            nextSelection.add(item.id)
          }
        }
        selectedIds.value = nextSelection
      })
    }
  }

  async function startScan(profile: 'smart' | 'junk' = 'smart') {
    await ensureListeners()
    items.value = []
    categoryTotals.value = []
    selectedIds.value = new Set()
    scannedFiles.value = 0
    matchedItems.value = 0
    totalLogicalBytes.value = 0
    totalPhysicalBytes.value = 0
    currentPath.value = ''
    elapsedMs.value = 0
    errorMessage.value = null
    status.value = 'scanning'

    taskId.value = await backendService.startScan(profile)
  }

  async function pauseScan() {
    if (!taskId.value) return
    await backendService.pauseScan(taskId.value)
  }

  async function resumeScan() {
    if (!taskId.value) return
    await backendService.resumeScan(taskId.value)
  }

  async function cancelScan() {
    if (!taskId.value) return
    await backendService.cancelScan(taskId.value)
  }

  function toggleItem(id: string) {
    const target = items.value.find((i) => i.id === id)
    if (!target || target.riskLevel === 'L4' || target.isSymlink) return
    const next = new Set(selectedIds.value)
    if (next.has(id)) {
      next.delete(id)
    } else {
      next.add(id)
    }
    selectedIds.value = next
  }

  function toggleCategory(category: ScanCategory, checked: boolean) {
    const next = new Set(selectedIds.value)
    for (const item of items.value) {
      if (item.category !== category) continue
      if (item.riskLevel === 'L4' || item.isSymlink) continue
      if (checked) {
        next.add(item.id)
      } else {
        next.delete(item.id)
      }
    }
    selectedIds.value = next
  }

  function selectOnlyL1() {
    const next = new Set<string>()
    for (const item of items.value) {
      if (item.riskLevel === 'L1' && !item.isSymlink) {
        next.add(item.id)
      }
    }
    selectedIds.value = next
  }

  function clearSelection() {
    selectedIds.value = new Set()
  }

  async function previewSelectedPlan(): Promise<CleanPlanPreview> {
    return backendService.previewCleanPlan(Array.from(selectedIds.value), cleanupMethod.value)
  }

  async function executeCleanIds(itemIds: string[], method: CleanupMethod): Promise<CleanBatchResult> {
    isCleaning.value = true
    const appStore = useAppStore()
    const historyStore = useHistoryStore()
    const t = i18n.global.t

    try {
      const result = await backendService.executeClean(itemIds, method)
      const removedSet = new Set(itemIds)
      const failedSet = new Set(result.failedItems.map((f) => f.itemId))

      items.value = items.value.filter((i) => !removedSet.has(i.id) || failedSet.has(i.id))
      const nextSelected = new Set(selectedIds.value)
      for (const id of removedSet) {
        if (!failedSet.has(id)) {
          nextSelected.delete(id)
        }
      }
      selectedIds.value = nextSelected
      recomputeCategoryTotals()

      await Promise.all([appStore.refreshOverviewAndPermissions(), historyStore.refreshAll()])

      if (method === 'quarantine') {
        appStore.showSnackbar({
          tone: 'info',
          message: t('snackbar.quarantineSuccess', {
            count: result.succeededCount,
            size: formatBytes(result.quarantinedBytes),
          }),
          actionLabel: t('snackbar.undoRestore'),
          onAction: async () => {
            const restored = await historyStore.restoreBatch(result.batchId)
            appStore.showSnackbar({
              tone: 'success',
              message: t('snackbar.restoreSuccess', {
                count: restored.restoredCount,
                size: formatBytes(restored.restoredBytes),
              }),
            })
          },
        })
      } else {
        appStore.showSnackbar({
          tone: 'success',
          message: t('snackbar.permanentSuccess', {
            count: result.succeededCount,
            size: formatBytes(result.freedBytes),
          }),
        })
      }

      return result
    } finally {
      isCleaning.value = false
    }
  }

  function removePathByWhitelist(path: string) {
    items.value = items.value.filter((item) => !item.path.startsWith(path))
    const next = new Set<string>()
    for (const item of items.value) {
      if (selectedIds.value.has(item.id)) next.add(item.id)
    }
    selectedIds.value = next
    recomputeCategoryTotals()
  }

  return {
    status,
    taskId,
    scannedFiles,
    matchedItems,
    totalLogicalBytes,
    totalPhysicalBytes,
    currentPath,
    elapsedMs,
    errorMessage,
    items,
    categoryTotals,
    selectedIds,
    cleanupMethod,
    isCleaning,
    selectedItems,
    selectedCount,
    selectedPhysicalBytes,
    selectedHighRiskCount,
    l1SelectableCount,
    startScan,
    pauseScan,
    resumeScan,
    cancelScan,
    toggleItem,
    toggleCategory,
    selectOnlyL1,
    clearSelection,
    previewSelectedPlan,
    executeCleanIds,
    removePathByWhitelist,
  }
})
