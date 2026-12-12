import { createI18n } from 'vue-i18n'
import zhCN from './zh-CN'
import zhTW from './zh-TW'
import enUS from './en-US'
import type { LocaleCode } from '@/types/ipc'

export const i18n = createI18n({
  legacy: false,
  locale: 'zh-CN' satisfies LocaleCode,
  fallbackLocale: 'en-US',
  messages: {
    'zh-CN': zhCN,
    'zh-TW': zhTW,
    'en-US': enUS,
  },
})
