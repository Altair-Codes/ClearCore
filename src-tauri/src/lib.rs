pub mod commands;
pub mod database;
pub mod engine;
pub mod models;
pub mod platform;
pub mod quarantine;
pub mod security;

use std::sync::Arc;
use tauri::Manager;

use commands::AppState;
use database::Database;
use engine::scanner::ScanStateStore;
use quarantine::QuarantineStore;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let app_data = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("clearcore"));

            let db_path = app_data.join("clearcore.db");
            let q_root = app_data.join("quarantine");

            let db = Arc::new(Database::open(&db_path).expect("failed to initialize SQLite database"));
            let quarantine = Arc::new(QuarantineStore::new(q_root));
            let scan_store = Arc::new(ScanStateStore::default());

            app.manage(AppState {
                db,
                quarantine,
                scan_store,
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_platform_info,
            commands::get_disk_overview,
            commands::get_permissions_status,
            commands::open_permission_settings,
            commands::list_rules,
            commands::start_scan,
            commands::pause_scan,
            commands::resume_scan,
            commands::cancel_scan,
            commands::preview_clean_plan,
            commands::execute_clean,
            commands::list_clean_history,
            commands::list_quarantine,
            commands::restore_quarantine,
            commands::purge_quarantine,
            commands::list_whitelist,
            commands::add_whitelist,
            commands::remove_whitelist,
            commands::get_settings,
            commands::update_settings,
            commands::reveal_in_file_manager,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ClearCore");
}
