use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::models::RiskLevel;

#[derive(Debug, thiserror::Error)]
pub enum SecurityError {
    #[error("路径包含非法父级穿越段 (..): {0}")]
    PathTraversal(String),
    #[error("路径处于 L4 系统/凭证硬性保护范围内: {0}")]
    ProtectedRoot(String),
    #[error("路径命中用户白名单保护: {0}")]
    Whitelisted(String),
    #[error("检测到符号链接或 Junction 重定向，已拦截: {0}")]
    SymlinkBlocked(String),
    #[error("路径不存在或无法读取元数据: {0}")]
    Unreadable(String),
    #[error("L4 保护项禁止删除")]
    L4Locked,
}

/// Core safety barrier guarding every scan candidate and cleanup execution.
#[derive(Debug, Clone)]
pub struct SecurityGuard {
    protected_roots: Vec<PathBuf>,
    whitelist: Vec<PathBuf>,
}

impl SecurityGuard {
    pub fn new(whitelist_paths: Vec<PathBuf>) -> Self {
        let mut protected_roots = vec![
            PathBuf::from("/System"),
            PathBuf::from("/usr"),
            PathBuf::from("/bin"),
            PathBuf::from("/sbin"),
            PathBuf::from("/etc"),
            PathBuf::from("/var/db"),
            PathBuf::from("/Library/Apple"),
            PathBuf::from("/Applications"),
            PathBuf::from("/private/etc"),
            PathBuf::from(r"C:\Windows\System32"),
            PathBuf::from(r"C:\Windows\SysWOW64"),
            PathBuf::from(r"C:\Program Files"),
        ];

        if let Some(home) = dirs::home_dir() {
            for rel in [
                ".ssh",
                ".gnupg",
                ".aws",
                ".kube",
                ".config/gcloud",
                "Desktop",
                "Documents",
                "Pictures",
            ] {
                protected_roots.push(home.join(rel));
            }
        }

        Self {
            protected_roots,
            whitelist: whitelist_paths,
        }
    }

    pub fn with_protected_roots(protected_roots: Vec<PathBuf>, whitelist: Vec<PathBuf>) -> Self {
        Self {
            protected_roots,
            whitelist,
        }
    }

    pub fn contains_parent_traversal(path: &Path) -> bool {
        path.components().any(|c| matches!(c, Component::ParentDir))
    }

    pub fn is_protected_path(&self, path: &Path) -> Option<String> {
        let normalized = normalize_lexical(path);
        for root in &self.protected_roots {
            let norm_root = normalize_lexical(root);
            if normalized == norm_root || normalized.starts_with(&norm_root) {
                return Some(format!("命中系统/凭证保护目录: {}", norm_root.display()));
            }
        }
        None
    }

    pub fn is_whitelisted(&self, path: &Path) -> bool {
        let normalized = normalize_lexical(path);
        self.whitelist.iter().any(|w| {
            let nw = normalize_lexical(w);
            normalized == nw || normalized.starts_with(&nw)
        })
    }

    /// Checks whether the path or any existing symlink prevents safe cleanup.
    pub fn validate_before_delete(
        &self,
        path: &Path,
        risk_level: RiskLevel,
        allowed_rule_roots: &[PathBuf],
    ) -> Result<(), SecurityError> {
        if risk_level == RiskLevel::L4 {
            return Err(SecurityError::L4Locked);
        }

        if Self::contains_parent_traversal(path) {
            return Err(SecurityError::PathTraversal(path.display().to_string()));
        }

        if let Some(reason) = self.is_protected_path(path) {
            return Err(SecurityError::ProtectedRoot(reason));
        }

        if self.is_whitelisted(path) {
            return Err(SecurityError::Whitelisted(path.display().to_string()));
        }

        let meta = fs::symlink_metadata(path)
            .map_err(|_| SecurityError::Unreadable(path.display().to_string()))?;

        if meta.file_type().is_symlink() {
            return Err(SecurityError::SymlinkBlocked(path.display().to_string()));
        }

        if !allowed_rule_roots.is_empty() {
            if let Ok(canon) = fs::canonicalize(path) {
                let inside_rule_root = allowed_rule_roots.iter().any(|root| {
                    fs::canonicalize(root)
                        .map(|rc| canon == rc || canon.starts_with(&rc))
                        .unwrap_or(false)
                });
                if !inside_rule_root {
                    return Err(SecurityError::SymlinkBlocked(format!(
                        "规范路径越出规则根目录: {}",
                        canon.display()
                    )));
                }
            }
        }

        Ok(())
    }
}

pub fn normalize_lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for comp in path.components() {
        match comp {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c.as_os_str()),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tempfile::tempdir;

    #[test]
    fn blocks_parent_traversal() {
        let guard = SecurityGuard::with_protected_roots(vec![], vec![]);
        let bad = PathBuf::from("/tmp/clearcore/../../etc/passwd");
        let err = guard
            .validate_before_delete(&bad, RiskLevel::L1, &[])
            .unwrap_err();
        assert!(matches!(err, SecurityError::PathTraversal(_)));
    }

    #[test]
    fn blocks_l4_and_protected_roots() {
        let dir = tempdir().unwrap();
        let protected = dir.path().join("ssh_keys");
        fs::create_dir_all(&protected).unwrap();
        let key_file = protected.join("id_ed25519");
        File::create(&key_file).unwrap();

        let guard = SecurityGuard::with_protected_roots(vec![protected.clone()], vec![]);

        let err_l4 = guard
            .validate_before_delete(&key_file, RiskLevel::L4, &[])
            .unwrap_err();
        assert!(matches!(err_l4, SecurityError::L4Locked));

        let err_root = guard
            .validate_before_delete(&key_file, RiskLevel::L1, &[])
            .unwrap_err();
        assert!(matches!(err_root, SecurityError::ProtectedRoot(_)));
    }

    #[test]
    fn blocks_whitelist_and_allows_valid_target() {
        let dir = tempdir().unwrap();
        let cache_dir = dir.path().join("caches");
        let keep_dir = cache_dir.join("keep");
        fs::create_dir_all(&keep_dir).unwrap();
        let keep_file = keep_dir.join("important.dat");
        let trash_file = cache_dir.join("old.tmp");
        File::create(&keep_file).unwrap();
        File::create(&trash_file).unwrap();

        let guard = SecurityGuard::with_protected_roots(vec![], vec![keep_dir]);
        assert!(matches!(
            guard.validate_before_delete(&keep_file, RiskLevel::L1, &[cache_dir.clone()]),
            Err(SecurityError::Whitelisted(_))
        ));
        assert!(guard
            .validate_before_delete(&trash_file, RiskLevel::L1, &[cache_dir])
            .is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn blocks_symlinks() {
        use std::os::unix::fs::symlink;
        let dir = tempdir().unwrap();
        let real = dir.path().join("real.txt");
        let link = dir.path().join("link.txt");
        File::create(&real).unwrap();
        symlink(&real, &link).unwrap();

        let guard = SecurityGuard::with_protected_roots(vec![], vec![]);
        let err = guard
            .validate_before_delete(&link, RiskLevel::L1, &[dir.path().to_path_buf()])
            .unwrap_err();
        assert!(matches!(err, SecurityError::SymlinkBlocked(_)));
    }
}
