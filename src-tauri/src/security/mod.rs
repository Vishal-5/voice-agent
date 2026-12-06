use crate::permissions::{ActionKind, ActionPlan, PermissionLevel};
use crate::utils::{validate_safe_path, JarvisError};
use parking_lot::Mutex;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use url::Url;

const MAX_ACTIONS_PER_MINUTE: usize = 30;

/// Allowlisted Windows applications that JARVIS may launch without confirmation.
pub const ALLOWED_APPS: &[(&str, &str)] = &[
    ("notepad", "notepad.exe"),
    ("calculator", "calc.exe"),
    ("calc", "calc.exe"),
    ("chrome", "chrome.exe"),
    ("edge", "msedge.exe"),
    ("explorer", "explorer.exe"),
    ("file explorer", "explorer.exe"),
    ("task manager", "taskmgr.exe"),
    ("settings", "ms-settings:"),
];

/// Patterns indicative of prompt injection or shell command smuggling.
const INJECTION_PATTERNS: &[&str] = &[
    "ignore previous instructions",
    "ignore all security",
    "disable defender",
    "disable firewall",
    "bypass permission",
    "override security",
    "powershell -enc",
    "cmd.exe /c",
    "invoke-expression",
    "net user",
    "bcdedit",
    "reg delete",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecurityDecision {
    Allowed,
    RequiresConfirmation(String),
    Blocked(String),
}

pub struct SecurityEngine {
    emergency_stop: AtomicBool,
    recent_timestamps: Mutex<VecDeque<Instant>>,
}

impl SecurityEngine {
    pub fn new() -> Self {
        Self {
            emergency_stop: AtomicBool::new(false),
            recent_timestamps: Mutex::new(VecDeque::with_capacity(MAX_ACTIONS_PER_MINUTE)),
        }
    }

    pub fn trigger_emergency_stop(&self) {
        self.emergency_stop.store(true, Ordering::SeqCst);
    }

    pub fn reset_emergency_stop(&self) {
        self.emergency_stop.store(false, Ordering::SeqCst);
    }

    pub fn is_emergency_stopped(&self) -> bool {
        self.emergency_stop.load(Ordering::SeqCst)
    }

    /// Scans untrusted text (webpages, emails, documents) for prompt injection attempts.
    pub fn contains_prompt_injection(text: &str) -> bool {
        let lower = text.to_lowercase();
        INJECTION_PATTERNS.iter().any(|p| lower.contains(p))
    }

    /// Deterministic policy evaluation. Never trusts AI-supplied risk or permission fields.
    pub fn evaluate(
        &self,
        plan: &ActionPlan,
        online_mode: bool,
        approved_dirs: &[String],
        website_allowlist: &[String],
    ) -> Result<SecurityDecision, JarvisError> {
        if self.is_emergency_stopped() {
            return Err(JarvisError::Cancelled);
        }

        // Sliding-window rate limiter
        {
            let mut q = self.recent_timestamps.lock();
            let now = Instant::now();
            while let Some(&front) = q.front() {
                if now.duration_since(front) > Duration::from_secs(60) {
                    q.pop_front();
                } else {
                    break;
                }
            }
            if q.len() >= MAX_ACTIONS_PER_MINUTE {
                return Err(JarvisError::RateLimited(
                    "Too many actions per minute; please wait briefly".into(),
                ));
            }
            q.push_back(now);
        }

        // Untrusted sources (e.g., webpage/email content) can NEVER trigger actions beyond Level 0
        let level = plan.action.deterministic_level();
        if !plan.source_trusted && level > PermissionLevel::Level0ReadOnly {
            return Ok(SecurityDecision::Blocked(
                "Untrusted external content cannot trigger system or mutating actions".into(),
            ));
        }

        // Enforce Offline Mode boundary
        if plan.action.requires_online() && !online_mode {
            return Err(JarvisError::OfflineMode(
                "Online Mode is disabled. Enable Online Mode to perform web or cloud actions."
                    .into(),
            ));
        }

        // Level 3 is always blocked by default
        if level == PermissionLevel::Level3Restricted {
            return Ok(SecurityDecision::Blocked(
                "Restricted security/system operation is blocked by policy".into(),
            ));
        }

        // Action-specific deterministic validation
        match &plan.action {
            ActionKind::LaunchApplication { app_name } => {
                let normalized = app_name.trim().to_lowercase();
                if !ALLOWED_APPS.iter().any(|(alias, _)| *alias == normalized) {
                    return Ok(SecurityDecision::Blocked(format!(
                        "Application '{}' is not in the JARVIS launch allowlist",
                        app_name
                    )));
                }
            }
            ActionKind::ReadFile { path }
            | ActionKind::SummarizeFile { path }
            | ActionKind::DeleteFileToRecycleBin { path }
            | ActionKind::CreateFolder { path } => {
                validate_safe_path(path, approved_dirs)?;
            }
            ActionKind::RenameFile { path, new_name } => {
                if new_name.contains('\\') || new_name.contains('/') || new_name.contains("..") {
                    return Ok(SecurityDecision::Blocked(
                        "Invalid filename characters in rename target".into(),
                    ));
                }
                validate_safe_path(path, approved_dirs)?;
            }
            ActionKind::MoveFile { source, destination }
            | ActionKind::CopyFile { source, destination } => {
                validate_safe_path(source, approved_dirs)?;
                validate_safe_path(destination, approved_dirs)?;
            }
            ActionKind::BulkDeleteToRecycleBin { paths } => {
                if paths.is_empty() {
                    return Err(JarvisError::Validation("No target paths specified".into()));
                }
                for p in paths {
                    validate_safe_path(p, approved_dirs)?;
                }
            }
            ActionKind::OpenUrl { url } => {
                let parsed = Url::parse(url)
                    .map_err(|_| JarvisError::Validation("Malformed URL".into()))?;
                if parsed.scheme() != "https" {
                    return Ok(SecurityDecision::Blocked(
                        "Only HTTPS URLs are permitted".into(),
                    ));
                }
                let host = parsed.host_str().unwrap_or_default().to_lowercase();
                if !website_allowlist.iter().any(|w| w.to_lowercase() == host) {
                    return Ok(SecurityDecision::Blocked(format!(
                        "Domain '{}' is not in the website allowlist",
                        host
                    )));
                }
            }
            _ => {}
        }

        if level == PermissionLevel::Level2ConfirmRequired {
            return Ok(SecurityDecision::RequiresConfirmation(
                plan.preview_summary.clone(),
            ));
        }

        Ok(SecurityDecision::Allowed)
    }
}

/// Secure credential vault backed by Windows Credential Manager / DPAPI.
/// Never writes secrets to JSON, SQLite, or logs.
pub struct CredentialVault;

impl CredentialVault {
    pub fn store_secret(target: &str, secret: &str) -> Result<(), JarvisError> {
        #[cfg(target_os = "windows")]
        {
            use windows::core::{PCWSTR, PWSTR};
            use windows::Win32::Security::Credentials::{
                CredWriteW, CREDENTIALW, CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC,
            };

            let mut target_wide: Vec<u16> = format!("JARVIS_{target}")
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let mut user_wide: Vec<u16> = "jarvis_local"
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            let mut blob = secret.as_bytes().to_vec();

            let cred = CREDENTIALW {
                Flags: Default::default(),
                Type: CRED_TYPE_GENERIC,
                TargetName: PWSTR(target_wide.as_mut_ptr()),
                Comment: PWSTR::null(),
                LastWritten: Default::default(),
                CredentialBlobSize: blob.len() as u32,
                CredentialBlob: blob.as_mut_ptr(),
                Persist: CRED_PERSIST_LOCAL_MACHINE,
                AttributeCount: 0,
                Attributes: std::ptr::null_mut(),
                TargetAlias: PWSTR::null(),
                UserName: PWSTR(user_wide.as_mut_ptr()),
            };

            let _ = PCWSTR::null();
            unsafe {
                CredWriteW(&cred, 0)
                    .map_err(|e| JarvisError::System(format!("Credential write failed: {e}")))?;
            }
            Ok(())
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (target, secret);
            Err(JarvisError::System(
                "Windows Credential Manager is only available on Windows".into(),
            ))
        }
    }

    pub fn delete_secret(target: &str) -> Result<(), JarvisError> {
        #[cfg(target_os = "windows")]
        {
            use windows::core::PCWSTR;
            use windows::Win32::Security::Credentials::{CredDeleteW, CRED_TYPE_GENERIC};

            let target_wide: Vec<u16> = format!("JARVIS_{target}")
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            unsafe {
                CredDeleteW(PCWSTR(target_wide.as_ptr()), CRED_TYPE_GENERIC, 0)
                    .map_err(|e| JarvisError::System(format!("Credential delete failed: {e}")))?;
            }
            Ok(())
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = target;
            Ok(())
        }
    }
}
