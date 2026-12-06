use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceStatus {
    pub listening: bool,
    pub speaking: bool,
    pub stt_engine: String,
    pub wake_word: String,
    pub last_confidence: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionResult {
    pub text: String,
    pub confidence: f32,
    pub accepted: bool,
    pub reason: Option<String>,
}

pub struct VoiceEngine {
    listening: AtomicBool,
    speaking: AtomicBool,
    stt_engine: Mutex<String>,
    wake_word: Mutex<String>,
    confidence_threshold: Mutex<f32>,
    last_confidence: Mutex<f32>,
}

impl VoiceEngine {
    pub fn new(stt_engine: String, wake_word: String, confidence_threshold: f32) -> Self {
        Self {
            listening: AtomicBool::new(false),
            speaking: AtomicBool::new(false),
            stt_engine: Mutex::new(stt_engine),
            wake_word: Mutex::new(wake_word),
            confidence_threshold: Mutex::new(confidence_threshold),
            last_confidence: Mutex::new(1.0),
        }
    }

    pub fn status(&self) -> VoiceStatus {
        VoiceStatus {
            listening: self.listening.load(Ordering::SeqCst),
            speaking: self.speaking.load(Ordering::SeqCst),
            stt_engine: self.stt_engine.lock().clone(),
            wake_word: self.wake_word.lock().clone(),
            last_confidence: *self.last_confidence.lock(),
        }
    }

    pub fn set_listening(&self, active: bool) {
        self.listening.store(active, Ordering::SeqCst);
    }

    pub fn stop_speaking(&self) {
        self.speaking.store(false, Ordering::SeqCst);
    }

    /// Evaluates offline speech transcription confidence before allowing command planning.
    /// Low-confidence speech is never executed and prompts the user to repeat.
    pub fn validate_transcription(&self, text: &str, confidence: f32) -> TranscriptionResult {
        *self.last_confidence.lock() = confidence;
        let threshold = *self.confidence_threshold.lock();

        if text.trim().is_empty() {
            return TranscriptionResult {
                text: String::new(),
                confidence,
                accepted: false,
                reason: Some("No speech detected".into()),
            };
        }

        if confidence < threshold {
            return TranscriptionResult {
                text: text.to_string(),
                confidence,
                accepted: false,
                reason: Some(format!(
                    "Low speech confidence ({:.0}% < {:.0}%). Please repeat your command.",
                    confidence * 100.0,
                    threshold * 100.0
                )),
            };
        }

        TranscriptionResult {
            text: text.to_string(),
            confidence,
            accepted: true,
            reason: None,
        }
    }

    /// Speaks text offline using Windows SAPI (System.Speech.Synthesis) without cloud services.
    pub fn speak_offline(&self, text: &str, speed: f32) {
        self.speaking.store(true, Ordering::SeqCst);
        let text_owned = text.chars().take(400).collect::<String>();
        let rate = ((speed - 1.0) * 5.0).round().clamp(-10.0, 10.0) as i32;

        #[cfg(target_os = "windows")]
        {
            std::thread::spawn(move || {
                // Uses local Windows SAPI COM voice; no network call.
                let safe_text = text_owned.replace('\'', "''").replace('"', " ");
                let ps_script = format!(
                    "Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; $s.Rate = {rate}; $s.Speak('{safe_text}');"
                );
                let _ = std::process::Command::new("powershell.exe")
                    .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_script])
                    .output();
            });
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (text_owned, rate);
        }
    }
}
