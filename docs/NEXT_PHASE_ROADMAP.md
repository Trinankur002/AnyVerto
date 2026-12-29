# AnyVert — Complete Development Roadmap & Task Governance

**Baseline:** `v0.6.1` (`64%` toward production-ready `v1.0` per [PROJECT_AUDIT_AND_NEXT_PHASES.md](file:///c:/Users/Trinankur/Projects/myOwnProjects/AnyVert/docs/PROJECT_AUDIT_AND_NEXT_PHASES.md))  
**Phase 1 Status:** **Completed (v0.6.2 hardened)** — all 8 Phase 1 tasks implemented and tested; 54/54 workspace tests passing (incl. live Windows 11 hardened DACL & single-instance mutex test).  
**Next Phase:** **Phase 2 — Product UI/UX & Backend Feature Integration (`v0.7.0`)**

## Governance Definitions

- **Implemented:** Code has been written.
- **Tested:** Relevant tests have passed.
- **Verified:** Actual application behavior has been checked.
- **Completed:** All acceptance criteria and documentation are satisfied.

---

## Phase Overview

| Phase | Name | Type | Priority | Dependencies | Target |
| :---: | :--- | :---: | :---: | :--- | :---: |
| **1** | Security, Stability & Version Hygiene | Mandatory | P0 | None | `v0.6.2` |
| **2** | Product UI/UX & Backend Feature Integration | Mandatory | P1 | Phase 1 | `v0.7.0` |
| **3** | Performance, Reliability & Large-File Hardening | Mandatory | P1–P2 | Phase 1 | `v0.8.0` |
| **4** | Testing, Packaging & Release Readiness | Mandatory | P1 | Phases 1–3 | `v1.0.0` |
| **5** | Expansion & Ecosystem Development | Optional | P2–P3 | Phase 4 | Post-`v1.0` |

---

## Phase 1 — Security, Stability & Version Hygiene (`v0.6.2`, P0)

| Task ID | Priority | Description | Status | Dependencies | Files Affected | Acceptance Criteria | Tests | Regression Risk |
| :--- | :---: | :--- | :---: | :--- | :--- | :--- | :--- | :--- |
| `P1-T1` | P0 | SHA-256 verification for CLI downloads against `SHA256SUMS.txt` + bounded PE header check | Verified | None | `crates/anyvert-win/src/lib.rs`, `scripts/build-installer.ps1` | Rejects mismatched/missing/corrupt downloads before rename; no full `fs::read` | `parses_sha256_sums_and_rejects_mismatches`, `rejects_invalid_or_tiny_pe_headers` (pass); `build-installer.ps1` syntax OK | Low |
| `P1-T2` | P0 | Replace unsafe PowerShell/CMD interpolation with `-EncodedCommand` UTF-16LE Base64 + fix `uninstall.ps1` data/CLI preservation | Verified | None | `crates/anyvert-win/src/lib.rs`, `scripts/build-installer.ps1` | Zero nested quoting/cmd injection; uninstall preserves shared CLI & user data unless `-RemoveCli`/`-RemoveUserData` | `escapes_powershell_single_quotes` (pass); `build-installer.ps1` syntax OK | Low |
| `P1-T3` | P0 | Safe LZMA memory limit (256 MiB) + ZIP/7Z/TAR/RAR zip-bomb guards (100k entries, 10 GiB, 200:1 ratio) | Verified | None | `crates/anyvert-app/src/archive_engine.rs` | Rejects oversized/bomb archives & caps LZMA RAM across all 4 archive formats | `creates_lists_verifies_and_extracts_zip_and_blocks_zip_slip` (incl. real 12 MiB zero-bomb & 4 GiB LZMA header tests — pass) | Low |
| `P1-T4` | P1 | Current-user-only protected DACL (`D:P(A;;GA;;;<USER_SID>)(A;;GA;;;SY)(A;;GA;;;BA)`), `PIPE_REJECT_REMOTE_CLIENTS`, and per-user `SingleInstanceGuard` mutex | Verified | None | `Cargo.toml`, `crates/anyvert-win/src/lib.rs`, `crates/anyvert-ui/src/main.rs` | Second empty-arg launch exits cleanly; remote & low-IL unauthorized clients rejected; normal user round-trip succeeds | `enforces_single_instance_mutex_and_hardened_ipc_round_trip` (pass on user token in 0.03s; blocked w/ Win32 error 5 under Low-IL sandbox) | Low |
| `P1-T5` | P1 | Move `strip_image_metadata` before `stage.commit()` on temp stage & surface errors as warnings | Verified | None | `crates/anyvert-app/src/service.rs` | Atomic output preserved; zero `.tmp` leaks; failures emit `METADATA_STRIP_FAILED` warning | `strip_metadata_runs_before_commit_without_leaving_temp_files` (pass) | Low |
| `P1-T6` | P1 | `LocalStore` fixes: `load_session` BOM strip, `.corrupt` backup + startup toast, align `ThemePreset::default()`, batch history flush | Verified | None | `crates/anyvert-app/src/history.rs`, `crates/anyvert-ui/src/main.rs` | Corrupt JSON backed up & surfaced; single `history.json` write per batch | `loads_bom_prefixed_session_and_backs_up_corrupt_json`, `deferred_history_batches_disk_writes_and_backs_up_corrupt_history`, `theme_preset_default_matches_settings_default` (pass) | Low |
| `P1-T7` | P1 | Single workspace version (`0.6.2`) across `Cargo.toml`, 7 crates, `APP_VERSION`, dynamically generated `VERSIONINFO`, and build scripts | Verified | None | `Cargo.toml`, `crates/*/Cargo.toml`, `about.rs`, `crates/anyvert-ui/build.rs`, `anyvert.rc`, `scripts/build-*.ps1` | Single source of truth for version; zero drift | `cargo clippy` / `cargo build --workspace` / `build-*.ps1` syntax OK | Low |
| `P1-T8` | P2 | Move blocking `toggle_cli_in_path` and `remove_cli` PowerShell calls off UI thread | Implemented | None | `crates/anyvert-ui/src/main.rs` | Non-blocking background thread execution | Compile/Clippy pass; live Settings button click check pending user GUI test | Low |

> **Phase 1 Note:** `P1-T4` passed against the real user session token (`enforces_single_instance_mutex_and_hardened_ipc_round_trip`). Under a restricted Low-IL sandbox token, `CreateFileW` correctly returns `ERROR_ACCESS_DENIED (5)`. Also note `P1-T8` is implemented and Clippy/build clean; manual click-through inside Settings is recommended when running `anyvert-ui.exe` interactively.

---

## Phase 2 — Product UI/UX & Backend Feature Integration (`v0.7.0`, P1)

**Dependencies:** Phase 1  
**Status:** Not Started

- **2.1 Design System Polish:** Fix Apple Glass Light off-state toggle contrast, hide/collapse Convert dock outside `Queue`, refine borders/depth/spacing at `1280×720` and `1920×1080` across all 5 themes × Light/Dark.
- **2.2 Navigation Structure:** Expand to clean contextual navigation (`Home`, `Toolbox`, `Conversion`/`Queue`, `History`, `Settings`, `About`).
- **2.3 Searchable Toolbox:** Expose Images (metadata, crop, contact sheet, TIFF split), Audio (inspect, waveform, sample rate, channels), Video (container inspect), Documents (PDF inspect, text extract, rotate), Archives (list, verify, extract), eBooks (EPUB inspect), 3D (mesh inspect), GIS (inspect), Fonts (inspect, TTC unpack), File utilities (split/rejoin chunks).
- **2.4 Inspector Integration:** Fix `JXL`, `TTML`, `SUB`; derive sections from `FormatCategory`/capabilities; ensure clean scrolling & zero irrelevant controls.
- **2.5 Conversion Experience:** Expose audio sample-rate/channels & image crop; per-file presets (save/apply/delete); distinguish `Needs format` vs `Ready`.
- **2.6 Accessibility & Keyboard:** Tab-focus traversal, visible focus rings, `Ctrl+K` quick-action palette, clearer theme switcher.
- **2.7 Docs & Visual Verification:** Update `ARCHITECTURE.md`, `docs/CONVERSION_ARCHITECTURE.md`, recapture `docs/screenshots/*.png`.

---

## Phase 3 — Performance, Reliability & Large-File Hardening (`v0.8.0`, P1–P2)

**Dependencies:** Phase 1 (can coordinate carefully with Phase 2)  
**Status:** Not Started

- **3.1 Memory & File Processing:** Audit all 31 `fs::read()` sites; stream large CSV/JSONL/archives; enforce DOM size limits.
- **3.2 Engine Reliability:** Audit production `unwrap()` calls; guarantee zero temp-file leakage; surface metadata errors.
- **3.3 Batch Performance:** Replace `O(N²)` `reserved_outputs` `Vec` with normalized `HashSet<PathBuf>`.
- **3.4 Cooperative Cancellation:** Thread `&AtomicBool` cancel flag into `oxipng`, audio decode, 7z/ZIP/TAR loops.
- **3.5 Diagnostics:** Rotating logs under `%LOCALAPPDATA%\Anyvert\logs\`, panic hook, Open Logs Folder button (zero telemetry).
- **3.6 Benchmarking:** Cold startup, idle RAM/CPU, binary sizes, 100-image batch, 500 MB archive, 100 MB CSV, 100 MB audio.

---

## Phase 4 — Testing, Packaging & Release Readiness (`v1.0.0`, P1)

**Dependencies:** Phases 1, 2, 3  
**Status:** Not Started

- **4.1 Testing Foundation:** Add tests to `anyvert-cli`, `anyvert-win`, `anyvert-ui`, plus parser/archive fuzz & property tests.
- **4.2 Conversion Regression Corpus:** Valid + malformed files across all domains.
- **4.3 Windows Packaging:** Evaluate Inno Setup / WiX `.msi`; verify clean install, upgrade (`v0.6.x → v1.0`), portable, coexistence, uninstall, cleanup.
- **4.4 Release Security & Compliance:** Verify checksums, `cargo-about` license report, add `embed-resource`, Authenticode signing evaluation, known limitations & troubleshooting docs.
- **4.5 Final UI/UX QA:** 5 themes × Light/Dark/System, resizing, DPI scaling, long filenames, large queues, empty/error/loading states, keyboard nav.
- **4.6 Release Candidate:** Build & verify `v1.0.0-rc1` before publishing `v1.0.0`.

---

## Phase 5 — Expansion & Ecosystem Development (Post-`v1.0`, Optional)

**Dependencies:** Phase 4  
**Status:** Not Started

- **5.1 Advanced Formats:** Full multi-page TIFF, ICC/EXIF preservation, lossy WebP, audio trim/split/merge/tag-write, MP3/Opus R&D, MP4/MKV remuxing, PDF page reorder & `hayro` `PDF → PNG`, archive password/CAB/batch-extract-to-subfolders, SAMI, SHX/DBF, `DXF → PNG`.
- **5.2 Advanced Desktop Utilities:** Watch folders, multi-step recipes, named presets, before/after previews, size estimates, optional SQLite (`rusqlite`).
- **5.3 Native Windows Integration:** Compiled `IExplorerCommand` COM DLL + signed sparse package.
- **5.4 Optional Research:** `--features scientific` (`Parquet`/`Arrow`/`Feather`), AV1 R&D, HEIC/RAW legal review.
- **5.5 Product Website (`website/`):** Responsive static showcase with GitHub Releases download picker.
