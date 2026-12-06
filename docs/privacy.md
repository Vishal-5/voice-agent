# JARVIS Privacy Policy & Data Handling

## Core Privacy Guarantees

1. **100% Offline Intelligence**: Speech recognition (Vosk / whisper.cpp), natural language understanding (llama.cpp GGUF), intent routing, security evaluation, and speech synthesis (Windows SAPI) run exclusively on your device.
2. **Zero Telemetry**: JARVIS contains no analytics, crash-reporting beacons, update checkers that phone home silently, or cloud synchronization.
3. **No Cloud AI**: Prompts, transcriptions, file paths, and conversation history are never sent to OpenAI, Anthropic, Google Gemini, or any third-party AI API.
4. **Ephemeral Audio**: Microphone audio is processed in-memory in real time and discarded immediately after transcription. Recordings are never saved to disk by default.
5. **Credential Isolation**: OAuth tokens for optional online integrations (e.g., Gmail) are stored in Windows Credential Manager / encrypted via Windows DPAPI, never in plaintext JSON, SQLite, or logs.
6. **Sanitized Audit Logs**: Audit logs record timestamps, action categories, permission decisions, and outcomes. They never record passwords, tokens, raw audio, full emails, or private file contents.
7. **User-Controlled Memory**: Local SQLite memory is transparent, inspectable, editable, exportable, and deletable with a single click ("Clear Memory").
