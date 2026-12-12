<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import {
  DialogContent,
  DialogDescription,
  DialogOverlay,
  DialogPortal,
  DialogRoot,
  DialogTitle,
} from 'reka-ui'
import {
  Activity,
  ArchiveRestore,
  Code2,
  Cpu,
  HardDrive,
  Layers,
  PackageX,
  Play,
  Radar,
  Search,
  Settings,
  SunMoon,
  Trash2,
} from 'lucide-vue-next'
import type { Component } from 'vue'
import type { NavModuleId } from '@/types/ipc'
import { useAppStore } from '@/stores/useAppStore'
import { useScannerStore } from '@/stores/useScannerStore'

interface CommandEntry {
  id: string
  label: string
  hint: string
  icon: Component
  run: () => void
}

const appStore = useAppStore()
const scannerStore = useScannerStore()
const { t } = useI18n()

const query = ref('')
const activeIdx = ref(0)

const entries = computed<CommandEntry[]>(() => {
  const navItems: Array<{ id: NavModuleId; icon: Component }> = [
    { id: 'smart-scan', icon: Radar },
    { id: 'junk-cleaner', icon: Trash2 },
    { id: 'deep-cleaner', icon: Layers },
    { id: 'developer-tools', icon: Code2 },
    { id: 'app-uninstaller', icon: PackageX },
    { id: 'memory-manager', icon: Cpu },
    { id: 'disk-analyzer', icon: HardDrive },
    { id: 'system-optimizer', icon: Activity },
    { id: 'history', icon: ArchiveRestore },
    { id: 'settings', icon: Settings },
  ]

  const navCommands: CommandEntry[] = navItems.map((item) => ({
    id: `nav:${item.id}`,
    label: t(`nav.items.${item.id}`),
    hint: item.id,
    icon: item.icon,
    run: () => appStore.navigateTo(item.id),
  }))

  const actionCommands: CommandEntry[] = [
    {
      id: 'action:scan',
      label: t('palette.actions.startScan'),
      hint: 'Smart Scan',
      icon: Play,
      run: () => {
        appStore.navigateTo('smart-scan')
        void scannerStore.startScan('smart')
      },
    },
    {
      id: 'action:theme',
      label: t('palette.actions.toggleTheme'),
      hint: 'Dark / Light / System',
      icon: SunMoon,
      run: () => {
        void appStore.cycleTheme()
      },
    },
  ]

  const all = [...actionCommands, ...navCommands]
  const q = query.value.trim().toLowerCase()
  if (!q) return all
  return all.filter(
    (entry) => entry.label.toLowerCase().includes(q) || entry.hint.toLowerCase().includes(q),
  )
})

watch(
  () => appStore.commandPaletteOpen,
  (open) => {
    if (open) {
      query.value = ''
      activeIdx.value = 0
    }
  },
)

watch(entries, (list) => {
  if (activeIdx.value >= list.length) {
    activeIdx.value = 0
  }
})

function executeEntry(entry: CommandEntry | undefined) {
  if (!entry) return
  appStore.commandPaletteOpen = false
  entry.run()
}

function handleKeydown(e: KeyboardEvent) {
  if (e.key === 'ArrowDown') {
    e.preventDefault()
    if (entries.value.length > 0) {
      activeIdx.value = (activeIdx.value + 1) % entries.value.length
    }
  } else if (e.key === 'ArrowUp') {
    e.preventDefault()
    if (entries.value.length > 0) {
      activeIdx.value = (activeIdx.value - 1 + entries.value.length) % entries.value.length
    }
  } else if (e.key === 'Enter') {
    e.preventDefault()
    executeEntry(entries.value[activeIdx.value])
  }
}
</script>

<template>
  <DialogRoot v-model:open="appStore.commandPaletteOpen">
    <DialogPortal>
      <DialogOverlay
        class="fixed inset-0 z-50"
        style="background-color: var(--bg-scrim);"
      />
      <DialogContent
        class="fixed left-1/2 top-[16vh] z-50 w-[min(540px,calc(100vw-32px))] -translate-x-1/2 overflow-hidden rounded-[var(--radius-xl)] border"
        style="
          background-color: var(--bg-elevated);
          border-color: var(--border-default);
          box-shadow: var(--shadow-elevated);
        "
        @keydown="handleKeydown"
      >
        <DialogTitle class="sr-only">{{ t('palette.title') }}</DialogTitle>
        <DialogDescription class="sr-only">{{ t('palette.hint') }}</DialogDescription>

        <div
          class="flex items-center gap-2.5 border-b px-4 py-3"
          style="border-color: var(--border-subtle);"
        >
          <Search :size="16" :stroke-width="1.75" style="color: var(--ink-muted);" aria-hidden="true" />
          <input
            v-model="query"
            type="text"
            autofocus
            :placeholder="t('palette.placeholder')"
            class="w-full bg-transparent text-[14px] outline-none"
            style="color: var(--ink-primary);"
          />
          <kbd
            class="rounded-[var(--radius-sm)] border px-1.5 py-0.5 text-[11px]"
            style="
              background-color: var(--bg-surface);
              border-color: var(--border-subtle);
              color: var(--ink-muted);
            "
          >
            Esc
          </kbd>
        </div>

        <div class="max-h-[320px] overflow-y-auto p-2" style="overscroll-behavior: contain;">
          <div
            v-if="entries.length === 0"
            class="py-8 text-center text-[13px]"
            style="color: var(--ink-muted);"
          >
            {{ t('palette.empty') }}
          </div>

          <button
            v-for="(entry, idx) in entries"
            :key="entry.id"
            type="button"
            class="flex w-full items-center justify-between rounded-[var(--radius-sm)] px-3 py-2 text-left text-[13px] cursor-pointer"
            :style="{
              backgroundColor: idx === activeIdx ? 'var(--bg-active)' : 'transparent',
              color: idx === activeIdx ? 'var(--ink-primary)' : 'var(--ink-secondary)',
            }"
            @mouseenter="activeIdx = idx"
            @click="executeEntry(entry)"
          >
            <span class="flex items-center gap-2.5 min-w-0">
              <component
                :is="entry.icon"
                :size="15"
                :stroke-width="1.75"
                :style="{ color: idx === activeIdx ? 'var(--brand-accent)' : 'var(--ink-muted)' }"
                aria-hidden="true"
              />
              <span class="truncate font-medium">{{ entry.label }}</span>
            </span>
            <span class="text-[11px] font-mono-path" style="color: var(--ink-muted);">
              {{ entry.hint }}
            </span>
          </button>
        </div>

        <div
          class="border-t px-4 py-2 text-[11px]"
          style="border-color: var(--border-subtle); color: var(--ink-muted);"
        >
          {{ t('palette.hint') }}
        </div>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>
