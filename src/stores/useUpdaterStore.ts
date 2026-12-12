import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { check, type DownloadEvent, type Update } from '@tauri-apps/plugin-updater'
import { relaunch } from '@tauri-apps/plugin-process'
import { i18n } from '@/i18n'
import { isTauriRuntime } from '@/services/backend'
import { useAppStore } from './useAppStore'

export type UpdaterStatus =
  | 'idle'
  | 'checking'
  | 'up-to-date'
  | 'available'
  | 'downloading'
  | 'ready'
  | 'error'
  | 'unsupported'

export const useUpdaterStore = defineStore('updater', () => {
  const status = ref<UpdaterStatus>('idle')
  const availableVersion = ref<string | null>(null)
  const releaseNotes = ref<string>('')
  const releaseDate = ref<string | null>(null)
  const downloadedBytes = ref(0)
  const totalBytes = ref(0)
  const errorMessage = ref<string | null>(null)
  const checkedAt = ref<number | null>(null)

  let pendingUpdate: Update | null = null

  const progressPercent = computed(() => {
    if (totalBytes.value <= 0) return 0
    return Math.min(100, Math.round((downloadedBytes.value / totalBytes.value) * 100))
  })

  async function checkForUpdates(silent = false): Promise<void> {
    if (status.value === 'checking' || status.value === 'downloading') return

    if (!isTauriRuntime()) {
      if (!silent) {
        status.value = 'unsupported'
        checkedAt.value = Date.now()
      }
      return
    }

    status.value = 'checking'
    errorMessage.value = null

    try {
      const update = await check()
      checkedAt.value = Date.now()

      if (update) {
        pendingUpdate = update
        availableVersion.value = update.version
        releaseNotes.value = update.body ?? ''
        releaseDate.value = update.date ?? null
        status.value = 'available'

        const appStore = useAppStore()
        const t = i18n.global.t
        appStore.showSnackbar(
          {
            tone: 'info',
            message: t('updater.availableNotice', { version: update.version }),
            actionLabel: t('updater.viewUpdate'),
            onAction: async () => {
              appStore.navigateTo('settings')
              appStore.dismissSnackbar()
            },
          },
          10000,
        )
      } else {
        pendingUpdate = null
        availableVersion.value = null
        releaseNotes.value = ''
        releaseDate.value = null
        status.value = 'up-to-date'
      }
    } catch (err) {
      if (silent) {
        status.value = 'idle'
        return
      }
      status.value = 'error'
      errorMessage.value = err instanceof Error ? err.message : String(err)
    }
  }

  async function downloadAndInstall(): Promise<void> {
    if (!pendingUpdate || status.value === 'downloading') return

    status.value = 'downloading'
    downloadedBytes.value = 0
    totalBytes.value = 0
    errorMessage.value = null

    try {
      await pendingUpdate.downloadAndInstall((event: DownloadEvent) => {
        if (event.event === 'Started') {
          totalBytes.value = event.data.contentLength ?? 0
        } else if (event.event === 'Progress') {
          downloadedBytes.value += event.data.chunkLength
        } else if (event.event === 'Finished') {
          status.value = 'ready'
        }
      })

      status.value = 'ready'
      await relaunch()
    } catch (err) {
      status.value = 'error'
      errorMessage.value = err instanceof Error ? err.message : String(err)
    }
  }

  return {
    status,
    availableVersion,
    releaseNotes,
    releaseDate,
    downloadedBytes,
    totalBytes,
    progressPercent,
    errorMessage,
    checkedAt,
    checkForUpdates,
    downloadAndInstall,
  }
})
