export type RiskLevel = 'L1' | 'L2' | 'L3' | 'L4'

export type ScanCategory =
  | 'systemCache'
  | 'userLogs'
  | 'crashReports'
  | 'browserCache'
  | 'tempFiles'
  | 'trash'
  | 'appResidual'
  | 'developerCache'
  | 'largeFiles'

export type CleanupMethod = 'quarantine' | 'permanent'

export type ScanStatus = 'idle' | 'scanning' | 'paused' | 'completed' | 'cancelled' | 'error'

export type ThemeMode = 'dark' | 'light' | 'system'

export type LocaleCode = 'zh-CN' | 'zh-TW' | 'en-US'

export type NavModuleId =
  | 'smart-scan'
  | 'junk-cleaner'
  | 'deep-cleaner'
  | 'developer-tools'
  | 'app-uninstaller'
  | 'memory-manager'
  | 'disk-analyzer'
  | 'system-optimizer'
  | 'history'
  | 'settings'

export interface ScanItem {
  id: string
  ruleId: string
  ruleName: string
  category: ScanCategory
  name: string
  path: string
  logicalBytes: number
  physicalBytes: number
  modifiedAt: number
  ageDays: number
  riskLevel: RiskLevel
  riskReason: string
  defaultSelected: boolean
  isDir: boolean
  isSymlink: boolean
  isHardlink: boolean
  isSparse: boolean
  isCloudPlaceholder: boolean
  requiresAppClosed: boolean
  protectedReason?: string
}

export interface ScanRuleSummary {
  id: string
  name: string
  platform: 'macos' | 'windows' | 'all'
  category: ScanCategory
  paths: string[]
  riskLevel: RiskLevel
  defaultSelected: boolean
  minAgeDays: number
  requiresAdmin: boolean
  requiresAppClosed: boolean
  cleanupMethod: CleanupMethod
  description: string
}

export interface CategoryTotal {
  category: ScanCategory
  itemCount: number
  logicalBytes: number
  physicalBytes: number
}

export interface ScanProgressEvent {
  taskId: string
  status: ScanStatus
  scannedFiles: number
  matchedItems: number
  totalLogicalBytes: number
  totalPhysicalBytes: number
  currentPath: string
  elapsedMs: number
  categoryTotals: CategoryTotal[]
  errorMessage?: string
}

export interface ScanItemsBatchEvent {
  taskId: string
  items: ScanItem[]
}

export interface CleanProgressEvent {
  batchId: string
  processed: number
  total: number
  currentPath: string
  quarantinedBytes: number
  freedBytes: number
}

export interface CleanPlanPreview {
  eligibleIds: string[]
  blockedItems: Array<{
    id: string
    path: string
    reason: string
  }>
  totalCount: number
  totalLogicalBytes: number
  totalPhysicalBytes: number
  requiresConfirmation: boolean
  highRiskCount: number
  method: CleanupMethod
  sameVolumeQuarantine: boolean
}

export interface CleanFailedItem {
  itemId: string
  path: string
  reason: string
}

export interface CleanBatchResult {
  batchId: string
  method: CleanupMethod
  executedAt: number
  succeededCount: number
  failedCount: number
  quarantinedBytes: number
  freedBytes: number
  sameVolumeQuarantine: boolean
  failedItems: CleanFailedItem[]
}

export interface CleanHistoryRecord {
  batchId: string
  executedAt: number
  method: CleanupMethod
  itemCount: number
  quarantinedBytes: number
  freedBytes: number
  status: 'completed' | 'partial' | 'restored' | 'purged'
  summary: string
}

export interface QuarantineItem {
  id: string
  batchId: string
  originalPath: string
  quarantinePath: string
  name: string
  category: ScanCategory
  riskLevel: RiskLevel
  logicalBytes: number
  physicalBytes: number
  quarantinedAt: number
  expiresAt: number
  status: 'quarantined' | 'restored' | 'purged'
}

export interface RestoreResult {
  batchId: string
  restoredCount: number
  failedCount: number
  restoredBytes: number
  failedItems: CleanFailedItem[]
}

export interface PurgeResult {
  batchId: string
  purgedCount: number
  failedCount: number
  freedBytes: number
  failedItems: CleanFailedItem[]
}

export interface WhitelistEntry {
  id: string
  path: string
  reason: string
  createdAt: number
}

export interface DiskOverview {
  mountPoint: string
  volumeName: string
  totalBytes: number
  availableBytes: number
  usedBytes: number
  lastBatch?: CleanHistoryRecord
  totalQuarantinedBytes: number
  totalActualFreedBytes: number
}

export interface PermissionStatus {
  platform: 'macos' | 'windows'
  fullDiskAccess: boolean
  isElevated: boolean
  message: string
}

export interface AppSettings {
  theme: ThemeMode
  locale: LocaleCode
  concurrencyMode: 'auto' | 'low' | 'balanced'
  quarantineRetentionDays: number
  includeHiddenTemp: boolean
  autoCheckUpdates: boolean
}

export interface PlatformInfo {
  os: 'macos' | 'windows'
  arch: string
  appVersion: string
  quarantineDir: string
  localOnly: true
}
