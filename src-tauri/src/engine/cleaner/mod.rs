use std::path::Path;

use chrono::Utc;
use uuid::Uuid;

use crate::database::Database;
use crate::engine::scanner::ScanStateStore;
use crate::models::{
    BlockedItemInfo, CleanBatchResult, CleanFailedItem, CleanHistoryRecord, CleanPlanPreview,
    CleanupMethod, PurgeResult, QuarantineItem, RestoreResult, RiskLevel,
};
use crate::quarantine::{remove_path, QuarantineStore};
use crate::security::SecurityGuard;

pub fn preview_plan(
    item_ids: &[String],
    method: CleanupMethod,
    store: &ScanStateStore,
    guard: &SecurityGuard,
) -> CleanPlanPreview {
    let candidates = store.get_entries_by_ids(item_ids);
    let mut eligible_ids = Vec::new();
    let mut blocked_items = Vec::new();
    let mut total_logical_bytes = 0_u64;
    let mut total_physical_bytes = 0_u64;
    let mut high_risk_count = 0_usize;

    for item in candidates {
        let allowed_roots = store.get_allowed_roots(&item.id);
        let path = Path::new(&item.path);
        match guard.validate_before_delete(path, item.risk_level, &allowed_roots) {
            Ok(()) => {
                if item.risk_level == RiskLevel::L3 {
                    high_risk_count += 1;
                }
                total_logical_bytes = total_logical_bytes.saturating_add(item.logical_bytes);
                total_physical_bytes = total_physical_bytes.saturating_add(item.physical_bytes);
                eligible_ids.push(item.id);
            }
            Err(err) => {
                blocked_items.push(BlockedItemInfo {
                    id: item.id,
                    path: item.path,
                    reason: err.to_string(),
                });
            }
        }
    }

    CleanPlanPreview {
        total_count: eligible_ids.len(),
        eligible_ids,
        blocked_items,
        total_logical_bytes,
        total_physical_bytes,
        requires_confirmation: method == CleanupMethod::Permanent || high_risk_count > 0,
        high_risk_count,
        method,
        same_volume_quarantine: method == CleanupMethod::Quarantine,
    }
}

