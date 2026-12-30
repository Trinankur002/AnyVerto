# AnyVerto `v1.1.2` — Release Engineering & Verification Checklist

## 1. Windows Distribution Architecture (Inno Setup 6 + Portable ZIP)
- **Installer (`AnyVerto-Setup-v<version>-win64.exe`)**: Compiled with **Inno Setup 6** (`packaging/inno/AnyVerto.iss` via `scripts/build-installer.ps1`).
  - Default per-user install (`PrivilegesRequired=lowest`, `%LOCALAPPDATA%\Programs\AnyVerto`) — zero Admin/UAC required.
  - Wizard options: install directory, Start Menu shortcut (default), optional Desktop shortcut, optional per-user Explorer `"Convert to..."` verb (`HKCU\Software\Classes\*\shell\AnyVertoConvert`, `MultiSelectModel=Player`), optional SHA-256-verified CLI download (`GetSHA256OfFile` against `SHA256SUMS.txt`), optional user `PATH` entry (`ChangesEnvironment=yes`).
  - Graceful upgrade & legacy `AnyVert` cleanup (removes old `AnyVert.lnk`, `Uninstall\AnyVert`, `AnyvertConvert` verb, and old `Programs\AnyVert` binaries without touching `%LOCALAPPDATA%\Anyvert\` user data or shared CLI).
  - Uninstaller (`unins000.exe`) removes binaries, shortcuts, installer-owned registry entries, Explorer verbs, and installer-added `PATH` entries; preserves settings, history, logs, and shared CLI by default with optional interactive complete-cleanup prompts.
- **Portable (`AnyVerto-v<version>-Portable-win64.zip`)**: Packaged via `scripts/build-portable.ps1` with `anyverto-ui.exe`, `portable.flag`, `README.md`, `LICENSE`, and opt-in context menu scripts. Zero installation, zero registry/PATH changes, zero console windows, isolated `%LOCALAPPDATA%\Anyvert\portable\` state, and logs under `%LOCALAPPDATA%\Anyvert\logs\`.
- **Standalone CLI (`AnyVerto-CLI-v<version>-win64.exe`)**: Remains a normal Windows console subsystem binary (`IMAGE_SUBSYSTEM_WINDOWS_CUI = 3`) supporting `--version` / `-V`. Zero duplicate bundling in Portable or Setup.

## 2. Clean Install, Upgrade, Coexistence & Uninstall Matrix
- [x] `anyverto-ui.exe` PE subsystem verified as `IMAGE_SUBSYSTEM_WINDOWS_GUI` (`2`) — zero console window on launch
- [x] `anyverto-cli.exe` PE subsystem verified as `IMAGE_SUBSYSTEM_WINDOWS_CUI` (`3`) — terminal output preserved
- [x] All `anyvert-win` child processes use `CREATE_NO_WINDOW` (`0x0800_0000`); user `PATH`, HKCU Explorer verb, and SHA-256 verification use native Win32 APIs (zero PowerShell)
- [x] Elevated HKLM Explorer operations use `ShellExecuteW("runas", ..., SW_HIDE)` self-elevation (legitimate UAC, zero PowerShell window)
- [x] Portable vs Installed coexistence: per-executable IPC identity + isolated `portable\` data dir
- [x] Cold-start multi-file Explorer IPC retry loop tested with 5 concurrent Unicode/space paths + 50-file batch
- [x] Inno Setup script compiled and verified with `ISCC.exe`
- [x] Exact 4 release assets: `AnyVerto-Setup-v<version>-win64.exe`, `AnyVerto-v<version>-Portable-win64.zip`, `AnyVerto-CLI-v<version>-win64.exe`, `SHA256SUMS.txt`

## 3. Manual Windows 11 Interactive Verification Checklist
- [ ] Run `AnyVerto-Setup-v1.1.2-win64.exe` wizard interactively and confirm zero UAC prompt and clean Add/Remove Programs entry
- [ ] Launch installed `AnyVerto` from Start Menu — confirm zero PowerShell/console flash
- [ ] Launch extracted Portable copy from a folder containing spaces & Unicode (e.g., `C:\Temp\AnyVerto 日本語 Test\`) alongside Installed copy
- [ ] Select 1, 2, 5, and 15+ mixed files in Windows 11 Explorer → **Show more options → Convert to...** (cold start and warm launch)
- [ ] Test optional **Install CLI** / **Update CLI** / **Add to PATH** / **Remove from PATH** / **Remove CLI** from Settings after GitHub Release upload
- [ ] Run `AnyVerto-Setup-v1.1.2-win64.exe` again to verify upgrade preserves data with no duplicate Start Menu/Explorer/ARP entries
- [ ] Uninstall via Windows **Settings → Apps** and verify default data preservation + optional complete-cleanup prompt

## 4. Quality & Security Gate
- [x] `cargo fmt --all -- --check` — zero diffs
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — zero warnings
- [x] Full `cargo test --workspace` suite passing
