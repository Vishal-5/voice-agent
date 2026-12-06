use crate::ai::LocalAiEngine;
use serde::{Deserialize, Serialize};
use sysinfo::System;

pub const HARD_RAM_CEILING_MB: u64 = 3072; // 3 GB hard limit

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MemoryPressureLevel {
    Normal,
    Warning,   // >= 80%
    High,      // >= 90%
    Critical,  // >= 95%
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RamBudgetStatus {
    pub app_ram_mb: u64,
    pub model_ram_mb: u64,
    pub budget_mb: u64,
    pub usage_percent: f32,
    pub pressure: MemoryPressureLevel,
}

/// Attaches the current process to a Windows Job Object with a strict 3 GB memory cap.
pub fn enforce_windows_job_object_limit(budget_mb: u64) {
    #[cfg(target_os = "windows")]
    {
        use windows::Win32::System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
            SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
            JOB_OBJECT_LIMIT_PROCESS_MEMORY,
        };
        use windows::Win32::System::Threading::GetCurrentProcess;

        unsafe {
            if let Ok(job) = CreateJobObjectW(None, None) {
                let mut info = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY;
                info.ProcessMemoryLimit = (budget_mb.min(HARD_RAM_CEILING_MB) as usize) * 1024 * 1024;
                let _ = SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    &info as *const _ as *const _,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                let _ = AssignProcessToJobObject(job, GetCurrentProcess());
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = budget_mb;
    }
}

pub fn check_ram_budget(budget_mb: u64, ai: &LocalAiEngine) -> RamBudgetStatus {
    let effective_budget = budget_mb.min(HARD_RAM_CEILING_MB).max(512);
    let mut sys = System::new();
    let app_ram_mb = if let Ok(pid) = sysinfo::get_current_pid() {
        sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
        sys.process(pid)
            .map(|p| p.memory() / (1024 * 1024))
            .unwrap_or(0)
    } else {
        0
    };

    let model_ram_mb = ai.status().model_ram_mb;
    let total_tracked = app_ram_mb + model_ram_mb;
    let usage_percent = ((total_tracked as f32 / effective_budget as f32) * 100.0).min(100.0);

    let pressure = if usage_percent >= 95.0 {
        ai.unload_for_memory_pressure();
        MemoryPressureLevel::Critical
    } else if usage_percent >= 90.0 {
        ai.shrink_context(512);
        MemoryPressureLevel::High
    } else if usage_percent >= 80.0 {
        MemoryPressureLevel::Warning
    } else {
        MemoryPressureLevel::Normal
    };

    RamBudgetStatus {
        app_ram_mb: total_tracked,
        model_ram_mb,
        budget_mb: effective_budget,
        usage_percent,
        pressure,
    }
}
