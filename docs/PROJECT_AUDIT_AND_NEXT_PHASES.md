# AnyVerto — Complete Project Audit & Next-Phase Readiness Assessment

**Audit Date:** 2026-12-29  
**Baseline:** `HEAD` at `a2019fb` (`v0.6.1` reported in `CHANGELOG.md` / `anyvert.rc` / `about.rs`; `0.1.0` in all 7 `Cargo.toml` manifests)  
**Scope:** Read-only repository-wide audit across all 7 Rust crates, build/packaging scripts, CI workflow, documentation, tests, and rendered UI screenshots.  
**Policy Checked:** 100% self-contained offline processing (zero external CLI wrappers).

---

## 1. Executive Summary

AnyVerto is **significantly further along than a prototype** — its core conversion engine, safety primitives, capability graph, CLI, and multi-theme GPUI `0.3.0` desktop interface are clean, well-factored, and pass formatting, strict Clippy, and all 45 unit tests.

However, **AnyVerto is NOT yet a polished, production-ready v1.0 release candidate.** It sits in a **strong late-beta / feature-incomplete v0.6.x state** where backend capability outpaces UI integration, security hardening, version hygiene, and real-world QA:

- **What is genuinely strong:** 7-crate Rust workspace architecture, 10 built-in pure-Rust/statically-linked engines (96 formats, 657 directed conversion edges per `docs/FORMAT_COMPATIBILITY.md` / `README.md`), magic-byte detection, atomic staging writes, Zip-Slip guards, zero `TODO`/`FIXME` debt markers, clean `cargo fmt` + `clippy -D warnings`, and a surprisingly cohesive 5-theme design system (`Native Windows`, `Obsidian Dark`, `Material 3 You`, `Apple Glass`, `Minimalist`) with independent Light/Dark/System polarity.
- **Biggest gaps preventing release readiness:**
  1. **Security & Supply-Chain Gaps:** In-app CLI download (`download_cli_from_github` in `crates/anyvert-win/src/lib.rs`) and `Install-AnyVert.ps1` do **not** verify SHA-256 checksums against `SHA256SUMS.txt` (only checks `len >= 1024 && starts_with(b"MZ")`). Named pipe IPC uses a default DACL (`ptr::null()`). PowerShell/cmd strings interpolate paths directly. `LzmaReader::new_mem_limit(file, u32::MAX, None)` allows up to 4 GB decompression allocations.
  2. **Backend-to-UI Feature Skew:** Nearly every deep utility added in `v0.4.0`–`v0.5.0` (`inspect_pdf`, `inspect_image_metadata`, `inspect_audio`, `inspect_video_container`, `inspect_mesh`, `inspect_gis`, `inspect_font`, `inspect_epub`, `list_archive_entries`, `verify_archive_integrity`, `crop`, `create_contact_sheet`, `extract_audio_waveform`, `audio_sample_rate`, `audio_channels`, `unpack_ttc_faces`, `split_tiff_pages`) is **absent from `crates/anyvert-ui/`**. Even `Jxl`, `Ttml`, and `Sub` are missing from `views/inspector.rs` format match arms.
  3. **Zero Tests in 3 Crates + No E2E/UI/Installer Tests:** `anyvert-ui`, `anyvert-cli`, and `anyvert-win` have **0 tests**, and there are no fuzz/property tests, large-file benchmarks, or clean-install/upgrade/uninstall verification tests.
  4. **Version Drift & Packaging Rough Edges:** All 7 `Cargo.toml` files report `0.1.0`, `scripts/build-portable.ps1` and `scripts/build-installer.ps1` default to `0.6.0`, while `about.rs` / `anyvert.rc` / `CHANGELOG.md` report `0.6.1`. Packaging is PowerShell-inside-`.zip` with no code signing (triggers SmartScreen) and inconsistent uninstall behavior (deletes shared managed CLI; leaves user data behind on installed uninstall).
  5. **Reliability & Edge-Case Rough Edges:** `LocalStore::load_session` lacks UTF-8 BOM stripping; `LocalStore::load_from` silently swallows corrupt JSON; `record_history` rewrites the full `history.json` on every single file in a batch; `strip_metadata` runs post-commit in-place and ignores errors; cancellation is not checked inside long-running engine calls.

---

## 2. Actual Project Completion Percentage

**Estimated Overall Completion toward a Production-Ready v1.0 Desktop Release: `64%`**

### Transparent Weighted Methodology

Each domain is scored on **verified implementation + UI wiring + test coverage + production hardening** (not mere compilation or roadmap checkboxes).

