import { invoke } from "@tauri-apps/api/core";
import type {
  AiStatus,
  AuditEntry,
  ExecutionResponse,
  JarvisSettings,
  MemoryItem,
  RamBudgetStatus,
  SystemTelemetry,
  VoiceStatus,
} from "../types/jarvis";
import { validateActionPlan } from "./securityPolicy";

const isTauri = (): boolean =>
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

const defaultSettings: JarvisSettings = {
  online_mode: false,
  ai_model_name: "llama3.2:1b",
  ai_model_path: "models/llama-3.2-1b-instruct-q4_k_m.gguf",
  ollama_url: "http://127.0.0.1:11434",
  ai_context_size: 2048,
  ram_budget_mb: 3072,
  cpu_threads: 4,
  gpu_acceleration: false,
  wake_word: "Hey Jarvis",
  continuous_listening: false,
  push_to_talk_key: "Ctrl+Space",
  stt_engine: "vosk",
  confidence_threshold: 0.65,
  tts_voice: "Microsoft David Desktop",
  tts_speed: 1.0,
  mic_sensitivity: 0.7,
  approved_directories: ["C:\\Users\\Public\\Documents", "C:\\Users\\Public\\Downloads"],
  website_allowlist: [
    "www.google.com",
    "www.bing.com",
    "duckduckgo.com",
    "www.youtube.com",
    "mail.google.com",
    "web.whatsapp.com",
    "api.open-meteo.com",
  ],
  logging_enabled: true,
  start_on_boot: false,
  animation_intensity: "high",
};

let browserPreviewSettings = { ...defaultSettings };
let browserAuditLogs: AuditEntry[] = [];
let browserMemory: MemoryItem[] = [];

