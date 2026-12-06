# JARVIS Installation & Build Guide (Windows 10 / 11)

## Prerequisites

1. **Windows 10 (19041+) or Windows 11** (x64) with Microsoft Edge WebView2 Runtime (pre-installed on Windows 11).
2. **Node.js 20+** (`npm` / `node`).
3. **Rust Toolchain** (`rustup` + `cargo`, MSVC `x86_64-pc-windows-msvc` target) + **Visual Studio 2022 Build Tools** ("Desktop development with C++").

## Optional Local AI & Voice Models (100% Offline)

1. **Local LLM (GGUF)**:
   - Place a 1B–3B Q4_K_M GGUF model (e.g., `llama-3.2-1b-instruct-q4_k_m.gguf`) in `models/`.
   - Enable the `local-llm` Cargo feature when building with `llama-cpp-2`.
   - If no GGUF model is present, JARVIS automatically operates in **Deterministic Local Command Router** mode with zero cloud fallback.
2. **Offline STT (Vosk / whisper.cpp)**:
   - Place `vosk-model-small-en-us-0.15` (~40 MB) in `models/vosk/` for fast offline wake-word & speech recognition.

## Development & Build Commands

```powershell
# 1. Install frontend dependencies
npm.cmd install

# 2. Run TypeScript & Security Policy tests
npm.cmd test

# 3. Build frontend bundle
npm.cmd run build

# 4. Run Rust backend unit & security tests (requires Rust + MSVC)
cd src-tauri
cargo test

# 5. Build Windows NSIS / MSI Installer & executable
npm.cmd run tauri build
```

Installer artifacts are output to:
- `src-tauri/target/release/bundle/nsis/JARVIS_1.0.0_x64-setup.exe`
- `src-tauri/target/release/bundle/msi/JARVIS_1.0.0_x64_en-US.msi`
- Portable binary: `src-tauri/target/release/jarvis-assistant.exe`
