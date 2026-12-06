pub mod ai;
pub mod commands;
pub mod files;
pub mod logging;
pub mod memory;
pub mod network;
pub mod permissions;
pub mod security;
pub mod settings;
pub mod system;
pub mod task_engine;
pub mod utils;
pub mod voice;

use ai::LocalAiEngine;
use commands::AppState;
use logging::AuditLogger;
use memory::MemoryStore;
use parking_lot::RwLock;
use security::SecurityEngine;
use settings::JarvisSettings;
use std::path::PathBuf;
use system::ram_monitor::{enforce_windows_job_object_limit, HARD_RAM_CEILING_MB};
use task_engine::TaskEngine;
use tauri::Manager;
use voice::VoiceEngine;

fn resolve_app_data_dir() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_else(|_| ".".into());
    PathBuf::from(base).join("JARVIS_LocalAssistant")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app_dir = resolve_app_data_dir();
    let _ = std::fs::create_dir_all(&app_dir);
    let settings_path = app_dir.join("settings.json");

    let mut initial_settings: JarvisSettings = std::fs::read_to_string(&settings_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    initial_settings.sanitize();

    // Enforce hard 3 GB RAM ceiling at OS process level
    enforce_windows_job_object_limit(initial_settings.ram_budget_mb.min(HARD_RAM_CEILING_MB));

    let ai = LocalAiEngine::new(
        initial_settings.ai_model_name.clone(),
        initial_settings.ai_model_path.clone(),
        initial_settings.ollama_url.clone(),
        initial_settings.ai_context_size,
    );
    ai.load_model_if_available();

    let audit = AuditLogger::new(app_dir.clone(), initial_settings.logging_enabled);
    let memory = MemoryStore::new(app_dir).expect("Failed to initialize local SQLite memory");
    let voice = VoiceEngine::new(
        initial_settings.stt_engine.clone(),
        initial_settings.wake_word.clone(),
        initial_settings.confidence_threshold,
    );

    let state = AppState {
        settings: RwLock::new(initial_settings),
        settings_path,
        ai,
        security: SecurityEngine::new(),
        audit,
        voice,
        memory,
        task_engine: TaskEngine::new(),
    };

    tauri::Builder::default()
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
            Ok(())
        })
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::submit_command,
            commands::confirm_action,
            commands::get_telemetry,
            commands::get_ram_budget,
            commands::get_ai_status,
            commands::get_voice_status,
            commands::toggle_listening,
            commands::submit_voice_transcription,
            commands::trigger_emergency_stop,
            commands::reset_emergency_stop,
            commands::get_settings,
            commands::update_settings,
            commands::get_audit_logs,
            commands::clear_audit_logs,
            commands::list_memory,
            commands::save_memory_item,
            commands::delete_memory_item,
            commands::clear_all_memory,
            commands::export_memory,
            commands::import_memory,
        ])
        .run(tauri::generate_context!())
        .expect("error while running JARVIS tauri application");
}
