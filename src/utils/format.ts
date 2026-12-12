const BYTE_UNITS = ['B', 'KB', 'MB', 'GB', 'TB'] as const

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return '0 B'
  }
  const base = 1024
  const exponent = Math.min(Math.floor(Math.log(bytes) / Math.log(base)), BYTE_UNITS.length - 1)
  const value = bytes / Math.pow(base, exponent)
  const unit = BYTE_UNITS[exponent] ?? 'B'
  if (exponent === 0) {
    return `${Math.round(value)} ${unit}`
  }
  return `${value >= 100 ? value.toFixed(0) : value >= 10 ? value.toFixed(1) : value.toFixed(2)} ${unit}`
}

export function formatCount(value: number, locale: string): string {
  return new Intl.NumberFormat(locale).format(value)
}

export function formatDurationMs(ms: number): string {
  if (ms < 1000) {
    return `${Math.max(0, Math.round(ms))} ms`
  }
  const seconds = ms / 1000
  if (seconds < 60) {
    return `${seconds.toFixed(1)} s`
  }
  const mins = Math.floor(seconds / 60)
  const rem = Math.round(seconds % 60)
  return `${mins}m ${rem}s`
}

/**
 * Switches from relative time to absolute date after 7 days (per UI-CHEATSHEET).
 */
export function formatSmartDate(epochMs: number, locale: string): string {
  const now = Date.now()
  const diffMs = now - epochMs
  const dayMs = 86_400_000

  if (diffMs >= 0 && diffMs < 7 * dayMs) {
    const rtf = new Intl.RelativeTimeFormat(locale, { numeric: 'auto' })
    if (diffMs < 60_000) {
      return rtf.format(-Math.max(1, Math.floor(diffMs / 1000)), 'second')
    }
    if (diffMs < 3_600_000) {
      return rtf.format(-Math.floor(diffMs / 60_000), 'minute')
    }
    if (diffMs < dayMs) {
      return rtf.format(-Math.floor(diffMs / 3_600_000), 'hour')
    }
    return rtf.format(-Math.floor(diffMs / dayMs), 'day')
  }

  return new Intl.DateTimeFormat(locale, {
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
    hour: '2-digit',
    minute: '2-digit',
  }).format(new Date(epochMs))
}

export function truncateMiddlePath(path: string, maxLen = 64): string {
  if (path.length <= maxLen) return path
  const head = Math.ceil(maxLen * 0.42)
  const tail = Math.floor(maxLen * 0.52)
  return `${path.slice(0, head)}...${path.slice(path.length - tail)}`
}
