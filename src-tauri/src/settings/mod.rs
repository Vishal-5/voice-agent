use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JarvisSettings {
    pub online_mode: bool,
    pub ai_model_name: String,
    pub ai_model_path: String,
    pub ollama_url: String,
    pub ai_context_size: u32,
    pub ram_budget_mb: u64,
    pub cpu_threads: u32,
    pub gpu_acceleration: bool,
    pub wake_word: String,
    pub continuous_listening: bool,
    pub push_to_talk_key: String,
    pub stt_engine: String, // "vosk" | "whisper"
    pub confidence_threshold: f32,
    pub tts_voice: String,
    pub tts_speed: f32,
    pub mic_sensitivity: f32,
    pub approved_directories: Vec<String>,
    pub website_allowlist: Vec<String>,
    pub logging_enabled: bool,
    pub start_on_boot: bool,
    pub animation_intensity: String, // "high" | "reduced" | "minimal"
}

impl Default for JarvisSettings {
    fn default() -> Self {
        let user_profile = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Public".into());
        let docs = PathBuf::from(&user_profile).join("Documents");
        let downloads = PathBuf::from(&user_profile).join("Downloads");

        Self {
            online_mode: false, // Strict offline-first default
            ai_model_name: "llama3.2:1b".into(),
            ai_model_path: "models/llama-3.2-1b-instruct-q4_k_m.gguf".into(),
            ollama_url: "http://127.0.0.1:11434".into(),
            ai_context_size: 2048,
            ram_budget_mb: 3072, // Hard 3 GB ceiling
            cpu_threads: 4,
            gpu_acceleration: false,
            wake_word: "Hey Jarvis".into(),
            continuous_listening: false, // Never listen continuously unless explicitly enabled
            push_to_talk_key: "Ctrl+Space".into(),
            stt_engine: "vosk".into(),
            confidence_threshold: 0.65,
            tts_voice: "Microsoft David Desktop".into(),
            tts_speed: 1.0,
            mic_sensitivity: 0.7,
            approved_directories: vec![
                docs.to_string_lossy().to_string(),
                downloads.to_string_lossy().to_string(),
            ],
            website_allowlist: vec![
                "www.google.com".into(),
                "www.bing.com".into(),
                "duckduckgo.com".into(),
                "www.youtube.com".into(),
                "mail.google.com".into(),
                "web.whatsapp.com".into(),
                "api.open-meteo.com".into(),
            ],
            logging_enabled: true,
            start_on_boot: false,
            animation_intensity: "high".into(),
        }
    }
}

impl JarvisSettings {
    /// Enforces safe bounds so invalid configurations are corrected automatically.
    pub fn sanitize(&mut self) {
        if self.ram_budget_mb == 0 || self.ram_budget_mb > 3072 {
            self.ram_budget_mb = 3072;
        }
        if self.ai_context_size < 256 || self.ai_context_size > 4096 {
            self.ai_context_size = 2048;
        }
        if self.cpu_threads == 0 || self.cpu_threads > 32 {
            self.cpu_threads = 4;
        }
        if !(0.3..=0.95).contains(&self.confidence_threshold) {
            self.confidence_threshold = 0.65;
        }
        if !(0.5..=2.0).contains(&self.tts_speed) {
            self.tts_speed = 1.0;
        }
        if self.wake_word.trim().is_empty() {
            self.wake_word = "Hey Jarvis".into();
        }
    }
}
