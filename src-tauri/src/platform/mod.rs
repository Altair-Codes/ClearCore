use std::path::Path;
use std::process::Command;

use sysinfo::Disks;

use crate::database::Database;
use crate::models::{DiskOverview, PermissionStatus, PlatformInfo};

pub fn get_platform_info(quarantine_dir: &Path) -> PlatformInfo {
    let os = if cfg!(target_os = "macos") {
        "macos"
    } else {
        "windows"
    };

    PlatformInfo {
        os: os.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        quarantine_dir: quarantine_dir.display().to_string(),
        local_only: true,
    }
}

pub fn get_disk_overview(db: &Database) -> DiskOverview {
    let disks = Disks::new_with_refreshed_list();
    let target_disk = disks
        .list()
        .iter()
        .find(|d| {
            let m = d.mount_point().to_string_lossy();
            m == "/" || m.eq_ignore_ascii_case("C:\\")
        })
        .or_else(|| disks.list().first());

    let (mount_point, volume_name, total_bytes, available_bytes) = match target_disk {
        Some(d) => (
            d.mount_point().display().to_string(),
            d.name().to_string_lossy().to_string(),
            d.total_space(),
            d.available_space(),
        ),
        None => ("/".to_string(), "System".to_string(), 0, 0),
    };

    let used_bytes = total_bytes.saturating_sub(available_bytes);
    let last_batch = db
        .list_clean_history()
        .ok()
        .and_then(|list| list.into_iter().next());
    let (total_quarantined_bytes, total_actual_freed_bytes) = db.totals_ledger().unwrap_or((0, 0));

    DiskOverview {
        mount_point,
        volume_name: if volume_name.is_empty() {
            "System Volume".to_string()
        } else {
            volume_name
        },
        total_bytes,
        available_bytes,
        used_bytes,
        last_batch,
        total_quarantined_bytes,
        total_actual_freed_bytes,
    }
}

pub fn probe_permissions() -> PermissionStatus {
    #[cfg(target_os = "macos")]
    {
        // Read-only probe against TCC-protected Safari/Mail dir to infer Full Disk Access.
        let fda_granted = dirs::home_dir()
            .map(|h| {
                let probe = h.join("Library/Safari");
                if !probe.exists() {
                    true
                } else {
                    std::fs::read_dir(probe).is_ok()
                }
            })
            .unwrap_or(false);

        PermissionStatus {
            platform: "macos".to_string(),
            full_disk_access: fda_granted,
            is_elevated: false,
            message: if fda_granted {
                "已获取完全磁盘访问权限".to_string()
            } else {
                "未检测到完全磁盘访问权限，部分受保护目录将被跳过".to_string()
            },
        }
    }

    #[cfg(target_os = "windows")]
    {
        PermissionStatus {
            platform: "windows".to_string(),
            full_disk_access: true,
            is_elevated: false,
            message: "标准用户权限运行中，系统级目录清理按需请求 UAC".to_string(),
        }
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        PermissionStatus {
            platform: "linux".to_string(),
            full_disk_access: true,
            is_elevated: false,
            message: "标准本地权限运行".to_string(),
        }
    }
}

pub fn open_permission_settings() {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles")
            .spawn();
    }
}

pub fn reveal_in_file_manager(path: &str) {
    #[cfg(target_os = "macos")]
    {
        let _ = Command::new("open").args(["-R", path]).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("explorer")
            .arg(format!("/select,{}", path))
            .spawn();
    }
}
