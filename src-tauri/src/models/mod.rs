use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskLevel {
    L1,
    L2,
    L3,
    L4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScanCategory {
    SystemCache,
    UserLogs,
    CrashReports,
    BrowserCache,
    TempFiles,
    Trash,
    AppResidual,
    DeveloperCache,
    LargeFiles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CleanupMethod {
    Quarantine,
    Permanent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ScanStatus {
    Idle,
    Scanning,
    Paused,
    Completed,
    Cancelled,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanItem {
    pub id: String,
    pub rule_id: String,
    pub rule_name: String,
    pub category: ScanCategory,
    pub name: String,
    pub path: String,
    pub logical_bytes: u64,
    pub physical_bytes: u64,
    pub modified_at: i64,
    pub age_days: u64,
    pub risk_level: RiskLevel,
    pub risk_reason: String,
    pub default_selected: bool,
    pub is_dir: bool,
    pub is_symlink: bool,
    pub is_hardlink: bool,
    pub is_sparse: bool,
    pub is_cloud_placeholder: bool,
    pub requires_app_closed: bool,
    pub protected_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanRule {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub category: ScanCategory,
    pub paths: Vec<String>,
    pub risk_level: RiskLevel,
    pub default_selected: bool,
    pub recursive: bool,
    pub follow_symlinks: bool,
    pub min_age_days: u64,
    pub requires_admin: bool,
    pub requires_app_closed: bool,
    #[serde(default)]
    pub protected_paths: Vec<String>,
    pub cleanup_method: CleanupMethod,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanRuleSummary {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub category: ScanCategory,
    pub paths: Vec<String>,
    pub risk_level: RiskLevel,
    pub default_selected: bool,
    pub min_age_days: u64,
    pub requires_admin: bool,
    pub requires_app_closed: bool,
    pub cleanup_method: CleanupMethod,
    pub description: String,
}

impl From<&CleanRule> for ScanRuleSummary {
    fn from(r: &CleanRule) -> Self {
        Self {
            id: r.id.clone(),
            name: r.name.clone(),
            platform: r.platform.clone(),
            category: r.category,
            paths: r.paths.clone(),
            risk_level: r.risk_level,
            default_selected: r.default_selected,
            min_age_days: r.min_age_days,
            requires_admin: r.requires_admin,
            requires_app_closed: r.requires_app_closed,
            cleanup_method: r.cleanup_method,
            description: r.description.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryTotal {
    pub category: ScanCategory,
    pub item_count: usize,
    pub logical_bytes: u64,
    pub physical_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgressEvent {
    pub task_id: String,
    pub status: ScanStatus,
    pub scanned_files: u64,
    pub matched_items: usize,
    pub total_logical_bytes: u64,
    pub total_physical_bytes: u64,
    pub current_path: String,
    pub elapsed_ms: u64,
    pub category_totals: Vec<CategoryTotal>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanItemsBatchEvent {
    pub task_id: String,
    pub items: Vec<ScanItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanProgressEvent {
    pub batch_id: String,
    pub processed: usize,
    pub total: usize,
    pub current_path: String,
    pub quarantined_bytes: u64,
    pub freed_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlockedItemInfo {
    pub id: String,
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanPlanPreview {
    pub eligible_ids: Vec<String>,
    pub blocked_items: Vec<BlockedItemInfo>,
    pub total_count: usize,
    pub total_logical_bytes: u64,
    pub total_physical_bytes: u64,
    pub requires_confirmation: bool,
    pub high_risk_count: usize,
    pub method: CleanupMethod,
    pub same_volume_quarantine: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanFailedItem {
    pub item_id: String,
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanBatchResult {
    pub batch_id: String,
    pub method: CleanupMethod,
    pub executed_at: i64,
    pub succeeded_count: usize,
    pub failed_count: usize,
    pub quarantined_bytes: u64,
    pub freed_bytes: u64,
    pub same_volume_quarantine: bool,
    pub failed_items: Vec<CleanFailedItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanHistoryRecord {
    pub batch_id: String,
    pub executed_at: i64,
    pub method: CleanupMethod,
    pub item_count: usize,
    pub quarantined_bytes: u64,
    pub freed_bytes: u64,
    pub status: String,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuarantineItem {
    pub id: String,
    pub batch_id: String,
    pub original_path: String,
    pub quarantine_path: String,
    pub name: String,
    pub category: ScanCategory,
    pub risk_level: RiskLevel,
    pub logical_bytes: u64,
    pub physical_bytes: u64,
    pub quarantined_at: i64,
    pub expires_at: i64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreResult {
    pub batch_id: String,
    pub restored_count: usize,
    pub failed_count: usize,
    pub restored_bytes: u64,
    pub failed_items: Vec<CleanFailedItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurgeResult {
    pub batch_id: String,
    pub purged_count: usize,
    pub failed_count: usize,
    pub freed_bytes: u64,
    pub failed_items: Vec<CleanFailedItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WhitelistEntry {
    pub id: String,
    pub path: String,
    pub reason: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskOverview {
    pub mount_point: String,
    pub volume_name: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_bytes: u64,
    pub last_batch: Option<CleanHistoryRecord>,
    pub total_quarantined_bytes: u64,
    pub total_actual_freed_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionStatus {
    pub platform: String,
    pub full_disk_access: bool,
    pub is_elevated: bool,
    pub message: String,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub theme: String,
    pub locale: String,
    pub concurrency_mode: String,
    pub quarantine_retention_days: u64,
    pub include_hidden_temp: bool,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "dark".to_string(),
            locale: "zh-CN".to_string(),
            concurrency_mode: "auto".to_string(),
            quarantine_retention_days: 14,
            include_hidden_temp: false,
            auto_check_updates: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformInfo {
    pub os: String,
    pub arch: String,
    pub app_version: String,
    pub quarantine_dir: String,
    pub local_only: bool,
}
