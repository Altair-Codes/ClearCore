import type {
  AppSettings,
  CategoryTotal,
  CleanBatchResult,
  CleanHistoryRecord,
  CleanPlanPreview,
  CleanupMethod,
  DiskOverview,
  PermissionStatus,
  PlatformInfo,
  PurgeResult,
  QuarantineItem,
  RestoreResult,
  ScanCategory,
  ScanItem,
  ScanItemsBatchEvent,
  ScanProgressEvent,
  ScanRuleSummary,
  ScanStatus,
  WhitelistEntry,
} from '@/types/ipc'

const DAY_MS = 86_400_000

const INITIAL_RULES: ScanRuleSummary[] = [
  {
    id: 'macos_user_caches',
    name: '用户应用缓存',
    platform: 'macos',
    category: 'systemCache',
    paths: ['${HOME}/Library/Caches'],
    riskLevel: 'L1',
    defaultSelected: true,
    minAgeDays: 3,
    requiresAdmin: false,
    requiresAppClosed: false,
    cleanupMethod: 'quarantine',
    description: 'Apple 规范定义的可丢弃应用缓存目录',
  },
  {
    id: 'macos_user_logs',
    name: '用户历史日志',
    platform: 'macos',
    category: 'userLogs',
    paths: ['${HOME}/Library/Logs'],
    riskLevel: 'L1',
    defaultSelected: true,
    minAgeDays: 7,
    requiresAdmin: false,
    requiresAppClosed: false,
    cleanupMethod: 'quarantine',
    description: '7 天前的应用运行文本日志',
  },
  {
    id: 'macos_diagnostic_reports',
    name: '崩溃诊断报告',
    platform: 'macos',
    category: 'crashReports',
    paths: ['${HOME}/Library/Logs/DiagnosticReports'],
    riskLevel: 'L1',
    defaultSelected: true,
    minAgeDays: 7,
    requiresAdmin: false,
    requiresAppClosed: false,
    cleanupMethod: 'quarantine',
    description: '历史崩溃与挂起诊断堆栈报告',
  },
  {
    id: 'macos_browser_caches',
    name: '浏览器媒体与离线缓存',
    platform: 'macos',
    category: 'browserCache',
    paths: ['${HOME}/Library/Caches/Google/Chrome', '${HOME}/Library/Caches/Microsoft Edge'],
    riskLevel: 'L2',
    defaultSelected: false,
    minAgeDays: 1,
    requiresAdmin: false,
    requiresAppClosed: true,
    cleanupMethod: 'quarantine',
    description: '浏览器缓存，清理后网页首次加载将重新缓存',
  },
  {
    id: 'macos_xcode_derived_data',
    name: 'Xcode 构建缓存',
    platform: 'macos',
    category: 'developerCache',
    paths: ['${HOME}/Library/Developer/Xcode/DerivedData'],
    riskLevel: 'L2',
    defaultSelected: false,
    minAgeDays: 7,
    requiresAdmin: false,
    requiresAppClosed: true,
    cleanupMethod: 'quarantine',
    description: '可重新生成的历史编译产物，清理时建议关闭 Xcode',
  },
  {
    id: 'macos_old_installers',
    name: '历史安装包与归档',
    platform: 'macos',
    category: 'largeFiles',
    paths: ['${HOME}/Downloads'],
    riskLevel: 'L3',
    defaultSelected: false,
    minAgeDays: 30,
    requiresAdmin: false,
    requiresAppClosed: false,
    cleanupMethod: 'quarantine',
    description: '超过 30 天未动过的 DMG / PKG 安装镜像，需人工核验确认',
  },
]

