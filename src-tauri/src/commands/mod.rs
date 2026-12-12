use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use chrono::Utc;
use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use crate::database::Database;
use crate::engine::cleaner;
use crate::engine::rules::load_rules_for_current_platform;
use crate::engine::scanner::{
    run_scan_task, ScanEventSink, ScanStateStore, ScanTaskControl,
};
use crate::models::{
    AppSettings, CleanBatchResult, CleanHistoryRecord, CleanPlanPreview, CleanupMethod,
    DiskOverview, PermissionStatus, PlatformInfo, PurgeResult, QuarantineItem, RestoreResult,
    ScanItemsBatchEvent, ScanProgressEvent, ScanRuleSummary, WhitelistEntry,
};
use crate::platform;
use crate::quarantine::QuarantineStore;
use crate::security::SecurityGuard;

pub struct AppState {
    pub db: Arc<Database>,
    pub quarantine: Arc<QuarantineStore>,
    pub scan_store: Arc<ScanStateStore>,
}

impl AppState {
    pub fn build_guard(&self) -> SecurityGuard {
        let wl = self
            .db
            .list_whitelist()
            .unwrap_or_default()
            .into_iter()
            .map(|e| PathBuf::from(e.path))
            .collect();
        SecurityGuard::new(wl)
    }
}

struct TauriScanSink {
    app: AppHandle,
}

impl ScanEventSink for TauriScanSink {
    fn on_progress(&self, event: ScanProgressEvent) {
        let _ = self.app.emit("scan:progress", event);
    }

    fn on_batch(&self, event: ScanItemsBatchEvent) {
        let _ = self.app.emit("scan:items-batch", event);
    }
}

#[tauri::command]
pub fn get_platform_info(state: State<'_, AppState>) -> PlatformInfo {
    platform::get_platform_info(state.quarantine.root_dir())
}

#[tauri::command]
pub fn get_disk_overview(state: State<'_, AppState>) -> DiskOverview {
    platform::get_disk_overview(&state.db)
}

#[tauri::command]
pub fn get_permissions_status() -> PermissionStatus {
    platform::probe_permissions()
}

#[tauri::command]
pub fn open_permission_settings() {
    platform::open_permission_settings();
}

#[tauri::command]
pub fn list_rules() -> Vec<ScanRuleSummary> {
    load_rules_for_current_platform()
        .iter()
        .map(ScanRuleSummary::from)
        .collect()
}

#[tauri::command]
pub fn start_scan(
    app: AppHandle,
    state: State<'_, AppState>,
    _profile: String,
    rule_ids: Option<Vec<String>>,
) -> Result<String, String> {
    let mut rules = load_rules_for_current_platform();
    if let Some(ids) = rule_ids {
        rules.retain(|r| ids.iter().any(|id| id == &r.id));
    }

    let task_id = format!("scan-{}", Uuid::new_v4());
    let control = Arc::new(ScanTaskControl::new());
    if let Ok(mut tasks) = state.scan_store.tasks.lock() {
        for prev in tasks.values() {
            prev.cancelled.store(true, Ordering::Relaxed);
        }
        tasks.clear();
        tasks.insert(task_id.clone(), Arc::clone(&control));
    }

    let settings = state.db.get_settings().unwrap_or_default();
    let guard = Arc::new(state.build_guard());
    let store = Arc::clone(&state.scan_store);
    let sink: Arc<dyn ScanEventSink> = Arc::new(TauriScanSink { app });
    let task_id_clone = task_id.clone();

    std::thread::spawn(move || {
        run_scan_task(
            task_id_clone,
            rules,
            guard,
            &settings.concurrency_mode,
            settings.include_hidden_temp,
            control,
            store,
            sink,
        );
    });

    Ok(task_id)
}

#[tauri::command]
pub fn pause_scan(state: State<'_, AppState>, task_id: String) {
    if let Ok(tasks) = state.scan_store.tasks.lock() {
        if let Some(ctrl) = tasks.get(&task_id) {
            ctrl.paused.store(true, Ordering::Relaxed);
        }
    }
}

#[tauri::command]
pub fn resume_scan(state: State<'_, AppState>, task_id: String) {
    if let Ok(tasks) = state.scan_store.tasks.lock() {
        if let Some(ctrl) = tasks.get(&task_id) {
            ctrl.paused.store(false, Ordering::Relaxed);
        }
    }
}

#[tauri::command]
pub fn cancel_scan(state: State<'_, AppState>, task_id: String) {
    if let Ok(tasks) = state.scan_store.tasks.lock() {
        if let Some(ctrl) = tasks.get(&task_id) {
            ctrl.cancelled.store(true, Ordering::Relaxed);
        }
    }
}

#[tauri::command]
pub fn preview_clean_plan(
    state: State<'_, AppState>,
    item_ids: Vec<String>,
    method: CleanupMethod,
) -> CleanPlanPreview {
    let guard = state.build_guard();
    cleaner::preview_plan(&item_ids, method, &state.scan_store, &guard)
}

#[tauri::command]
pub fn execute_clean(
    state: State<'_, AppState>,
    item_ids: Vec<String>,
    method: CleanupMethod,
) -> CleanBatchResult {
    let guard = state.build_guard();
    let settings = state.db.get_settings().unwrap_or_default();
    cleaner::execute_clean(
        &item_ids,
        method,
        settings.quarantine_retention_days,
        &state.scan_store,
        &guard,
        &state.quarantine,
        &state.db,
    )
}

#[tauri::command]
pub fn list_clean_history(state: State<'_, AppState>) -> Result<Vec<CleanHistoryRecord>, String> {
    state.db.list_clean_history().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_quarantine(state: State<'_, AppState>) -> Result<Vec<QuarantineItem>, String> {
    state.db.list_active_quarantine().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn restore_quarantine(
    state: State<'_, AppState>,
    batch_id: String,
    item_ids: Option<Vec<String>>,
) -> RestoreResult {
    cleaner::restore_quarantine(&batch_id, item_ids.as_deref(), &state.quarantine, &state.db)
}

#[tauri::command]
pub fn purge_quarantine(
    state: State<'_, AppState>,
    batch_id: String,
    item_ids: Option<Vec<String>>,
) -> PurgeResult {
    cleaner::purge_quarantine(&batch_id, item_ids.as_deref(), &state.quarantine, &state.db)
}

#[tauri::command]
pub fn list_whitelist(state: State<'_, AppState>) -> Result<Vec<WhitelistEntry>, String> {
    state.db.list_whitelist().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_whitelist(
    state: State<'_, AppState>,
    path: String,
    reason: Option<String>,
) -> Result<WhitelistEntry, String> {
    let entry = WhitelistEntry {
        id: format!("wl-{}", Uuid::new_v4()),
        path: path.trim().to_string(),
        reason: reason
            .filter(|r| !r.trim().is_empty())
            .unwrap_or_else(|| "用户手动保护路径".to_string()),
        created_at: Utc::now().timestamp_millis(),
    };
    state.db.add_whitelist(&entry).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_whitelist(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.db.remove_whitelist(&id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    state.db.get_settings().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_settings(
    state: State<'_, AppState>,
    settings: AppSettings,
) -> Result<AppSettings, String> {
    state.db.save_settings(&settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reveal_in_file_manager(path: String) {
    platform::reveal_in_file_manager(&path);
}
