import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type {
  AppSettings,
  CleanBatchResult,
  CleanHistoryRecord,
  CleanPlanPreview,
  CleanProgressEvent,
  CleanupMethod,
  DiskOverview,
  PermissionStatus,
  PlatformInfo,
  PurgeResult,
  QuarantineItem,
  RestoreResult,
  ScanItemsBatchEvent,
  ScanProgressEvent,
  ScanRuleSummary,
  WhitelistEntry,
} from '@/types/ipc'
import { mockAdapter } from './mockAdapter'

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

const mockListeners = {
  progress: new Set<(ev: ScanProgressEvent) => void>(),
  batch: new Set<(ev: ScanItemsBatchEvent) => void>(),
  cleanProgress: new Set<(ev: CleanProgressEvent) => void>(),
}

export const backendService = {
  async getPlatformInfo(): Promise<PlatformInfo> {
    if (isTauriRuntime()) {
      return invoke<PlatformInfo>('get_platform_info')
    }
    return mockAdapter.getPlatformInfo()
  },

  async getDiskOverview(): Promise<DiskOverview> {
    if (isTauriRuntime()) {
      return invoke<DiskOverview>('get_disk_overview')
    }
    return mockAdapter.getDiskOverview()
  },

  async getPermissionsStatus(): Promise<PermissionStatus> {
    if (isTauriRuntime()) {
      return invoke<PermissionStatus>('get_permissions_status')
    }
    return mockAdapter.getPermissionsStatus()
  },

  async openPermissionSettings(): Promise<void> {
    if (isTauriRuntime()) {
      return invoke<void>('open_permission_settings')
    }
    mockAdapter.openPermissionSettings()
  },

  async listRules(): Promise<ScanRuleSummary[]> {
    if (isTauriRuntime()) {
      return invoke<ScanRuleSummary[]>('list_rules')
    }
    return mockAdapter.listRules()
  },

  async startScan(profile: 'smart' | 'junk', ruleIds?: string[]): Promise<string> {
    if (isTauriRuntime()) {
      return invoke<string>('start_scan', { profile, ruleIds })
    }
    return mockAdapter.startScan(
      (ev) => mockListeners.progress.forEach((fn) => fn(ev)),
      (ev) => mockListeners.batch.forEach((fn) => fn(ev)),
    )
  },

  async pauseScan(taskId: string): Promise<void> {
    if (isTauriRuntime()) {
      return invoke<void>('pause_scan', { taskId })
    }
    mockAdapter.pauseScan(taskId, (ev) => mockListeners.progress.forEach((fn) => fn(ev)))
  },

  async resumeScan(taskId: string): Promise<void> {
    if (isTauriRuntime()) {
      return invoke<void>('resume_scan', { taskId })
    }
    mockAdapter.resumeScan(taskId, (ev) => mockListeners.progress.forEach((fn) => fn(ev)))
  },

  async cancelScan(taskId: string): Promise<void> {
    if (isTauriRuntime()) {
      return invoke<void>('cancel_scan', { taskId })
    }
    mockAdapter.cancelScan(taskId, (ev) => mockListeners.progress.forEach((fn) => fn(ev)))
  },

  async previewCleanPlan(itemIds: string[], method: CleanupMethod): Promise<CleanPlanPreview> {
    if (isTauriRuntime()) {
      return invoke<CleanPlanPreview>('preview_clean_plan', { itemIds, method })
    }
    return mockAdapter.previewCleanPlan(itemIds, method)
  },

  async executeClean(itemIds: string[], method: CleanupMethod): Promise<CleanBatchResult> {
    if (isTauriRuntime()) {
      return invoke<CleanBatchResult>('execute_clean', { itemIds, method })
    }
    return mockAdapter.executeClean(itemIds, method)
  },

  async listCleanHistory(): Promise<CleanHistoryRecord[]> {
    if (isTauriRuntime()) {
      return invoke<CleanHistoryRecord[]>('list_clean_history')
    }
    return mockAdapter.listCleanHistory()
  },

  async listQuarantine(): Promise<QuarantineItem[]> {
    if (isTauriRuntime()) {
      return invoke<QuarantineItem[]>('list_quarantine')
    }
    return mockAdapter.listQuarantine()
  },

  async restoreQuarantine(batchId: string, itemIds?: string[]): Promise<RestoreResult> {
    if (isTauriRuntime()) {
      return invoke<RestoreResult>('restore_quarantine', { batchId, itemIds })
    }
    return mockAdapter.restoreQuarantine(batchId, itemIds)
  },

  async purgeQuarantine(batchId: string, itemIds?: string[]): Promise<PurgeResult> {
    if (isTauriRuntime()) {
      return invoke<PurgeResult>('purge_quarantine', { batchId, itemIds })
    }
    return mockAdapter.purgeQuarantine(batchId, itemIds)
  },

  async listWhitelist(): Promise<WhitelistEntry[]> {
    if (isTauriRuntime()) {
      return invoke<WhitelistEntry[]>('list_whitelist')
    }
    return mockAdapter.listWhitelist()
  },

  async addWhitelist(path: string, reason?: string): Promise<WhitelistEntry> {
    if (isTauriRuntime()) {
      return invoke<WhitelistEntry>('add_whitelist', { path, reason })
    }
    return mockAdapter.addWhitelist(path, reason)
  },

  async removeWhitelist(id: string): Promise<void> {
    if (isTauriRuntime()) {
      return invoke<void>('remove_whitelist', { id })
    }
    mockAdapter.removeWhitelist(id)
  },

  async getSettings(): Promise<AppSettings> {
    if (isTauriRuntime()) {
      return invoke<AppSettings>('get_settings')
    }
    return mockAdapter.getSettings()
  },

  async updateSettings(settings: AppSettings): Promise<AppSettings> {
    if (isTauriRuntime()) {
      return invoke<AppSettings>('update_settings', { settings })
    }
    return mockAdapter.updateSettings(settings)
  },

  async revealInFileManager(path: string): Promise<void> {
    if (isTauriRuntime()) {
      return invoke<void>('reveal_in_file_manager', { path })
    }
  },

  async onScanProgress(cb: (ev: ScanProgressEvent) => void): Promise<UnlistenFn> {
    if (isTauriRuntime()) {
      return listen<ScanProgressEvent>('scan:progress', (e) => cb(e.payload))
    }
    mockListeners.progress.add(cb)
    return () => {
      mockListeners.progress.delete(cb)
    }
  },

  async onScanItemsBatch(cb: (ev: ScanItemsBatchEvent) => void): Promise<UnlistenFn> {
    if (isTauriRuntime()) {
      return listen<ScanItemsBatchEvent>('scan:items-batch', (e) => cb(e.payload))
    }
    mockListeners.batch.add(cb)
    return () => {
      mockListeners.batch.delete(cb)
    }
  },

  async onCleanProgress(cb: (ev: CleanProgressEvent) => void): Promise<UnlistenFn> {
    if (isTauriRuntime()) {
      return listen<CleanProgressEvent>('clean:progress', (e) => cb(e.payload))
    }
    mockListeners.cleanProgress.add(cb)
    return () => {
      mockListeners.cleanProgress.delete(cb)
    }
  },
}