| Domain | Weight | Score | Weighted | Basis |
| :--- | :---: | :---: | :---: | :--- |
| Core Safety, Models & Detection (`anyvert-core`, `anyvert-detect`, `anyvert-registry`) | 15% | 88% | 13.2% | Clean architecture, directed-edge contract test, magic-byte sniffing, atomic staging, reserved names. Minor gaps: `O(N²)` batch reservation, no zip-bomb/size guard. |
| Conversion Engines & Processing Backends (`anyvert-app`) | 20% | 76% | 15.2% | 10 real engines, 96 formats, 657 edges. Missing: lossy audio encoders (MP3/Opus/AAC), full multi-page TIFF, audio trim/merge/tag write, PDF page reorder/rasterize, video remux/transcode, SHX/DBF, CAB/password archives, ICC/EXIF preservation, streaming I/O for large files. |
| Desktop UI/UX & Multi-Theme Design System (`anyvert-ui`) | 20% | 68% | 13.6% | Strong 5-theme system + Light/Dark/System polarity, per-file inspector, floating dropdowns, sliders. Missing: Toolbox/Home/Automation/Presets/Queue separation, all deep inspectors, `JXL`/`TTML`/`SUB` inspector controls, audio resample/channel UI, crop/contact-sheet UI, inline previews, Apple Glass Light off-toggle contrast fix, bottom dock hiding on Settings/History/About. |
| CLI Parity & Automation (`anyvert-cli`) | 10% | 78% | 7.8% | Broad subcommand coverage (`matrix`, `inspect-deep`, `pdf-*`, `archive-*`, `convert`, `dedup`, `rename`, etc.). Zero automated CLI tests. |
| Windows Integration, IPC & Packaging (`anyvert-win`, `scripts/`, CI) | 10% | 55% | 5.5% | Single-instance pipe IPC & Reveal work; opt-in scripts exist; CI builds/checks/releases. Missing: SHA-256 verification on CLI download, pipe ACL hardening, single-instance lock with empty args, compiled `IExplorerCommand` COM DLL, native `.msi`/`.exe` installer, code signing, unified versioning. |
| Testing, QA & Performance Verification | 15% | 34% | 5.1% | 45 unit tests pass (all in 4 crates); 0 tests in `ui`/`cli`/`win`; no E2E, UI, fuzz, property, stress, or clean-install tests; no startup/memory/throughput benchmarks. |
| Documentation & Release Hygiene | 10% | 36% | 3.6% | Good README/CHANGELOG/coverage docs, but `ROADMAP.md`, `ARCHITECTURE.md`, `docs/CONVERSION_ARCHITECTURE.md`, `docs/screenshots/`, `Cargo.toml` versions, and build script default versions are out of sync. No structured logging/diagnostics or crash reporting guide. |
| **Total** | **100%** | — | **64.0%** | **Late-beta core; needs hardening, UI wiring, QA, and release engineering before v1.0.** |

---

## 3. Complete Feature Inventory & Status

Status definitions:
- `COMPLETE` — Fully implemented and verified against code + tests.
- `PARTIALLY COMPLETE` — Implemented and usable, but missing key functionality, UI wiring, or polish.
- `INCOMPLETE` — Started or stubbed, not finished.
- `NOT IMPLEMENTED` — Planned in docs/roadmap, absent from code.
- `NEEDS VERIFICATION` — Code exists, but not adequately tested in real-world scenarios.
- `BLOCKED` — Depends on external/legal/unresolved architectural R&D.

### 3.1 Core Infrastructure & Safety

