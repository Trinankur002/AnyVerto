# AnyVerto `v1.1.2` — Troubleshooting Guide

## Diagnostic Logs
AnyVerto writes zero telemetry. Rotating local logs (`2 MiB` × 3 backups) and crash panic reports are saved to:
```
%LOCALAPPDATA%\Anyvert\logs\anyvert.log
```
You can open this folder directly inside the app via **Settings -> Diagnostics & Uninstall -> Open Logs Folder**, or from the **`Ctrl+K` Command Palette** (`Open Local Diagnostic Logs Folder`).

---

## Common Issues & Resolutions

### 1. Windows SmartScreen ("Windows protected your PC")
Release binaries are verified by SHA-256 (`SHA256SUMS.txt`) rather than a commercial Authenticode certificate.
- Verify the downloaded `.exe` or `.zip` hash against `SHA256SUMS.txt` using PowerShell: `Get-FileHash .\AnyVerto-Setup-v1.1.2-win64.exe -Algorithm SHA256`.
- Click **More info -> Run anyway** in the SmartScreen prompt.

### 2. Settings or History Reset Notice on Startup
If Windows lost power or an external editor left invalid JSON in `%LOCALAPPDATA%\Anyvert\`, AnyVerto preserves the damaged file as `settings.json.corrupt`, `history.json.corrupt`, or `session.json.corrupt` instead of overwriting it, logs a warning, and notifies you on startup.

### 3. Second Launch Opens No New Window
AnyVerto enforces a single running GUI instance per executable path (so Portable and Installed copies can run side-by-side) via a named mutex and protected current-user named pipe. If you pass file paths from Explorer's *"Convert to..."* context menu, they forward directly into the already open window. If an earlier instance crashed hard, wait a few seconds or check Task Manager for `anyverto-ui.exe`.

### 4. "Exceeds the 512 MiB in-memory processing limit" Error
DOM-parsed formats (`JSON`, `YAML`, `XML`, 3D meshes, `PDF`, `Fonts`) enforce a `512 MiB` memory ceiling to prevent crashes. For large datasets, convert `CSV <-> TSV <-> JSONL` or single-stream compression (`GZip`, `XZ`, `LZMA`, `LZ4`, `Brotli`), which use streaming pipelines.

### 5. Archive Blocked ("Zip-Slip blocked" or "ratio exceeds limit")
AnyVerto blocks archives containing `..` / rooted traversal paths, compression ratios above `200:1` (past `10 MiB`), more than `100,000` entries, `> 10 GiB` total output, or LZMA dictionaries larger than `256 MiB`. Re-pack legitimate high-density archives with standard presets if triggered.

### 6. CLI Download Fails ("SHA256SUMS.txt mismatch" or Offline)
In-app **Install CLI** fetches `AnyVerto-CLI-v<version>-win64.exe` and `SHA256SUMS.txt` from GitHub Releases and refuses mismatched hashes. On air-gapped machines, place `AnyVerto-CLI-v<version>-win64.exe` manually at `%LOCALAPPDATA%\Anyvert\bin\anyverto-cli.exe` after verifying its SHA-256 hash.
