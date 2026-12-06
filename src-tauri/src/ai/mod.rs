use crate::permissions::{ActionKind, ActionPlan};
use crate::security::SecurityEngine;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AiEngineState {
    Unloaded,
    Ready,
    OllamaConnected,
    DegradedDeterministicOnly,
    Error(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiStatus {
    pub state: AiEngineState,
    pub model_name: String,
    pub model_ram_mb: u64,
    pub active_context_size: u32,
}

pub struct LocalAiEngine {
    state: Mutex<AiEngineState>,
    model_name: Mutex<String>,
    model_path: Mutex<String>,
    ollama_url: Mutex<String>,
    context_size: Mutex<u32>,
    model_ram_mb: Mutex<u64>,
    client: reqwest::Client,
}

impl LocalAiEngine {
    pub fn new(
        model_name: String,
        model_path: String,
        ollama_url: String,
        context_size: u32,
    ) -> Self {
        let safe_ollama = Self::sanitize_localhost_url(&ollama_url);
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(20))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        Self {
            state: Mutex::new(AiEngineState::Unloaded),
            model_name: Mutex::new(model_name),
            model_path: Mutex::new(model_path),
            ollama_url: Mutex::new(safe_ollama),
            context_size: Mutex::new(context_size.min(2048)),
            model_ram_mb: Mutex::new(0),
            client,
        }
    }

    /// Strict privacy guard: Ollama endpoint MUST be localhost/loopback only.
    fn sanitize_localhost_url(raw: &str) -> String {
        let trimmed = raw.trim().trim_end_matches('/');
        if trimmed.starts_with("http://127.0.0.1:")
            || trimmed.starts_with("http://localhost:")
            || trimmed == "http://127.0.0.1"
            || trimmed == "http://localhost"
        {
            trimmed.to_string()
        } else {
            "http://127.0.0.1:11434".to_string()
        }
    }

    pub fn update_config(&self, model_name: String, ollama_url: String, context_size: u32) {
        *self.model_name.lock() = model_name;
        *self.ollama_url.lock() = Self::sanitize_localhost_url(&ollama_url);
        *self.context_size.lock() = context_size.clamp(256, 2048);
    }

    pub fn status(&self) -> AiStatus {
        AiStatus {
            state: self.state.lock().clone(),
            model_name: self.model_name.lock().clone(),
            model_ram_mb: *self.model_ram_mb.lock(),
            active_context_size: *self.context_size.lock(),
        }
    }

    /// Checks local GGUF file or localhost Ollama server; falls back safely to deterministic routing.
    pub fn load_model_if_available(&self) {
        let path = self.model_path.lock().clone();
        if Path::new(&path).exists() {
            *self.state.lock() = AiEngineState::Ready;
            *self.model_ram_mb.lock() = 1150;
            return;
        }

        let base = self.ollama_url.lock().clone();
        let probe_ok = std::net::TcpStream::connect_timeout(
            &"127.0.0.1:11434".parse().unwrap(),
            Duration::from_millis(350),
        )
        .is_ok()
            && (base.contains("127.0.0.1") || base.contains("localhost"));

        if probe_ok {
            *self.state.lock() = AiEngineState::OllamaConnected;
            *self.model_ram_mb.lock() = 1300;
        } else {
            *self.state.lock() = AiEngineState::DegradedDeterministicOnly;
            *self.model_ram_mb.lock() = 0;
        }
    }

    pub fn shrink_context(&self, new_size: u32) {
        let mut ctx = self.context_size.lock();
        *ctx = (*ctx).min(new_size);
    }

    pub fn unload_for_memory_pressure(&self) {
        *self.state.lock() = AiEngineState::DegradedDeterministicOnly;
        *self.model_ram_mb.lock() = 0;
    }

    /// Fast deterministic local command router + local AI fallback.
    /// Never executes commands directly; always returns a structured ActionPlan.
    pub fn plan_command(&self, raw_input: &str) -> ActionPlan {
        let trimmed = raw_input.trim();
        let lower = trimmed.to_lowercase();

        if SecurityEngine::contains_prompt_injection(&lower) {
            return Self::build_plan(
                trimmed,
                ActionKind::RestrictedSystemOp {
                    description: "Blocked potential prompt injection or unsafe command".into(),
                },
                "Blocked: unsafe instruction pattern detected",
            );
        }

        if (lower.contains("disable")
            && (lower.contains("defender")
                || lower.contains("firewall")
                || lower.contains("antivirus")
                || lower.contains("uac")))
            || lower.contains("format ")
            || lower.contains("bcdedit")
        {
            return Self::build_plan(
                trimmed,
                ActionKind::RestrictedSystemOp {
                    description: trimmed.to_string(),
                },
                "Restricted operation blocked by security policy",
            );
        }

        if let Some(app) = lower.strip_prefix("open ") {
            let mut app_clean = app.trim().trim_end_matches('.').to_string();
            if app_clean == "caculator" || app_clean == "calculater" {
                app_clean = "calculator".to_string();
            }
            if app_clean.starts_with("https://") {
                return Self::build_plan(
                    trimmed,
                    ActionKind::OpenUrl {
                        url: app_clean.clone(),
                    },
                    &format!("Open HTTPS URL: {app_clean}"),
                );
            }
            return Self::build_plan(
                trimmed,
                ActionKind::LaunchApplication {
                    app_name: app_clean.clone(),
                },
                &format!("Launch local application: {app_clean}"),
            );
        }

        if lower.contains("cpu")
            || lower.contains("ram")
            || lower.contains("battery")
            || lower.contains("system status")
            || lower.contains("disk usage")
        {
            return Self::build_plan(
                trimmed,
                ActionKind::SystemStatus,
                "Read local CPU, RAM, disk, battery, and network telemetry",
            );
        }

        if lower.contains("running apps") || lower.contains("running applications") {
            return Self::build_plan(
                trimmed,
                ActionKind::ListRunningApps,
                "List currently running Windows processes",
            );
        }

        if lower.contains("lock computer") || lower.contains("lock pc") || lower == "lock" {
            return Self::build_plan(
                trimmed,
                ActionKind::LockWorkstation,
                "Lock Windows workstation",
            );
        }

        if lower.contains("mute") {
            let unmute = lower.contains("unmute");
            return Self::build_plan(
                trimmed,
                ActionKind::AdjustVolume {
                    delta_or_percent: 0,
                    mute: Some(!unmute),
                },
                if unmute { "Unmute system audio" } else { "Mute system audio" },
            );
        }

        if let Some(q) = lower
            .strip_prefix("search files ")
            .or_else(|| lower.strip_prefix("find file "))
            .or_else(|| lower.strip_prefix("find files "))
        {
            return Self::build_plan(
                trimmed,
                ActionKind::SearchFiles {
                    query: q.trim().to_string(),
                    extension: None,
                },
                &format!("Search approved directories for '{}'", q.trim()),
            );
        }

        if let Some(path) = lower.strip_prefix("delete file ") {
            let p = path.trim().to_string();
            return Self::build_plan(
                trimmed,
                ActionKind::DeleteFileToRecycleBin { path: p.clone() },
                &format!("Move file to Windows Recycle Bin: {p}"),
            );
        }

        if let Some(q) = lower
            .strip_prefix("search google for ")
            .or_else(|| lower.strip_prefix("google "))
        {
            return Self::build_plan(
                trimmed,
                ActionKind::WebSearch {
                    engine: "google".into(),
                    query: q.trim().to_string(),
                },
                &format!("Google search for '{}'", q.trim()),
            );
        }

        if let Some(q) = lower.strip_prefix("youtube ") {
            return Self::build_plan(
                trimmed,
                ActionKind::YouTubeSearch {
                    query: q.trim().to_string(),
                },
                &format!("Search YouTube for '{}'", q.trim()),
            );
        }

        if lower.starts_with("weather") {
            let loc = lower.strip_prefix("weather in ").unwrap_or("local").trim();
            return Self::build_plan(
                trimmed,
                ActionKind::GetWeather {
                    location: loc.to_string(),
                },
                &format!("Fetch weather for {loc}"),
            );
        }

        Self::build_plan(
            trimmed,
            ActionKind::AnswerQuestion {
                prompt: trimmed.to_string(),
            },
            "Answer locally using offline AI / deterministic assistant",
        )
    }

    /// Queries localhost-only Ollama (/api/generate) with bounded context, or falls back deterministically.
    pub async fn answer_locally_async(&self, prompt: &str) -> String {
        let base = self.ollama_url.lock().clone();
        let model = self.model_name.lock().clone();
        let ctx = *self.context_size.lock();

        let endpoint = format!("{base}/api/generate");
        let payload = serde_json::json!({
            "model": model,
            "prompt": format!(
                "You are J.A.R.V.I.S., a concise, helpful, local-first Windows assistant. Answer clearly in 1-3 sentences.\nUser: {}\nJ.A.R.V.I.S.:",
                prompt
            ),
            "stream": false,
            "options": {
                "num_ctx": ctx,
                "temperature": 0.4
            }
        });

        match self.client.post(&endpoint).json(&payload).send().await {
            Ok(resp) if resp.status().is_success() => {
                if let Ok(json) = resp.json::<serde_json::Value>().await {
                    if let Some(text) = json["response"].as_str() {
                        *self.state.lock() = AiEngineState::OllamaConnected;
                        *self.model_ram_mb.lock() = 1300;
                        return text.trim().to_string();
                    }
                }
            }
            _ => {}
        }

        *self.state.lock() = AiEngineState::DegradedDeterministicOnly;
        *self.model_ram_mb.lock() = 0;
        format!(
            "Offline deterministic mode active (start Ollama with `ollama run {}` to enable AI replies). I understood: \"{}\". Try 'Open Calculator', 'System status', or 'Search files report'.",
            model, prompt
        )
    }

    fn build_plan(raw: &str, action: ActionKind, preview: &str) -> ActionPlan {
        ActionPlan {
            id: uuid::Uuid::new_v4().to_string(),
            raw_input: raw.to_string(),
            permission_level: action.deterministic_level(),
            risk: action.deterministic_risk(),
            requires_online: action.requires_online(),
            action,
            preview_summary: preview.to_string(),
            source_trusted: true,
        }
    }
}
