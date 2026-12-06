use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum JarvisError {
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("Action blocked by security policy: {0}")]
    BlockedAction(String),
    #[error("Confirmation required for action: {0}")]
    ConfirmationRequired(String),
    #[error("Offline mode active: {0}")]
    OfflineMode(String),
    #[error("Validation error: {0}")]
    Validation(String),
    #[error("Rate limit exceeded: {0}")]
    RateLimited(String),
    #[error("Operation cancelled")]
    Cancelled,
    #[error("Memory budget exceeded: {0}")]
    MemoryLimit(String),
    #[error("System error: {0}")]
    System(String),
    #[error("Not found: {0}")]
    NotFound(String),
}

impl serde::Serialize for JarvisError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

/// Sensitive path fragments that JARVIS must NEVER access, even if inside a user folder.
const FORBIDDEN_PATH_FRAGMENTS: &[&str] = &[
    "\\appdata\\local\\google\\chrome\\user data",
    "\\appdata\\local\\microsoft\\edge\\user data",
    "\\appdata\\roaming\\mozilla\\firefox\\profiles",
    "\\.ssh",
    "\\.gnupg",
    "\\.aws",
    "\\windows\\system32",
    "\\windows\\syswow64",
    "\\sam",
    "ntuser.dat",
    "login data",
    "cookies",
    "web data",
];

/// Canonicalizes a path and rejects traversal or forbidden sensitive locations.
pub fn validate_safe_path(raw: &str, approved_dirs: &[String]) -> Result<PathBuf, JarvisError> {
    if raw.trim().is_empty() {
        return Err(JarvisError::Validation("Path cannot be empty".into()));
    }
    if raw.contains('\0') {
        return Err(JarvisError::Validation("Null byte in path".into()));
    }

    let candidate = Path::new(raw);
    let canonical = if candidate.exists() {
        std::fs::canonicalize(candidate)
            .map_err(|e| JarvisError::Validation(format!("Invalid path: {e}")))?
    } else {
        // For new files/folders, canonicalize the parent directory
        let parent = candidate
            .parent()
            .ok_or_else(|| JarvisError::Validation("Missing parent directory".into()))?;
        let file_name = candidate
            .file_name()
            .ok_or_else(|| JarvisError::Validation("Missing file name".into()))?;
        let canon_parent = std::fs::canonicalize(parent)
            .map_err(|e| JarvisError::Validation(format!("Parent directory invalid: {e}")))?;
        canon_parent.join(file_name)
    };

    let lower = canonical.to_string_lossy().to_lowercase();
    for forbidden in FORBIDDEN_PATH_FRAGMENTS {
        if lower.contains(forbidden) {
            return Err(JarvisError::BlockedAction(format!(
                "Access to protected path is forbidden: {}",
                forbidden
            )));
        }
    }

    if approved_dirs.is_empty() {
        return Err(JarvisError::PermissionDenied(
            "No approved directories configured".into(),
        ));
    }

    let in_approved = approved_dirs.iter().any(|dir| {
        if let Ok(canon_dir) = std::fs::canonicalize(dir) {
            canonical.starts_with(&canon_dir)
        } else {
            false
        }
    });

    if !in_approved {
        return Err(JarvisError::PermissionDenied(
            "Path is outside user-approved directories".into(),
        ));
    }

    Ok(canonical)
}
