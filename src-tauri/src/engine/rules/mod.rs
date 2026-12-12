use std::path::PathBuf;

use crate::models::CleanRule;

const MACOS_JUNK_JSON: &str = include_str!("../../../../rules/macos/junk.json");
const WINDOWS_JUNK_JSON: &str = include_str!("../../../../rules/windows/junk.json");

pub fn current_platform_name() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "linux"
    }
}

pub fn load_rules_for_current_platform() -> Vec<CleanRule> {
    let raw = if cfg!(target_os = "windows") {
        WINDOWS_JUNK_JSON
    } else {
        MACOS_JUNK_JSON
    };
    serde_json::from_str::<Vec<CleanRule>>(raw).unwrap_or_default()
}

pub fn expand_rule_path(template: &str) -> Option<PathBuf> {
    let mut expanded = template.to_string();

    if expanded.contains("${HOME}") {
        let home = dirs::home_dir()?;
        expanded = expanded.replace("${HOME}", &home.to_string_lossy());
    }
    if expanded.contains("${TEMP}") {
        let temp = std::env::temp_dir();
        expanded = expanded.replace("${TEMP}", &temp.to_string_lossy());
    }
    if expanded.contains("${LOCALAPPDATA}") {
        let local_app = dirs::data_local_dir().or_else(dirs::home_dir)?;
        expanded = expanded.replace("${LOCALAPPDATA}", &local_app.to_string_lossy());
    }

    Some(PathBuf::from(expanded))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_embedded_rules_and_expands_home() {
        let rules: Vec<CleanRule> = serde_json::from_str(MACOS_JUNK_JSON).unwrap();
        assert!(!rules.is_empty());
        assert!(rules.iter().all(|r| !r.follow_symlinks));

        let win_rules: Vec<CleanRule> = serde_json::from_str(WINDOWS_JUNK_JSON).unwrap();
        assert!(!win_rules.is_empty());

        let expanded = expand_rule_path("${HOME}/Library/Caches").unwrap();
        assert!(!expanded.to_string_lossy().contains("${HOME}"));
    }
}
