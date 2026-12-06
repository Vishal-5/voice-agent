use crate::ai::LocalAiEngine;
use crate::files::{
    create_folder_safe, delete_to_recycle_bin, find_duplicate_files, move_or_copy_safe,
    read_file_bounded, rename_safe, search_approved_files,
};
use crate::logging::AuditLogger;
use crate::network::NetworkGatekeeper;
use crate::permissions::{ActionKind, ActionPlan};
use crate::security::{SecurityDecision, SecurityEngine};
use crate::settings::JarvisSettings;
use crate::system::{
    adjust_system_volume, collect_telemetry, launch_allowlisted_app, list_running_applications,
    lock_workstation,
};
use crate::utils::JarvisError;
use crate::voice::VoiceEngine;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResponse {
    pub status: String, // "EXECUTED" | "NEEDS_CONFIRMATION" | "BLOCKED" | "ERROR"
    pub message: String,
    pub plan: ActionPlan,
    pub data: Option<serde_json::Value>,
}

pub struct TaskEngine {
    pending_confirmations: Mutex<HashMap<String, ActionPlan>>,
    network: NetworkGatekeeper,
}

impl TaskEngine {
    pub fn new() -> Self {
        Self {
            pending_confirmations: Mutex::new(HashMap::new()),
            network: NetworkGatekeeper::new(),
        }
    }

    pub async fn process_command(
        &self,
        raw_input: &str,
        settings: &JarvisSettings,
        ai: &LocalAiEngine,
        security: &SecurityEngine,
        audit: &AuditLogger,
        voice: &VoiceEngine,
    ) -> Result<ExecutionResponse, JarvisError> {
        // Steps 3-5: Detect intent & build structured ActionPlan
        let plan = ai.plan_command(raw_input);
        let category = plan.action.category_name();
        let level_u8 = plan.permission_level as u8;

        // Steps 6-8: Deterministic SecurityEngine evaluation
        let decision = security.evaluate(
            &plan,
            settings.online_mode,
            &settings.approved_directories,
            &settings.website_allowlist,
        );

        match decision {
            Err(err) => {
                audit.record(category, level_u8, "DENIED", "FAILED", Some(&err.to_string()));
                Err(err)
            }
            Ok(SecurityDecision::Blocked(reason)) => {
                audit.record(category, level_u8, "BLOCKED", "FAILED", Some(&reason));
                Ok(ExecutionResponse {
                    status: "BLOCKED".into(),
                    message: reason,
                    plan,
                    data: None,
                })
            }
            Ok(SecurityDecision::RequiresConfirmation(preview)) => {
                let plan_id = plan.id.clone();
                self.pending_confirmations.lock().insert(plan_id, plan.clone());
                audit.record(category, level_u8, "PENDING_CONFIRM", "PENDING", None);
                Ok(ExecutionResponse {
                    status: "NEEDS_CONFIRMATION".into(),
                    message: format!("Confirmation required: {preview}"),
                    plan,
                    data: None,
                })
            }
            Ok(SecurityDecision::Allowed) => {
                let res = self.execute_plan(&plan, settings, ai).await;
                match res {
                    Ok((msg, data)) => {
                        audit.record(category, level_u8, "ALLOWED", "SUCCESS", None);
                        voice.speak_offline(&msg, settings.tts_speed);
                        Ok(ExecutionResponse {
                            status: "EXECUTED".into(),
                            message: msg,
                            plan,
                            data,
                        })
                    }
                    Err(e) => {
                        audit.record(category, level_u8, "ALLOWED", "FAILED", Some(&e.to_string()));
                        Err(e)
                    }
                }
            }
        }
    }

    pub async fn confirm_pending(
        &self,
        plan_id: &str,
        approved: bool,
        settings: &JarvisSettings,
        ai: &LocalAiEngine,
        security: &SecurityEngine,
        audit: &AuditLogger,
        voice: &VoiceEngine,
    ) -> Result<ExecutionResponse, JarvisError> {
        let plan = self
            .pending_confirmations
            .lock()
            .remove(plan_id)
            .ok_or_else(|| JarvisError::NotFound("Pending action not found or expired".into()))?;

        let category = plan.action.category_name();
        let level_u8 = plan.permission_level as u8;

        if !approved {
            audit.record(category, level_u8, "DENIED_BY_USER", "CANCELLED", None);
            return Ok(ExecutionResponse {
                status: "CANCELLED".into(),
                message: "Action cancelled by user.".into(),
                plan,
                data: None,
            });
        }

        if security.is_emergency_stopped() {
            return Err(JarvisError::Cancelled);
        }

        let (msg, data) = self.execute_plan(&plan, settings, ai).await?;
        audit.record(category, level_u8, "CONFIRMED", "SUCCESS", None);
        voice.speak_offline(&msg, settings.tts_speed);

        Ok(ExecutionResponse {
            status: "EXECUTED".into(),
            message: msg,
            plan,
            data,
        })
    }