| Feature | Status | Works Today | Missing / Limitations | Evidence |
| :--- | :---: | :--- | :--- | :--- |
| Workspace Architecture (7 crates) | `COMPLETE` | Clean layering (`core`, `detect`, `registry`, `app`, `win`, `cli`, `ui`). | Optional `anyvert-store` (SQLite) not yet added. | `Cargo.toml`, `crates/*` |
| Magic-byte Detection & Mismatch Warning | `COMPLETE` | Inspects content signatures for 96 formats incl. `.m4a`, `.xls` OLE2, fonts, GIS, archives. | 5 unit tests only; no fuzz corpus against malformed headers. | `crates/anyvert-detect/src/lib.rs` |
| Directed-Edge Capability Registry | `COMPLETE` | `EngineRegistry` with `OperationSemantic`, `ConversionFidelity`, contract test. | Verified via `every_declared_convert_edge_resolves_and_matrix_is_consistent`. | `crates/anyvert-registry/src/lib.rs` |
| Atomic Staging & Safe Writes | `COMPLETE` | `AtomicStage` (`NamedTempFile`), reserved Windows names, extended `\\?\` paths, source protection, 3 collision policies. | No disk-space preflight check; post-commit `strip_metadata` breaks atomicity (`service.rs:376-384`). | `crates/anyvert-core/src/safety.rs` |
| Parallel Batch Execution | `PARTIALLY COMPLETE` | Bounded 1–8 threads (`execute_batch_parallel`), collision-safe reservation, per-file options. | `O(N²)` `Mutex<Vec<PathBuf>>` reservation; cancellation only checked between jobs/before commit (not inside heavy engines). | `crates/anyvert-app/src/service.rs:150-390` |
| Local Persistence (Settings/History/Session) | `PARTIALLY COMPLETE` | Atomic JSON in `%LOCALAPPDATA%\Anyvert\`, UTF-8 BOM strip on settings/history. | `load_session` lacks BOM strip; parse errors silently wiped; `record_history` rewrites full `history.json` per file; `ThemePreset::default()` (`Obsidian`) mismatches `PersistedSettings::default()` (`NativeWindows`). | `crates/anyvert-app/src/history.rs` |
| Structured Logging & Diagnostics | `NOT IMPLEMENTED` | Errors returned via `AnyvertError` and UI toasts/history strings. | No `tracing`/`log` crate, no rotating diagnostic log file, no crash/panic report capture. | Workspace `Cargo.toml` |

### 3.2 Conversion Engines & File Utilities

| Feature / Domain | Status | Works Today | Missing / Limitations | Evidence |
| :--- | :---: | :--- | :--- | :--- |
| Raster Images & Vector (`rust-image`, `rust-vector-pdf`) | `PARTIALLY COMPLETE` | 17 inputs × 13 raster outputs; `SVG`/`SVGZ` → vector `PDF`; `JXL` read; `DXF` 2D → `SVG`/`PDF`; rotate/flip/resize/flatten; animated `GIF → GIF`; `crop` & `create_contact_sheet` helpers. | Lossy `WebP` encode absent; `AVIF`/`HEIC`/`RAW` absent; multi-page `TIFF` full iteration incomplete (`split_tiff_pages` helper only); ICC/EXIF preservation absent; `DXF → PNG` edge absent; `JXL` missing in UI Inspector; `crop`/`contact_sheet` not in UI. | `image_engine.rs`, `vector_engine.rs`, `views/inspector.rs:81` |
| Image Optimization & Privacy (`optimize_engine.rs`) | `COMPLETE` (CLI/Backend) / `PARTIALLY COMPLETE` (UI) | Lossless PNG (`oxipng`), magic-byte EXIF/XMP/TIFF stripping (`JPEG`/`PNG`/`WebP`/`TIFF`), `inspect_image_metadata`. | `inspect_image_metadata` not exposed in UI; batch `strip_metadata` runs post-commit & ignores errors; `fs::read` loads full file into RAM. | `optimize_engine.rs`, `service.rs:376` |
| Archives & Streams (`rust-archive`) | `PARTIALLY COMPLETE` | `ZIP`/`7Z`/`TAR`/`TAR.GZ`/`TAR.XZ` create/extract/repack/list/verify; `TAR.BZ2`/`RAR4`/`RAR5`/`CBR` read-only; `GZIP`/`XZ`/`LZMA`/`LZ4`/`Brotli` R/W; `ZSTD`/`BZ2` read; `CBZ`/`CBT → PDF`; `Images → CBZ`; binary split/rejoin; Zip-Slip guard. | `CAB` extract, password-protected archives, batch extract-to-subfolders absent; `LzmaReader` has `u32::MAX` (4 GB) mem limit; no zip-bomb ratio/byte cap; `list_archive_entries`/`verify_archive_integrity` not in UI. | `archive_engine.rs:437,538` |
| Audio (`rust-audio`) | `PARTIALLY COMPLETE` | Decode `MP3`/`WAV`/`FLAC`/`OGG`/`M4A`/`AIFF`/`CAF`/`ALAC` & `MP4`/`M4V`/`MOV`/`MKV`/`WebM` audio → 16/24-bit `WAV` or lossless `FLAC`; `lofty` tag inspect; linear resample, channel mixdown, waveform peaks. | Lossy encoding (`MP3`/`Opus`/`AAC`) absent; trim/split/merge absent; tag preservation on write absent; resample/channels/waveform/tag inspector **not wired into UI**. | `audio_engine.rs`, `views/inspector.rs` |
| Video Containers (`video_engine.rs`) | `PARTIALLY COMPLETE` | Container metadata inspection (`MP4`/`M4V`/`MOV` ISO BMFF + `MKV`/`WebM` EBML) & audio extraction via `rust-audio`. | No remuxing, frame/GIF preview export, or video transcoding (`AV1` R&D only); `inspect_video_container` not in UI; `media-hint` Smart Action is a disabled stub. | `video_engine.rs`, `smart_actions.rs:163` |
| Data, Markup & Spreadsheets (`rust-data-markup`) | `PARTIALLY COMPLETE` | RFC 4180 `CSV`/`TSV`, `JSON`/`JSONL`/`JSON5`/`TOML`/`YAML`/`XML`/`INI`/`MessagePack`/`CBOR`/`Base64`; `XLSX`/`XLS`/`ODS` multi-sheet read; `MD ↔ HTML ↔ TXT`; `encoding_rs` transcode. | Whole-file `fs::read` (memory risk for giant datasets); `Parquet`/`Arrow`/`Feather` absent (feature-gate deferred). | `data_markup_engine.rs` |
| Subtitles | `PARTIALLY COMPLETE` | `SRT`/`VTT`/`SBV`/`LRC`/`ASS`/`SSA`/`TTML`/`DFXP`/`SUB` interop with timestamp shift & FPS scaling. | `SAMI` absent; `Ttml` & `Sub` missing from UI Inspector `is_subtitle` match arm. | `data_markup_engine.rs`, `views/inspector.rs:102` |
| PDF & Office Writers (`pdf_engine.rs`, `pdf_merge.rs`, `office_writer.rs`) | `PARTIALLY COMPLETE` | `Images → PDF`, merge, split, rotate, inspect, text extract, strip metadata, JPEG image extract; `CSV`/`TSV`/`JSON → XLSX`; `MD`/`TXT → DOCX` & paginated Helvetica PDF. | PDF page reordering absent; `PDF → PNG` rasterization absent (`hayro` R&D); exact Office → PDF layout absent; `inspect_pdf`/text extract/rotate not in UI. | `pdf_engine.rs`, `office_writer.rs` |
| E-books & RTF (`rust-ebook-doc`) | `PARTIALLY COMPLETE` | `FB2 → TXT/MD/HTML/EPUB`, `MD/TXT/HTML → EPUB 3`, `RTF → TXT`, `inspect_epub` w/ DRM flag. | `inspect_epub` not in UI; no `MOBI`/`AZW3` (proprietary/DRM). | `ebook_engine.rs` |
| 3D Meshes, GIS & Fonts (`mesh_gis_font_engine.rs`) | `PARTIALLY COMPLETE` | `STL ↔ OBJ ↔ OFF ↔ PLY ↔ GLTF ↔ GLB ↔ 3MF`; `GeoJSON ↔ GPX ↔ KML ↔ KMZ` + read-only `SHP` (`.prj` check); `TTF`/`OTF ↔ WOFF 1.0` + `unpack_ttc_faces`; deep inspectors. | `SHX` index & `DBF` attribute import absent; `WOFF2` encode absent; parametric CAD (`STEP`/`IGES`/`DWG`) deferred; none of `inspect_mesh`/`inspect_gis`/`inspect_font`/`unpack_ttc_faces` are in UI. | `mesh_gis_font_engine.rs` |
| Duplicate Finder (`dedup.rs`) | `COMPLETE` | Size → 64 KiB SHA-256 → full SHA-256; safely unchecks extras; never deletes files. | Wired to Queue `Duplicates` button; tested against NIST vector. | `dedup.rs` |
| Sequential Rename & Undo (`rename.rs`) | `COMPLETE` | Two-phase Windows-safe temp swap + Undo. | UI offers fixed rename flow; customizable pattern/preview modal not yet built. | `rename.rs` |
| Deterministic Smart Actions | `PARTIALLY COMPLETE` | Rule-based actions (`WebP`, `oxipng`, strip meta, `Images → PDF`, `Merge PDF`, `Split PDF`, `Strip PDF meta`, `Extract Media`, `Merge CSV/Text`, `Create ZIP`). | `media-hint` is a disabled placeholder; no archive extract/verify or audio Smart Actions. | `smart_actions.rs` |

### 3.3 UI/UX, Windows Integration & Product Features

| Feature | Status | Works Today | Missing / Limitations | Evidence |
| :--- | :---: | :--- | :--- | :--- |
| Multi-Theme Design System (5 themes + Light/Dark/System) | `COMPLETE` (minor contrast fix needed) | Modular `theme/` with live switching, OS appearance tracking, 5-card Settings gallery. | `Apple Glass` Light off-state toggle contrast is too faint; `docs/screenshots/` outdated vs `HEAD`. | `crates/anyvert-ui/src/theme/*` |
| Navigation & Searchable Toolbox | `NOT IMPLEMENTED` | 4 pages: `Queue`, `History`, `Settings`, `About`. | `Home`, `Toolbox`, `Conversion`, `Queue`, `Automation`, favorites, recent tools, `Ctrl+K` command palette all absent. | `crates/anyvert-ui/src/main.rs:51` |
| Named Presets, Recipes, Previews & Watch Folders | `NOT IMPLEMENTED` | Per-file overrides persist in `session.json`. | No saved presets, multi-step recipes, before/after previews, estimated output size, or watch folders. | `ROADMAP.md` Phase 5 |
| SQLite Storage (`rusqlite`) | `NOT IMPLEMENTED` | Atomic JSON files capped at 500 history records. | No SQLite query/filter/search backend. | `history.rs` |
| Single-Instance Named-Pipe IPC & Reveal | `PARTIALLY COMPLETE` | Forwards file args via `\\.\pipe\Anyvert.SingleInstance.<user>`; `explorer.exe /select,`. | No mutex/single-instance enforcement when launched with empty args; default pipe DACL (`ptr::null()`). | `crates/anyvert-win/src/lib.rs:344-455` |
| Context Menu Registration | `NEEDS VERIFICATION` | Elevated UAC HKLM verb + opt-in `SendTo`/`LegacyRegistry` scripts. | Compiled `IExplorerCommand` COM DLL (`anyvert_shell_ext.dll`) + code signing **NOT IMPLEMENTED**. | `scripts/install-context-menu.ps1`, `lib.rs:48` |
| In-App CLI Install / Remove / PATH | `PARTIALLY COMPLETE` | Non-blocking download into `%LOCALAPPDATA%\Anyvert\bin\`, user `PATH` toggle, remove. | **No SHA-256 verification** of downloaded binary; full `fs::read` just to check `"MZ"` header; PowerShell string interpolation. | `crates/anyvert-win/src/lib.rs:183-245` |
| Portable & Setup Packaging + Uninstall | `PARTIALLY COMPLETE` | `build-portable.ps1` & `build-installer.ps1` + CI release upload of 3 unique assets + `SHA256SUMS.txt`. | Default `$Version = '0.6.0'`; no `.msi`/`.exe` installer; no code signing; `Install-AnyVert.ps1` lacks SHA-256 check; `uninstall.ps1` deletes shared CLI unconditionally while leaving user data behind. | `scripts/build-*.ps1`, `.github/workflows/ci-release.yml` |
| Marketing Website (`website/`) | `NOT IMPLEMENTED` | Not present in repo. | Entire Phase 7 website absent. | `git ls-files` |

---

## 4. UI/UX & Design System Audit

Evaluated directly against `crates/anyvert-ui/src/` and the rendered PNG screenshots in `docs/screenshots/`.

### 4.1 Strengths (Keep — Do Not Rewrite)
- The modular `crates/anyvert-ui/src/theme/` architecture (`tokens.rs` + 5 distinct language specs) is **excellent**: every theme genuinely changes typography (`Segoe UI Variable`, `Cascadia Mono`, `Georgia`), radii, borders, elevation, nav indicator, button bevel, toggle geometry, and slider rail.
- Clean zero-hardcoded-theme-color discipline outside `theme/`.
- Live OS polarity tracking (`observe_window_appearance`) and responsive Settings 5-card visual preview gallery.
- Honest `apple_glass.rs` architectural note documenting GPUI `0.3.0`'s lack of per-element `backdrop-filter`.

### 4.2 Glassmorphism Quality Assessment
- **Current rating:** **Good-to-very-good faux-liquid glass** (7.5/10 aesthetically, limited technically).
- **What works:** Five-tier material hierarchy (*Background*, *Secondary*, *Primary*, *Floating*, *Interactive*), floating sidebar/inspector panes, floating capsule bottom dock, directional inset specular rim highlights, and analytical ambient light pools look refined and cohesive in both Dark and Light modes.
- **Where it falls short of true Apple-quality glassmorphism:** Because GPUI `0.3.0` on Windows only provides window-level `WindowBackgroundAppearance::Blurred` and no per-element backdrop-filter sampling or refraction shader, scrolling queue cards beneath floating overlays do not optically blur/refract through the dock or dropdowns. Also, the **Light-mode off-state toggle switch** loses edge definition and looks washed out.

### 4.3 Screen-by-Screen Improvement List

| Screen / Component | Issue Identified | Severity | Priority | Evidence |
| :--- | :--- | :---: | :---: | :--- |
| **Apple Glass (Light) — Toggle Switch** | Off-state toggle knob (white) on pale translucent track lacks visible border contrast ("Strip EXIF / metadata"). | High | P1 | `docs/screenshots/apple-glass-light.png` |
| **Global Shell — Floating Bottom Dock** | Convert dock remains visible on `Settings`, `History`, and `About`, wasting height and overlapping/clipping the bottom setting description (`"Controls what happens..."`). | Medium | P1 | `docs/screenshots/apple-glass-settings.png` |
| **Queue Rows — Status Badge** | Rows with **no target format selected** (`sample.pdf → Select…`) still display a prominent `Ready` pill with an info icon, indistinguishable from valid queued conversions. | Medium | P1 | `apple-glass-dark.png`, `obsidian-dark.png`, `minimalist-light.png` |
| **Inspector Panel — Format Parity & Vertical Overflow** | `Jxl`, `Ttml`, `Sub` missing from Inspector format arms; `Queue & Batch` / `Batch Format` clipped at bottom edge at default window height requiring scroll; audio sample-rate/channels, crop, and contact sheet controls absent. | High | P1 | `views/inspector.rs:81-113`, `windows-dark.png`, `apple-glass-dark.png` |
| **Sidebar — Navigation & Theme Switcher** | Bottom-left theme pill (`Dark · click to cycle`) cycles silently on single click (accidental switch risk, poor discoverability). No `Toolbox`/Inspector view for deep file inspection. | Low | P2 | `docs/screenshots/*`, `main.rs:51` |
| **Queue Rows — Visual Richness** | No image thumbnail previews, no estimated output size before conversion, no drag-to-reorder. | Low | P3 | `views/workspace.rs` |
| **Accessibility & Keyboard Nav** | Shortcuts exist (`Ctrl+O`, `Ctrl+Shift+O`, `Ctrl+A`, `Ctrl+Enter`, `Delete`, `Esc`), but no full tab-focus ring traversal across all custom controls, no screen-reader / UI Automation labels, and no high-contrast Windows theme awareness. | Medium | P2 | `crates/anyvert-ui/src/` |
| **Docs Screenshots** | `apple-glass-settings.png` and sidebar subtitles show old copy (`"zero cloud sync"`, `"Local · Offline"`) removed in commit `a2019fb`. | Low | P3 | `docs/screenshots/apple-glass-settings.png` |

---

## 5. Technical Architecture Audit

| Area | Assessment | Key Findings |
| :--- | :--- | :--- |
| Module Organization | **Strong** | Clean 7-crate separation. `mesh_gis_font_engine.rs` (1,942 LOC), `data_markup_engine.rs` (1,918 LOC), `archive_engine.rs` (1,492 LOC), and `main.rs` (2,109 LOC) are getting large and could eventually be split by sub-domain (not urgent / no rewrite needed). |
| Error Handling | **Good** | Structured `thiserror` `AnyvertError`. However, `unwrap()` appears heavily in `service.rs` (59 occurrences — mostly tests/mutex locks), `mesh_gis_font_engine.rs` (47), `archive_engine.rs` (28), and `data_markup_engine.rs` (15). Production mutex locks and error paths should be audited to avoid panics. |
| Async & Concurrency | **Good (Minor Gaps)** | `std::thread::scope` worker pool avoids global runtime bloat; `install_cli` runs in a background thread polled via 120ms timer. However, `toggle_cli_in_path` and `remove_cli` execute PowerShell synchronously on the UI thread (brief freeze risk). |
| Memory Management | **Needs Attention** | 31 `fs::read()` sites (including production paths in `archive_engine.rs:348`, `data_markup_engine.rs:341,366,369`, `ebook_engine.rs:225`, `image_engine.rs:243`, `mesh_gis_font_engine.rs`, `optimize_engine.rs:27,82`, and `anyvert-win/src/lib.rs` CLI download check) load entire files into RAM with no size cap. `LzmaReader` allows `u32::MAX` (4 GB) memory limit. |
| File System Safety | **Strong (1 Fix Needed)** | `AtomicStage`, reserved-name sanitization, `\\?\` extended paths, and Zip-Slip checks are solid. Exception: `service.rs:376-384` runs `strip_image_metadata` in-place *after* `stage.commit` and ignores errors. |
| Windows API & IPC | **Needs Hardening** | `CreateNamedPipeW` passes `ptr::null()` security attributes (default DACL). `try_forward_to_running_instance` returns `false` when `paths.is_empty()` — allowing duplicate GUI windows that race on `session.json`/`settings.json`/`history.json`. |
| Supply Chain & Shell Invocation | **High Risk** | `download_cli_from_github` (`anyvert-win/src/lib.rs:183-245`) and `Install-AnyVert.ps1` download executables over HTTPS with **no SHA-256 verification** against `SHA256SUMS.txt` (and no Authenticode check). `install_context_menu_elevated`, `launch_uninstall`, `set_dir_in_user_path`, and `download_cli_from_github` build PowerShell/cmd strings with minimal quoting/escaping. |
| Configuration & State | **Fair** | `LocalStore` handles JSON atomically, but `load_session()` omits UTF-8 BOM stripping, corrupt JSON files are silently discarded, `record_history()` rewrites full `history.json` per item, and `ThemePreset::default()` (`Obsidian`) conflicts with `PersistedSettings::default()` (`NativeWindows`). |
| Logging & Diagnostics | **Missing** | No file-backed structured log or panic hook. Hard for users to report conversion failures. |
| Dependencies & Licensing | **Good** | Exact version pins (`=x.y.z`) in workspace `Cargo.toml`. `THIRD_PARTY_LICENSES.md` honestly notes `unrar` (RARLAB UnRAR license, read-only), though `embed-resource` is missing from the table and full transitive license inventory (`cargo-about`) hasn't been generated. |

---

## 6. Performance & Reliability Audit

### 6.1 Verified Commands & Exact Results

| Command | Exit Code | Result |
| :--- | :---: | :--- |
| `cargo fmt --all -- --check` | `0` | Clean — zero formatting diffs. |
| `cargo clippy --workspace --all-targets -- -D warnings` | `0` | Clean — zero warnings across all 7 crates and targets. |
| `cargo test --workspace` *(bare shell, no `dev-shell.ps1`)* | `1` | Failed: `linker link.exe not found` (MSVC environment not loaded by default). |
| `. .\scripts\dev-shell.ps1; cargo test --workspace` | `0` | **45 passed, 0 failed, 0 ignored** (compile: `1m 03s`; runtime: `0.14s`). Breakdown: `anyvert-app` **33**, `anyvert-core` **6**, `anyvert-detect` **5**, `anyvert-registry` **1**, `anyvert-cli` **0**, `anyvert-ui` **0**, `anyvert-win` **0**, doc-tests **0**. |

### 6.2 Performance & Reliability Risks
- **Unmeasured runtime metrics:** No automated benchmarks exist for cold startup time, idle RAM/CPU, release binary size, or throughput on large files (100 MB+ / 1 GB+ images, archives, JSON, or audio).
- **Large-file OOM / thrashing:** Whole-file `fs::read()` in multiple engines + `LzmaReader::new_mem_limit(..., u32::MAX, None)` + `download_cli_from_github` reading the full `.exe` into RAM just to check `b"MZ"`.
- **Batch scaling:** `reserved_outputs` linear scan is `O(N²)` and `LocalStore::record_history` writes full JSON on every completed file.
- **Cancellation responsiveness:** Mid-file cancellation is not cooperative inside heavy engines (`oxipng`, `.7z`, audio decode), leaving UI in "Cancelling…" until the current item finishes.
- **UI thread blocking:** `toggle_cli_in_path` and `remove_cli` invoke PowerShell synchronously on the main UI thread.

---

## 7. Conversion & Utility Coverage Gap Analysis

Compared against established web converters (CloudConvert/Convertio/Zamzar) and desktop tools (XnConvert, HandBrake, Subtitle Edit):

| Category | High-ROI Missing Capabilities (Recommend) | Low-ROI / Bloat / Deferred | Dependencies / License / Offline |
| :--- | :--- | :--- | :--- |
| **Images** | Full multi-page `TIFF` split/create (`tiff` crate); ICC/EXIF preservation; wire `JXL` + `crop` + `contact_sheet` to UI; lossy `WebP` evaluation. | `HEIC` (patent/legal risk); Camera `RAW` (`rawler` LGPL-2.1 needs review); `AVIF` (`rav1e` heavy binary/build). | Pure Rust (`tiff` MIT/Apache-2.0) — 100% offline. |
| **Audio** | Trim/split/merge; preserve tags on write (`lofty`); wire sample-rate/channels/waveform/tag inspector to UI; evaluate pure-Rust `MP3`/`Opus` encoders. | Pure-Rust `AAC` encoding (infeasible). | Pure Rust (`lofty` MIT/Apache-2.0; acoustic QA needed for lossy encoders). |
| **Video** | Wire `inspect_video_container` to UI; evaluate pure-Rust `MP4`/`MKV` remuxing (zero transcode) & `GIF`/frame preview extraction. | Full `H.264`/`H.265` transcoding (out of scope under zero-FFmpeg policy). | R&D (`rav1d`/`rav1e` if `AV1` pursued later). |
| **Archives** | Batch extract-to-subfolders; zip-bomb & bounded LZMA mem limits; wire `list_archive_entries`/`verify_archive_integrity` to UI; evaluate `CAB` & password-protected ZIP/7Z. | Obscure legacy compression formats. | Pure Rust (`zip` AES / `sevenz-rust2` / `cfb`). |
| **Documents & PDF** | PDF page reordering; wire `inspect_pdf`, text extract, rotate, and strip-meta tools to UI; evaluate `hayro` for `PDF → PNG`. | Pixel-perfect `DOCX`/`PPTX`/`XLSX → PDF` pagination (massive layout engine). | Pure Rust (`lopdf` MIT; `hayro` R&D). |
| **Data, Subtitles & Fonts** | Wire `Ttml`/`Sub` inspector controls; `SAMI` subtitles; streaming CSV/JSON/JSONL for large files; optional `--features scientific` for `Parquet`/`Arrow`. | `WOFF2` full glyph encoder. | Pure Rust; keep heavy scientific crates feature-gated. |
| **3D / GIS** | `DXF → PNG` edge; `SHX` + `DBF` attribute import; wire `inspect_mesh`/`inspect_gis`/`inspect_font`/`unpack_ttc_faces` to UI. | Parametric B-rep CAD (`STEP`/`IGES`/`DWG`), medical (`DICOM`/`NIfTI`). | Pure Rust; huge ROI gap is UI exposure, not missing exotic formats. |

---

## 8. Testing & Release Readiness

- **Unit Tests:** 45 passing across `core`, `detect`, `registry`, `app`. **0 tests** in `ui`, `cli`, and `win`.
- **Integration / E2E / UI Tests:** None. No automated test runs `anyvert-cli.exe` end-to-end or launches `anyvert-ui.exe` to smoke-test UI flows.
- **Security / Fuzz Tests:** No fuzzing or property tests for parsers/archives (`safe_join_entry`, `XML`, `DXF`, `SHP`, `3MF`, `TTF`, `LZMA`/`ZSTD`).
- **Windows Install / Upgrade / Uninstall:** Not verified via automated scripts. `uninstall.ps1` has inconsistent cleanup semantics (deletes shared CLI; retains `%LOCALAPPDATA%\Anyvert\` data).
- **Versioning & Signing:** **Blocking inconsistency** across `Cargo.toml` (`0.1.0`), build scripts (`0.6.0`), and `about.rs` / `anyvert.rc` / `CHANGELOG.md` (`0.6.1`). Release binaries are unsigned (Windows SmartScreen warning).
- **Release Docs:** `THIRD_PARTY_LICENSES.md` omits `embed-resource` and lacks transitive `cargo-about` output.

---

## 9. Technical Debt Register

| ID | Finding | Severity | Priority | Complexity | Dependencies | Recommended Resolution |
| :--- | :--- | :---: | :---: | :---: | :--- | :--- |
| TD-01 | CLI download lacks SHA-256 verification (`anyvert-win/src/lib.rs:183-245`, `scripts/build-installer.ps1`) | Critical | P0 | Small | None | Download & verify against `SHA256SUMS.txt` (or embedded release hash / Authenticode) before renaming `.part` to `.exe`; stream-read header instead of `fs::read`. |
| TD-02 | PowerShell/cmd string interpolation in `anyvert-win/src/lib.rs` & `uninstall.ps1` | High | P0 | Medium | None | Replace string-built scripts with properly escaped args, Windows registry APIs (`windows-sys`), or dedicated helper script avoiding `cmd.exe /C rmdir /s /q` injection edge cases. |
| TD-03 | `LzmaReader::new_mem_limit(file, u32::MAX, None)` + missing zip-bomb limits (`archive_engine.rs:538`) | High | P0 | Small | None | Cap LZMA dictionary memory (e.g., 128–256 MB) and enforce configurable max extracted bytes / file count / compression ratio. |
| TD-04 | Named pipe IPC uses default DACL (`ptr::null()`) & allows multiple GUI instances on empty args (`anyvert-win/src/lib.rs`) | High | P1 | Medium | None | Restrict pipe DACL to current user SID; add named Windows mutex so launching a second instance focuses existing window instead of racing on JSON files. |
| TD-05 | `strip_image_metadata` runs in-place post-commit & ignores errors (`service.rs:376-384`) | Medium | P1 | Small | None | Strip metadata on `stage.temp_path()` *before* `stage.commit()`; surface warnings/errors cleanly. |
| TD-06 | Version drift (`Cargo.toml` = `0.1.0`, `build-*.ps1` = `0.6.0`, `about.rs`/`anyvert.rc`/`CHANGELOG.md` = `0.6.1`) | Medium | P1 | Small | None | Move version to `[workspace.package].version`, read via `CARGO_PKG_VERSION` / `build.rs`, and default packaging scripts to read workspace version. |
| TD-07 | `LocalStore` bugs: `load_session` lacks BOM strip, silent corrupt JSON wipe, `record_history` rewrites full file per item, `ThemePreset::default()` mismatch (`history.rs`) | Medium | P1 | Small | None | Strip BOM in `load_session`; back up & toast on corrupt JSON; batch-flush history at end of batch; align `ThemePreset::default()` with `NativeWindows`. |
| TD-08 | `Jxl`, `Ttml`, `Sub` missing from Inspector format match arms (`views/inspector.rs:81-113`) | Medium | P1 | Small | None | Derive Inspector sections from `FormatCategory` / capability flags instead of hand-maintained format lists. |
| TD-09 | Zero tests in `anyvert-cli`, `anyvert-win`, `anyvert-ui` | High | P1 | Medium | None | Add CLI smoke/contract tests, `anyvert-win` unit tests (install kind, path helpers, pipe round-trip), and headless logic tests for UI state transitions. |
| TD-10 | All `v0.4`/`v0.5` deep inspectors & advanced audio/image tools unexposed in GUI | High | P1 | Large | Inspector/Toolbox UX | Add a `Toolbox` / `Inspector` drawer or view wiring PDF, image, audio, video, archive, EPUB, 3D, GIS, and font inspectors + audio/image controls. |
| TD-11 | Apple Glass Light off-state toggle contrast & floating bottom dock clipping `Settings` | Medium | P1 | Small | None | Darken/outline Apple Glass Light off-toggle track; hide/collapse Convert dock outside `Queue` (or add matching bottom padding). |
| TD-12 | Queue row `Ready` badge shown even when no target format is selected (`sample.pdf → Select…`) | Medium | P1 | Small | None | Show distinct muted `Needs format` state when `target_format.is_none()`. |
| TD-13 | Unbounded `fs::read()` across engines (31 call sites incl. production paths) | Medium | P2 | Large | None | Add file-size guardrails and migrate large-file formats (archives, CSV/JSONL, meshes) to streaming I/O. |
| TD-14 | `O(N²)` `reserved_outputs` scan & coarse mid-file cancellation (`service.rs`) | Low | P2 | Medium | None | Use normalized `HashSet<PathBuf>` for path reservations; thread `cancel_flag` into long-running engines (`oxipng`, audio, 7z). |
| TD-15 | Synchronous PowerShell calls on UI thread (`toggle_cli_in_path`, `remove_cli`) | Low | P2 | Small | None | Move to background threads like `install_cli`, or use direct Windows registry APIs. |
| TD-16 | No structured logging / diagnostic log file | Medium | P2 | Small | None | Add file-backed rotating log (`%LOCALAPPDATA%\Anyvert\logs\`) and panic hook for supportability. |
| TD-17 | `uninstall.ps1` deletes shared CLI unconditionally & leaves user data; no `.msi`/`.exe` or code signing | Medium | P2 | Medium | Signing cert | Ask/preserve shared CLI if desired; offer "keep or delete settings/history"; evaluate WiX/Inno Setup wrapper + code signing. |
| TD-18 | Large monolithic source files (`main.rs` 2,109 LOC, `mesh_gis_font_engine.rs` 1,942 LOC, `data_markup_engine.rs` 1,918 LOC) | Low | P3 | Medium | None | Split gradually only when editing those areas (no big-bang rewrite). |
| TD-19 | `THIRD_PARTY_LICENSES.md` omits `embed-resource` & lacks transitive inventory | Low | P3 | Small | None | Add `embed-resource`; generate full transitive report via `cargo-about` before v1.0. |
| TD-20 | Outdated documentation & screenshots (see §10) | Low | P3 | Small | None | Sync docs and recapture screenshots after UI polish fixes. |

---

## 10. Conflicting / Outdated Documentation Found

| Document | Current Claim | Actual Codebase State |
| :--- | :--- | :--- |
| `ROADMAP.md:64` | `- [ ] Appearance Polarity` (unchecked) | **Implemented** in `v0.6.0` (`theme/mod.rs`, `history.rs`, `views/settings.rs`). |
| `ARCHITECTURE.md:11-14` | `5 native engines`, `Obsidian dark desktop interface` | **10 native engines**, **5 themes** with Light/Dark/System polarity. |
| `docs/CONVERSION_ARCHITECTURE.md:29` | `GPUI 0.3.0 Obsidian dark desktop interface` | **5 themes** with Light/Dark/System polarity. |
| `crates/*/Cargo.toml` | `version = "0.1.0"` | App reports `0.6.1` (`about.rs`, `anyvert.rc`, `CHANGELOG.md`). |
| `scripts/build-portable.ps1` & `build-installer.ps1` | Default `$Version = '0.6.0'` | Current release version is `0.6.1`. |
| `docs/screenshots/apple-glass-settings.png` | Shows `"zero cloud sync"` subtitle | Removed in commit `a2019fb`. |
| `THIRD_PARTY_LICENSES.md` | Lists direct dependencies | Missing build-dep `embed-resource`. |

---

## 11. Concise Answers to Final Review Questions

1. **What is the actual state of AnyVerto today?**  
   A genuinely impressive, self-contained **late-beta (`~64%` v1.0 readiness)** Windows desktop file converter with 10 real native engines, 96 formats, a clean 7-crate Rust architecture, 45 passing unit tests, zero Clippy warnings, and a strong 5-theme GPUI UI — but with unhardened CLI download/IPC/archive paths, major UI wiring gaps for `v0.4`/`v0.5` features, version drift, zero tests in `ui`/`cli`/`win`, and unsigned PowerShell-zip packaging.
2. **What are the biggest remaining problems?**  
   (a) Unverified CLI downloads & unhardened PowerShell/cmd/IPC/LZMA paths; (b) `v0.4`/`v0.5` deep inspectors & advanced controls exist in backend/CLI but are invisible in the GUI; (c) zero automated tests in `anyvert-ui`, `anyvert-cli`, and `anyvert-win` plus zero E2E/installer QA; (d) version drift & unsigned packaging.
3. **What is already good enough and should not be unnecessarily rewritten?**  
   The 7-crate workspace layout, `anyvert-core` safety model (`AtomicStage`, reserved names, `\\?\`), `anyvert-detect` magic-byte engine, `anyvert-registry` directed-edge contract, the 10 built-in native engines, and the modular 5-theme `crates/anyvert-ui/src/theme/` design system.
4. **What must be addressed before the next release?**  
   P0 items: SHA-256 verification for CLI downloads, PowerShell/cmd escaping & pipe hardening, LZMA/zip-bomb memory limits. P1 items: `strip_metadata` before commit, single-instance mutex, version unification, `LocalStore` fixes, `JXL`/`TTML`/`SUB` Inspector fix, Apple Glass Light off-toggle contrast, hiding Convert dock outside `Queue`, `Needs format` row badge, and baseline `cli`/`win` tests.
5. **What should we work on next, and in what order?**  
   See [NEXT_PHASE_ROADMAP.md](file:///c:/Users/Trinankur/Projects/myOwnProjects/AnyVert/docs/NEXT_PHASE_ROADMAP.md): Phase 1 (Security, Stability & Versioning) → Phase 2 (UI Polish & Feature Wiring) → Phase 3 (Reliability & Large-File Hardening) → Phase 4 (Testing, Packaging & Release v1.0) → Phase 5 (Optional Expansions & Marketing Website).
6. **What is the realistic path toward a polished, production-ready AnyVerto?**  
   Focus strictly on **hardening what already exists and surfacing the 10 native engines in the UI** rather than chasing exotic new formats (AVIF/HEIC/RAW/CAD/video transcoding). With focused execution across Phases 1–4, AnyVerto can reach a trustworthy, polished `v1.0` release on its existing architecture without any rewrite.
