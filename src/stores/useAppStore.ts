import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { i18n } from '@/i18n'
import { backendService, isTauriRuntime } from '@/services/backend'
import type {
  AppSettings,
  DiskOverview,
  LocaleCode,
  NavModuleId,
  PermissionStatus,
  PlatformInfo,
  ScanItem,
  ThemeMode,
} from '@/types/ipc'

export interface SnackbarNotice {
  id: string
  message: string
  tone: 'info' | 'success' | 'warning'
  actionLabel?: string
  onAction?: () => Promise<void>
}

export interface ConfirmDialogRequest {
  title: string
  description: string
  confirmLabel: string
  tone: 'warning' | 'danger'
  onConfirm: () => Promise<void>
}

export const useAppStore = defineStore('app', () => {
  const runtimeMode = ref<'tauri' | 'preview'>(isTauriRuntime() ? 'tauri' : 'preview')
  const activeModule = ref<NavModuleId>('smart-scan')
  const sidebarCollapsed = ref(false)
  const commandPaletteOpen = ref(false)
  const inspectedItem = ref<ScanItem | null>(null)
  const snackbar = ref<SnackbarNotice | null>(null)
  const confirmDialog = ref<ConfirmDialogRequest | null>(null)

  const themeMode = ref<ThemeMode>('dark')
  const resolvedTheme = ref<'dark' | 'light'>('dark')
  const locale = ref<LocaleCode>('zh-CN')

  const platformInfo = ref<PlatformInfo>({
    os: 'macos',
    arch: 'arm64',
    appVersion: '0.1.0',
    quarantineDir: '',
    localOnly: true,
  })
  const diskOverview = ref<DiskOverview>({
    mountPoint: '/',
    volumeName: 'System',
    totalBytes: 0,
    availableBytes: 0,
    usedBytes: 0,
    totalQuarantinedBytes: 0,
    totalActualFreedBytes: 0,
  })
  const permissions = ref<PermissionStatus>({
    platform: 'macos',
    fullDiskAccess: true,
    isElevated: false,
    message: '',
  })
  const settings = ref<AppSettings>({
    theme: 'dark',
    locale: 'zh-CN',
    concurrencyMode: 'auto',
    quarantineRetentionDays: 14,
    includeHiddenTemp: false,
    autoCheckUpdates: true,
  })

  let snackbarTimer: ReturnType<typeof setTimeout> | null = null
  let mediaListenerAttached = false

  const isMac = computed(() => platformInfo.value.os === 'macos')

  function applyTheme(mode: ThemeMode) {
    themeMode.value = mode
    const prefersDark =
      typeof window !== 'undefined' && window.matchMedia('(prefers-color-scheme: dark)').matches
    const effective: 'dark' | 'light' = mode === 'system' ? (prefersDark ? 'dark' : 'light') : mode
    resolvedTheme.value = effective
    if (typeof document !== 'undefined') {
      document.documentElement.dataset.theme = effective
    }
  }

  function applyLocale(next: LocaleCode) {
    locale.value = next
    i18n.global.locale.value = next
    if (typeof document !== 'undefined') {
      document.documentElement.lang = next
    }
  }

  async function setTheme(mode: ThemeMode) {
    applyTheme(mode)
    settings.value = await backendService.updateSettings({ ...settings.value, theme: mode })
  }

  async function cycleTheme() {
    const order: ThemeMode[] = ['dark', 'light', 'system']
    const idx = order.indexOf(themeMode.value)
    const next = order[(idx + 1) % order.length] ?? 'dark'
    await setTheme(next)
  }

  async function setLocale(next: LocaleCode) {
    applyLocale(next)
    settings.value = await backendService.updateSettings({ ...settings.value, locale: next })
  }

  async function saveSettings(partial: Partial<AppSettings>) {
    const updated = await backendService.updateSettings({ ...settings.value, ...partial })
    settings.value = updated
    applyTheme(updated.theme)
    applyLocale(updated.locale)
  }

  function navigateTo(module: NavModuleId) {
    activeModule.value = module
    inspectedItem.value = null
  }

  function openInspector(item: ScanItem) {
    inspectedItem.value = item
  }

  function closeInspector() {
    inspectedItem.value = null
  }

  function showSnackbar(notice: Omit<SnackbarNotice, 'id'>, durationMs = 6500) {
    if (snackbarTimer) {
      clearTimeout(snackbarTimer)
      snackbarTimer = null
    }
    const id = `sb-${Date.now()}`
    snackbar.value = { ...notice, id }
    if (!notice.onAction && durationMs > 0) {
      snackbarTimer = setTimeout(() => {
        if (snackbar.value?.id === id) {
          snackbar.value = null
        }
      }, durationMs)
    }
  }

  function dismissSnackbar() {
    if (snackbarTimer) {
      clearTimeout(snackbarTimer)
      snackbarTimer = null
    }
    snackbar.value = null
  }

  function requestConfirmation(req: ConfirmDialogRequest) {
    confirmDialog.value = req
  }

  function closeConfirmation() {
    confirmDialog.value = null
  }

  async function refreshOverviewAndPermissions() {
    const [overview, perm] = await Promise.all([
      backendService.getDiskOverview(),
      backendService.getPermissionsStatus(),
    ])
    diskOverview.value = overview
    permissions.value = perm
  }

  async function openPermissionSettings() {
    await backendService.openPermissionSettings()
    await refreshOverviewAndPermissions()
  }

  async function bootstrap() {
    if (!mediaListenerAttached && typeof window !== 'undefined') {
      mediaListenerAttached = true
      const mq = window.matchMedia('(prefers-color-scheme: dark)')
      mq.addEventListener('change', () => {
        if (themeMode.value === 'system') {
          applyTheme('system')
        }
      })
    }

    const [pInfo, loadedSettings] = await Promise.all([
      backendService.getPlatformInfo(),
      backendService.getSettings(),
    ])
    platformInfo.value = pInfo
    settings.value = loadedSettings
    applyTheme(loadedSettings.theme)
    applyLocale(loadedSettings.locale)
    await refreshOverviewAndPermissions()
  }

  return {
    runtimeMode,
    activeModule,
    sidebarCollapsed,
    commandPaletteOpen,
    inspectedItem,
    snackbar,
    confirmDialog,
    themeMode,
    resolvedTheme,
    locale,
    platformInfo,
    diskOverview,
    permissions,
    settings,
    isMac,
    setTheme,
    cycleTheme,
    setLocale,
    saveSettings,
    navigateTo,
    openInspector,
    closeInspector,
    showSnackbar,
    dismissSnackbar,
    requestConfirmation,
    closeConfirmation,
    refreshOverviewAndPermissions,
    openPermissionSettings,
    bootstrap,
  }
})
