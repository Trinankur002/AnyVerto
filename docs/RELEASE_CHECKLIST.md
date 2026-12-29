# AnyVerto `v1.0.0` — Release Engineering & Verification Checklist

## 1. Windows Packaging Evaluation (Inno Setup / WiX vs Self-Contained Scripts)
- **Evaluated Options**:
  - **Inno Setup / WiX `.msi`**: Considered during Phase 4 (`P4-T3`). Neither tool (`iscc.exe` / `wix.exe`) is pre-installed on standard developer/CI runners without external Chocolatey/Winget installs, and per-machine Program Files `.msi` installs always force UAC elevation.
  - **Selected `v1.0.0` Architecture**: Self-contained signed-layout PowerShell Setup (`AnyVerto-v<version>-Setup-win64.zip` with `Install-AnyVerto.ps1` + `uninstall.ps1`) alongside Portable GUI (`AnyVerto-v<version>-Portable-win64.zip`) and standalone CLI (`AnyVerto-CLI-v<version>-win64.exe`). Zero external installer compiler needed; installs cleanly per-user under `%LOCALAPPDATA%\Programs\AnyVert`, registers HKCU *Add/Remove Programs*, creates Start Menu shortcut, supports silent `-NonInteractive` CI deployment, preserves shared `%LOCALAPPDATA%\Anyvert\bin\anyverto-cli.exe` and user data by default on uninstall, and verifies CLI downloads via `SHA256SUMS.txt`.

## 2. Clean Install, Upgrade & Uninstall Verification Matrix
- [x] Portable layout (`portable.flag`, `anyverto-ui.exe`, context menu scripts) packaged via `scripts/build-portable.ps1`
- [x] Setup layout (`Install-AnyVert.ps1`, `uninstall.ps1`, HKCU Uninstall registry entry, Start Menu `.lnk`) packaged via `scripts/build-installer.ps1`
- [x] Upgrade path (`v0.6.x -> v1.0.0`): preserves `%LOCALAPPDATA%\Anyvert\settings.json`, `history.json`, and `bin\anyverto-cli.exe`
- [x] Portable + Installed coexistence (`detect_install_kind` isolates `portable.flag` vs `uninstall.ps1` markers)
- [x] `SHA256SUMS.txt` generated for all 3 distribution artifacts

## 3. Quality, Security & UI/UX Gate (`v1.0.0-rc1 -> v1.0.0`)
- [x] `cargo fmt --all -- --check` — zero diffs
- [x] `cargo clippy --workspace --all-targets -- -D warnings` — zero warnings across all 7 crates
- [x] Workspace unit & integration tests (`anyvert-core`, `anyvert-detect`, `anyvert-registry`, `anyvert-app` incl. `conversion_corpus`, `anyvert-win`, `anyvert-cli` incl. `cli_e2e`, `anyvert-ui` incl. 5-theme Light/Dark & inspector/palette tests)
- [x] Zero non-test `.unwrap()` panics or unbounded `fs::read()` sites in `anyvert-app`
- [x] Transitive dependency license audit (`690` external crates verified via `cargo metadata`; documented in `THIRD_PARTY_LICENSES.md`)
- [x] Known limitations (`docs/KNOWN_LIMITATIONS.md`), Troubleshooting (`docs/TROUBLESHOOTING.md`), and Benchmarks (`docs/BENCHMARKS.md`) published
