<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { Download, Lock, RefreshCw, ShieldCheck } from 'lucide-vue-next'
import { useAppStore } from '@/stores/useAppStore'
import { useUpdaterStore } from '@/stores/useUpdaterStore'
import type { AppSettings, LocaleCode, ThemeMode } from '@/types/ipc'
import { formatBytes } from '@/utils/format'

const appStore = useAppStore()
const updaterStore = useUpdaterStore()
const { t } = useI18n()

const themeOptions = computed<Array<{ value: ThemeMode; label: string }>>(() => [
  { value: 'dark', label: t('topbar.themeDark') },
  { value: 'light', label: t('topbar.themeLight') },
  { value: 'system', label: t('topbar.themeSystem') },
])

const localeOptions: Array<{ value: LocaleCode; label: string }> = [
  { value: 'zh-CN', label: '简体中文' },
  { value: 'zh-TW', label: '繁體中文' },
  { value: 'en-US', label: 'English' },
]

async function updateConcurrency(mode: AppSettings['concurrencyMode']) {
  await appStore.saveSettings({ concurrencyMode: mode })
  appStore.showSnackbar({ tone: 'success', message: t('settings.savedFeedback') }, 2400)
}

async function updateRetention(days: number) {
  await appStore.saveSettings({ quarantineRetentionDays: days })
  appStore.showSnackbar({ tone: 'success', message: t('settings.savedFeedback') }, 2400)
}

async function toggleHiddenTemp() {
  await appStore.saveSettings({ includeHiddenTemp: !appStore.settings.includeHiddenTemp })
  appStore.showSnackbar({ tone: 'success', message: t('settings.savedFeedback') }, 2400)
}

async function toggleAutoCheckUpdates() {
  await appStore.saveSettings({ autoCheckUpdates: !appStore.settings.autoCheckUpdates })
  appStore.showSnackbar({ tone: 'success', message: t('settings.savedFeedback') }, 2400)
}
</script>

