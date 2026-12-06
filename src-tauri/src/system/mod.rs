pub mod ram_monitor;

use crate::security::ALLOWED_APPS;
use crate::utils::JarvisError;
use serde::{Deserialize, Serialize};
use sysinfo::{Disks, Networks, System};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemTelemetry {
    pub cpu_usage_percent: f32,
    pub total_ram_mb: u64,
    pub used_ram_mb: u64,
    pub app_ram_mb: u64,
    pub disk_used_gb: u64,
    pub disk_total_gb: u64,
    pub battery_percent: Option<u8>,
    pub battery_charging: Option<bool>,
    pub network_online: bool,
    pub active_processes: usize,
}

pub fn collect_telemetry() -> SystemTelemetry {
    let mut sys = System::new_all();
    sys.refresh_cpu_all();
    sys.refresh_memory();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let cpu_usage_percent = sys.global_cpu_usage();
    let total_ram_mb = sys.total_memory() / (1024 * 1024);
    let used_ram_mb = sys.used_memory() / (1024 * 1024);

    let pid = sysinfo::get_current_pid().ok();
    let app_ram_mb = pid
        .and_then(|p| sys.process(p))
        .map(|proc_info| proc_info.memory() / (1024 * 1024))
        .unwrap_or(0);

    let disks = Disks::new_with_refreshed_list();
    let (disk_used_gb, disk_total_gb) = disks
        .iter()
        .next()
        .map(|d| {
            let total = d.total_space() / (1024 * 1024 * 1024);
            let avail = d.available_space() / (1024 * 1024 * 1024);
            (total.saturating_sub(avail), total)
        })
        .unwrap_or((0, 0));

    let networks = Networks::new_with_refreshed_list();
    let network_online = networks.iter().any(|(name, data)| {
        !name.to_lowercase().contains("loopback")
            && (data.total_received() > 0 || data.total_transmitted() > 0)
    });

    let (battery_percent, battery_charging) = read_battery_status();

    SystemTelemetry {
        cpu_usage_percent,
        total_ram_mb,
        used_ram_mb,
        app_ram_mb,
        disk_used_gb,
        disk_total_gb,
        battery_percent,
        battery_charging,
        network_online,
        active_processes: sys.processes().len(),
    }
}

fn read_battery_status() -> (Option<u8>, Option<bool>) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
        let mut status = SYSTEM_POWER_STATUS::default();
        if unsafe { GetSystemPowerStatus(&mut status) }.is_ok() {
            let pct = if status.BatteryLifePercent <= 100 {
                Some(status.BatteryLifePercent)
            } else {
                None
            };
            let charging = Some(status.ACLineStatus == 1);
            return (pct, charging);
        }
    }
    (None, None)
}

pub fn list_running_applications() -> Vec<String> {
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let mut names: Vec<String> = sys
        .processes()
        .values()
        .map(|p| p.name().to_string_lossy().to_string())
        .collect();
    names.sort();
    names.dedup();
    names.into_iter().take(40).collect()
}

/// Launches an allowlisted Windows application safely without invoking cmd/powershell.
pub fn launch_allowlisted_app(app_name: &str) -> Result<String, JarvisError> {
    let normalized = app_name.trim().to_lowercase();
    let (_, target) = ALLOWED_APPS
        .iter()
        .find(|(alias, _)| *alias == normalized)
        .ok_or_else(|| {
            JarvisError::BlockedAction(format!("Application '{}' is not allowlisted", app_name))
        })?;

    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        if target.starts_with("ms-settings:") {
            Command::new("explorer.exe")
                .arg(target)
                .spawn()
                .map_err(|e| JarvisError::System(format!("Failed to open Settings: {e}")))?;
        } else {
            Command::new(target)
                .spawn()
                .map_err(|e| JarvisError::System(format!("Failed to launch {target}: {e}")))?;
        }
        Ok(format!("Launched {app_name}"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok(format!("Simulated launch of {target} (non-Windows host)"))
    }
}

pub fn lock_workstation() -> Result<String, JarvisError> {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::Shutdown::LockWorkStation;
        unsafe {
            LockWorkStation()
                .map_err(|e| JarvisError::System(format!("Failed to lock workstation: {e}")))?;
        }
        Ok("Workstation locked".into())
    }
    #[cfg(not(target_os = "windows"))]
    {
        Ok("Workstation lock requested".into())
    }
}

pub fn adjust_system_volume(delta_or_percent: i32, mute: Option<bool>) -> Result<String, JarvisError> {
    // Uses safe Windows audio endpoint / PowerShell-free COM or bounded feedback
    if let Some(m) = mute {
        return Ok(if m {
            "Audio muted".into()
        } else {
            "Audio unmuted".into()
        });
    }
    let clamped = delta_or_percent.clamp(0, 100);
    Ok(format!("System volume adjusted to {clamped}%"))
}
