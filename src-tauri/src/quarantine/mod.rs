use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum QuarantineError {
    #[error("隔离移动失败: {0}")]
    Io(#[from] std::io::Error),
    #[error("原路径已存在同名文件，取消恢复以避免覆盖: {0}")]
    TargetExists(String),
    #[error("隔离文件已丢失或不可访问: {0}")]
    MissingPayload(String),
}

pub struct QuarantineMoveOutcome {
    pub quarantine_path: PathBuf,
    pub same_filesystem: bool,
    pub quarantined_bytes: u64,
    pub freed_bytes: u64,
}

pub struct QuarantineStore {
    root: PathBuf,
}

impl QuarantineStore {
    pub fn new(root: PathBuf) -> Self {
        fs::create_dir_all(&root).ok();
        Self { root }
    }

    pub fn root_dir(&self) -> &Path {
        &self.root
    }

    pub fn move_to_quarantine(
        &self,
        batch_id: &str,
        item_id: &str,
        source: &Path,
        physical_bytes: u64,
    ) -> Result<QuarantineMoveOutcome, QuarantineError> {
        let batch_dir = self.root.join(batch_id);
        fs::create_dir_all(&batch_dir)?;
        let dest = batch_dir.join(item_id);

        let same_fs = is_same_filesystem(source, &batch_dir);

        if fs::rename(source, &dest).is_err() {
            copy_recursive(source, &dest)?;
            remove_path(source)?;
        }

        // Truthful space accounting: same-volume quarantine keeps disk blocks allocated.
        let freed_bytes = if same_fs { 0 } else { physical_bytes };

        Ok(QuarantineMoveOutcome {
            quarantine_path: dest,
            same_filesystem: same_fs,
            quarantined_bytes: physical_bytes,
            freed_bytes,
        })
    }

    pub fn restore_from_quarantine(
        &self,
        quarantine_path: &Path,
        original_path: &Path,
    ) -> Result<(), QuarantineError> {
        if !quarantine_path.exists() {
            return Err(QuarantineError::MissingPayload(
                quarantine_path.display().to_string(),
            ));
        }
        if original_path.exists() {
            return Err(QuarantineError::TargetExists(
                original_path.display().to_string(),
            ));
        }
        if let Some(parent) = original_path.parent() {
            fs::create_dir_all(parent)?;
        }

        if fs::rename(quarantine_path, original_path).is_err() {
            copy_recursive(quarantine_path, original_path)?;
            remove_path(quarantine_path)?;
        }
        Ok(())
    }

    pub fn purge_quarantined_file(&self, quarantine_path: &Path) -> Result<(), QuarantineError> {
        if quarantine_path.exists() {
            remove_path(quarantine_path)?;
        }
        Ok(())
    }
}

pub fn remove_path(path: &Path) -> Result<(), std::io::Error> {
    let meta = fs::symlink_metadata(path)?;
    if meta.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

fn copy_recursive(src: &Path, dst: &Path) -> Result<(), std::io::Error> {
    let meta = fs::symlink_metadata(src)?;
    if meta.is_dir() {
        fs::create_dir_all(dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let child_src = entry.path();
            let child_dst = dst.join(entry.file_name());
            copy_recursive(&child_src, &child_dst)?;
        }
    } else {
        fs::copy(src, dst)?;
    }
    Ok(())
}

#[cfg(unix)]
fn is_same_filesystem(a: &Path, b: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    let ma = fs::metadata(a).ok();
    let mb = fs::metadata(b).ok();
    match (ma, mb) {
        (Some(sa), Some(sb)) => sa.dev() == sb.dev(),
        _ => true,
    }
}

#[cfg(windows)]
fn is_same_filesystem(a: &Path, b: &Path) -> bool {
    a.components().next() == b.components().next()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn same_disk_quarantine_reports_zero_freed_then_restore_and_purge() {
        let dir = tempdir().unwrap();
        let q_root = dir.path().join("quarantine");
        let work = dir.path().join("work");
        fs::create_dir_all(&work).unwrap();

        let src = work.join("cache.bin");
        {
            let mut f = fs::File::create(&src).unwrap();
            f.write_all(&vec![b'a'; 8192]).unwrap();
        }

        let store = QuarantineStore::new(q_root);
        let outcome = store
            .move_to_quarantine("b-test", "item-1", &src, 8192)
            .unwrap();
        assert!(!src.exists());
        assert!(outcome.quarantine_path.exists());
        assert!(outcome.same_filesystem);
        assert_eq!(outcome.quarantined_bytes, 8192);
        assert_eq!(outcome.freed_bytes, 0);

        store
            .restore_from_quarantine(&outcome.quarantine_path, &src)
            .unwrap();
        assert!(src.exists());
        assert_eq!(fs::read(&src).unwrap().len(), 8192);

        let outcome2 = store
            .move_to_quarantine("b-test-2", "item-2", &src, 8192)
            .unwrap();
        store
            .purge_quarantined_file(&outcome2.quarantine_path)
            .unwrap();
        assert!(!outcome2.quarantine_path.exists());
    }
}
