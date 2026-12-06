use std::path::Path;

/// Strict privacy guardrails inspired by codex-pulse:
/// - Never persist raw prompts, assistant responses, or auth tokens.
/// - Redact home directories and keep only project basenames for attribution.
/// - Mask emails/account identifiers to short non-sensitive hints.
pub fn sanitize_project_name(raw_path: Option<&str>) -> String {
    let Some(path_str) = raw_path else {
        return "workspace".to_string();
    };
    let trimmed = path_str.trim();
    if trimmed.is_empty() {
        return "workspace".to_string();
    }

    Path::new(trimmed)
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| "workspace".to_string())
}

/// Redact absolute local paths before showing them in diagnostics or syncing to Android.
pub fn redact_home_path(path: &Path) -> String {
    let display = path.to_string_lossy().to_string();
    if let Some(home) = dirs::home_dir() {
        let home_str = home.to_string_lossy().to_string();
        if let Some(rest) = display.strip_prefix(&home_str) {
            return format!("~{}", rest);
        }
    }
    display
}

/// Mask an email address for UI hints, e.g. `al***@gmail.com`.
pub fn mask_account_hint(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some((user, domain)) = trimmed.split_once('@') {
        let prefix: String = user.chars().take(2).collect();
        return format!("{}***@{}", prefix, domain);
    }
    if trimmed.len() <= 4 {
        return "***".to_string();
    }
    let prefix: String = trimmed.chars().take(3).collect();
    format!("{}***", prefix)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_only_project_basename() {
        assert_eq!(
            sanitize_project_name(Some("/Users/alice/Projects/AgentMeter")),
            "AgentMeter"
        );
        assert_eq!(sanitize_project_name(None), "workspace");
    }

    #[test]
    fn masks_email_accounts() {
        assert_eq!(mask_account_hint("alice@example.com"), "al***@example.com");
        assert_eq!(mask_account_hint("dev_account"), "dev***");
    }
}
