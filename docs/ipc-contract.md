# ClearCore IPC & Rule Contract (Phase 1+)

This document freezes the data contracts shared between:
- **Vue 3 + TypeScript Frontend** (`src/types/ipc.ts`, `src/services/backend.ts`)
- **Rust + Tauri 2 Engine** (`src-tauri/src/models/mod.rs`, `src-tauri/src/commands/mod.rs`)
- **JSON Rule Packs** (`rules/**/*.json`)

All JSON payloads over Tauri IPC use `camelCase` field names (`#[serde(rename_all = "camelCase")]`).

---

## 1. Core Enumerations

- `RiskLevel`: `"L1" | "L2" | "L3" | "L4"`
  - `L1`: Safe, verified ephemeral temp/cache/logs; auto-selected after scan.
  - `L2`: Optional rebuildable caches (browser/dev tools); unchecked by default.
  - `L3`: High-risk items (user data, backups, large archives); unchecked + explicit review & `AlertDialog`.
  - `L4`: System/credential/source-protected; checkbox disabled, blocked from deletion by `SecurityGuard`.
- `ScanCategory`: `"systemCache" | "userLogs" | "crashReports" | "browserCache" | "tempFiles" | "trash" | "appResidual" | "developerCache" | "largeFiles"`
- `CleanupMethod`: `"quarantine" | "permanent"`
- `ScanStatus`: `"idle" | "scanning" | "paused" | "completed" | "cancelled" | "error"`

---

## 2. Tauri Commands

| Command | Request Args | Return Type | Notes |
| --- | --- | --- | --- |
| `get_platform_info` | — | `PlatformInfo` | Returns OS (`macos`/`windows`), arch, appVersion, quarantineDir |
| `get_disk_overview` | — | `DiskOverview` | Real `sysinfo` disk stats + last batch summary |
| `get_permissions_status` | — | `PermissionStatus` | Probes macOS FDA / Windows elevation state (read-only) |
| `open_permission_settings` | — | `void` | Opens macOS Privacy_AllFiles or Windows guidance |
| `list_rules` | — | `ScanRuleSummary[]` | Lists loaded rules for current platform |
| `start_scan` | `{ profile: "smart" \| "junk", ruleIds?: string[] }` | `string` (taskId) | Spawns bounded Rayon/Walkdir scan, emits `scan:*` events |
| `pause_scan` | `{ taskId: string }` | `void` | Sets atomic pause flag |
| `resume_scan` | `{ taskId: string }` | `void` | Clears atomic pause flag |
| `cancel_scan` | `{ taskId: string }` | `void` | Sets atomic cancel flag |
| `preview_clean_plan` | `{ itemIds: string[], method: CleanupMethod }` | `CleanPlanPreview` | Re-checks `SecurityGuard`, symlinks, L4 locks, and calculates byte totals |
| `execute_clean` | `{ itemIds: string[], method: CleanupMethod }` | `CleanBatchResult` | Executes move-to-quarantine or permanent delete; enforces same-disk `freedBytes = 0` for quarantine |
| `list_clean_history` | — | `CleanHistoryRecord[]` | Ordered newest-first from SQLite |
| `list_quarantine` | — | `QuarantineItem[]` | Active quarantined items |
| `restore_quarantine` | `{ batchId: string, itemIds?: string[] }` | `RestoreResult` | Restores quarantined files back to `originalPath` |
| `purge_quarantine` | `{ batchId: string, itemIds?: string[] }` | `PurgeResult` | Permanently deletes quarantined files and reports real `freedBytes` |
| `list_whitelist` | — | `WhitelistEntry[]` | Protected paths configured by user |
| `add_whitelist` | `{ path: string, reason?: string }` | `WhitelistEntry` | Canonicalizes & stores user-protected path |
| `remove_whitelist` | `{ id: string }` | `void` | Removes user whitelist entry |
| `get_settings` | — | `AppSettings` | Persisted local preferences |
| `update_settings` | `{ settings: AppSettings }` | `AppSettings` | Updates SQLite settings |
| `reveal_in_file_manager` | `{ path: string }` | `void` | `open -R` (macOS) / `explorer /select,` (Windows) |

---

## 3. Tauri Events (Rust → Frontend, ~80ms batched)

- `scan:progress` → `ScanProgressEvent`:
  `{ taskId, status, scannedFiles, matchedItems, totalLogicalBytes, totalPhysicalBytes, currentPath, elapsedMs, categoryTotals }`
- `scan:items-batch` → `ScanItemsBatchEvent`:
  `{ taskId, items: ScanItem[] }`
- `clean:progress` → `CleanProgressEvent`:
  `{ batchId, processed, total, currentPath, quarantinedBytes, freedBytes }`

---

## 4. Truthful Space Accounting Invariant

1. When `method === "quarantine"` and source & quarantine root reside on the same filesystem (`st_dev` on Unix / volume root on Windows):
   - `quarantinedBytes` = physical bytes moved into quarantine
   - `freedBytes` = `0` (explicitly NOT overstated)
2. When `method === "permanent"` or `purge_quarantine` is executed:
   - `freedBytes` = physical bytes actually unlinked from disk.
