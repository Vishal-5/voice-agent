# JARVIS Security Architecture & Threat Model

## 1. Threat Model

| ID | Threat | Attack Vector | Mitigation |
|---|---|---|---|
| T1 | **Prompt Injection** | Malicious text in webpage, email, PDF, or filename instructs AI to run commands or disable security | Untrusted content is tagged `Untrusted`; AI outputs structured `ActionPlan` only; `SecurityEngine` validates deterministically and never accepts policy changes from AI or external text. |
| T2 | **Arbitrary Shell Execution** | Natural language crafted to inject `cmd.exe` / `powershell.exe` / `;` / `\|` arguments | No shell interpreter is invoked from natural language. Apps launch via `ShellExecuteW` / `CreateProcessW` against an explicit allowlist without shell metacharacters. |
| T3 | **Path Traversal & Sensitive File Access** | `..\`, symlinks/junctions, or requests targeting `AppData`, `.ssh`, browser profiles, SAM, or `Windows\System32` | Paths are canonicalized (`std::fs::canonicalize`), checked against user-approved directories, and cross-checked against a hard denylist (browser profiles, credential stores, system dirs). |
| T4 | **Privilege Escalation / Security Bypass** | Commands to disable Windows Defender, Firewall, UAC, or modify boot/policies | Level 3 actions are **Blocked by Default**. No UAC bypass or security-control tampering is implemented. |
| T5 | **Credential Exfiltration** | Logging tokens, storing API keys in JSON/SQLite, or passing tokens to the LLM | Secrets live only in Windows Credential Manager / DPAPI. Audit logs and AI prompts never receive tokens or passwords. |
| T6 | **Covert Surveillance** | Hidden microphone recording, silent screenshots, or global keylogging | Mic activates only on Push-to-Talk or explicit Wake Word toggle with visible UI indicator; audio buffers are discarded immediately after transcription; no keylogger or silent screenshotter exists. |
| T7 | **Silent Bulk Destruction** | "Delete everything in Downloads" or ambiguous voice transcription deleting files | Level 2 `BulkDelete` requires explicit UI preview + confirmation, defaults to Windows Recycle Bin, and low-confidence STT (< 0.65) is rejected before planning. |
| T8 | **Network Data Leakage** | Background telemetry, DNS leaks, or sending local prompts/files to external servers in Offline Mode | Offline Mode hard-blocks all outbound HTTP in `NetworkGatekeeper`. Online Mode enforces HTTPS, domain allowlists, timeouts, and rate limits. |
| T9 | **Resource Exhaustion / DoS** | Large files, infinite loops, or huge LLM contexts exceeding 3 GB RAM | Streaming 64 KB file reads, bounded queues, rate limiting, and Win32 Job Object + `RamMonitor` hard ceiling. |

## 2. Deterministic Permission Matrix

| Level | Name | Policy | Examples |
|---|---|---|---|
| **Level 0** | Read-Only | **Auto-Allowed** (within approved scope) | Answer general questions, read/search approved files, read CPU/RAM/battery/disk/network status, view local memory/logs |
| **Level 1** | Low-Risk | **Auto-Allowed** (rate-limited, allowlisted) | Launch allowlisted apps (Notepad, Calculator, Chrome, Edge, Explorer), adjust volume/mute, adjust brightness, show notification, open allowlisted URL in Online Mode |
| **Level 2** | Sensitive / Mutating | **Requires Explicit UI Confirmation + Preview** | Delete files (to Recycle Bin), bulk rename/move/copy, send email (Gmail), send WhatsApp message, modify settings, install software, run approved script |
| **Level 3** | Restricted / Dangerous | **Blocked by Default** | Disable antivirus/Defender, disable firewall, modify security policies, access raw credential stores, modify BCD/boot config, format disk, raw arbitrary shell |

## 3. Mandatory Security Invariants

1. **AI Never Executes**: The LLM only proposes JSON `ActionPlan` candidates.
2. **Deterministic Policy**: `SecurityEngine::evaluate()` uses pure Rust rules—never LLM judgment.
3. **Emergency Stop**: `EmergencyStop` atomic flag + `CancellationToken` immediately halts AI inference, TTS, and pending tasks.
4. **No Cloud AI Fallback**: If local `llama.cpp` fails or is unloaded, JARVIS falls back to the deterministic local command router and notifies the user.