function buildSampleItems(): ScanItem[] {
  const now = Date.now()
  return [
    {
      id: 'item-01',
      ruleId: 'macos_user_caches',
      ruleName: '用户应用缓存',
      category: 'systemCache',
      name: 'com.apple.helpd.cache',
      path: '/Users/songh/Library/Caches/com.apple.helpd/Cache.db',
      logicalBytes: 428_500_120,
      physicalBytes: 430_014_464,
      modifiedAt: now - 12 * DAY_MS,
      ageDays: 12,
      riskLevel: 'L1',
      riskReason: '位于标准可丢弃缓存目录且超过 3 天未写入',
      defaultSelected: true,
      isDir: false,
      isSymlink: false,
      isHardlink: false,
      isSparse: false,
      isCloudPlaceholder: false,
      requiresAppClosed: false,
    },
    {
      id: 'item-02',
      ruleId: 'macos_user_caches',
      ruleName: '用户应用缓存',
      category: 'systemCache',
      name: 'Homebrew.downloads',
      path: '/Users/songh/Library/Caches/Homebrew/downloads',
      logicalBytes: 1_842_301_000,
      physicalBytes: 1_845_493_760,
      modifiedAt: now - 9 * DAY_MS,
      ageDays: 9,
      riskLevel: 'L1',
      riskReason: '已完成安装的 Homebrew 归档缓存，可按需重新下载',
      defaultSelected: true,
      isDir: true,
      isSymlink: false,
      isHardlink: false,
      isSparse: false,
      isCloudPlaceholder: false,
      requiresAppClosed: false,
    },
    {
      id: 'item-03',
      ruleId: 'macos_user_logs',
      ruleName: '用户历史日志',
      category: 'userLogs',
      name: 'JetBrains.idea.2026-10.log',
      path: '/Users/songh/Library/Logs/JetBrains/IntelliJIdea2026.2/idea.log.1',
      logicalBytes: 312_480_000,
      physicalBytes: 314_572_800,
      modifiedAt: now - 16 * DAY_MS,
      ageDays: 16,
      riskLevel: 'L1',
      riskReason: '轮转归档历史文本日志，保留最近日志不影响 IDE 运行',
      defaultSelected: true,
      isDir: false,
      isSymlink: false,
      isHardlink: false,
      isSparse: false,
      isCloudPlaceholder: false,
      requiresAppClosed: false,
    },
    {
      id: 'item-04',
      ruleId: 'macos_diagnostic_reports',
      ruleName: '崩溃诊断报告',
      category: 'crashReports',
      name: 'WindowServer_2026-11-04.ips',
      path: '/Users/songh/Library/Logs/DiagnosticReports/WindowServer_2026-11-04.ips',
      logicalBytes: 68_420_000,
      physicalBytes: 69_206_016,
      modifiedAt: now - 38 * DAY_MS,
      ageDays: 38,
      riskLevel: 'L1',
      riskReason: '超过 30 天的历史崩溃转储报告',
      defaultSelected: true,
      isDir: false,
      isSymlink: false,
      isHardlink: false,
      isSparse: false,
      isCloudPlaceholder: false,
      requiresAppClosed: false,
    },
    {
      id: 'item-05',
      ruleId: 'macos_user_caches',
      ruleName: '系统临时文件',
      category: 'tempFiles',
      name: 'vite-build-cache-8f2a',
      path: '/private/var/folders/cc/clearcore_tmp/vite-build-cache-8f2a',
      logicalBytes: 518_120_000,
      physicalBytes: 520_093_696,
      modifiedAt: now - 5 * DAY_MS,
      ageDays: 5,
      riskLevel: 'L1',
      riskReason: '过期临时目录构建中间缓存',
      defaultSelected: true,
      isDir: true,
      isSymlink: false,
      isHardlink: false,
      isSparse: false,
      isCloudPlaceholder: false,
      requiresAppClosed: false,
    },
    {
      id: 'item-06',
      ruleId: 'macos_browser_caches',
      ruleName: '浏览器媒体与离线缓存',
      category: 'browserCache',
      name: 'Chrome.CodeCache',
      path: '/Users/songh/Library/Caches/Google/Chrome/Default/Code Cache',
      logicalBytes: 1_248_500_000,
      physicalBytes: 1_258_291_200,
      modifiedAt: now - 2 * DAY_MS,
      ageDays: 2,
      riskLevel: 'L2',
      riskReason: 'V8 字节码编译缓存，清理后首次访问网页需重新编译',
      defaultSelected: false,
      isDir: true,
      isSymlink: false,
      isHardlink: false,
      isSparse: false,
      isCloudPlaceholder: false,
      requiresAppClosed: true,
    },
    {
      id: 'item-07',
      ruleId: 'macos_xcode_derived_data',
      ruleName: 'Xcode 构建缓存',
      category: 'developerCache',
      name: 'DerivedData/ClearCore-Runner',
      path: '/Users/songh/Library/Developer/Xcode/DerivedData/ClearCore-Runner',
      logicalBytes: 3_620_000_000,
      physicalBytes: 3_640_655_872,
      modifiedAt: now - 11 * DAY_MS,
      ageDays: 11,
      riskLevel: 'L2',
      riskReason: 'Xcode 编译中间产物，删除后下次构建将执行完整增量重编',
      defaultSelected: false,
      isDir: true,
      isSymlink: false,
      isHardlink: false,
      isSparse: false,
      isCloudPlaceholder: false,
      requiresAppClosed: true,
    },
    {
      id: 'item-08',
      ruleId: 'macos_old_installers',
      ruleName: '历史安装包与归档',
      category: 'largeFiles',
      name: 'Xcode_16.2_Universal.xip',
      path: '/Users/songh/Downloads/Xcode_16.2_Universal.xip',
      logicalBytes: 4_850_000_000,
      physicalBytes: 4_854_906_880,
      modifiedAt: now - 45 * DAY_MS,
      ageDays: 45,
      riskLevel: 'L3',
      riskReason: '高风险大型安装包归档，请核实不再需要离线安装后再处理',
      defaultSelected: false,
      isDir: false,
      isSymlink: false,
      isHardlink: false,
      isSparse: false,
      isCloudPlaceholder: false,
      requiresAppClosed: false,
    },
    {
      id: 'item-09',
      ruleId: 'system_guard_ssh',
      ruleName: 'SecurityGuard 系统守卫',
      category: 'appResidual',
      name: '.ssh/id_ed25519',
      path: '/Users/songh/.ssh/id_ed25519',
      logicalBytes: 4_096,
      physicalBytes: 4_096,
      modifiedAt: now - 220 * DAY_MS,
      ageDays: 220,
      riskLevel: 'L4',
      riskReason: '受系统凭证保护边界拦截，永久禁止纳入任何清理计划',
      defaultSelected: false,
      isDir: false,
      isSymlink: false,
      isHardlink: false,
      isSparse: false,
      isCloudPlaceholder: false,
      requiresAppClosed: false,
      protectedReason: 'L4 硬性保护目录：SSH 密钥与用户凭证',
    },
  ]
}

