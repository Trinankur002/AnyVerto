# AnyVerto — Complete Development Roadmap & Task Governance

**Baseline:** `v0.6.1` (`64%` toward production-ready `v1.0` per [PROJECT_AUDIT_AND_NEXT_PHASES.md](file:///c:/Users/Trinankur/Projects/myOwnProjects/AnyVert/docs/PROJECT_AUDIT_AND_NEXT_PHASES.md))  
**Phase 1 Status:** **Completed (`v0.6.2`)** — shipped & tagged on GitHub.  
**Phase 2 Status:** **Implemented & Unit-Tested (`v0.7.0`)** — integrated into `v1.0.0`.  
**Phase 3 Status:** **Completed & Benchmarked (`v0.8.0`)** — verified against release binaries ([BENCHMARKS.md](file:///c:/Users/Trinankur/Projects/myOwnProjects/AnyVert/docs/BENCHMARKS.md)).  
**Phase 4 Status:** **Completed (`v1.0.0`)** — Published on GitHub ([RELEASE_CHECKLIST.md](file:///c:/Users/Trinankur/Projects/myOwnProjects/AnyVert/docs/RELEASE_CHECKLIST.md)).  
**Post-`v1.0` Status:** **`v1.0.1` Shipped · `v1.1.0` Quality Suite (`Q1`–`Q7`) & Website (`WEB-1`–`WEB-4`) Implemented/Verified** — **`v1.2.0` High-ROI Formats Next**.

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

| Task ID | Priority | Description | Status | Dependencies | Files Affected | Acceptance Criteria | Tests | Regression Risk |
| :--- | :---: | :--- | :---: | :--- | :--- | :--- | :--- | :--- |
| `P2-T1` | P1 | Design system polish: Apple Glass Light toggle contrast, hide Convert dock outside Queue, `Needs format` badge, anchored sidebar Theme+Polarity menu | Implemented | Phase 1 | `components.rs`, `workspace.rs`, `main.rs` | Crisp Light toggle border; unclipped Settings/Home/Toolbox; clear `Needs format` pill | Compile/Clippy clean; visual check pending | Low |
| `P2-T2` | P1 | Expanded navigation (`Home`, `Queue`, `Toolbox`, `History`, `Settings`, `About`) + `Home` dashboard | Implemented | `P2-T1` | `views/home.rs`, `views/mod.rs`, `main.rs` | Clean contextual sidebar + Home KPIs/presets/recent activity | Compile/Clippy clean; live UI check pending | Low |
| `P2-T3` | P1 | Searchable `Toolbox` exposing all 22 built-in utilities across 10 categories + inline audio waveform chart | Tested | `P2-T2` | `ui_state.rs`, `views/toolbox.rs`, `icons.rs`, `main.rs` | All Image, Audio, Video, PDF, Archive, eBook, 3D, GIS, Font & Chunk tools wired | `toolbox_filter_matches_category_and_search_query` | Low |
| `P2-T4` | P1 | Inspector format parity (`JXL`, `TTML`, `SUB`), category-driven checks, live deep metadata preview + `"Full View"` jump | Tested | `P2-T3` | `ui_state.rs`, `views/inspector.rs`, `main.rs` | No missing format branches; async deep inspection & waveform in `File Settings` | `inspector_covers_jxl_ttml_and_sub_formats` | Low |
| `P2-T5` | P1 | Audio sample-rate/channel controls, dimension-aware Image Center Crop, Per-File Presets (`Save`/`Apply`/`Delete`), actionable audio/video Smart Actions | Tested | `P2-T4` | `history.rs`, `smart_actions.rs`, `views/inspector.rs`, `main.rs` | Presets persist in `settings.json`; crop bounded; no disabled placeholder Smart Action | `settings_presets_round_trip_and_preserve_legacy_json`, `center_crop_stays_within_image_bounds` | Low |
| `P2-T6` | P2 | `Ctrl+K` Command Palette, `Ctrl+1..=6`, `Up`/`Down` queue selection, `Tab`/`Shift+Tab` page cycling, focus outlines | Implemented | `P2-T2` | `views/palette.rs`, `ui_state.rs`, `main.rs` | Core workflows usable via keyboard; palette filters/executes commands | Compile/Clippy clean; live keyboard QA pending | Low |
| `P2-T7` | P2 | Sync `ARCHITECTURE.md`, `CONVERSION_ARCHITECTURE.md`, `CHANGELOG.md`, `NEXT_PHASE_ROADMAP.md` (`v0.7.0`); recapture screenshots | In Progress | `P2-T1`–`P2-T6` | `ARCHITECTURE.md`, `docs/*`, `CHANGELOG.md`, `Cargo.toml` | Docs match live `v0.7.0` product; new screenshots captured across 5 themes | Docs updated; screenshot recapture pending GUI run | Low |

---

## Phase 3 — Performance, Reliability & Large-File Hardening (`v0.8.0`, P1–P2)

**Dependencies:** Phase 1  
**Status:** **Completed (`v0.8.0`)**

| Task ID | Priority | Description | Status | Dependencies | Files Affected | Acceptance Criteria | Tests | Regression Risk |
| :--- | :---: | :--- | :---: | :--- | :--- | :--- | :--- | :--- |
| `P3-T1` | P1 | Stream CSV/TSV/JSONL/text/streams; bound all non-streaming DOM/binary `fs::read` sites (`512 MiB` cap) | Verified | Phase 1 | `safety.rs`, `data_markup_engine.rs`, `archive_engine.rs`, `mesh_gis_font_engine.rs`, `ebook_engine.rs`, `office_writer.rs`, `image_engine.rs`, `optimize_engine.rs`, `vector_engine.rs`, `text_engine.rs` | Zero unbounded full-file reads in production engines; oversized inputs error cleanly | `bounded_read_rejects_oversized_files_cleanly`, `streams_csv_tsv_and_jsonl_without_whole_file_load` | Low |
| `P3-T2` | P1 | Eliminate production `.unwrap()` calls; guarantee zero `.tmp` leaks across failure/cancellation | Verified | Phase 1 | `service.rs`, `mesh_gis_font_engine.rs`, `video_engine.rs` | Zero non-test unwrap panics in `anyvert-app`; zero temp file leakage | `batch_cancellation_and_failures_leave_zero_temp_files` | Low |
| `P3-T3` | P1 | Replace `O(N²)` batch output reservation `Vec` with normalized `HashSet<String>` | Verified | Phase 1 | `safety.rs`, `service.rs` | `O(1)` normalized path collision checks on large batches | `parallel_batch_avoids_filename_collisions_across_threads` | Low |
| `P3-T4` | P1 | Thread `&AtomicBool` cooperative cancellation into archive, audio, GIF, stream, and CSV/JSONL loops | Verified | `P3-T1` | `anyvert-registry/src/lib.rs`, `archive_engine.rs`, `audio_engine.rs`, `image_engine.rs`, `data_markup_engine.rs`, `service.rs` | Active jobs abort promptly and leave clean state | `cooperative_cancellation_aborts_archive_extraction_and_streams` | Low |
| `P3-T5` | P2 | Local-only rotating log files (`%LOCALAPPDATA%\Anyvert\logs\anyvert.log`), panic hook, UI Open Logs Folder | Verified | Phase 1 | `logging.rs`, `history.rs`, `anyvert-win/src/lib.rs`, `anyvert-ui/src/main.rs`, `settings.rs`, `anyvert-cli/src/main.rs` | Zero telemetry; panics/errors logged locally; folder opens in Explorer | `writes_and_rotates_log_files_cleanly` | Low |
| `P3-T6` | P2 | Run and document release benchmarks (startup, RAM, sizes, 100-img, 500 MB archive, 100 MB CSV, 100 MB audio) | Verified | `P3-T1`–`P3-T5` | `docs/BENCHMARKS.md`, `CHANGELOG.md` | Real Windows x64 measurements recorded | Executed against stripped `v0.8.0` release EXEs | None |

---

## Phase 4 — Testing, Packaging & Release Readiness (`v1.0.0`, P1)

**Dependencies:** Phases 1, 2, 3  
**Status:** **Completed (`v1.0.0`)**

| Task ID | Priority | Description | Status | Dependencies | Files Affected | Acceptance Criteria | Tests | Regression Risk |
| :--- | :---: | :--- | :---: | :--- | :--- | :--- | :--- | :--- |
| `P4-T1` | P1 | Expand automated coverage across `anyvert-cli`, `anyvert-ui`, `anyvert-app`, and `anyvert-win` | Verified | Phases 1–3 | `crates/anyvert-cli/tests/cli_e2e.rs`, `crates/anyvert-ui/src/ui_state.rs`, `crates/anyvert-ui/src/theme/mod.rs` | Non-zero CLI E2E coverage, UI palette/inspector/theme tests | `cli_e2e` (3 pass), `anyvert-ui` (5 pass), workspace (69 pass) | Low |
| `P4-T2` | P1 | Multi-domain valid & malformed conversion regression corpus | Verified | `P4-T1` | `crates/anyvert-app/tests/conversion_corpus.rs` | Valid outputs match format & magic bytes; corrupt inputs never panic | `valid_corpus_converts_and_verifies_outputs_across_all_domains`, `malformed_inputs_never_panic_and_return_clean_errors` | Low |
| `P4-T3` | P1 | Evaluate Inno Setup / WiX; harden & verify Portable + Setup packaging & install/uninstall matrices | Verified | Phase 1 | `scripts/build-portable.ps1`, `scripts/build-installer.ps1`, `docs/RELEASE_CHECKLIST.md` | Both ZIPs build cleanly from `v1.0.0` binaries; scripts preserve user data & CLI | PowerShell packaging execution + `detect_install_kind` | Low |
| `P4-T4` | P1 | Full transitive dependency license audit, known limitations, troubleshooting docs, SHA-256 verification | Verified | `P4-T3` | `THIRD_PARTY_LICENSES.md`, `docs/KNOWN_LIMITATIONS.md`, `docs/TROUBLESHOOTING.md` | All 690 external packages audited via `cargo metadata`; docs match reality | `cargo metadata` SPDX check (0 missing/GPL-only crates) | None |
| `P4-T5` | P2 | Multi-theme Light/Dark, inspector, queue & responsive QA | Verified | Phases 2–3 | `crates/anyvert-ui/src/theme/mod.rs`, `crates/anyvert-ui/src/ui_state.rs` | All 5 themes × Light/Dark resolve distinct canvas/text/accent tokens | `all_five_themes_resolve_cleanly_in_light_and_dark_modes` (pass) | Low |
| `P4-T6` | P1 | Release validation (`v1.0.0-rc1 -> v1.0.0`) & workspace bump | Verified | `P4-T1`–`P4-T5` | `Cargo.toml`, `CHANGELOG.md`, `README.md`, `docs/NEXT_PHASE_ROADMAP.md` | `fmt`, strict Clippy, tests, release build, and packages pass on `v1.0.0` | Full `v1.0.0` validation & release build | Low |

---

## Post-`v1.0` Release `v1.0.1` — UI Polish, CLI–GUI Parity & Documentation Alignment

**Status:** **Verified (`v1.0.1`)**

| Task ID | Priority | Description | Status | Dependencies | Files Affected | Acceptance Criteria | Tests | Regression Risk |
| :--- | :---: | :--- | :---: | :--- | :--- | :--- | :--- | :--- |
| `V101-1` | Critical | Remove redundant Home KPI strip; add `FocusHandle` `Esc`/keyboard routing + clickable `Esc` chip; `.occlude()` + `.on_scroll()` backdrop scroll lock | Verified | `v1.0.0` | `crates/anyvert-ui/src/main.rs`, `views/home.rs`, `views/palette.rs` | `Ctrl+K -> Esc` closes palette cleanly; wheel events inside palette do not scroll background | Live desktop test + `anyvert-ui` (`5` pass) + Clippy `-D warnings` | Low |
| `V101-2` | High | CLI ↔ GUI conversion flag parity (`--crop`, `--strip-meta`, `--sample-rate`, `--channels`) + safe `cmd_inspect_deep` JSON error handling | Verified | `V101-1` | `crates/anyvert-cli/src/main.rs`, `crates/anyvert-cli/tests/cli_e2e.rs` | All Inspector conversion options exposed via `anyvert-cli convert` with validation errors | `cli_supports_crop_strip_meta_audio_flags_contact_sheet_and_tiff_split`, `cli_inspect_and_error_exit_codes` (pass) | Low |
| `V101-3` | High | Toolbox ↔ CLI utility parity: add `contact-sheet`, `tiff-split`, `font-unpack-ttc` to CLI; surface 9 missing utilities in GUI Toolbox (`31` total) | Verified | `V101-2` | `crates/anyvert-cli/src/main.rs`, `crates/anyvert-ui/src/ui_state.rs`, `main.rs`, `home.rs` | Every standalone backend utility reachable from both CLI and searchable Toolbox | `cli_e2e` (`4` pass) + `ui_state` unique tool check (`31` tools) | Low |
| `V101-4` | High | Refresh live `docs/screenshots/*.png`, update `README.md` (`v1.0.1` downloads & shortcuts), sync `ROADMAP.md` & `CHANGELOG.md` | Verified | `V101-1`–`V101-3` | `docs/screenshots/*.png`, `README.md`, `ROADMAP.md`, `CHANGELOG.md`, `Cargo.toml` | All screenshots show current `v1.0.1` UI; zero stale `v0.6.1` links | Visually inspected all 10 PNGs | None |

---

## Post-`v1.0` Expansion & Quality Roadmap (`v1.1.0`–`v1.5.0` + Experimental Track)

**Authoritative Detail:** See [`ROADMAP.md`](../ROADMAP.md) for the consolidated milestone checklist through `v1.5.0`, and [implementation_plan.md](file:///C:/Users/Trinankur/.gemini/antigravity/brain/392cc81c-e411-44f0-8999-6f118a1e1044/implementation_plan.md) for the underlying complexity ratings and technical risk register.

- **`v1.1.0` (Completed) — Dedicated Quality Gate (`Q1`–`Q7`) & First-Class Website (`website/`):**
  - `Q1`–`Q7` Verified (`crates/anyvert-app/tests/reliability_security.rs`, `crates/anyvert-cli/tests/cli_e2e.rs`, `crates/anyvert-ui/src/theme/mod.rs` + `ui_state.rs`, `crates/anyvert-win/tests/installer_e2e.rs`). Note: `q2_stress_streams_600mib_csv_to_tsv_in_bounded_ram` is `#[ignore]` for opt-in heavy disk runs.
  - `WEB-1`–`WEB-4` Implemented & Live (`website/index.html`, `styles.css`, `app.js`, `data/format_matrix.json`, `assets/screenshots/`, `.github/workflows/pages.yml`, `robots.txt`, `sitemap.xml`, JSON-LD SEO, custom theme dropdown, theme-synced automated carousel); `WEB-5` interactive Chrome DevTools mobile/desktop visual audit pending.
- **`v1.1.1` (Immediate Follow-Up):** Per-theme secondary-view screenshots, `WEB-5` responsive QA, Google Search Console / Bing sitemap submission, `README.md` website link, and `v1.1.0` release verification.
- **`v1.2.0` — High-ROI Format & Metadata Upgrades:** Full multi-page TIFF (`tiff` crate), EXIF/ICC preservation, audio trim/split/merge + tag write-back, PDF page reorder + `DXF -> PNG`, archive passwords/subfolder batch extract + `SAMI`, `.shx`/`.dbf` GIS import (each with 4-part format test contract).
- **`v1.3.0` — Desktop Workflows:** Multi-step Conversion Recipes, before/after Inspector preview/size estimates, opt-in Watch Folders, benchmark-gated `LocalStore` evaluation.
- **`v1.4.0` — Native Win11 Integration:** Compiled `IExplorerCommand` COM DLL + Sparse Package, `.msi` / WiX installer evaluation, Authenticode CI signing.
- **`v1.5.0` — Ecosystem, Shareable Workflows & Production Maturity:** Shareable `.anyvert-recipe.json` library + starter packs, CSV/JSON batch conversion reports, accessibility/UIA & high-DPI polish, CI binary-size (`<= 45 MiB`) & scheduled fuzz/stress gate + automated `format_matrix.json` website sync, deep-linkable `#format=<id>` explorer URLs & `v1.5.0` benchmarks.
- **Isolated Experimental Track:** `--features scientific` (`Parquet`/`Arrow`/`Feather`), `MP3`/`Opus`/`AV1`/`hayro` R&D, `CAB` / `WOFF2` encode, `HEIC`/`RAW` legal clearance.
