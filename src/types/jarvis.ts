export type PermissionLevel =
  | "Level0ReadOnly"
  | "Level1LowRisk"
  | "Level2ConfirmRequired"
  | "Level3Restricted";

export type RiskLevel = "Low" | "Medium" | "High" | "Critical";

export interface ActionPlan {
  id: string;
  raw_input: string;
  action: {
    type: string;
    payload?: Record<string, unknown>;
  };
  permission_level: PermissionLevel;
  risk: RiskLevel;
  requires_online: boolean;
  preview_summary: string;
  source_trusted: boolean;
}

export interface ExecutionResponse {
  status: "EXECUTED" | "NEEDS_CONFIRMATION" | "BLOCKED" | "CANCELLED" | "ERROR";
  message: string;
  plan: ActionPlan;
  data?: unknown;
}

export interface SystemTelemetry {
  cpu_usage_percent: number;
  total_ram_mb: number;
  used_ram_mb: number;
  app_ram_mb: number;
  disk_used_gb: number;
  disk_total_gb: number;
  battery_percent: number | null;
  battery_charging: boolean | null;
  network_online: boolean;
  active_processes: number;
}

export interface RamBudgetStatus {
  app_ram_mb: number;
  model_ram_mb: number;
  budget_mb: number;
  usage_percent: number;
  pressure: "Normal" | "Warning" | "High" | "Critical";
}

export interface AiStatus {
  state: "Unloaded" | "Ready" | "OllamaConnected" | "DegradedDeterministicOnly" | { Error: string };
  model_name: string;
  model_ram_mb: number;
  active_context_size: number;
}

export interface VoiceStatus {
  listening: boolean;
  speaking: boolean;
  stt_engine: string;
  wake_word: string;
  last_confidence: number;
}

export interface JarvisSettings {
  online_mode: boolean;
  ai_model_name: string;
  ai_model_path: string;
  ollama_url: string;
  ai_context_size: number;
  ram_budget_mb: number;
  cpu_threads: number;
  gpu_acceleration: boolean;
  wake_word: string;
  continuous_listening: boolean;
  push_to_talk_key: string;
  stt_engine: string;
  confidence_threshold: number;
  tts_voice: string;
  tts_speed: number;
  mic_sensitivity: number;
  approved_directories: string[];
  website_allowlist: string[];
  logging_enabled: boolean;
  start_on_boot: boolean;
  animation_intensity: "high" | "reduced" | "minimal";
}

export interface AuditEntry {
  id: string;
  timestamp: string;
  action_category: string;
  permission_level: number;
  decision: string;
  result: string;
  error_category: string | null;
}

export interface MemoryItem {
  id: string;
  category: string;
  key: string;
  value: string;
  updated_at: string;
}

export interface CommandHistoryItem {
  id: string;
  timestamp: string;
  input: string;
  response: ExecutionResponse;
}