class MockBackendAdapter {
  private itemsPool: ScanItem[] = buildSampleItems()
  private history: CleanHistoryRecord[] = [
    {
      batchId: 'batch-init-01',
      executedAt: Date.now() - 3 * DAY_MS,
      method: 'quarantine',
      itemCount: 3,
      quarantinedBytes: 912_400_000,
      freedBytes: 0,
      status: 'completed',
      summary: '安全隔离系统日志与临时缓存（同盘移动未释放物理空间）',
    },
  ]
  private quarantine: QuarantineItem[] = [
    {
      id: 'q-init-01',
      batchId: 'batch-init-01',
      originalPath: '/Users/songh/Library/Caches/com.apple.Safari/fsCachedData',
      quarantinePath: '/Users/songh/.clearcore_quarantine/batch-init-01/q-init-01',
      name: 'fsCachedData',
      category: 'browserCache',
      riskLevel: 'L1',
      logicalBytes: 910_000_000,
      physicalBytes: 912_400_000,
      quarantinedAt: Date.now() - 3 * DAY_MS,
      expiresAt: Date.now() + 11 * DAY_MS,
      status: 'quarantined',
    },
  ]
  private whitelist: WhitelistEntry[] = [
    {
      id: 'wl-01',
      path: '/Users/songh/Documents/personal-project-folder',
      reason: '本地个人代码仓库根目录（默认保护）',
      createdAt: Date.now() - 15 * DAY_MS,
    },
  ]
  private settings: AppSettings = {
    theme: 'dark',
    locale: 'zh-CN',
    concurrencyMode: 'auto',
    quarantineRetentionDays: 14,
    includeHiddenTemp: false,
    autoCheckUpdates: true,
  }
  private permissions: PermissionStatus = {
    platform: 'macos',
    fullDiskAccess: false,
    isElevated: false,
    message: '浏览器预览模式：可演示权限提示与重新检测流程',
  }

  private activeTimer: ReturnType<typeof setInterval> | null = null
  private activeTaskId: string | null = null
  private scanPaused = false
  private scanIndex = 0
  private scannedFilesCount = 0
  private scanStartAt = 0
  private streamedItems: ScanItem[] = []

  getPlatformInfo(): PlatformInfo {
    return {
      os: 'macos',
      arch: 'arm64',
      appVersion: '0.1.0',
      quarantineDir: '/Users/songh/Library/Application Support/com.clearcore.app/quarantine',
      localOnly: true,
    }
  }

