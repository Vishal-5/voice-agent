# JARVIS Local-First AI Assistant — Architecture

## 1. High-Level Architecture Diagram

```mermaid
flowchart TB
    subgraph UI["Frontend (React + TypeScript + Vite — Tauri WebView)"]
        HUD["JARVIS Circular HUD & Waveform"]
        Dash["System Status & RAM Monitor"]
        Chat["Command Input / History / Action Plan"]
        Confirm["Permission & Confirmation Modal"]
        Settings["Settings, Memory & Audit Log Viewer"]
        Panic["Global Emergency Stop"]
    end

    subgraph IPC["Tauri 2 Typed IPC Bridge (Invoke + Events)"]
        Cmds["Tauri Commands & Cancellation Tokens"]
    end

    subgraph Core["Rust Backend Core (src-tauri)"]
        TaskEngine["Task Execution Engine (13-Step Pipeline)"]
        Router["Deterministic Local Command Router"]
        SecEngine["Deterministic Security & Permission Engine (L0-L3)"]
        Audit["Sanitized Local Audit Logger"]
        RamMon["RAM Budget Enforcer (<= 3 GB + Win32 Job Object)"]
    end

    subgraph LocalSubsystems["100% Offline Subsystems"]
        AI["Local AI Engine (llama.cpp GGUF 1B-3B Q4)"]
        Voice["Offline Voice (Vosk/whisper.cpp STT + Win SAPI TTS)"]
        WinSys["Windows Control (Win32 API / UIA / Processes)"]
        Files["Safe File Manager (Allowlisted Dirs + Recycle Bin)"]
        Memory["Local Memory (SQLite)"]
        Creds["Credential Vault (Windows DPAPI / Credential Manager)"]
    end

    subgraph IsolatedOnline["Isolated Online Module (Disabled in Offline Mode)"]
        NetGate["Network Gatekeeper (HTTPS + Domain Allowlist + Rate Limit)"]
        Search["Web / YouTube Search"]
        Comms["Gmail / WhatsApp Safe Workflows"]
    end

    UI <--> IPC
    IPC <--> TaskEngine
    TaskEngine --> Router
    Router -->|Simple deterministic match| SecEngine
    Router -->|Complex NLU| AI
    AI -->|Structured Action Plan only| SecEngine
    SecEngine -->|Allowed / Confirmed| WinSys
    SecEngine -->|Allowed / Confirmed| Files
    SecEngine -->|Online Mode + Allowed| NetGate
    NetGate --> Search
    NetGate --> Comms
    Voice <--> TaskEngine
    Memory <--> TaskEngine
    Creds <--> NetGate
    SecEngine --> Audit
    RamMon --> AI
    RamMon --> UI
    Panic --> TaskEngine
```

## 2. 13-Step Task Execution Pipeline

Every voice or text command follows a strict, non-bypassable pipeline:

1. **Input Capture**: Receive text or push-to-talk / wake-word audio.
2. **Local Transcription**: Vosk (fast) or whisper.cpp (high-accuracy) converts audio locally; low-confidence results trigger a repeat prompt.
3. **Intent Detection**: Deterministic local command router runs first; if no deterministic match, local llama.cpp GGUF model classifies intent.
4. **Parameter Extraction**: Extract typed parameters (app name, path, query, recipient) into strict Rust structs.
5. **Structured Action Plan**: Produce an `ActionPlan` with `ActionKind`, `RiskLevel`, and target scope.
6. **Plan Validation**: Validate paths (canonicalize, block traversal), app names (allowlist), and schema invariants.
7. **Permission Evaluation**: Deterministic `SecurityEngine` evaluates `PermissionLevel` (0–3), ignoring any prompt text.
8. **Risk & Rate Check**: Enforce per-minute rate limits and emergency-stop state.
9. **Confirmation Gate**: Level 2 actions pause and emit a confirmation preview to the UI; Level 3 actions are blocked by default.
10. **Execution**: Execute the permitted handler (Windows API, File Manager, or Isolated Network Module).
11. **Result Verification**: Verify return status and sanitize output.
12. **User Feedback**: Update UI state and speak concise response via Windows SAPI (interruptible).
13. **Audit Logging**: Write a minimal, credential-free audit record to the local rotating log.

## 3. RAM Budget (Hard Ceiling: 3,072 MB)

| Component | Target Idle | Peak Budget | Enforcement |
|---|---:|---:|---|
| OS WebView2 + React/Vite UI | 120 MB | 220 MB | Bounded command history (200 items), virtualized logs |
| Rust Core + Task Engine + SQLite | 30 MB | 60 MB | Bounded channels, streaming file reads (64 KB chunks) |
| Vosk Small EN Model (Wake + Fast STT) | 50 MB | 90 MB | Single instance, unloaded if voice disabled |
| Local LLM (1B–3B Q4_K_M GGUF + KV Cache) | 0 MB (lazy) / 1,400 MB | 2,200 MB | Context capped at 2048 tokens; auto-unload under pressure |
| Headroom / Safety Buffer | — | 502 MB | Win32 Job Object hard limit + proactive `RamMonitor` |
| **Total Application Budget** | **~200 MB (lazy) / ~1.6 GB** | **<= 3,072 MB** | **Hard ceiling enforced** |

### Memory Pressure Degradation Policy
- **>= 80% of budget (2.45 GB)**: Warn user in UI; pause optional background indexing.
- **>= 90% of budget (2.76 GB)**: Shrink LLM context window to 512 tokens; trim conversation history.
- **>= 95% of budget (2.92 GB)**: Safely unload LLM weights and switch to deterministic local command router until memory recovers.

## 4. Technology Justification

- **Tauri 2 + Rust**: Native Windows binary, ~10x lower memory footprint than Electron, memory-safe backend, direct Win32 API access via `windows` crate, strict IPC boundary.
- **React + TypeScript + Vite**: Responsive, strongly-typed HUD with smooth CSS/Canvas animations and minimal bundle size.
- **llama.cpp (GGUF Q4)**: Runs efficiently on CPU without requiring a dedicated GPU; optional CUDA/Vulkan offload when available; supports strict context/RAM bounds.
- **Vosk + whisper.cpp**: 100% offline STT; Vosk provides low-latency streaming wake-word/command recognition (~50 MB RAM), while whisper.cpp offers optional higher accuracy.
- **Windows SAPI**: Built into Windows 10/11, zero extra RAM/disk footprint, offline natural voices.
- **SQLite (`rusqlite` bundled)**: Zero-server ACID local storage for preferences, shortcuts, and bounded conversation context.
- **Windows DPAPI / Credential Manager**: OS-level encryption bound to the Windows user account; zero plaintext secrets on disk.
