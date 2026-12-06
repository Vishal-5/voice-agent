use crate::utils::JarvisError;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnlineSearchResult {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

/// Isolated network gatekeeper. Never active when `online_mode == false`.
pub struct NetworkGatekeeper {
    client: reqwest::Client,
}

impl NetworkGatekeeper {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .https_only(true)
            .user_agent("JARVIS-LocalAssistant/1.0")
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());

        Self { client }
    }

    pub fn validate_https_allowlist(
        url_str: &str,
        allowlist: &[String],
    ) -> Result<Url, JarvisError> {
        let parsed = Url::parse(url_str)
            .map_err(|_| JarvisError::Validation("Invalid URL format".into()))?;
        if parsed.scheme() != "https" {
            return Err(JarvisError::BlockedAction(
                "Only HTTPS connections are allowed".into(),
            ));
        }
        let host = parsed.host_str().unwrap_or_default().to_lowercase();
        if !allowlist.iter().any(|w| w.to_lowercase() == host) {
            return Err(JarvisError::BlockedAction(format!(
                "Host '{}' is not in the website allowlist",
                host
            )));
        }
        Ok(parsed)
    }

    /// Opens an allowlisted HTTPS URL in the user's default browser.
    pub fn open_in_browser(url_str: &str, allowlist: &[String]) -> Result<String, JarvisError> {
        let parsed = Self::validate_https_allowlist(url_str, allowlist)?;
        #[cfg(target_os = "windows")]
        {
            std::process::Command::new("rundll32.exe")
                .args(["url.dll,FileProtocolHandler", parsed.as_str()])
                .spawn()
                .map_err(|e| JarvisError::System(format!("Failed to open browser: {e}")))?;
        }
        Ok(format!("Opened {} in default browser", parsed.as_str()))
    }

    pub fn build_search_url(engine: &str, query: &str) -> String {
        let encoded: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
        match engine.to_lowercase().as_str() {
            "bing" => format!("https://www.bing.com/search?q={encoded}"),
            "duckduckgo" => format!("https://duckduckgo.com/?q={encoded}"),
            "youtube" => format!("https://www.youtube.com/results?search_query={encoded}"),
            _ => format!("https://www.google.com/search?q={encoded}"),
        }
    }

    pub async fn fetch_weather(&self, location: &str) -> Result<String, JarvisError> {
        // Uses Open-Meteo (no API key, HTTPS, privacy-friendly)
        let encoded: String = url::form_urlencoded::byte_serialize(location.as_bytes()).collect();
        let geo_url = format!(
            "https://geocoding-api.open-meteo.com/v1/search?name={encoded}&count=1&format=json"
        );
        let resp = self
            .client
            .get(&geo_url)
            .send()
            .await
            .map_err(|e| JarvisError::System(format!("Weather lookup failed: {e}")))?;
        let json: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| JarvisError::System(format!("Weather parse failed: {e}")))?;

        let first = json["results"]
            .as_array()
            .and_then(|a| a.first())
            .ok_or_else(|| JarvisError::NotFound(format!("Location '{location}' not found")))?;

        let lat = first["latitude"].as_f64().unwrap_or(0.0);
        let lon = first["longitude"].as_f64().unwrap_or(0.0);
        let name = first["name"].as_str().unwrap_or(location);

        let weather_url = format!(
            "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current_weather=true"
        );
        let w_resp = self
            .client
            .get(&weather_url)
            .send()
            .await
            .map_err(|e| JarvisError::System(format!("Forecast fetch failed: {e}")))?;
        let w_json: serde_json::Value = w_resp
            .json()
            .await
            .map_err(|e| JarvisError::System(format!("Forecast parse failed: {e}")))?;

        let temp = w_json["current_weather"]["temperature"].as_f64().unwrap_or(0.0);
        let wind = w_json["current_weather"]["windspeed"].as_f64().unwrap_or(0.0);
        Ok(format!(
            "Current weather in {name}: {temp:.1}°C, wind {wind:.1} km/h"
        ))
    }
}