pub fn execute_clean(
    item_ids: &[String],
    method: CleanupMethod,
    retention_days: u64,
    store: &ScanStateStore,
    guard: &SecurityGuard,
    quarantine: &QuarantineStore,
    db: &Database,
) -> CleanBatchResult {
    let preview = preview_plan(item_ids, method, store, guard);
    let batch_id = format!("batch-{}", Uuid::new_v4());
    let executed_at = Utc::now().timestamp_millis();
    let expires_at = executed_at + (retention_days as i64) * 86_400_000;

    let mut failed_items: Vec<CleanFailedItem> = preview
        .blocked_items
        .iter()
        .map(|b| CleanFailedItem {
            item_id: b.id.clone(),
            path: b.path.clone(),
            reason: b.reason.clone(),
        })
        .collect();

    let candidates = store.get_entries_by_ids(&preview.eligible_ids);
    let mut succeeded_ids = Vec::new();
    let mut quarantined_bytes = 0_u64;
    let mut freed_bytes = 0_u64;
    let mut same_volume_quarantine = method == CleanupMethod::Quarantine;

    for item in candidates {
        let src_path = Path::new(&item.path);
        let allowed_roots = store.get_allowed_roots(&item.id);

        if let Err(err) = guard.validate_before_delete(src_path, item.risk_level, &allowed_roots) {
            failed_items.push(CleanFailedItem {
                item_id: item.id,
                path: item.path,
                reason: err.to_string(),
            });
            continue;
        }

        match method {
            CleanupMethod::Quarantine => {
                match quarantine.move_to_quarantine(
                    &batch_id,
                    &item.id,
                    src_path,
                    item.physical_bytes,
                ) {
                    Ok(outcome) => {
                        same_volume_quarantine &= outcome.same_filesystem;
                        quarantined_bytes =
                            quarantined_bytes.saturating_add(outcome.quarantined_bytes);
                        freed_bytes = freed_bytes.saturating_add(outcome.freed_bytes);

                        let q_record = QuarantineItem {
                            id: item.id.clone(),
                            batch_id: batch_id.clone(),
                            original_path: item.path.clone(),
                            quarantine_path: outcome.quarantine_path.display().to_string(),
                            name: item.name.clone(),
                            category: item.category,
                            risk_level: item.risk_level,
                            logical_bytes: item.logical_bytes,
                            physical_bytes: item.physical_bytes,
                            quarantined_at: executed_at,
                            expires_at,
                            status: "quarantined".to_string(),
                        };
                        db.insert_quarantine_item(&q_record).ok();
                        succeeded_ids.push(item.id);
                    }
                    Err(err) => {
                        failed_items.push(CleanFailedItem {
                            item_id: item.id,
                            path: item.path,
                            reason: err.to_string(),
                        });
                    }
                }
            }
            CleanupMethod::Permanent => match remove_path(src_path) {
                Ok(()) => {
                    freed_bytes = freed_bytes.saturating_add(item.physical_bytes);
                    succeeded_ids.push(item.id);
                }
                Err(err) => {
                    failed_items.push(CleanFailedItem {
                        item_id: item.id,
                        path: item.path,
                        reason: err.to_string(),
                    });
                }
            },
        }
    }

    store.remove_entries(&succeeded_ids);

    let status = if failed_items.is_empty() {
        "completed"
    } else {
        "partial"
    };

    let summary = match method {
        CleanupMethod::Quarantine => {
            format!("安全隔离 {} 项文件（同盘移动暂未释放物理空间）", succeeded_ids.len())
        }
        CleanupMethod::Permanent => {
            format!("彻底清理 {} 项文件，已释放磁盘空间", succeeded_ids.len())
        }
    };

    let history_record = CleanHistoryRecord {
        batch_id: batch_id.clone(),
        executed_at,
        method,
        item_count: succeeded_ids.len(),
        quarantined_bytes,
        freed_bytes,
        status: status.to_string(),
        summary,
    };
    db.insert_clean_batch(&history_record).ok();

    CleanBatchResult {
        batch_id,
        method,
        executed_at,
        succeeded_count: succeeded_ids.len(),
        failed_count: failed_items.len(),
        quarantined_bytes,
        freed_bytes,
        same_volume_quarantine,
        failed_items,
    }
}

pub fn restore_quarantine(
    batch_id: &str,
    item_ids: Option<&[String]>,
    quarantine: &QuarantineStore,
    db: &Database,
) -> RestoreResult {
    let active = db.list_active_quarantine().unwrap_or_default();
    let targets: Vec<QuarantineItem> = active
        .into_iter()
        .filter(|q| {
            q.batch_id == batch_id
                && item_ids
                    .map(|ids| ids.iter().any(|id| id == &q.id))
                    .unwrap_or(true)
        })
        .collect();

    let mut restored_count = 0_usize;
    let mut restored_bytes = 0_u64;
    let mut failed_items = Vec::new();

    for item in targets {
        match quarantine.restore_from_quarantine(
            Path::new(&item.quarantine_path),
            Path::new(&item.original_path),
        ) {
            Ok(()) => {
                db.update_quarantine_status(&item.id, "restored").ok();
                restored_count += 1;
                restored_bytes = restored_bytes.saturating_add(item.physical_bytes);
            }
            Err(err) => {
                failed_items.push(CleanFailedItem {
                    item_id: item.id,
                    path: item.original_path,
                    reason: err.to_string(),
                });
            }
        }
    }

    if db.count_active_in_batch(batch_id).unwrap_or(1) == 0 {
        db.update_batch_status(batch_id, "restored").ok();
    }

    RestoreResult {
        batch_id: batch_id.to_string(),
        restored_count,
        failed_count: failed_items.len(),
        restored_bytes,
        failed_items,
    }
}

