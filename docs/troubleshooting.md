# JARVIS Troubleshooting Guide

## Common Issues & Safe Recovery

### 1. Local AI Model Not Loaded (`DegradedDeterministicOnly`)
- **Cause**: The configured `.gguf` file was not found at `ai_model_path`, or RAM pressure exceeded 95% of the 3 GB ceiling.
- **Recovery**: JARVIS continues working using the deterministic local command router (`Open Calculator`, `System status`, `Search files ...`). Verify the `.gguf` path in **Settings** and ensure free system RAM.

### 2. Online Commands Blocked (`OfflineMode`)
- **Cause**: JARVIS defaults to **100% Offline Mode**.
- **Recovery**: Click **Offline Mode** in the top header to switch to **Online Mode** for explicit web/YouTube/weather tasks, then switch back to **Offline Mode** when finished.

### 3. Path Permission Denied
- **Cause**: Target file/folder is outside `approved_directories` or matches a protected system/browser profile path.
- **Recovery**: Add the specific user folder in **Settings -> Approved Directories**. Protected paths (`AppData\...\Chrome\User Data`, `.ssh`, `Windows\System32`) are permanently blocked by design.

### 4. Emergency Stop Active (`HALTED`)
- **Cause**: The **STOP** button was triggered.
- **Recovery**: Click **Resume** in the top header to re-enable command execution.