export const jarvisApi = {
  async submitCommand(input: string): Promise<ExecutionResponse> {
    if (isTauri()) {
      return invoke<ExecutionResponse>("submit_command", { input });
    }
    // Browser-only fallback for UI preview when Tauri runtime isn't attached
    const lower = input.trim().toLowerCase();
    const isRestricted =
      lower.includes("disable defender") || lower.includes("disable firewall");
    const isOnline = lower.startsWith("google ") || lower.startsWith("youtube ");
    const isDelete = lower.startsWith("delete file ");
    const openTarget = lower.startsWith("open ")
      ? lower.slice(5).trim().replace(/^caculator$/, "calculator")
      : null;
    const isSysStatus =
      lower.includes("system status") || lower.includes("cpu") || lower.includes("ram");
    const isRunningApps = lower.includes("running apps");

    const actionType = isRestricted
      ? "RestrictedSystemOp"
      : isDelete
      ? "DeleteFileToRecycleBin"
      : isOnline
      ? "WebSearch"
      : openTarget
      ? "LaunchApplication"
      : isSysStatus
      ? "SystemStatus"
      : isRunningApps
      ? "ListRunningApps"
      : "AnswerQuestion";

    const plan = {
      id: crypto.randomUUID(),
      raw_input: input,
      action: {
        type: actionType,
        payload: openTarget ? { app_name: openTarget } : { input },
      },
      permission_level: isRestricted
        ? ("Level3Restricted" as const)
        : isDelete
        ? ("Level2ConfirmRequired" as const)
        : isOnline || openTarget
        ? ("Level1LowRisk" as const)
        : ("Level0ReadOnly" as const),
      risk: isRestricted ? ("Critical" as const) : isDelete ? ("High" as const) : ("Low" as const),
      requires_online: isOnline,
      preview_summary: input,
      source_trusted: true,
    };

    const evalRes = validateActionPlan(plan, browserPreviewSettings);
    const entry: AuditEntry = {
      id: crypto.randomUUID(),
      timestamp: new Date().toISOString(),
      action_category: plan.action.type,
      permission_level:
        plan.permission_level === "Level3Restricted"
          ? 3
          : isDelete
          ? 2
          : openTarget || isOnline
          ? 1
          : 0,
      decision: evalRes.decision,
      result: evalRes.decision === "ALLOW" ? "SUCCESS" : "PENDING",
      error_category: evalRes.decision === "BLOCK" ? evalRes.reason ?? null : null,
    };
    browserAuditLogs = [entry, ...browserAuditLogs].slice(0, 100);

    if (evalRes.decision === "BLOCK") {
      return { status: "BLOCKED", message: evalRes.reason ?? "Blocked", plan };
    }
    if (evalRes.decision === "CONFIRM") {
      return {
        status: "NEEDS_CONFIRMATION",
        message: `Confirmation required: ${plan.preview_summary}`,
        plan,
      };
    }
    if (openTarget) {
      return {
        status: "EXECUTED",
        message: `Planned LaunchApplication('${openTarget}'). Note: You are viewing the browser preview at localhost:1420 — browsers block launching Windows .exe files. Run via Tauri desktop app ('npm.cmd run tauri dev') to actually open ${openTarget}.`,
        plan,
      };
    }
    return {
      status: "EXECUTED",
      message: `Processed locally (UI preview mode): "${input}"`,
      plan,
    };
  },

  async confirmAction(planId: string, approved: boolean): Promise<ExecutionResponse> {
    if (isTauri()) {
      return invoke<ExecutionResponse>("confirm_action", { planId, approved });
    }
    return {
      status: approved ? "EXECUTED" : "CANCELLED",
      message: approved ? "Confirmed and executed." : "Action cancelled by user.",
      plan: {
        id: planId,
        raw_input: "",
        action: { type: "ConfirmedAction" },
        permission_level: "Level2ConfirmRequired",
        risk: "Medium",
        requires_online: false,
        preview_summary: "",
        source_trusted: true,
      },
    };
  },

  async getTelemetry(): Promise<SystemTelemetry> {
    if (isTauri()) return invoke<SystemTelemetry>("get_telemetry");
    return {
      cpu_usage_percent: 14.2,
      total_ram_mb: 16384,
      used_ram_mb: 6120,
      app_ram_mb: 165,
      disk_used_gb: 210,
      disk_total_gb: 512,
      battery_percent: 88,
      battery_charging: true,
      network_online: true,
      active_processes: 142,
    };
  },

  async getRamBudget(): Promise<RamBudgetStatus> {
    if (isTauri()) return invoke<RamBudgetStatus>("get_ram_budget");
    return {
      app_ram_mb: 165,
      model_ram_mb: 0,
      budget_mb: 3072,
      usage_percent: 5.4,
      pressure: "Normal",
    };
  },

  async getAiStatus(): Promise<AiStatus> {
    if (isTauri()) return invoke<AiStatus>("get_ai_status");
    return {
      state: "DegradedDeterministicOnly",
      model_name: browserPreviewSettings.ai_model_name,
      model_ram_mb: 0,
      active_context_size: browserPreviewSettings.ai_context_size,
    };
  },

  async getVoiceStatus(): Promise<VoiceStatus> {
    if (isTauri()) return invoke<VoiceStatus>("get_voice_status");
    return {
      listening: false,
      speaking: false,
      stt_engine: browserPreviewSettings.stt_engine,
      wake_word: browserPreviewSettings.wake_word,
      last_confidence: 0.94,
    };
  },

  async toggleListening(active: boolean): Promise<VoiceStatus> {
    if (isTauri()) return invoke<VoiceStatus>("toggle_listening", { active });
    return {
      listening: active,
      speaking: false,
      stt_engine: browserPreviewSettings.stt_engine,
      wake_word: browserPreviewSettings.wake_word,
      last_confidence: 0.94,
    };
  },

  async triggerEmergencyStop(): Promise<boolean> {
    if (isTauri()) return invoke<boolean>("trigger_emergency_stop");
    return true;
  },

  async resetEmergencyStop(): Promise<boolean> {
    if (isTauri()) return invoke<boolean>("reset_emergency_stop");
    return false;
  },

  async getSettings(): Promise<JarvisSettings> {
    if (isTauri()) return invoke<JarvisSettings>("get_settings");
    return browserPreviewSettings;
  },

  async updateSettings(newSettings: JarvisSettings): Promise<JarvisSettings> {
    if (isTauri()) return invoke<JarvisSettings>("update_settings", { newSettings });
    browserPreviewSettings = { ...newSettings };
    return browserPreviewSettings;
  },

  async getAuditLogs(limit = 100): Promise<AuditEntry[]> {
    if (isTauri()) return invoke<AuditEntry[]>("get_audit_logs", { limit });
    return browserAuditLogs.slice(0, limit);
  },

  async clearAuditLogs(): Promise<void> {
    if (isTauri()) return invoke<void>("clear_audit_logs");
    browserAuditLogs = [];
  },

  async listMemory(): Promise<MemoryItem[]> {
    if (isTauri()) return invoke<MemoryItem[]>("list_memory");
    return browserMemory;
  },

  async saveMemoryItem(category: string, key: string, value: string): Promise<MemoryItem> {
    if (isTauri()) return invoke<MemoryItem>("save_memory_item", { category, key, value });
    const item: MemoryItem = {
      id: crypto.randomUUID(),
      category,
      key,
      value,
      updated_at: new Date().toISOString(),
    };
    browserMemory = [item, ...browserMemory.filter((m) => !(m.category === category && m.key === key))];
    return item;
  },

  async deleteMemoryItem(id: string): Promise<void> {
    if (isTauri()) return invoke<void>("delete_memory_item", { id });
    browserMemory = browserMemory.filter((m) => m.id !== id);
  },

  async clearAllMemory(): Promise<void> {
    if (isTauri()) return invoke<void>("clear_all_memory");
    browserMemory = [];
  },

  async exportMemory(): Promise<string> {
    if (isTauri()) return invoke<string>("export_memory");
    return JSON.stringify(browserMemory, null, 2);
  },
};