  getDiskOverview(): DiskOverview {
    const quarantinedActive = this.quarantine
      .filter((q) => q.status === 'quarantined')
      .reduce((acc, q) => acc + q.physicalBytes, 0)
    const totalFreed = this.history.reduce((acc, h) => acc + h.freedBytes, 0)
    const baseUsed = 342_800_000_000 - totalFreed
    const total = 512_000_000_000
    return {
      mountPoint: '/',
      volumeName: 'Macintosh HD',
      totalBytes: total,
      usedBytes: baseUsed,
      availableBytes: total - baseUsed,
      lastBatch: this.history[0],
      totalQuarantinedBytes: quarantinedActive,
      totalActualFreedBytes: totalFreed,
    }
  }

  getPermissionsStatus(): PermissionStatus {
    return { ...this.permissions }
  }

  openPermissionSettings(): void {
    this.permissions = {
      ...this.permissions,
      fullDiskAccess: true,
      message: '已授权完全磁盘访问权限',
    }
  }

  listRules(): ScanRuleSummary[] {
    return [...INITIAL_RULES]
  }

  startScan(
    onProgress: (ev: ScanProgressEvent) => void,
    onBatch: (ev: ScanItemsBatchEvent) => void,
  ): string {
    if (this.activeTimer) {
      clearInterval(this.activeTimer)
      this.activeTimer = null
    }
    const taskId = `scan-${Date.now()}`
    this.activeTaskId = taskId
    this.scanPaused = false
    this.scanIndex = 0
    this.scannedFilesCount = 0
    this.scanStartAt = Date.now()
    this.streamedItems = []

    const whitelistedPrefixes = this.whitelist.map((w) => w.path)
    const eligiblePool = this.itemsPool.filter(
      (item) => !whitelistedPrefixes.some((prefix) => item.path.startsWith(prefix)),
    )

    onProgress({
      taskId,
      status: 'scanning',
      scannedFiles: 0,
      matchedItems: 0,
      totalLogicalBytes: 0,
      totalPhysicalBytes: 0,
      currentPath: '/Users/songh/Library/Caches',
      elapsedMs: 0,
      categoryTotals: [],
    })

    this.activeTimer = setInterval(() => {
      if (this.activeTaskId !== taskId) return
      if (this.scanPaused) return

      const chunkSize = 2
      const nextChunk = eligiblePool.slice(this.scanIndex, this.scanIndex + chunkSize)
      this.scanIndex += chunkSize
      this.scannedFilesCount += 680 + Math.floor(Math.random() * 420)

      if (nextChunk.length > 0) {
        this.streamedItems.push(...nextChunk)
        onBatch({ taskId, items: nextChunk })
      }

      const done = this.scanIndex >= eligiblePool.length
      const status: ScanStatus = done ? 'completed' : 'scanning'
      const lastPath =
        nextChunk[nextChunk.length - 1]?.path ??
        this.streamedItems[this.streamedItems.length - 1]?.path ??
        '/Users/songh/Library/Caches'

      onProgress({
        taskId,
        status,
        scannedFiles: this.scannedFilesCount,
        matchedItems: this.streamedItems.length,
        totalLogicalBytes: this.streamedItems.reduce((s, i) => s + i.logicalBytes, 0),
        totalPhysicalBytes: this.streamedItems.reduce((s, i) => s + i.physicalBytes, 0),
        currentPath: lastPath,
        elapsedMs: Date.now() - this.scanStartAt,
        categoryTotals: computeCategoryTotals(this.streamedItems),
      })

      if (done && this.activeTimer) {
        clearInterval(this.activeTimer)
        this.activeTimer = null
      }
    }, 180)

    return taskId
  }

  pauseScan(taskId: string, onProgress: (ev: ScanProgressEvent) => void): void {
    if (this.activeTaskId !== taskId) return
    this.scanPaused = true
    onProgress({
      taskId,
      status: 'paused',
      scannedFiles: this.scannedFilesCount,
      matchedItems: this.streamedItems.length,
      totalLogicalBytes: this.streamedItems.reduce((s, i) => s + i.logicalBytes, 0),
      totalPhysicalBytes: this.streamedItems.reduce((s, i) => s + i.physicalBytes, 0),
      currentPath: this.streamedItems[this.streamedItems.length - 1]?.path ?? '',
      elapsedMs: Date.now() - this.scanStartAt,
      categoryTotals: computeCategoryTotals(this.streamedItems),
    })
  }

