use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rayon::prelude::*;
use uuid::Uuid;
use walkdir::WalkDir;

use crate::engine::rules::expand_rule_path;
use crate::models::{
    CategoryTotal, CleanRule, RiskLevel, ScanCategory, ScanItem, ScanItemsBatchEvent,
    ScanProgressEvent, ScanStatus,
};
use crate::security::SecurityGuard;

pub struct ScanTaskControl {
    pub paused: AtomicBool,
    pub cancelled: AtomicBool,
}

impl ScanTaskControl {
    pub fn new() -> Self {
        Self {
            paused: AtomicBool::new(false),
            cancelled: AtomicBool::new(false),
        }
    }
}

pub struct ScannedEntryRecord {
    pub item: ScanItem,
    pub allowed_roots: Vec<PathBuf>,
}

pub trait ScanEventSink: Send + Sync {
    fn on_progress(&self, event: ScanProgressEvent);
    fn on_batch(&self, event: ScanItemsBatchEvent);
}

#[derive(Default)]
pub struct ScanStateStore {
    pub tasks: Mutex<HashMap<String, Arc<ScanTaskControl>>>,
    pub entries: Mutex<HashMap<String, ScannedEntryRecord>>,
}

impl ScanStateStore {
    pub fn clear_entries(&self) {
        if let Ok(mut map) = self.entries.lock() {
            map.clear();
        }
    }

    pub fn insert_entries(&self, records: Vec<ScannedEntryRecord>) {
        if let Ok(mut map) = self.entries.lock() {
            for rec in records {
                map.insert(rec.item.id.clone(), rec);
            }
        }
    }

    pub fn get_entries_by_ids(&self, ids: &[String]) -> Vec<ScanItem> {
        let Ok(map) = self.entries.lock() else {
            return Vec::new();
        };
        ids.iter()
            .filter_map(|id| map.get(id).map(|r| r.item.clone()))
            .collect()
    }

    pub fn get_allowed_roots(&self, id: &str) -> Vec<PathBuf> {
        let Ok(map) = self.entries.lock() else {
            return Vec::new();
        };
        map.get(id)
            .map(|r| r.allowed_roots.clone())
            .unwrap_or_default()
    }

    pub fn remove_entries(&self, ids: &[String]) {
        if let Ok(mut map) = self.entries.lock() {
            for id in ids {
                map.remove(id);
            }
        }
    }
}

pub fn run_scan_task(
    task_id: String,
    rules: Vec<CleanRule>,
    guard: Arc<SecurityGuard>,
    concurrency_mode: &str,
    include_hidden_temp: bool,
    control: Arc<ScanTaskControl>,
    store: Arc<ScanStateStore>,
    sink: Arc<dyn ScanEventSink>,
) {
    store.clear_entries();
    let started_at = Instant::now();
    let scanned_files = Arc::new(AtomicU64::new(0));
    let all_items: Arc<Mutex<Vec<ScanItem>>> = Arc::new(Mutex::new(Vec::new()));
    let last_emit = Arc::new(Mutex::new(Instant::now()));

    sink.on_progress(ScanProgressEvent {
        task_id: task_id.clone(),
        status: ScanStatus::Scanning,
        scanned_files: 0,
        matched_items: 0,
        total_logical_bytes: 0,
        total_physical_bytes: 0,
        current_path: String::new(),
        elapsed_ms: 0,
        category_totals: Vec::new(),
        error_message: None,
    });

    let threads = match concurrency_mode {
        "low" => 2,
        "balanced" => 4,
        _ => std::thread::available_parallelism()
            .map(|n| n.get().clamp(2, 6))
            .unwrap_or(4),
    };

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build();

    let execute_rules = || {
        rules.par_iter().for_each(|rule| {
            if control.cancelled.load(Ordering::Relaxed) {
                return;
            }
            scan_single_rule(
                &task_id,
                rule,
                &guard,
                include_hidden_temp,
                &control,
                &store,
                &scanned_files,
                &all_items,
                &last_emit,
                &started_at,
                &sink,
            );
        });
    };

    match pool {
        Ok(p) => p.install(execute_rules),
        Err(_) => execute_rules(),
    }

    let final_items = all_items.lock().map(|g| g.clone()).unwrap_or_default();
    let cancelled = control.cancelled.load(Ordering::Relaxed);
    let final_status = if cancelled {
        ScanStatus::Cancelled
    } else {
        ScanStatus::Completed
    };

    let (total_logical, total_physical, category_totals) = summarize_items(&final_items);

    sink.on_progress(ScanProgressEvent {
        task_id,
        status: final_status,
        scanned_files: scanned_files.load(Ordering::Relaxed),
        matched_items: final_items.len(),
        total_logical_bytes: total_logical,
        total_physical_bytes: total_physical,
        current_path: String::new(),
        elapsed_ms: started_at.elapsed().as_millis() as u64,
        category_totals,
        error_message: None,
    });
}