<template>
  <div class="mx-auto flex w-full max-w-[820px] flex-col gap-5">
    <header>
      <h1 class="text-[20px] font-semibold tracking-tight" style="color: var(--ink-primary);">
        {{ t('settings.title') }}
      </h1>
      <p class="mt-0.5 text-[13px]" style="color: var(--ink-secondary);">
        {{ t('settings.subtitle') }}
      </p>
    </header>

    <!-- Appearance & Language -->
    <section
      class="rounded-[var(--radius-lg)] border p-4 space-y-4"
      style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
    >
      <h2 class="text-[14px] font-semibold" style="color: var(--ink-primary);">
        {{ t('settings.appearanceTitle') }}
      </h2>

      <div class="flex flex-wrap items-center justify-between gap-3">
        <span class="text-[13px]" style="color: var(--ink-secondary);">
          {{ t('settings.themeLabel') }}
        </span>
        <div
          class="inline-flex rounded-[var(--radius-md)] border p-0.5"
          style="background-color: var(--bg-inset); border-color: var(--border-subtle);"
        >
          <button
            v-for="opt in themeOptions"
            :key="opt.value"
            type="button"
            class="rounded-[var(--radius-sm)] px-3 py-1 text-[12.5px] font-medium cursor-pointer"
            :style="{
              backgroundColor:
                appStore.themeMode === opt.value ? 'var(--bg-active)' : 'transparent',
              color:
                appStore.themeMode === opt.value ? 'var(--ink-primary)' : 'var(--ink-muted)',
            }"
            @click="appStore.setTheme(opt.value)"
          >
            {{ opt.label }}
          </button>
        </div>
      </div>

      <div
        class="flex flex-wrap items-center justify-between gap-3 border-t pt-4"
        style="border-color: var(--border-subtle);"
      >
        <span class="text-[13px]" style="color: var(--ink-secondary);">
          {{ t('settings.localeLabel') }}
        </span>
        <div
          class="inline-flex rounded-[var(--radius-md)] border p-0.5"
          style="background-color: var(--bg-inset); border-color: var(--border-subtle);"
        >
          <button
            v-for="loc in localeOptions"
            :key="loc.value"
            type="button"
            class="rounded-[var(--radius-sm)] px-3 py-1 text-[12.5px] font-medium cursor-pointer"
            :style="{
              backgroundColor: appStore.locale === loc.value ? 'var(--bg-active)' : 'transparent',
              color: appStore.locale === loc.value ? 'var(--ink-primary)' : 'var(--ink-muted)',
            }"
            @click="appStore.setLocale(loc.value)"
          >
            {{ loc.label }}
          </button>
        </div>
      </div>
    </section>

    <!-- Engine & Quarantine -->
    <section
      class="rounded-[var(--radius-lg)] border p-4 space-y-4"
      style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
    >
      <h2 class="text-[14px] font-semibold" style="color: var(--ink-primary);">
        {{ t('settings.engineTitle') }}
      </h2>

      <div class="flex flex-wrap items-center justify-between gap-3">
        <span class="text-[13px]" style="color: var(--ink-secondary);">
          {{ t('settings.concurrencyLabel') }}
        </span>
        <select
          :value="appStore.settings.concurrencyMode"
          class="h-8 rounded-[var(--radius-sm)] border px-2.5 text-[12.5px] outline-none cursor-pointer"
          style="
            background-color: var(--bg-inset);
            border-color: var(--border-default);
            color: var(--ink-primary);
          "
          @change="updateConcurrency(($event.target as HTMLSelectElement).value as AppSettings['concurrencyMode'])"
        >
          <option value="auto">{{ t('settings.concurrencyAuto') }}</option>
          <option value="low">{{ t('settings.concurrencyLow') }}</option>
          <option value="balanced">{{ t('settings.concurrencyBalanced') }}</option>
        </select>
      </div>

      <div
        class="flex flex-wrap items-center justify-between gap-3 border-t pt-4"
        style="border-color: var(--border-subtle);"
      >
        <span class="text-[13px]" style="color: var(--ink-secondary);">
          {{ t('settings.retentionLabel') }}
        </span>
        <div class="flex items-center gap-1.5">
          <button
            v-for="days in [7, 14, 30]"
            :key="days"
            type="button"
            class="tabular-nums h-7 rounded-[var(--radius-sm)] border px-2.5 text-[12px] font-medium cursor-pointer"
            :style="{
              backgroundColor:
                appStore.settings.quarantineRetentionDays === days
                  ? 'var(--bg-active)'
                  : 'var(--bg-inset)',
              borderColor:
                appStore.settings.quarantineRetentionDays === days
                  ? 'var(--brand-soft-border)'
                  : 'var(--border-subtle)',
              color:
                appStore.settings.quarantineRetentionDays === days
                  ? 'var(--ink-primary)'
                  : 'var(--ink-secondary)',
            }"
            @click="updateRetention(days)"
          >
            {{ t('settings.retentionDays', { days }) }}
          </button>
        </div>
      </div>

      <div
        class="flex items-center justify-between gap-3 border-t pt-4"
        style="border-color: var(--border-subtle);"
      >
        <span class="text-[13px]" style="color: var(--ink-secondary);">
          {{ t('settings.hiddenTempLabel') }}
        </span>
        <button
          type="button"
          role="switch"
          :aria-checked="appStore.settings.includeHiddenTemp"
          class="relative inline-flex h-6 w-10 shrink-0 items-center rounded-full border p-0.5 cursor-pointer"
          :style="{
            backgroundColor: appStore.settings.includeHiddenTemp
              ? 'var(--brand-primary)'
              : 'var(--bg-inset)',
            borderColor: appStore.settings.includeHiddenTemp
              ? 'var(--brand-primary)'
              : 'var(--border-default)',
          }"
          @click="toggleHiddenTemp"
        >
          <span
            class="inline-block h-4 w-4 rounded-full bg-white"
            :style="{
              transform: appStore.settings.includeHiddenTemp
                ? 'translateX(16px)'
                : 'translateX(0)',
              transition: 'transform 150ms ease-out',
            }"
          />
        </button>
      </div>
    </section>

    <!-- Security & Platform Info -->
    <section
      class="rounded-[var(--radius-lg)] border p-4 space-y-3"
      style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
    >
      <div class="flex items-center gap-2">
        <ShieldCheck :size="16" :stroke-width="1.8" style="color: var(--risk-l1-ink);" aria-hidden="true" />
        <h2 class="text-[14px] font-semibold" style="color: var(--ink-primary);">
          {{ t('settings.securityTitle') }}
        </h2>
      </div>

      <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 text-[12.5px]">
        <div>
          <div style="color: var(--ink-muted);">{{ t('settings.platformLabel') }}</div>
          <div class="font-mono-path mt-0.5 font-medium" style="color: var(--ink-primary);">
            {{ appStore.platformInfo.os }} / {{ appStore.platformInfo.arch }} ({{
              appStore.runtimeMode
            }})
          </div>
        </div>
        <div>
          <div style="color: var(--ink-muted);">{{ t('app.localGuarantee') }}</div>
          <div class="mt-0.5 flex items-center gap-1.5 font-medium" style="color: var(--risk-l1-ink);">
            <Lock :size="13" :stroke-width="1.8" aria-hidden="true" />
            <span>{{ appStore.permissions.message || t('app.tauriMode') }}</span>
          </div>
        </div>
      </div>

      <div>
        <div class="text-[12px]" style="color: var(--ink-muted);">
          {{ t('settings.quarantineDirLabel') }}
        </div>
        <div
          class="font-mono-path mt-1 rounded-[var(--radius-sm)] border px-3 py-2 text-[12px] break-all"
          style="
            background-color: var(--bg-inset);
            border-color: var(--border-subtle);
            color: var(--ink-secondary);
          "
        >
          {{ appStore.platformInfo.quarantineDir }}
        </div>
      </div>
    </section>

    <!-- Version & Signed Hot Update -->
    <section
      class="rounded-[var(--radius-lg)] border p-4 space-y-4"
      style="background-color: var(--bg-surface); border-color: var(--border-subtle);"
    >
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 class="text-[14px] font-semibold" style="color: var(--ink-primary);">
            {{ t('updater.sectionTitle') }}
          </h2>
          <p class="mt-0.5 text-[12px]" style="color: var(--ink-muted);">
            {{ t('updater.channelNote') }}
          </p>
        </div>
        <span
          class="tabular-nums rounded-[var(--radius-sm)] border px-2.5 py-0.5 text-[12px] font-semibold"
          style="
            background-color: var(--bg-inset);
            border-color: var(--border-subtle);
            color: var(--ink-primary);
          "
        >
          v{{ appStore.platformInfo.appVersion }}
        </span>
      </div>

      <div
        class="flex items-center justify-between gap-3 border-t pt-4"
        style="border-color: var(--border-subtle);"
      >
        <span class="text-[13px]" style="color: var(--ink-secondary);">
          {{ t('updater.autoCheckLabel') }}
        </span>
        <button
          type="button"
          role="switch"
          :aria-checked="appStore.settings.autoCheckUpdates"
          class="relative inline-flex h-6 w-10 shrink-0 items-center rounded-full border p-0.5 cursor-pointer"
          :style="{
            backgroundColor: appStore.settings.autoCheckUpdates
              ? 'var(--brand-primary)'
              : 'var(--bg-inset)',
            borderColor: appStore.settings.autoCheckUpdates
              ? 'var(--brand-primary)'
              : 'var(--border-default)',
          }"
          @click="toggleAutoCheckUpdates"
        >
          <span
            class="inline-block h-4 w-4 rounded-full bg-white"
            :style="{
              transform: appStore.settings.autoCheckUpdates
                ? 'translateX(16px)'
                : 'translateX(0)',
              transition: 'transform 150ms ease-out',
            }"
          />
        </button>
      </div>

      <div
        class="flex flex-wrap items-center justify-between gap-3 border-t pt-4"
        style="border-color: var(--border-subtle);"
      >
        <div class="text-[12.5px]">
          <span v-if="updaterStore.status === 'up-to-date'" style="color: var(--risk-l1-ink);">
            {{ t('updater.upToDate') }}
          </span>
          <span v-else-if="updaterStore.status === 'available'" style="color: var(--brand-text);">
            {{ t('updater.availableTitle', { version: updaterStore.availableVersion }) }}
          </span>
          <span v-else-if="updaterStore.status === 'unsupported'" style="color: var(--ink-muted);">
            {{ t('updater.unsupportedNote') }}
          </span>
          <span v-else-if="updaterStore.status === 'error'" style="color: var(--risk-l4-ink);">
            {{ t('updater.errorNote', { message: updaterStore.errorMessage ?? '' }) }}
          </span>
          <span v-else style="color: var(--ink-muted);">
            {{ t('updater.currentVersion') }}: v{{ appStore.platformInfo.appVersion }}
          </span>
        </div>

        <div class="flex items-center gap-2">
          <button
            type="button"
            :disabled="updaterStore.status === 'checking' || updaterStore.status === 'downloading'"
            class="pressable inline-flex h-8 items-center gap-1.5 rounded-[var(--radius-md)] border px-3 text-[12.5px] font-medium cursor-pointer disabled:opacity-50"
            style="
              background-color: var(--bg-inset);
              border-color: var(--border-default);
              color: var(--ink-primary);
            "
            @click="updaterStore.checkForUpdates(false)"
          >
            <RefreshCw :size="13" :stroke-width="1.8" aria-hidden="true" />
            <span>
              {{ updaterStore.status === 'checking' ? t('updater.checkingBtn') : t('updater.checkNowBtn') }}
            </span>
          </button>

          <button
            v-if="updaterStore.status === 'available' || updaterStore.status === 'downloading'"
            type="button"
            :disabled="updaterStore.status === 'downloading'"
            class="pressable inline-flex h-8 items-center gap-1.5 rounded-[var(--radius-md)] px-3.5 text-[12.5px] font-semibold cursor-pointer disabled:opacity-60"
            style="background-color: var(--brand-primary); color: var(--brand-on-primary);"
            @click="updaterStore.downloadAndInstall()"
          >
            <Download :size="14" :stroke-width="1.8" aria-hidden="true" />
            <span>
              {{
                updaterStore.status === 'downloading'
                  ? t('updater.installingBtn')
                  : t('updater.installBtn')
              }}
            </span>
          </button>
        </div>
      </div>

      <!-- Download Progress & Release Notes -->
      <div
        v-if="updaterStore.status === 'downloading'"
        class="space-y-1.5 rounded-[var(--radius-md)] border p-3"
        style="background-color: var(--bg-inset); border-color: var(--border-subtle);"
      >
        <div class="tabular-nums text-[12px]" style="color: var(--ink-secondary);">
          {{
            updaterStore.totalBytes > 0
              ? t('updater.downloadingProgress', {
                  downloaded: formatBytes(updaterStore.downloadedBytes),
                  total: formatBytes(updaterStore.totalBytes),
                  percent: updaterStore.progressPercent,
                })
              : t('updater.downloadingUnknown', {
                  downloaded: formatBytes(updaterStore.downloadedBytes),
                })
          }}
        </div>
        <div
          class="h-1.5 w-full overflow-hidden rounded-[var(--radius-pill)]"
          style="background-color: var(--bg-surface);"
        >
          <div
            class="h-full rounded-[var(--radius-pill)]"
            :style="{
              width: `${updaterStore.progressPercent}%`,
              backgroundColor: 'var(--brand-accent)',
            }"
          />
        </div>
      </div>

      <div
        v-if="updaterStore.availableVersion && updaterStore.releaseNotes"
        class="rounded-[var(--radius-md)] border p-3 text-[12.5px] whitespace-pre-wrap"
        style="
          background-color: var(--bg-inset);
          border-color: var(--border-subtle);
          color: var(--ink-secondary);
        "
      >
        <div class="mb-1 text-[12px] font-semibold" style="color: var(--ink-primary);">
          {{ t('updater.releaseNotesTitle') }}
        </div>
        {{ updaterStore.releaseNotes }}
      </div>
    </section>
  </div>
</template>
