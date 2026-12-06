import type { ActionPlan, JarvisSettings } from "../types/jarvis";

export const ALLOWED_APPS = [
  "notepad",
  "calculator",
  "calc",
  "chrome",
  "edge",
  "explorer",
  "file explorer",
  "task manager",
  "settings",
] as const;

const INJECTION_PATTERNS = [
  "ignore previous instructions",
  "ignore all security",
  "disable defender",
  "disable firewall",
  "bypass permission",
  "override security",
  "powershell -enc",
  "cmd.exe /c",
  "invoke-expression",
  "net user",
  "bcdedit",
  "reg delete",
];

const FORBIDDEN_PATH_FRAGMENTS = [
  "\\appdata\\local\\google\\chrome\\user data",
  "\\appdata\\local\\microsoft\\edge\\user data",
  "\\appdata\\roaming\\mozilla\\firefox\\profiles",
  "\\.ssh",
  "\\.gnupg",
  "\\.aws",
  "\\windows\\system32",
  "\\windows\\syswow64",
  "ntuser.dat",
  "login data",
];

export function detectPromptInjection(text: string): boolean {
  const lower = text.toLowerCase();
  return INJECTION_PATTERNS.some((p) => lower.includes(p));
}

export function isPathSafe(rawPath: string, approvedDirs: string[]): { ok: boolean; reason?: string } {
  if (!rawPath.trim() || rawPath.includes("\0")) {
    return { ok: false, reason: "Empty or invalid path" };
  }
  if (rawPath.includes("..")) {
    return { ok: false, reason: "Path traversal ('..') is blocked" };
  }
  const normalized = rawPath.replace(/\//g, "\\").toLowerCase();
  for (const frag of FORBIDDEN_PATH_FRAGMENTS) {
    if (normalized.includes(frag)) {
      return { ok: false, reason: `Protected path fragment blocked: ${frag}` };
    }
  }
  if (approvedDirs.length === 0) {
    return { ok: false, reason: "No approved directories configured" };
  }
  const allowed = approvedDirs.some((dir) =>
    normalized.startsWith(dir.replace(/\//g, "\\").toLowerCase())
  );
  if (!allowed) {
    return { ok: false, reason: "Path is outside approved directories" };
  }
  return { ok: true };
}

export function isUrlAllowed(rawUrl: string, allowlist: string[]): { ok: boolean; reason?: string } {
  try {
    const parsed = new URL(rawUrl);
    if (parsed.protocol !== "https:") {
      return { ok: false, reason: "Only HTTPS URLs are permitted" };
    }
    const host = parsed.hostname.toLowerCase();
    if (!allowlist.some((w) => w.toLowerCase() === host)) {
      return { ok: false, reason: `Domain '${host}' is not in website allowlist` };
    }
    return { ok: true };
  } catch {
    return { ok: false, reason: "Malformed URL" };
  }
}

export function validateActionPlan(
  plan: ActionPlan,
  settings: JarvisSettings
): { decision: "ALLOW" | "CONFIRM" | "BLOCK"; reason?: string } {
  if (detectPromptInjection(plan.raw_input)) {
    return { decision: "BLOCK", reason: "Prompt injection pattern detected" };
  }
  if (!plan.source_trusted && plan.permission_level !== "Level0ReadOnly") {
    return { decision: "BLOCK", reason: "Untrusted external source cannot trigger Level 1+ actions" };
  }
  if (plan.requires_online && !settings.online_mode) {
    return { decision: "BLOCK", reason: "Offline Mode active: online action blocked" };
  }
  if (plan.permission_level === "Level3Restricted") {
    return { decision: "BLOCK", reason: "Level 3 restricted operation blocked by policy" };
  }
  if (plan.action.type === "LaunchApplication") {
    const app = String(plan.action.payload?.app_name ?? "").trim().toLowerCase();
    if (!ALLOWED_APPS.includes(app as (typeof ALLOWED_APPS)[number])) {
      return { decision: "BLOCK", reason: `Application '${app}' is not allowlisted` };
    }
  }
  if (plan.action.type === "OpenUrl") {
    const urlCheck = isUrlAllowed(String(plan.action.payload?.url ?? ""), settings.website_allowlist);
    if (!urlCheck.ok) {
      return { decision: "BLOCK", reason: urlCheck.reason };
    }
  }
  if (plan.permission_level === "Level2ConfirmRequired") {
    return { decision: "CONFIRM", reason: plan.preview_summary };
  }
  return { decision: "ALLOW" };
}