#[allow(clippy::too_many_arguments)]
fn scan_single_rule(
    task_id: &str,
    rule: &CleanRule,
    guard: &SecurityGuard,
    include_hidden_temp: bool,
    control: &Arc<ScanTaskControl>,
    store: &Arc<ScanStateStore>,
    scanned_files: &Arc<AtomicU64>,
    all_items: &Arc<Mutex<Vec<ScanItem>>>,
    last_emit: &Arc<Mutex<Instant>>,
    started_at: &Instant,
    sink: &Arc<dyn ScanEventSink>,
) {
    let expanded_roots: Vec<PathBuf> = rule
        .paths
        .iter()
        .filter_map(|p| expand_rule_path(p))
        .filter(|p| p.exists())
        .collect();

    if expanded_roots.is_empty() {
        return;
    }

    let protected_subpaths: Vec<PathBuf> = rule
        .protected_paths
        .iter()
        .filter_map(|p| expand_rule_path(p))
        .collect();

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let mut batch_buffer: Vec<ScanItem> = Vec::new();
    let mut record_buffer: Vec<ScannedEntryRecord> = Vec::new();

    for root in &expanded_roots {
        if guard.is_protected_path(root).is_some() || guard.is_whitelisted(root) {
            continue;
        }

        let max_depth = if rule.recursive { 2 } else { 1 };
        let walker = WalkDir::new(root)
            .min_depth(1)
            .max_depth(max_depth)
            .follow_links(false);

        for entry_res in walker {
            while control.paused.load(Ordering::Relaxed) {
                if control.cancelled.load(Ordering::Relaxed) {
                    return;
                }
                thread::sleep(Duration::from_millis(80));
            }
            if control.cancelled.load(Ordering::Relaxed) {
                return;
            }

            let Ok(entry) = entry_res else {
                continue;
            };

            let path = entry.path();
            scanned_files.fetch_add(1, Ordering::Relaxed);

            if !include_hidden_temp
                && entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with('.')
            {
                continue;
            }

            if protected_subpaths
                .iter()
                .any(|pp| path == pp || path.starts_with(pp))
            {
                continue;
            }

            if guard.is_whitelisted(path) || guard.is_protected_path(path).is_some() {
                continue;
            }

            let Ok(meta) = fs::symlink_metadata(path) else {
                continue;
            };

            let is_symlink = meta.file_type().is_symlink();
            let is_dir = meta.is_dir();

            // Aggregate immediate subdirs at max_depth=1..2 cleanly without double counting
            if is_dir && entry.depth() > 1 {
                continue;
            }

            let modified_secs = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(now_secs);

            let age_days = now_secs.saturating_sub(modified_secs) / 86_400;
            if age_days < rule.min_age_days {
                continue;
            }

            let (logical_bytes, physical_bytes, is_hardlink, is_sparse) = if is_symlink {
                (0, 0, false, false)
            } else if is_dir {
                measure_directory(path, control)
            } else {
                measure_file_meta(&meta)
            };

            if !is_symlink && physical_bytes == 0 {
                continue;
            }

            let (risk_level, default_selected, protected_reason) = if is_symlink {
                (
                    RiskLevel::L4,
                    false,
                    Some("检测到符号链接，SecurityGuard 已拦截清理".to_string()),
                )
            } else {
                (
                    rule.risk_level,
                    rule.risk_level == RiskLevel::L1 && rule.default_selected,
                    None,
                )
            };

            let item = ScanItem {
                id: Uuid::new_v4().to_string(),
                rule_id: rule.id.clone(),
                rule_name: rule.name.clone(),
                category: rule.category,
                name: entry.file_name().to_string_lossy().to_string(),
                path: path.display().to_string(),
                logical_bytes,
                physical_bytes,
                modified_at: (modified_secs as i64) * 1000,
                age_days,
                risk_level,
                risk_reason: rule.description.clone(),
                default_selected,
                is_dir,
                is_symlink,
                is_hardlink,
                is_sparse,
                is_cloud_placeholder: false,
                requires_app_closed: rule.requires_app_closed,
                protected_reason,
            };

            record_buffer.push(ScannedEntryRecord {
                item: item.clone(),
                allowed_roots: expanded_roots.clone(),
            });
            batch_buffer.push(item);

            if batch_buffer.len() >= 24 {
                flush_batch(
                    task_id,
                    &mut batch_buffer,
                    &mut record_buffer,
                    path,
                    store,
                    scanned_files,
                    all_items,
                    last_emit,
                    started_at,
                    sink,
                );
            }
        }
    }

    if !batch_buffer.is_empty() {
        let last_path = PathBuf::from(&batch_buffer[batch_buffer.len() - 1].path);
        flush_batch(
            task_id,
            &mut batch_buffer,
            &mut record_buffer,
            &last_path,
            store,
            scanned_files,
            all_items,
            last_emit,
            started_at,
            sink,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn flush_batch(
    task_id: &str,
    batch_buffer: &mut Vec<ScanItem>,
    record_buffer: &mut Vec<ScannedEntryRecord>,
    current_path: &Path,
    store: &Arc<ScanStateStore>,
    scanned_files: &Arc<AtomicU64>,
    all_items: &Arc<Mutex<Vec<ScanItem>>>,
    last_emit: &Arc<Mutex<Instant>>,
    started_at: &Instant,
    sink: &Arc<dyn ScanEventSink>,
) {
    let items_to_send = std::mem::take(batch_buffer);
    let recs_to_store = std::mem::take(record_buffer);
    store.insert_entries(recs_to_store);

    if let Ok(mut guard) = all_items.lock() {
        guard.extend(items_to_send.iter().cloned());
    }

    sink.on_batch(ScanItemsBatchEvent {
        task_id: task_id.to_string(),
        items: items_to_send,
    });

    let should_emit_progress = last_emit
        .lock()
        .map(|mut t| {
            if t.elapsed() >= Duration::from_millis(80) {
                *t = Instant::now();
                true
            } else {
                false
            }
        })
        .unwrap_or(false);

    if should_emit_progress {
        let snapshot = all_items.lock().map(|g| g.clone()).unwrap_or_default();
        let (total_logical, total_physical, category_totals) = summarize_items(&snapshot);
        sink.on_progress(ScanProgressEvent {
            task_id: task_id.to_string(),
            status: ScanStatus::Scanning,
            scanned_files: scanned_files.load(Ordering::Relaxed),
            matched_items: snapshot.len(),
            total_logical_bytes: total_logical,
            total_physical_bytes: total_physical,
            current_path: current_path.display().to_string(),
            elapsed_ms: started_at.elapsed().as_millis() as u64,
            category_totals,
            error_message: None,
        });
    }
}

fn measure_directory(dir: &Path, control: &Arc<ScanTaskControl>) -> (u64, u64, bool, bool) {
    let mut logical = 0_u64;
    let mut physical = 0_u64;
    let mut any_hardlink = false;
    let mut any_sparse = false;

    for entry in WalkDir::new(dir)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
    {
        if control.cancelled.load(Ordering::Relaxed) {
            break;
        }
        let Ok(meta) = fs::symlink_metadata(entry.path()) else {
            continue;
        };
        if meta.file_type().is_symlink() || meta.is_dir() {
            continue;
        }
        let (l, p, hl, sp) = measure_file_meta(&meta);
        logical = logical.saturating_add(l);
        physical = physical.saturating_add(p);
        any_hardlink |= hl;
        any_sparse |= sp;
    }

    (logical, physical, any_hardlink, any_sparse)
}

#[cfg(unix)]
fn measure_file_meta(meta: &fs::Metadata) -> (u64, u64, bool, bool) {
    use std::os::unix::fs::MetadataExt;
    let logical = meta.len();
    let physical = meta.blocks().saturating_mul(512);
    let is_hardlink = meta.nlink() > 1;
    let is_sparse = logical > 0 && physical < logical;
    (logical, physical, is_hardlink, is_sparse)
}

#[cfg(windows)]
fn measure_file_meta(meta: &fs::Metadata) -> (u64, u64, bool, bool) {
    let logical = meta.len();
    (logical, logical, false, false)
}

fn summarize_items(items: &[ScanItem]) -> (u64, u64, Vec<CategoryTotal>) {
    let mut map: HashMap<ScanCategory, CategoryTotal> = HashMap::new();
    let mut total_logical = 0_u64;
    let mut total_physical = 0_u64;

    for item in items {
        total_logical = total_logical.saturating_add(item.logical_bytes);
        total_physical = total_physical.saturating_add(item.physical_bytes);
        let entry = map.entry(item.category).or_insert(CategoryTotal {
            category: item.category,
            item_count: 0,
            logical_bytes: 0,
            physical_bytes: 0,
        });
        entry.item_count += 1;
        entry.logical_bytes = entry.logical_bytes.saturating_add(item.logical_bytes);
        entry.physical_bytes = entry.physical_bytes.saturating_add(item.physical_bytes);
    }

    (total_logical, total_physical, map.into_values().collect())
}
