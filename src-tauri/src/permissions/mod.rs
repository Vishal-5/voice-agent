use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum PermissionLevel {
    Level0ReadOnly = 0,
    Level1LowRisk = 1,
    Level2ConfirmRequired = 2,
    Level3Restricted = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum ActionKind {
    // Level 0 — Read-only
    AnswerQuestion { prompt: String },
    SystemStatus,
    SearchFiles { query: String, extension: Option<String> },
    ReadFile { path: String },
    SummarizeFile { path: String },
    ListRunningApps,
    FindDuplicates { directory: String },

    // Level 1 — Low-risk
    LaunchApplication { app_name: String },
    AdjustVolume { delta_or_percent: i32, mute: Option<bool> },
    AdjustBrightness { percent: u8 },
    ShowNotification { title: String, body: String },
    LockWorkstation,
    OpenUrl { url: String },
    WebSearch { engine: String, query: String },
    YouTubeSearch { query: String },
    GetWeather { location: String },

    // Level 2 — Requires explicit user confirmation
    DeleteFileToRecycleBin { path: String },
    BulkDeleteToRecycleBin { paths: Vec<String> },
    MoveFile { source: String, destination: String },
    CopyFile { source: String, destination: String },
    RenameFile { path: String, new_name: String },
    CreateFolder { path: String },
    SendEmail { to: String, subject: String, body: String },
    SendWhatsApp { contact: String, message: String },
    UpdateSettings,

    // Level 3 — Restricted / Blocked by default
    RestrictedSystemOp { description: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionPlan {
    pub id: String,
    pub raw_input: String,
    pub action: ActionKind,
    pub permission_level: PermissionLevel,
    pub risk: RiskLevel,
    pub requires_online: bool,
    pub preview_summary: String,
    pub source_trusted: bool,
}

impl ActionKind {
    pub fn category_name(&self) -> &'static str {
        match self {
            ActionKind::AnswerQuestion { .. } => "AnswerQuestion",
            ActionKind::SystemStatus => "SystemStatus",
            ActionKind::SearchFiles { .. } => "SearchFiles",
            ActionKind::ReadFile { .. } => "ReadFile",
            ActionKind::SummarizeFile { .. } => "SummarizeFile",
            ActionKind::ListRunningApps => "ListRunningApps",
            ActionKind::FindDuplicates { .. } => "FindDuplicates",
            ActionKind::LaunchApplication { .. } => "LaunchApplication",
            ActionKind::AdjustVolume { .. } => "AdjustVolume",
            ActionKind::AdjustBrightness { .. } => "AdjustBrightness",
            ActionKind::ShowNotification { .. } => "ShowNotification",
            ActionKind::LockWorkstation => "LockWorkstation",
            ActionKind::OpenUrl { .. } => "OpenUrl",
            ActionKind::WebSearch { .. } => "WebSearch",
            ActionKind::YouTubeSearch { .. } => "YouTubeSearch",
            ActionKind::GetWeather { .. } => "GetWeather",
            ActionKind::DeleteFileToRecycleBin { .. } => "DeleteFileToRecycleBin",
            ActionKind::BulkDeleteToRecycleBin { .. } => "BulkDeleteToRecycleBin",
            ActionKind::MoveFile { .. } => "MoveFile",
            ActionKind::CopyFile { .. } => "CopyFile",
            ActionKind::RenameFile { .. } => "RenameFile",
            ActionKind::CreateFolder { .. } => "CreateFolder",
            ActionKind::SendEmail { .. } => "SendEmail",
            ActionKind::SendWhatsApp { .. } => "SendWhatsApp",
            ActionKind::UpdateSettings => "UpdateSettings",
            ActionKind::RestrictedSystemOp { .. } => "RestrictedSystemOp",
        }
    }

    pub fn deterministic_level(&self) -> PermissionLevel {
        match self {
            ActionKind::AnswerQuestion { .. }
            | ActionKind::SystemStatus
            | ActionKind::SearchFiles { .. }
            | ActionKind::ReadFile { .. }
            | ActionKind::SummarizeFile { .. }
            | ActionKind::ListRunningApps
            | ActionKind::FindDuplicates { .. } => PermissionLevel::Level0ReadOnly,

            ActionKind::LaunchApplication { .. }
            | ActionKind::AdjustVolume { .. }
            | ActionKind::AdjustBrightness { .. }
            | ActionKind::ShowNotification { .. }
            | ActionKind::LockWorkstation
            | ActionKind::OpenUrl { .. }
            | ActionKind::WebSearch { .. }
            | ActionKind::YouTubeSearch { .. }
            | ActionKind::GetWeather { .. } => PermissionLevel::Level1LowRisk,

            ActionKind::DeleteFileToRecycleBin { .. }
            | ActionKind::BulkDeleteToRecycleBin { .. }
            | ActionKind::MoveFile { .. }
            | ActionKind::CopyFile { .. }
            | ActionKind::RenameFile { .. }
            | ActionKind::CreateFolder { .. }
            | ActionKind::SendEmail { .. }
            | ActionKind::SendWhatsApp { .. }
            | ActionKind::UpdateSettings => PermissionLevel::Level2ConfirmRequired,

            ActionKind::RestrictedSystemOp { .. } => PermissionLevel::Level3Restricted,
        }
    }

    pub fn deterministic_risk(&self) -> RiskLevel {
        match self.deterministic_level() {
            PermissionLevel::Level0ReadOnly => RiskLevel::Low,
            PermissionLevel::Level1LowRisk => RiskLevel::Low,
            PermissionLevel::Level2ConfirmRequired => match self {
                ActionKind::BulkDeleteToRecycleBin { .. }
                | ActionKind::SendEmail { .. }
                | ActionKind::SendWhatsApp { .. } => RiskLevel::High,
                _ => RiskLevel::Medium,
            },
            PermissionLevel::Level3Restricted => RiskLevel::Critical,
        }
    }

    pub fn requires_online(&self) -> bool {
        matches!(
            self,
            ActionKind::OpenUrl { .. }
                | ActionKind::WebSearch { .. }
                | ActionKind::YouTubeSearch { .. }
                | ActionKind::GetWeather { .. }
                | ActionKind::SendEmail { .. }
                | ActionKind::SendWhatsApp { .. }
        )
    }
}
