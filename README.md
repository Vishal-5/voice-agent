# J.A.R.V.I.S. — Secure, Local-First AI Assistant for Windows

A production-structured, privacy-first personal AI desktop assistant built with **Tauri 2 + Rust + React + TypeScript + Vite**, designed to operate offline-first within a strict **3 GB RAM ceiling**.

## Key Features

- **100% Offline Core**: Local deterministic command router + local `llama.cpp` GGUF model hook, offline STT (`Vosk` / `whisper.cpp` abstraction), and offline Windows SAPI speech synthesis. Zero cloud AI fallback.
- **Deterministic Security Engine (Levels 0–3)**: AI only proposes structured `ActionPlan` objects; `SecurityEngine` deterministically validates permissions, allowlists, path canonicalization, prompt injection patterns, and rate limits.
- **3 GB Hard RAM Ceiling**: Enforced via Windows Job Objects (`JOB_OBJECT_LIMIT_PROCESS_MEMORY`) and continuous `RamMonitor` graceful degradation.
- **Isolated Online Mode**: Disabled by default (`online_mode: false`). When enabled by the user, enforces HTTPS, domain allowlists, and timeouts.
- **Local SQLite Memory & Sanitized Audit Logs**: User-inspectable, exportable, and deletable memory; credentials stored only via Windows Credential Manager (`CredWriteW` / `CredDeleteW`).
- **Futuristic JARVIS HUD**: Animated circular core, voice waveform, live CPU/RAM/Disk/Battery/Network telemetry, confirmation modal for Level 2 actions, and global **STOP** button.

## Documentation

- [Architecture & RAM Budget](docs/architecture.md)
- [Security & Threat Model](docs/security.md)
- [Privacy Policy](docs/privacy.md)
- [Installation & Build Guide](docs/installation.md)
- [Troubleshooting Guide](docs/troubleshooting.md)