pub fn purge_quarantine(
    batch_id: &str,
    item_ids: Option<&[String]>,
    quarantine: &QuarantineStore,
    db: &Database,
) -> PurgeResult {
    let active = db.list_active_quarantine().unwrap_or_default();
    let targets: Vec<QuarantineItem> = active
        .into_iter()
        .filter(|q| {
            (batch_id == "__ALL__" || q.batch_id == batch_id)
                && item_ids
                    .map(|ids| ids.iter().any(|id| id == &q.id))
                    .unwrap_or(true)
        })
        .collect();

    let mut purged_count = 0_usize;
    let mut freed_bytes = 0_u64;
    let mut failed_items = Vec::new();

    for item in targets {
        match quarantine.purge_quarantined_file(Path::new(&item.quarantine_path)) {
            Ok(()) => {
                db.update_quarantine_status(&item.id, "purged").ok();
                purged_count += 1;
                freed_bytes = freed_bytes.saturating_add(item.physical_bytes);
            }
            Err(err) => {
                failed_items.push(CleanFailedItem {
                    item_id: item.id,
                    path: item.quarantine_path,
                    reason: err.to_string(),
                });
            }
        }
    }

    if purged_count > 0 {
        let record = CleanHistoryRecord {
            batch_id: format!("purge-{}", Uuid::new_v4()),
            executed_at: Utc::now().timestamp_millis(),
            method: CleanupMethod::Permanent,
            item_count: purged_count,
            quarantined_bytes: 0,
            freed_bytes,
            status: "purged".to_string(),
            summary: format!("彻底清空隔离区 {} 项，已实际释放磁盘空间", purged_count),
        };
        db.insert_clean_batch(&record).ok();
    }

    PurgeResult {
        batch_id: batch_id.to_string(),
        purged_count,
        failed_count: failed_items.len(),
        freed_bytes,
        failed_items,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::scanner::ScannedEntryRecord;
    use crate::models::{ScanCategory, ScanItem};
    use std::fs::{self, File};
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn clean_quarantine_then_purge_records_real_freed_bytes() {
        let dir = tempdir().unwrap();
        let cache_root = dir.path().join("caches");
        let q_root = dir.path().join("quarantine");
        fs::create_dir_all(&cache_root).unwrap();

        let target = cache_root.join("junk.bin");
        {
            let mut f = File::create(&target).unwrap();
            f.write_all(&vec![b'x'; 4096]).unwrap();
        }

        let item = ScanItem {
            id: "i-1".into(),
            rule_id: "r1".into(),
            rule_name: "test".into(),
            category: ScanCategory::SystemCache,
            name: "junk.bin".into(),
            path: target.display().to_string(),
            logical_bytes: 4096,
            physical_bytes: 4096,
            modified_at: 0,
            age_days: 10,
            risk_level: RiskLevel::L1,
            risk_reason: "test".into(),
            default_selected: true,
            is_dir: false,
            is_symlink: false,
            is_hardlink: false,
            is_sparse: false,
            is_cloud_placeholder: false,
            requires_app_closed: false,
            protected_reason: None,
        };

        let store = ScanStateStore::default();
        store.insert_entries(vec![ScannedEntryRecord {
            item,
            allowed_roots: vec![cache_root],
        }]);

        let guard = SecurityGuard::with_protected_roots(vec![], vec![]);
        let q_store = QuarantineStore::new(q_root);
        let db = Database::open_in_memory().unwrap();

        let res = execute_clean(
            &["i-1".into()],
            CleanupMethod::Quarantine,
            14,
            &store,
            &guard,
            &q_store,
            &db,
        );
        assert_eq!(res.succeeded_count, 1);
        assert_eq!(res.quarantined_bytes, 4096);
        assert_eq!(res.freed_bytes, 0);

        let purge = purge_quarantine(&res.batch_id, None, &q_store, &db);
        assert_eq!(purge.purged_count, 1);
        assert_eq!(purge.freed_bytes, 4096);
    }
}
