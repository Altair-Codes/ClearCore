<script setup lang="ts">
import { computed, type Component } from 'vue'
import { useI18n } from 'vue-i18n'
import { getCurrentWindow } from '@tauri-apps/api/window'
import {
  Activity,
  ArchiveRestore,
  ArrowDownToLine,
  Code2,
  Cpu,
  HardDrive,
  Languages,
  Layers,
  Minus,
  Moon,
  Monitor,
  PackageX,
  PanelLeftClose,
  PanelLeftOpen,
  Radar,
  Search,
  Settings,
  Square,
  Sun,
  Trash2,
  X,
} from 'lucide-vue-next'
import BrandMark from '@/components/common/BrandMark.vue'
import PermissionBanner from '@/components/common/PermissionBanner.vue'
import CommandPalette from '@/components/common/CommandPalette.vue'
import ConfirmAlertDialog from '@/components/common/ConfirmAlertDialog.vue'
import ActionSnackbar from '@/components/common/ActionSnackbar.vue'
import FileDetailDrawer from '@/components/cleaner/FileDetailDrawer.vue'
import { isTauriRuntime } from '@/services/backend'
import { useAppStore } from '@/stores/useAppStore'
import { useHistoryStore } from '@/stores/useHistoryStore'
import { useScannerStore } from '@/stores/useScannerStore'
import { useUpdaterStore } from '@/stores/useUpdaterStore'
import type { LocaleCode, NavModuleId } from '@/types/ipc'
import { formatBytes } from '@/utils/format'

interface NavGroup {
  key: 'overview' | 'cleanup' | 'performance' | 'safety'
  items: Array<{
    id: NavModuleId
    icon: Component
    badge?: () => number | null
  }>
}

const appStore = useAppStore()
const scannerStore = useScannerStore()
const historyStore = useHistoryStore()
const updaterStore = useUpdaterStore()
const { t } = useI18n()

const navGroups = computed<NavGroup[]>(() => [
  {
    key: 'overview',
    items: [{ id: 'smart-scan', icon: Radar }],
  },
  {
    key: 'cleanup',
    items: [
      {
        id: 'junk-cleaner',
        icon: Trash2,
        badge: () => (scannerStore.items.length > 0 ? scannerStore.items.length : null),
      },
      { id: 'deep-cleaner', icon: Layers },
      { id: 'developer-tools', icon: Code2 },
      { id: 'app-uninstaller', icon: PackageX },
    ],
  },
  {
    key: 'performance',
    items: [
      { id: 'memory-manager', icon: Cpu },
      { id: 'disk-analyzer', icon: HardDrive },
      { id: 'system-optimizer', icon: Activity },
    ],
  },
  {
    key: 'safety',
    items: [
      {
        id: 'history',
        icon: ArchiveRestore,
        badge: () =>
          historyStore.activeQuarantineCount > 0 ? historyStore.activeQuarantineCount : null,
      },
    ],
  },
])

const themeIcon = computed(() => {
  if (appStore.themeMode === 'dark') return Moon
  if (appStore.themeMode === 'light') return Sun
  return Monitor
})

const themeLabel = computed(() => {
  if (appStore.themeMode === 'dark') return t('topbar.themeDark')
  if (appStore.themeMode === 'light') return t('topbar.themeLight')
  return t('topbar.themeSystem')
})

function cycleLocale() {
  const order: LocaleCode[] = ['zh-CN', 'zh-TW', 'en-US']
  const idx = order.indexOf(appStore.locale)
  const next = order[(idx + 1) % order.length] ?? 'zh-CN'
  void appStore.setLocale(next)
}

async function winMinimize() {
  if (!isTauriRuntime()) return
  await getCurrentWindow().minimize()
}

async function winMaximize() {
  if (!isTauriRuntime()) return
  await getCurrentWindow().toggleMaximize()
}

async function winClose() {
  if (!isTauriRuntime()) return
  await getCurrentWindow().close()
}

const showFdaWarning = computed(
  () => appStore.isMac && !appStore.permissions.fullDiskAccess,
)
</script>