  resumeScan(taskId: string, onProgress: (ev: ScanProgressEvent) => void): void {
    if (this.activeTaskId !== taskId) return
    this.scanPaused = false
    onProgress({
      taskId,
      status: 'scanning',
      scannedFiles: this.scannedFilesCount,
      matchedItems: this.streamedItems.length,
      totalLogicalBytes: this.streamedItems.reduce((s, i) => s + i.logicalBytes, 0),
      totalPhysicalBytes: this.streamedItems.reduce((s, i) => s + i.physicalBytes, 0),
      currentPath: this.streamedItems[this.streamedItems.length - 1]?.path ?? '',
      elapsedMs: Date.now() - this.scanStartAt,
      categoryTotals: computeCategoryTotals(this.streamedItems),
    })
  }

  cancelScan(taskId: string, onProgress: (ev: ScanProgressEvent) => void): void {
    if (this.activeTaskId !== taskId) return
    if (this.activeTimer) {
      clearInterval(this.activeTimer)
      this.activeTimer = null
    }
    this.activeTaskId = null
    onProgress({
      taskId,
      status: 'cancelled',
      scannedFiles: this.scannedFilesCount,
      matchedItems: this.streamedItems.length,
      totalLogicalBytes: this.streamedItems.reduce((s, i) => s + i.logicalBytes, 0),
      totalPhysicalBytes: this.streamedItems.reduce((s, i) => s + i.physicalBytes, 0),
      currentPath: '',
      elapsedMs: Date.now() - this.scanStartAt,
      categoryTotals: computeCategoryTotals(this.streamedItems),
    })
  }

  previewCleanPlan(itemIds: string[], method: CleanupMethod): CleanPlanPreview {
    const idSet = new Set(itemIds)
    const selected = this.itemsPool.filter((i) => idSet.has(i.id))
    const eligible: ScanItem[] = []
    const blocked: CleanPlanPreview['blockedItems'] = []

    for (const item of selected) {
      if (item.riskLevel === 'L4' || item.isSymlink) {
        blocked.push({
          id: item.id,
          path: item.path,
          reason: item.protectedReason ?? '受 SecurityGuard 保护，禁止清理',
        })
      } else {
        eligible.push(item)
      }
    }

    const highRiskCount = eligible.filter((i) => i.riskLevel === 'L3').length
    const totalLogicalBytes = eligible.reduce((s, i) => s + i.logicalBytes, 0)
    const totalPhysicalBytes = eligible.reduce((s, i) => s + i.physicalBytes, 0)

    return {
      eligibleIds: eligible.map((i) => i.id),
      blockedItems: blocked,
      totalCount: eligible.length,
      totalLogicalBytes,
      totalPhysicalBytes,
      requiresConfirmation: method === 'permanent' || highRiskCount > 0,
      highRiskCount,
      method,
      sameVolumeQuarantine: method === 'quarantine',
    }
  }

  executeClean(itemIds: string[], method: CleanupMethod): CleanBatchResult {
    const preview = this.previewCleanPlan(itemIds, method)
    const eligibleSet = new Set(preview.eligibleIds)
    const targets = this.itemsPool.filter((i) => eligibleSet.has(i.id))
    const batchId = `batch-${Date.now()}`
    const now = Date.now()

    const totalPhysical = targets.reduce((s, i) => s + i.physicalBytes, 0)
    const quarantinedBytes = method === 'quarantine' ? totalPhysical : 0
    // Truthful accounting: moving within same disk frees 0 bytes
    const freedBytes = method === 'permanent' ? totalPhysical : 0

    if (method === 'quarantine') {
      const expiresAt = now + this.settings.quarantineRetentionDays * DAY_MS
      for (const item of targets) {
        this.quarantine.unshift({
          id: `q-${item.id}-${now}`,
          batchId,
          originalPath: item.path,
          quarantinePath: `${this.getPlatformInfo().quarantineDir}/${batchId}/${item.id}`,
          name: item.name,
          category: item.category,
          riskLevel: item.riskLevel,
          logicalBytes: item.logicalBytes,
          physicalBytes: item.physicalBytes,
          quarantinedAt: now,
          expiresAt,
          status: 'quarantined',
        })
      }
    }

    this.itemsPool = this.itemsPool.filter((i) => !eligibleSet.has(i.id))

    const record: CleanHistoryRecord = {
      batchId,
      executedAt: now,
      method,
      itemCount: targets.length,
      quarantinedBytes,
      freedBytes,
      status: preview.blockedItems.length > 0 ? 'partial' : 'completed',
      summary:
        method === 'quarantine'
          ? `移入隔离区 ${targets.length} 项（同盘移动暂未释放空间）`
          : `彻底清理 ${targets.length} 项，实际释放磁盘空间`,
    }
    this.history.unshift(record)

    return {
      batchId,
      method,
      executedAt: now,
      succeededCount: targets.length,
      failedCount: preview.blockedItems.length,
      quarantinedBytes,
      freedBytes,
      sameVolumeQuarantine: method === 'quarantine',
      failedItems: preview.blockedItems.map((b) => ({
        itemId: b.id,
        path: b.path,
        reason: b.reason,
      })),
    }
  }