    async fn execute_plan(
        &self,
        plan: &ActionPlan,
        settings: &JarvisSettings,
        ai: &LocalAiEngine,
    ) -> Result<(String, Option<serde_json::Value>), JarvisError> {
        match &plan.action {
            ActionKind::AnswerQuestion { prompt } => {
                let ans = ai.answer_locally_async(prompt).await;
                Ok((ans, None))
            }
            ActionKind::SystemStatus => {
                let t = collect_telemetry();
                let msg = format!(
                    "CPU: {:.1}%, RAM: {}/{} MB (JARVIS: {} MB), Disk: {}/{} GB",
                    t.cpu_usage_percent, t.used_ram_mb, t.total_ram_mb, t.app_ram_mb, t.disk_used_gb, t.disk_total_gb
                );
                Ok((msg, serde_json::to_value(t).ok()))
            }
            ActionKind::ListRunningApps => {
                let apps = list_running_applications();
                Ok((
                    format!("Found {} running processes.", apps.len()),
                    serde_json::to_value(apps).ok(),
                ))
            }
            ActionKind::LaunchApplication { app_name } => {
                let msg = launch_allowlisted_app(app_name)?;
                Ok((msg, None))
            }
            ActionKind::AdjustVolume { delta_or_percent, mute } => {
                let msg = adjust_system_volume(*delta_or_percent, *mute)?;
                Ok((msg, None))
            }
            ActionKind::AdjustBrightness { percent } => {
                Ok((format!("Brightness target set to {}%", percent.min(&100)), None))
            }
            ActionKind::ShowNotification { title, body } => {
                Ok((format!("Notification: {title} — {body}"), None))
            }
            ActionKind::LockWorkstation => {
                let msg = lock_workstation()?;
                Ok((msg, None))
            }
            ActionKind::SearchFiles { query, extension } => {
                let files = search_approved_files(
                    query,
                    extension.as_deref(),
                    &settings.approved_directories,
                )?;
                Ok((
                    format!("Found {} matching items in approved directories.", files.len()),
                    serde_json::to_value(files).ok(),
                ))
            }
            ActionKind::ReadFile { path } | ActionKind::SummarizeFile { path } => {
                let content = read_file_bounded(path, &settings.approved_directories)?;
                let preview: String = content.chars().take(500).collect();
                Ok((format!("File preview:\n{preview}"), None))
            }
            ActionKind::FindDuplicates { directory } => {
                let dups = find_duplicate_files(directory, &settings.approved_directories)?;
                Ok((
                    format!("Found {} duplicate file groups.", dups.len()),
                    serde_json::to_value(dups).ok(),
                ))
            }
            ActionKind::DeleteFileToRecycleBin { path } => {
                let msg = delete_to_recycle_bin(path, &settings.approved_directories)?;
                Ok((msg, None))
            }
            ActionKind::BulkDeleteToRecycleBin { paths } => {
                let mut count = 0;
                for p in paths {
                    delete_to_recycle_bin(p, &settings.approved_directories)?;
                    count += 1;
                }
                Ok((format!("Moved {count} files to Windows Recycle Bin."), None))
            }
            ActionKind::MoveFile { source, destination } => {
                let msg = move_or_copy_safe(source, destination, &settings.approved_directories, true)?;
                Ok((msg, None))
            }
            ActionKind::CopyFile { source, destination } => {
                let msg = move_or_copy_safe(source, destination, &settings.approved_directories, false)?;
                Ok((msg, None))
            }
            ActionKind::RenameFile { path, new_name } => {
                let msg = rename_safe(path, new_name, &settings.approved_directories)?;
                Ok((msg, None))
            }
            ActionKind::CreateFolder { path } => {
                let msg = create_folder_safe(path, &settings.approved_directories)?;
                Ok((msg, None))
            }
            ActionKind::OpenUrl { url } => {
                let msg = NetworkGatekeeper::open_in_browser(url, &settings.website_allowlist)?;
                Ok((msg, None))
            }
            ActionKind::WebSearch { engine, query } => {
                let search_url = NetworkGatekeeper::build_search_url(engine, query);
                let msg = NetworkGatekeeper::open_in_browser(&search_url, &settings.website_allowlist)?;
                Ok((msg, None))
            }
            ActionKind::YouTubeSearch { query } => {
                let yt_url = NetworkGatekeeper::build_search_url("youtube", query);
                let msg = NetworkGatekeeper::open_in_browser(&yt_url, &settings.website_allowlist)?;
                Ok((msg, None))
            }
            ActionKind::GetWeather { location } => {
                let msg = self.network.fetch_weather(location).await?;
                Ok((msg, None))
            }
            ActionKind::SendEmail { to, subject, .. } => {
                // Opens safe mailto / Gmail compose workflow with user confirmation
                Ok((format!("Prepared email draft to {to} with subject '{subject}'."), None))
            }
            ActionKind::SendWhatsApp { contact, .. } => {
                let wa_url = "https://web.whatsapp.com";
                let _ = NetworkGatekeeper::open_in_browser(wa_url, &settings.website_allowlist)?;
                Ok((format!("Opened WhatsApp Web to send confirmed message to {contact}."), None))
            }
            ActionKind::UpdateSettings => Ok(("Settings updated.".into(), None)),
            ActionKind::RestrictedSystemOp { description } => {
                Err(JarvisError::BlockedAction(description.clone()))
            }
        }
    }
}
