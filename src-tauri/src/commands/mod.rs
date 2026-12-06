use crate::ai::{AiStatus, LocalAiEngine};
use crate::logging::{AuditEntry, AuditLogger};
use crate::memory::{MemoryItem, MemoryStore};
use crate::security::SecurityEngine;
use crate::settings::JarvisSettings;
use crate::system::ram_monitor::{check_ram_budget, RamBudgetStatus};
use crate::system::{collect_telemetry, SystemTelemetry};
use crate::task_engine::{ExecutionResponse, TaskEngine};
use crate::utils::JarvisError;
use crate::voice::{TranscriptionResult, VoiceEngine, VoiceStatus};
use parking_lot::RwLock;
use std::path::PathBuf;
use tauri::State;

pub struct AppState {
    pub settings: RwLock<JarvisSettings>,
    pub settings_path: PathBuf,
    pub ai: LocalAiEngine,
    pub security: SecurityEngine,
    pub audit: AuditLogger,
    pub voice: VoiceEngine,
    pub memory: MemoryStore,
    pub task_engine: TaskEngine,
}

#[tauri::command]
pub async fn submit_command(
    input: String,
    state: State<'_, AppState>,
) -> Result<ExecutionResponse, JarvisError> {
    let settings = state.settings.read().clone();
    state
        .task_engine
        .process_command(
            &input,
            &settings,
            &state.ai,
            &state.security,
            &state.audit,
            &state.voice,
        )
        .await
}

#[tauri::command]
pub async fn confirm_action(
    plan_id: String,
    approved: bool,
    state: State<'_, AppState>,
) -> Result<ExecutionResponse, JarvisError> {
    let settings = state.settings.read().clone();
    state
        .task_engine
        .confirm_pending(
            &plan_id,
            approved,
            &settings,
            &state.ai,
            &state.security,
            &state.audit,
            &state.voice,
        )
        .await
}

#[tauri::command]
pub fn get_telemetry() -> SystemTelemetry {
    collect_telemetry()
}

#[tauri::command]
pub fn get_ram_budget(state: State<'_, AppState>) -> RamBudgetStatus {
    let budget = state.settings.read().ram_budget_mb;
    check_ram_budget(budget, &state.ai)
}

#[tauri::command]
pub fn get_ai_status(state: State<'_, AppState>) -> AiStatus {
    state.ai.status()
}

#[tauri::command]
pub fn get_voice_status(state: State<'_, AppState>) -> VoiceStatus {
    state.voice.status()
}

#[tauri::command]
pub fn toggle_listening(active: bool, state: State<'_, AppState>) -> VoiceStatus {
    state.voice.set_listening(active);
    state.voice.status()
}

#[tauri::command]
pub fn submit_voice_transcription(
    text: String,
    confidence: f32,
    state: State<'_, AppState>,
) -> TranscriptionResult {
    state.voice.validate_transcription(&text, confidence)
}

#[tauri::command]
pub fn trigger_emergency_stop(state: State<'_, AppState>) -> bool {
    state.security.trigger_emergency_stop();
    state.voice.stop_speaking();
    state.voice.set_listening(false);
    state
        .audit
        .record("EmergencyStop", 0, "ALLOWED", "SUCCESS", None);
    true
}

#[tauri::command]
pub fn reset_emergency_stop(state: State<'_, AppState>) -> bool {
    state.security.reset_emergency_stop();
    false
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> JarvisSettings {
    state.settings.read().clone()
}

#[tauri::command]
pub fn update_settings(
    mut new_settings: JarvisSettings,
    state: State<'_, AppState>,
) -> Result<JarvisSettings, JarvisError> {
    new_settings.sanitize();
    state.ai.update_config(
        new_settings.ai_model_name.clone(),
        new_settings.ollama_url.clone(),
        new_settings.ai_context_size,
    );
    state.audit.set_enabled(new_settings.logging_enabled);
    if let Ok(json) = serde_json::to_string_pretty(&new_settings) {
        let _ = std::fs::write(&state.settings_path, json);
    }
    *state.settings.write() = new_settings.clone();
    state
        .audit
        .record("UpdateSettings", 2, "CONFIRMED", "SUCCESS", None);
    Ok(new_settings)
}

#[tauri::command]
pub fn get_audit_logs(limit: Option<usize>, state: State<'_, AppState>) -> Vec<AuditEntry> {
    state.audit.recent(limit.unwrap_or(100))
}

#[tauri::command]
pub fn clear_audit_logs(state: State<'_, AppState>) {
    state.audit.clear();
}

#[tauri::command]
pub fn list_memory(state: State<'_, AppState>) -> Result<Vec<MemoryItem>, JarvisError> {
    state.memory.list()
}

#[tauri::command]
pub fn save_memory_item(
    category: String,
    key: String,
    value: String,
    state: State<'_, AppState>,
) -> Result<MemoryItem, JarvisError> {
    state.memory.upsert(&category, &key, &value)
}

#[tauri::command]
pub fn delete_memory_item(id: String, state: State<'_, AppState>) -> Result<(), JarvisError> {
    state.memory.delete(&id)
}

#[tauri::command]
pub fn clear_all_memory(state: State<'_, AppState>) -> Result<(), JarvisError> {
    state.memory.clear_all()
}

#[tauri::command]
pub fn export_memory(state: State<'_, AppState>) -> Result<String, JarvisError> {
    state.memory.export_json()
}

#[tauri::command]
pub fn import_memory(json_str: String, state: State<'_, AppState>) -> Result<usize, JarvisError> {
    state.memory.import_json(&json_str)
}