  listCleanHistory(): CleanHistoryRecord[] {
    return [...this.history]
  }

  listQuarantine(): QuarantineItem[] {
    return this.quarantine.filter((q) => q.status === 'quarantined')
  }

  restoreQuarantine(batchId: string, itemIds?: string[]): RestoreResult {
    const idFilter = itemIds ? new Set(itemIds) : null
    const targets = this.quarantine.filter(
      (q) =>
        q.status === 'quarantined' &&
        q.batchId === batchId &&
        (!idFilter || idFilter.has(q.id)),
    )

    let restoredBytes = 0
    for (const q of targets) {
      q.status = 'restored'
      restoredBytes += q.physicalBytes
      this.itemsPool.push({
        id: `restored-${q.id}`,
        ruleId: 'restored_item',
        ruleName: '已从隔离区恢复',
        category: q.category,
        name: q.name,
        path: q.originalPath,
        logicalBytes: q.logicalBytes,
        physicalBytes: q.physicalBytes,
        modifiedAt: q.quarantinedAt,
        ageDays: 7,
        riskLevel: q.riskLevel,
        riskReason: '已从隔离区恢复至原路径',
        defaultSelected: q.riskLevel === 'L1',
        isDir: false,
        isSymlink: false,
        isHardlink: false,
        isSparse: false,
        isCloudPlaceholder: false,
        requiresAppClosed: false,
      })
    }

    const batchStillHasActive = this.quarantine.some(
      (q) => q.batchId === batchId && q.status === 'quarantined',
    )
    if (!batchStillHasActive) {
      const batch = this.history.find((h) => h.batchId === batchId)
      if (batch) batch.status = 'restored'
    }

    return {
      batchId,
      restoredCount: targets.length,
      failedCount: 0,
      restoredBytes,
      failedItems: [],
    }
  }

  purgeQuarantine(batchId: string, itemIds?: string[]): PurgeResult {
    const idFilter = itemIds ? new Set(itemIds) : null
    const targets = this.quarantine.filter(
      (q) =>
        q.status === 'quarantined' &&
        (batchId === '__ALL__' || q.batchId === batchId) &&
        (!idFilter || idFilter.has(q.id)),
    )

    let freedBytes = 0
    for (const q of targets) {
      q.status = 'purged'
      freedBytes += q.physicalBytes
    }

    if (targets.length > 0) {
      this.history.unshift({
        batchId: `purge-${Date.now()}`,
        executedAt: Date.now(),
        method: 'permanent',
        itemCount: targets.length,
        quarantinedBytes: 0,
        freedBytes,
        status: 'purged',
        summary: `彻底清空隔离区 ${targets.length} 项，实际释放磁盘空间`,
      })
    }

    return {
      batchId,
      purgedCount: targets.length,
      failedCount: 0,
      freedBytes,
      failedItems: [],
    }
  }

  listWhitelist(): WhitelistEntry[] {
    return [...this.whitelist]
  }

  addWhitelist(path: string, reason = '用户手动保护路径'): WhitelistEntry {
    const trimmed = path.trim()
    const existing = this.whitelist.find((w) => w.path === trimmed)
    if (existing) return existing
    const entry: WhitelistEntry = {
      id: `wl-${Date.now()}`,
      path: trimmed,
      reason: reason.trim() || '用户手动保护路径',
      createdAt: Date.now(),
    }
    this.whitelist.unshift(entry)
    return entry
  }

  removeWhitelist(id: string): void {
    this.whitelist = this.whitelist.filter((w) => w.id !== id)
  }

  getSettings(): AppSettings {
    return { ...this.settings }
  }

  updateSettings(next: AppSettings): AppSettings {
    this.settings = { ...next }
    return { ...this.settings }
  }
}

function computeCategoryTotals(items: ScanItem[]): CategoryTotal[] {
  const map = new Map<ScanCategory, CategoryTotal>()
  for (const item of items) {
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
  return Array.from(map.values())
}

export const mockAdapter = new MockBackendAdapter()
