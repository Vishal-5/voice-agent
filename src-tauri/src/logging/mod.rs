use chrono::{DateTime, Utc};
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

const MAX_IN_MEMORY_LOGS: usize = 500;
const MAX_LOG_FILE_BYTES: u64 = 2 * 1024 * 1024; // 2 MB rotation threshold

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub action_category: String,
    pub permission_level: u8,
    pub decision: String,       // "ALLOWED" | "CONFIRMED" | "DENIED" | "BLOCKED"
    pub result: String,         // "SUCCESS" | "FAILED" | "CANCELLED" | "PENDING"
    pub error_category: Option<String>,
}

pub struct AuditLogger {
    log_path: PathBuf,
    entries: Mutex<VecDeque<AuditEntry>>,
    enabled: Mutex<bool>,
}

impl AuditLogger {
    pub fn new(app_dir: PathBuf, enabled: bool) -> Self {
        let log_dir = app_dir.join("logs");
        let _ = fs::create_dir_all(&log_dir);
        let log_path = log_dir.join("jarvis_audit.jsonl");

        Self {
            log_path,
            entries: Mutex::new(VecDeque::with_capacity(MAX_IN_MEMORY_LOGS)),
            enabled: Mutex::new(enabled),
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        *self.enabled.lock() = enabled;
    }

    /// Records a minimal, sanitized audit entry (never logs secrets, tokens, or raw content).
    pub fn record(
        &self,
        action_category: &str,
        permission_level: u8,
        decision: &str,
        result: &str,
        error_category: Option<&str>,
    ) {
        if !*self.enabled.lock() {
            return;
        }

        let entry = AuditEntry {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            action_category: sanitize_field(action_category),
            permission_level,
            decision: decision.to_string(),
            result: result.to_string(),
            error_category: error_category.map(sanitize_field),
        };

        {
            let mut mem = self.entries.lock();
            if mem.len() >= MAX_IN_MEMORY_LOGS {
                mem.pop_front();
            }
            mem.push_back(entry.clone());
        }

        self.rotate_if_needed();
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)
        {
            if let Ok(line) = serde_json::to_string(&entry) {
                let _ = writeln!(file, "{line}");
            }
        }
    }

    pub fn recent(&self, limit: usize) -> Vec<AuditEntry> {
        let mem = self.entries.lock();
        mem.iter().rev().take(limit).cloned().collect()
    }

    pub fn clear(&self) {
        self.entries.lock().clear();
        let _ = fs::remove_file(&self.log_path);
    }

    fn rotate_if_needed(&self) {
        if let Ok(meta) = fs::metadata(&self.log_path) {
            if meta.len() >= MAX_LOG_FILE_BYTES {
                let backup = self.log_path.with_extension("jsonl.1");
                let _ = fs::rename(&self.log_path, backup);
            }
        }
    }
}

/// Strips potential tokens, bearer strings, or overly long payloads from audit strings.
fn sanitize_field(input: &str) -> String {
    let lower = input.to_lowercase();
    if lower.contains("bearer ") || lower.contains("password") || lower.contains("token=") {
        return "[REDACTED_SENSITIVE_PATTERN]".into();
    }
    input.chars().take(120).collect()
}