<template>
  <div
    class="flex h-screen w-full flex-col overflow-hidden"
    style="background-color: var(--bg-canvas); color: var(--ink-primary);"
  >
    <!-- Fused Top Titlebar (44px) -->
    <header
      data-tauri-drag-region
      class="flex h-[var(--titlebar-h)] shrink-0 items-center justify-between border-b px-3"
      style="background-color: var(--bg-sidebar); border-color: var(--border-subtle);"
    >
      <!-- Left: macOS traffic lights spacer + brand -->
      <div data-tauri-drag-region class="flex items-center gap-2.5 min-w-0">
        <div v-if="appStore.isMac" class="w-[68px] shrink-0" aria-hidden="true" />
        <div class="flex items-center gap-2">
          <BrandMark :size="20" />
          <span class="text-[13.5px] font-semibold tracking-tight" style="color: var(--ink-primary);">
            {{ t('app.name') }}
          </span>
          <span
            v-if="appStore.locale !== 'en-US'"
            class="text-[12px]"
            style="color: var(--ink-muted);"
          >
            {{ t('app.cnName') }}
          </span>
        </div>
        <span
          v-if="appStore.runtimeMode === 'preview'"
          class="hidden rounded-[var(--radius-sm)] border px-2 py-0.5 text-[11px] sm:inline-flex"
          style="
            background-color: var(--bg-surface);
            border-color: var(--border-subtle);
            color: var(--ink-muted);
          "
        >
          {{ t('app.previewMode') }}
        </span>
      </div>

      <!-- Center: Command Palette Trigger (Cmd/Ctrl+K) -->
      <button
        type="button"
        class="pressable hidden h-7 w-[250px] items-center justify-between rounded-[var(--radius-md)] border px-2.5 text-[12px] cursor-pointer md:inline-flex"
        style="
          background-color: var(--bg-surface);
          border-color: var(--border-subtle);
          color: var(--ink-muted);
        "
        @click="appStore.commandPaletteOpen = true"
      >
        <span class="flex items-center gap-1.5 truncate">
          <Search :size="13" :stroke-width="1.75" aria-hidden="true" />
          <span class="truncate">{{ t('nav.quickCommand') }}</span>
        </span>
        <kbd
          class="rounded-[4px] border px-1 py-0.2 text-[10.5px]"
          style="background-color: var(--bg-inset); border-color: var(--border-subtle);"
        >
          {{ appStore.isMac ? '⌘K' : 'Ctrl+K' }}
        </kbd>
      </button>

      <!-- Right: Update pill + Disk pill + Theme + Locale + Windows Controls -->
      <div class="flex items-center gap-1.5 shrink-0">
        <button
          v-if="updaterStore.status === 'available' && updaterStore.availableVersion"
          type="button"
          class="pressable inline-flex h-7 items-center gap-1.5 rounded-[var(--radius-sm)] border px-2.5 text-[12px] font-medium cursor-pointer"
          style="
            background-color: var(--brand-soft-bg);
            border-color: var(--brand-soft-border);
            color: var(--brand-text);
          "
          @click="appStore.navigateTo('settings')"
        >
          <ArrowDownToLine :size="13" :stroke-width="1.8" aria-hidden="true" />
          <span class="tabular-nums">{{ t('updater.availablePill', { version: updaterStore.availableVersion }) }}</span>
        </button>

        <div
          class="hidden items-center gap-1.5 rounded-[var(--radius-sm)] border px-2.5 py-1 text-[12px] sm:inline-flex"
          style="
            background-color: var(--bg-surface);
            border-color: var(--border-subtle);
            color: var(--ink-secondary);
          "
        >
          <HardDrive :size="13" :stroke-width="1.75" style="color: var(--brand-accent);" aria-hidden="true" />
          <span>{{ t('topbar.diskFree') }}</span>
          <span class="tabular-nums font-semibold" style="color: var(--ink-primary);">
            {{ formatBytes(appStore.diskOverview.availableBytes) }}
          </span>
        </div>

        <button
          type="button"
          class="pressable inline-flex h-7 items-center gap-1.5 rounded-[var(--radius-sm)] border px-2 text-[12px] cursor-pointer"
          style="
            background-color: var(--bg-surface);
            border-color: var(--border-subtle);
            color: var(--ink-secondary);
          "
          :aria-label="t('topbar.switchTheme')"
          :title="themeLabel"
          @click="appStore.cycleTheme()"
        >
          <component :is="themeIcon" :size="14" :stroke-width="1.75" aria-hidden="true" />
          <span class="hidden lg:inline">{{ themeLabel }}</span>
        </button>

        <button
          type="button"
          class="pressable inline-flex h-7 items-center gap-1 rounded-[var(--radius-sm)] border px-2 text-[12px] cursor-pointer"
          style="
            background-color: var(--bg-surface);
            border-color: var(--border-subtle);
            color: var(--ink-secondary);
          "
          :aria-label="t('topbar.switchLocale')"
          @click="cycleLocale"
        >
          <Languages :size="14" :stroke-width="1.75" aria-hidden="true" />
          <span class="tabular-nums">{{ appStore.locale === 'en-US' ? 'EN' : appStore.locale === 'zh-TW' ? '繁' : '简' }}</span>
        </button>

        <!-- Windows Custom Controls (only inside Tauri on Windows) -->
        <div v-if="!appStore.isMac && appStore.runtimeMode === 'tauri'" class="ml-1 flex items-center gap-0.5">
          <button
            type="button"
            class="inline-flex h-7 w-8 items-center justify-center rounded-[var(--radius-sm)] cursor-pointer"
            style="color: var(--ink-secondary);"
            aria-label="Minimize"
            @click="winMinimize"
          >
            <Minus :size="14" :stroke-width="1.75" aria-hidden="true" />
          </button>
          <button
            type="button"
            class="inline-flex h-7 w-8 items-center justify-center rounded-[var(--radius-sm)] cursor-pointer"
            style="color: var(--ink-secondary);"
            aria-label="Maximize"
            @click="winMaximize"
          >
            <Square :size="12" :stroke-width="1.75" aria-hidden="true" />
          </button>
          <button
            type="button"
            class="inline-flex h-7 w-8 items-center justify-center rounded-[var(--radius-sm)] cursor-pointer"
            style="color: var(--ink-secondary);"
            aria-label="Close"
            @click="winClose"
          >
            <X :size="14" :stroke-width="1.75" aria-hidden="true" />
          </button>
        </div>
      </div>
    </header>

    <!-- Body: Collapsible Sidebar + Main Viewport + Overlay Drawer -->
    <div class="relative flex min-h-0 flex-1 overflow-hidden">
      <!-- Left Collapsible Rail -->
      <nav
        aria-label="主导航"
        class="flex shrink-0 flex-col border-r"
        :style="{
          width: appStore.sidebarCollapsed ? 'var(--sidebar-collapsed-w)' : 'var(--sidebar-w)',
          backgroundColor: 'var(--bg-sidebar)',
          borderColor: 'var(--border-subtle)',
        }"
      >
        <div class="flex-1 overflow-y-auto px-2 py-3 space-y-4">
          <div v-for="group in navGroups" :key="group.key" class="space-y-1">
            <div
              v-if="!appStore.sidebarCollapsed"
              class="px-2.5 pb-1 text-[11.5px] font-medium"
              style="color: var(--ink-muted);"
            >
              {{ t(`nav.groups.${group.key}`) }}
            </div>

            <button
              v-for="item in group.items"
              :key="item.id"
              type="button"
              class="pressable relative flex h-8.5 w-full items-center gap-2.5 rounded-[var(--radius-sm)] px-2.5 text-[13px] font-medium cursor-pointer"
              :class="appStore.sidebarCollapsed ? 'justify-center px-0' : ''"
              :style="{
                backgroundColor:
                  appStore.activeModule === item.id ? 'var(--bg-active)' : 'transparent',
                color:
                  appStore.activeModule === item.id
                    ? 'var(--ink-primary)'
                    : 'var(--ink-secondary)',
              }"
              :title="appStore.sidebarCollapsed ? t(`nav.items.${item.id}`) : undefined"
              :aria-current="appStore.activeModule === item.id ? 'page' : undefined"
              @click="appStore.navigateTo(item.id)"
            >
              <span
                v-if="appStore.activeModule === item.id"
                class="absolute left-0 top-1.5 bottom-1.5 w-[3px] rounded-r-full"
                style="background-color: var(--brand-accent);"
                aria-hidden="true"
              />
              <component
                :is="item.icon"
                :size="16"
                :stroke-width="1.75"
                class="shrink-0"
                :style="{
                  color:
                    appStore.activeModule === item.id
                      ? 'var(--brand-accent)'
                      : 'var(--ink-muted)',
                }"
                aria-hidden="true"
              />
              <span v-if="!appStore.sidebarCollapsed" class="flex-1 truncate text-left">
                {{ t(`nav.items.${item.id}`) }}
              </span>
              <span
                v-if="!appStore.sidebarCollapsed && item.badge && item.badge() !== null"
                class="tabular-nums rounded-[var(--radius-pill)] px-1.5 py-0.2 text-[11px] font-semibold"
                style="
                  background-color: var(--brand-soft-bg);
                  color: var(--brand-text);
                "
              >
                {{ item.badge() }}
              </span>
            </button>
          </div>
        </div>

        <!-- Bottom Pinned Quarantine Summary + Settings + Collapse -->
        <div
          class="border-t p-2 space-y-1.5"
          style="border-color: var(--border-subtle);"
        >
          <button
            v-if="!appStore.sidebarCollapsed"
            type="button"
            class="pressable flex w-full items-center justify-between rounded-[var(--radius-sm)] border px-2.5 py-1.5 text-[12px] cursor-pointer"
            style="
              background-color: var(--bg-surface);
              border-color: var(--border-subtle);
              color: var(--ink-secondary);
            "
            @click="appStore.navigateTo('history')"
          >
            <span>{{ t('nav.quarantineSummary') }}</span>
            <span class="tabular-nums font-semibold" style="color: var(--ink-primary);">
              {{ formatBytes(historyStore.activeQuarantineBytes) }}
            </span>
          </button>

          <div class="flex items-center gap-1" :class="appStore.sidebarCollapsed ? 'flex-col' : ''">
            <button
              type="button"
              class="pressable relative flex h-8 flex-1 items-center gap-2 rounded-[var(--radius-sm)] px-2.5 text-[13px] font-medium cursor-pointer"
              :class="appStore.sidebarCollapsed ? 'w-full justify-center px-0' : ''"
              :style="{
                backgroundColor:
                  appStore.activeModule === 'settings' ? 'var(--bg-active)' : 'transparent',
                color:
                  appStore.activeModule === 'settings'
                    ? 'var(--ink-primary)'
                    : 'var(--ink-secondary)',
              }"
              :title="t('nav.items.settings')"
              @click="appStore.navigateTo('settings')"
            >
              <Settings
                :size="16"
                :stroke-width="1.75"
                :style="{
                  color:
                    appStore.activeModule === 'settings'
                      ? 'var(--brand-accent)'
                      : 'var(--ink-muted)',
                }"
                aria-hidden="true"
              />
              <span v-if="!appStore.sidebarCollapsed">{{ t('nav.items.settings') }}</span>
            </button>

            <button
              type="button"
              class="pressable inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-[var(--radius-sm)] cursor-pointer"
              style="color: var(--ink-muted);"
              :aria-label="
                appStore.sidebarCollapsed ? t('nav.expandSidebar') : t('nav.collapseSidebar')
              "
              :title="
                appStore.sidebarCollapsed ? t('nav.expandSidebar') : t('nav.collapseSidebar')
              "
              @click="appStore.sidebarCollapsed = !appStore.sidebarCollapsed"
            >
              <PanelLeftOpen
                v-if="appStore.sidebarCollapsed"
                :size="16"
                :stroke-width="1.75"
                aria-hidden="true"
              />
              <PanelLeftClose v-else :size="16" :stroke-width="1.75" aria-hidden="true" />
            </button>
          </div>
        </div>
      </nav>

      <!-- Main Workspace Viewport -->
      <main class="flex min-w-0 flex-1 flex-col overflow-hidden">
        <div
          v-if="showFdaWarning"
          class="shrink-0 px-4 pt-3"
        >
          <PermissionBanner
            :visible="showFdaWarning"
            @open-settings="appStore.openPermissionSettings()"
            @recheck="appStore.refreshOverviewAndPermissions()"
          />
        </div>

        <div class="min-h-0 flex-1 overflow-y-auto p-4">
          <slot />
        </div>
      </main>

      <!-- Contextual Right Detail Drawer -->
      <FileDetailDrawer />
    </div>

    <CommandPalette />
    <ConfirmAlertDialog />
    <ActionSnackbar />
  </div>
</template>
