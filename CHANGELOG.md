# Changelog

All notable changes to AnyVerto will be documented in this file.

## [1.1.2] - 2026-12-30 (Windows Distribution, Inno Setup Installer, Zero-Console & Explorer Hardening)

### Added
- **Professional Inno Setup 6 Windows Installer (`packaging/inno/AnyVerto.iss`, `scripts/build-installer.ps1`)**: Replaced the PowerShell-in-ZIP setup bundle with a native per-user Windows installer (`AnyVerto-Setup-v1.1.2-win64.exe`, `PrivilegesRequired=lowest`, zero Admin/UAC required). Features Start Menu & optional Desktop shortcuts, optional per-user Explorer `"Convert to..."` integration, optional GitHub Releases CLI download verified natively via Inno Setup `GetSHA256OfFile` + optional user `PATH` entry (`ChangesEnvironment=yes`), graceful upgrade/cleanup of legacy `AnyVert` installations, and clean `unins000.exe` uninstallation preserving user data and shared CLI by default with optional explicit complete cleanup.
- **Native Win32 Registry, PATH & BCrypt SHA-256 (`crates/anyvert-win/src/lib.rs`)**: Replaced PowerShell subprocesses for user `PATH` inspection/updates (`REG_EXPAND_SZ` preserved + `WM_SETTINGCHANGE` broadcast), Explorer context-menu registration/status/removal (`HKCU\Software\Classes\*\shell\AnyVertoConvert` + `SHChangeNotify`), and CLI SHA-256 digest verification (`BCrypt`).
- **CLI `--version` / `-V` & Outdated Version Detection (`crates/anyvert-cli`, `anyvert-win`, `settings.rs`)**: Added `-V` / `--version` / `version` to `anyverto-cli.exe`; Settings now detects installed CLI versions, flags mismatches against the running GUI version, and provides one-click **Update CLI**.
- **CI Release Pipeline Verification (`.github/workflows/ci-release.yml`)**: Installs Inno Setup 6, compiles `AnyVerto-Setup-v{VERSION}-win64.exe`, verifies PE subsystems (`anyverto-ui.exe` = GUI `2`, `anyverto-cli.exe` = CONSOLE `3`), binary size budget (`<= 45 MiB`), CLI `--version`, portable ZIP structure, and generates `SHA256SUMS.txt` across the exact 4 release assets.

### Fixed
- **Eliminated Unwanted Console & PowerShell Windows (`anyvert-ui`, `anyvert-win`)**: Configured `anyverto-ui.exe` with `#![cfg_attr(windows, windows_subsystem = "windows")]` (while keeping `anyverto-cli.exe` as a console app); centralized child process spawning through `hidden_command` (`CREATE_NO_WINDOW = 0x0800_0000`) and `run_hidden_powershell` with stderr capture; replaced elevated HKLM PowerShell launchers with silent self-elevation (`ShellExecuteW("runas", ..., SW_HIDE)` invoking `--elevated-register-menu` / `--elevated-unregister-menu`).
- **Explorer Multi-File Cold-Start Race & Per-User Integration (`anyvert-win`, `anyvert-ui`)**: Fixed secondary Explorer-spawned processes silently dropping files when the primary instance had not yet bound its named pipe (added `WaitNamedPipeW` + `try_forward_to_running_instance_with_retry` and raised IPC cap to `4 MiB`); defaulted Explorer integration to zero-Admin per-user `HKCU` (`MultiSelectModel=Player`, quoted `"<exe>",0` icon, legacy `AnyvertConvert` cleanup); normalized case-insensitive queue deduplication and activated the window on Explorer import.
- **Portable / Installed Coexistence & Safe Uninstall (`anyvert-app`, `anyvert-win`)**: Keyed single-instance mutex and named pipe by executable path hash so Portable and Installed editions run side-by-side; isolated Portable settings/history/session under `%LOCALAPPDATA%\Anyvert\portable\` (one-time copy of `settings.json` for backward compatibility) while keeping logs under `%LOCALAPPDATA%\Anyvert\logs\`; fixed Portable removal so it never wipes Installed user data or shared `bin\anyverto-cli.exe`.
- **Atomic CLI Updates & Download Error Reporting (`anyvert-win`)**: Added RAII `.part` cleanup guard, stderr capture for actionable network/HTTP error messages, strict `AnyVerto-CLI-v{VERSION}-win64.exe` checksum matching, and backup-swap `atomic_replace_file` so failed updates never corrupt an existing working CLI.

## [1.1.1] - 2026-12-30 (Audit Remediation, AnyVerto Rebrand & Toolbox Search)

### Fixed
- **Inline Text Input Focus, Key Fallback & Caret (`anyvert-ui`)**: Switched `#anyvert-root` to `.capture_key_down` with `cx.stop_propagation()` for handled keys; added `extract_typed_text` fallback (`space` / single printable `key` when Windows `key_char` is `None`); added `Ctrl+V` paste and `Ctrl+Backspace` clear; focused `this.focus_handle` on mouse-down inside `tb-search-box`, `tb-search-clear`, and `insp-preset-name`; added `on_mouse_down_out` blur and a crisp `1.5px` accent caret across Toolbox search, Command Palette, and Inspector preset input.
- **Multi-Page TIFF Splitting (`image_engine.rs`)**: Replaced single-frame `image::codecs::tiff::TiffDecoder` read in `split_tiff_pages` with `tiff::decoder::Decoder` IFD iteration so multi-page `.tiff` files export every page atomically with collision-safe naming (and added a 3-page TIFF regression test).
- **Image Crop-Before-Resize Order (`image_engine.rs`)**: Ordered pixel transforms as `crop` (in source coordinates) → `resize` → `rotate`/`flip` so crop rectangles match source image dimensions while preserving resize-then-rotate semantics.
- **glTF/GLB & Mesh Parser Crash/OOM Guards (`mesh_gis_font_engine.rs`)**: Replaced unchecked `accessors[...]`/`views[...]` indexing in `extract_gltf_mesh` with bounds-checked `.get(...)` errors, and capped `Vec::with_capacity` allocations against actual buffer/line lengths across `parse_gltf_json`/`parse_glb`, `parse_off`, `parse_ply`, and `unpack_ttc_faces`.
- **Two-Phase Rename Rollback & Case-Insensitive Collisions (`rename.rs`)**: Extended Phase 2 failure rollback to restore remaining staged `.tmp` files and already-moved items (zero `.tmp` orphans); added monotonic `AtomicU64` sequence to temp filenames; switched on-disk collision check to `normalize_path_key`.
- **Archive & Stream Hardening (`archive_engine.rs`)**: Blocked NTFS Alternate Data Stream (`:`) and null bytes in `safe_join_entry`; applied `ExtractionGuard` zip-bomb limits to `verify_archive_integrity` and `extract_container_media`; replaced `.expect()` panic in `split_file_chunks` with proper `Result` error propagation; streamed `stream -> stream` conversions directly instead of buffering up to 1 GiB in RAM; applied `to_extended_length_path` consistently across extractors including RAR.
- **PDF Bounded Loads & Safe Image Extraction (`pdf_engine.rs`)**: Routed `lopdf` loads through `read_file_bounded` (`512 MiB` ceiling) + `Document::load_mem`; rejected encrypted PDFs cleanly during merge/split/rotate/text-extract/strip; updated `extract_pdf_images` to use `AtomicStage`, `sanitize_filename_stem`, and collision-safe non-overwriting output paths.
- **Audio PCM Buffer Cap (`audio_engine.rs`)**: Bounded decoded PCM buffers to `512 MiB` and validated non-zero channels/sample rate before encoding WAV/FLAC.
- **XLSX Number & PDF Wrapping Guards (`office_writer.rs`)**: Guarded `write_xlsx_rows` against non-finite floats (`NaN`/`inf`) and leading-zero string IDs (e.g., `"00501"`); fixed `wrap_text` to count Unicode chars and wrap words longer than line width.
- **CLI `chunk-split --size-mb` & Error Hygiene (`anyvert-cli`)**: Implemented `--size-mb` parsing and unknown `--*` flag rejection in `cmd_chunk_split` (plus `--size` validation); removed dead closure stub in `cmd_inspect_deep`; replaced `.unwrap()` in `cmd_archive_verify`.
- **UI Responsiveness, Safety & Persistence (`anyvert-ui`)**: Moved spreadsheet worksheet discovery (`list_spreadsheet_sheets`) and all heavy Smart Actions (`images-to-pdf`, `png-optimize`, `img-strip-meta`, `pdf-merge`, `pdf-strip-meta`, `pdf-split`, `office-extract-media`, `merge-csv`, `merge-text`, `zip-selected`) off the UI thread; added `AtomicStage` and collision-safe naming to Toolbox outputs (`archive-create`, `cbz-create`, `pdf-merge`, `data-merge-csv`, `data-merge-text`, `file-rejoin-chunks`); added `KMZ` support to Toolbox `archive-extract`; freed `deep_inspect_cache`/`deep_inspect_pending` on row removal/clear; persisted session on import/format/copy; guarded `Tab` shortcut while typing in inline inputs.
- **Website & Branding Accuracy (`website/`, `docs/`, `packaging/`, engines)**: Removed literal markdown backticks in `website/index.html`; fixed `<noscript>` format list to match real pure-Rust engines (removed unsupported `AVIF`, `Opus`, `AVI`, `WOFF2`); added Left/Right keyboard navigation to carousel; updated stale fallback tag `v1.0.0 -> v1.1.0`; rewrote `docs/DESIGN_SYSTEM.md` for the 5-theme modular design system; synced version/branding strings across `KNOWN_LIMITATIONS.md`, `TROUBLESHOOTING.md`, `RELEASE_CHECKLIST.md`, `CONVERSION_ARCHITECTURE.md`, `AppxManifest.xml`, `anyvert.rc`, `data_markup_engine.rs`, `ebook_engine.rs`, and sequential rename prefix (`"anyverto"`).
- **Website Responsive CSS & Live Site Link (`website/styles.css`, `README.md`)**: Fixed mobile/tablet header wrapping (`@media (max-width: 960px)`), left-edge clipping of `#theme-menu` dropdown at narrow widths (`<= 520px`), flexbox horizontal overflow in `.checksum-box`, `minmax(min(..., 100%), 1fr)` grid tracks, mobile search/CTA/carousel-arrow sizing, and linked the live GitHub Pages site from `README.md`.

### Added
- **Weekly Stress & Security Audit CI (`.github/workflows/nightly-stress-audit.yml`, `deny.toml`)**: Scheduled Monday 04:00 UTC + `workflow_dispatch` workflow running the ignored `600 MiB` streaming CSV release stress test (`q2_stress_streams_600mib_csv_to_tsv_in_bounded_ram`), `cargo-audit --deny warnings`, and `cargo-deny check advisories licenses bans sources` against a `deny.toml` allowlist matching `THIRD_PARTY_LICENSES.md` (`690` external crates).
- **Upgraded Toolbox Search (`ui_state.rs`, `views/toolbox.rs`, `main.rs`)**: Added synonym `keywords` across all 31 tools; switched `filter_toolbox_tools` to automatic **cross-category** multi-token AND matching with dot-normalized extensions (`.tiff` ↔ `tiff`) and relevance ranking; auto-synced highlighted card and right-hand runner panel to the top match; added live result count, `Ctrl+F` focus shortcut, `Up`/`Down`/`Enter`/two-stage `Esc` keyboard navigation, compact `×` clear button, and empty-state recovery (`Clear search` + `Open Queue & Converter` on conversion-intent queries).

## [1.1.0] - 2026-12-29 (Quality Gate `Q1`–`Q7` & Official Product Website)

### Added
- **Dedicated Reliability & Security Suite (`Q1`–`Q7`)**:
  - `crates/anyvert-app/tests/reliability_security.rs`: Crash recovery (`AtomicStage` drop cleanup, truncated/BOM `settings.json`/`history.json`/`session.json` backup, interrupted sequential rename rollback, mid-batch parallel cancellation), `> 512 MiB` bounded read rejection + `1,000`-item `HashSet` collision stress (`+ #[ignore]` `600 MiB` CSV stream stress), `1,200`-iteration deterministic mutator fuzzing across parsers/codecs, and `ZIP`/`TAR`/`7Z` Zip-Slip + 260+ char Windows long-path extraction checks.
  - `crates/anyvert-ui/src/theme/mod.rs` & `ui_state.rs`: Multi-theme WCAG AA contrast (`>= 4.5`) and `FileFormat::ALL` capability invariants (`Q5`).
  - `crates/anyvert-cli/tests/cli_e2e.rs`: Automated CLI ↔ GUI Toolbox/Inspector parity guard (`Q6`).
  - `crates/anyvert-win/tests/installer_e2e.rs`: PowerShell AST parser validation across all packaging/context-menu scripts, Portable vs Installed marker coexistence, PE header & SHA-256 tamper verification (`Q7`).
- **Official Product Showcase & Live Download Portal (`website/`)**:
  - Zero-dependency static site (`website/index.html`, `styles.css`, `app.js`, `data/format_matrix.json`, `assets/screenshots/`) mirroring all 5 AnyVerto design languages × Light/Dark polarity, interactive screenshot switcher, searchable 96-format explorer, verified benchmark metrics, live GitHub Releases API download picker with `SHA256SUMS.txt` copy helper, and `.github/workflows/pages.yml` GitHub Pages deployment workflow.

### Fixed
- **Font Parser Fuzz Guard (`mesh_gis_font_engine.rs`)**: Pre-validated SFNT directory offset/length bounds before `ttf_parser::Face::parse` (plus `catch_unwind` guard) so malformed fonts never trigger integer-overflow assertions in `ttf-parser`.
- **Two-Phase Rename Rollback (`rename.rs`)**: Added Phase 1 failure rollback so missing/locked files restore already-staged items cleanly with zero `.anyvert-ren-*.tmp` leftovers.
- **Extended-Length Path Slash Normalization & Archive Creation (`safety.rs`, `archive_engine.rs`)**: Normalized `/` -> `\` when prepending `\\?\` and routed `create_dir_all`/`File::create` in `ZIP`/`TAR`/`7Z` extractors through `to_extended_length_path` for >= 260-char Windows nested paths; collapsed `..` runs cleanly after trailing-dot trimming in `sanitize_filename_stem`.

## [1.0.1] - 2026-12-29 (UI Polish & CLI–GUI Parity)

### Fixed
- **Command Palette Scroll & Escape Focus (`anyvert-ui`)**: Attached a root `FocusHandle` (`.track_focus(&self.focus_handle)`) in `main.rs` so `Esc`, `Ctrl+K`, arrow keys, and palette typing respond reliably whether opened via keyboard or mouse; added `.occlude()` and `.on_scroll()` isolation on `palette-backdrop` so scrolling the Command Palette no longer scrolls background views; made the palette `Esc` badge clickable.
- **Home Dashboard Cleanup (`home.rs`)**: Removed the redundant top 3 KPI summary cards (`Built-in Coverage`, `Current Queue`, `Local History`) and dynamically synced the Toolbox link count.

### Added
- **Full CLI ↔ GUI Conversion & Utility Parity (`anyvert-cli`, `anyvert-ui`)**:
  - Added `--crop <x,y,w,h>`, `--strip-meta`, `--sample-rate <hz>`, and `--channels <1|2|mono|stereo>` flags to `anyvert-cli convert`.
  - Added `contact-sheet`, `tiff-split`, and `font-unpack-ttc` subcommands to `anyvert-cli`; replaced `.unwrap()` calls in deep JSON inspection with safe fallbacks.
  - Surfaced `img-merge-pdf`, `pdf-merge`, `pdf-strip-meta`, `office-extract-media`, `archive-create`, `cbz-create`, `data-merge-csv`, `data-merge-text`, and `file-dedup` directly in the searchable GUI **Toolbox** (`31` total tools).

## [1.0.0] - 2026-12-29 (Phase 4 — Production Release Hardening)

### Added
- **CLI & Multi-Domain Conversion Corpus Tests**: Added `crates/anyvert-cli/tests/cli_e2e.rs` (testing compiled `anyvert-cli` binary workflows & exit codes end-to-end) and `crates/anyvert-app/tests/conversion_corpus.rs` (valid & intentionally malformed inputs across Images, Audio, Video container inspection, PDF, Archives, Structured Data, eBooks, 3D Meshes, GIS, Fonts, and Subtitles).
- **UI View-Model & Multi-Theme Polarity Tests**: Added Light/Dark polarity resolution and palette contrast tests across all 5 design languages in `theme::tests` plus Command Palette & deep-inspector category tests in `ui_state::tests`.
- **Production Documentation & Compliance**:
  - Updated [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md) with `embed-resource` and full 690-package transitive SPDX audit from `cargo metadata`.
  - Published [`docs/KNOWN_LIMITATIONS.md`](docs/KNOWN_LIMITATIONS.md), [`docs/TROUBLESHOOTING.md`](docs/TROUBLESHOOTING.md), and [`docs/RELEASE_CHECKLIST.md`](docs/RELEASE_CHECKLIST.md).

### Verified
- Full workspace formatting (`cargo fmt --all -- --check`), strict Clippy (`-D warnings`), workspace unit/E2E/corpus test suites, release build (`v1.0.0`), Portable & Setup ZIP packaging, and `SHA256SUMS.txt` checksum verification.

## [0.8.0] - 2026-12-29 (Phase 3 — Performance, Reliability & Large-File Hardening)

### Added
- **Streaming Large-Dataset & Compression Pipelines**: Added bounded-RAM `BufReader`/`BufWriter` streaming for `CSV <-> TSV`, `CSV/TSV -> JSONL`, two-pass `JSONL -> CSV/TSV`, `JSONL` normalization, text merging, and 64 KiB chunked single-stream compression (`Gzip`, `XZ`, `LZMA`, `LZ4`, `Brotli`).
- **Bounded In-Memory Guardrails (`anyvert-core`)**: Added `read_file_bounded` and `read_to_string_bounded` (`DEFAULT_MAX_MEMORY_FILE_BYTES = 512 MiB`) across all non-streaming DOM, 3D mesh, GIS, Font, eBook, SVG/SVGZ, Office, and structured-data loaders to surface clear size-limit errors instead of OOM panics.
- **Cooperative Mid-Operation Cancellation**: Added `ConversionEngine::execute_to_stage_cancellable` across `PureArchiveEngine` (ZIP, 7z, RAR, TAR/Gzip/XZ/Bz2 loops + stream copy), `NativeAudioEngine` (Symphonia packet decode loop), `RasterImageEngine` (GIF frame loop + transforms), and streaming `DataMarkupEngine`.
- **Zero-Telemetry Rotating Diagnostics & Panic Hook**: Added `crates/anyvert-app/src/logging.rs` writing rotating logs (`2 MiB` × 3 backups) under `%LOCALAPPDATA%\Anyvert\logs\anyvert.log`, installed panic hooks in `anyvert-ui` and `anyvert-cli`, added Settings → **Open Logs Folder**, and added a `Ctrl+K` palette action.
- **Benchmark Suite Documentation**: Recorded real Windows x64 release measurements (`anyvert-ui.exe` 36.42 MiB / 360 ms startup / 90 MiB idle RAM; 100 PNG->WebP in 411 ms; 112 MiB CSV->TSV in 1.33 s; 100 MiB WAV->FLAC in 857 ms; 500 MiB guarded ZIP extract in 529 ms) in [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md).

### Fixed
- **Batch Reservation Scaling (`service.rs`, `safety.rs`)**: Replaced `O(N²)` `Vec<PathBuf>` batch output reservation with canonical normalized `HashSet<String>` (`plan_output_path_set`).
- **Production `.unwrap()` Removal**: Eliminated all 32 slice `try_into().unwrap()` calls across binary parsers (`mesh_gis_font_engine.rs`, `video_engine.rs`) and replaced all 9 `Mutex::lock().unwrap()` calls in `service.rs` with poison-safe handling.

## [0.7.0] - 2026-12-29 (Phase 2 — Product UI/UX & Backend Feature Integration)

### Added
- **Expanded Navigation (`Home` & `Toolbox`)**: Added a **Home** overview dashboard (KPIs, featured utilities, saved presets, recent activity) and a **Toolbox** page (`Ctrl+1..=6` shortcuts) organizing **22 built-in utilities & deep inspectors** across 10 searchable categories (*Images, Audio, Video, Documents, Archives, eBooks, 3D, GIS, Fonts, File Utilities*).
- **`Ctrl+K` Command Palette & Keyboard Traversal**: Added a floating quick-action palette to jump between pages, launch any Toolbox tool, run queue actions, save presets, and switch themes/color modes; added `Up`/`Down` queue selection navigation and `Tab`/`Shift+Tab` page cycling.
- **Deep Metadata & Waveform Integration in Inspector**: Focused files asynchronously inspect metadata in `File Settings` (image dimensions/EXIF, audio codec + inline visual **waveform bar strip**, video container boxes, PDF pages/encryption, archive entry counts, EPUB DRM/chapters, 3D bounds, GIS CRS/bounds, font glyphs) with one-click jump to **Full View** in Toolbox.
- **Audio & Image Conversion Controls + Per-File Presets**: Exposed **Audio Sample Rate** (`48/44.1/32/22/16 kHz`), **Audio Channels** (`Mono`/`Stereo`), and dimension-aware **Image Center Crop** (`1:1`, `16:9`, `4:3`, `50%`) in `File Settings`, plus named **Conversion Presets** (`Save`, `Apply`, `Delete`) persisted in `settings.json`.
- **Anchored Sidebar Theme & Polarity Switcher**: Clicking the bottom-left theme pill now opens a floating menu to pick any of the 5 design languages or Light/Dark/System color mode directly.

### Fixed
- **Inspector Format Parity (`ui_state.rs`)**: Fixed missing `JXL`, `TTML`, and MicroDVD `.sub` format support by deriving image, crop, audio, and subtitle sections from category/capability helpers.
- **UI Polish & Contrast**: Improved **Apple Glass Light** off-state toggle contrast with crisp track borders; hid the bottom Convert dock outside `Queue` (unless a batch is running) to prevent Settings clipping; added distinct **`Needs format`** status badges when a row has no target format selected; replaced the disabled `media-hint` Smart Action stub with actionable `Audio → Lossless FLAC` and `Extract Audio → WAV` actions.

## [0.6.2] - 2026-12-29 (Phase 1 — Security, Stability & Version Hygiene)

### Security
- **CLI Download SHA-256 Verification (`anyvert-win`, `build-installer.ps1`)**: Both in-app `Install CLI` and `Install-AnyVert.ps1` now download `SHA256SUMS.txt` and verify the downloaded executable's SHA-256 digest before moving `.part` into place, rejecting missing, corrupted, or mismatched files. PE header validation now reads only the first 2 bytes instead of loading the entire binary into RAM.
- **Hardened Named-Pipe IPC & Single-Instance Mutex (`anyvert-win`, `anyvert-ui`)**: Added a protected current-user-only DACL (`D:P(A;;GA;;;<USER_SID>)(A;;GA;;;SY)(A;;GA;;;BA)`) plus `PIPE_REJECT_REMOTE_CLIENTS` on `CreateNamedPipeW`, and a per-user `Local\Anyvert.SingleInstanceMutex.<user>` guard so duplicate empty-arg launches exit cleanly instead of racing on JSON persistence files.
- **Encoded PowerShell Execution (`anyvert-win`)**: Replaced nested-quote PowerShell and `cmd.exe /C rmdir` calls with UTF-16LE Base64 `-EncodedCommand` scripts using `ps_single_quote_escape`.
- **Archive Safety Limits (`anyvert-app`)**: Capped LZMA decompression memory at 256 MiB (down from `u32::MAX`), capped single-stream in-memory decompression at 1 GiB, and added `ExtractionGuard` (100k entries, 10 GiB extracted size, 200:1 compression ratio) across `ZIP`, `7Z`, `TAR`, and `RAR` extraction.

### Fixed
- **Atomic Metadata Stripping (`anyvert-app`)**: Moved `strip_image_metadata` onto `stage.temp_path()` *before* `stage.commit()`; errors now emit explicit `METADATA_STRIP_FAILED` warnings instead of failing silently post-commit.
- **`LocalStore` Integrity & Batch Performance (`anyvert-app`, `anyvert-ui`)**: Added UTF-8 BOM stripping to `load_session()`, `.corrupt` backup + startup warning toast on malformed JSON, aligned `ThemePreset::default()` with `NativeWindows`, and batched `history.json` writes to once per batch via `push_history_deferred`.
- **Non-Blocking CLI Controls (`anyvert-ui`)**: Moved `toggle_cli_in_path` and `remove_cli` off the UI thread.
- **Safe Uninstall Defaults (`scripts/build-installer.ps1`)**: `uninstall.ps1` now preserves the shared managed CLI and user data unless `-RemoveCli` or `-RemoveUserData` is explicitly passed.

### Changed
- **Single Workspace Version Source (`Cargo.toml`, `anyvert-ui/build.rs`, `scripts/build-*.ps1`)**: Added `[workspace.package] version = "0.6.2"` inherited by all 7 crates, wired `APP_VERSION` to `env!("CARGO_PKG_VERSION")`, dynamically generated Windows `VERSIONINFO` in `build.rs`, and updated packaging scripts to read the version directly from `Cargo.toml`.

## [0.6.1] - 2026-12-29 (Unified In-App CLI Management & Deduplicated Release Assets)

### Added
- **In-App CLI Install / Remove / PATH Controls (Both Portable & Setup)**: Any GUI build can now click **`Install CLI`** in **Settings → Optional CLI Tool** to download `AnyVerto-CLI-v<version>-win64.exe` into `%LOCALAPPDATA%\Anyvert\bin\anyvert-cli.exe` (PE-header verified, non-blocking background thread, no Admin/UAC required), toggle **`Add to PATH`** / **`Remove from PATH`**, and click **`Remove CLI`** to uninstall cleanly.
- **Self-Explanatory, Zero-Duplicate Release Assets**: Release workflows now publish exactly 3 distinct files plus checksums:
  - `AnyVert-v<version>-Portable-win64.zip` (GUI only)
  - `AnyVert-v<version>-Setup-win64.zip` (Windows installer; optionally downloads the CLI instead of bundling a duplicate copy)
  - `AnyVerto-CLI-v<version>-win64.exe` (optional standalone CLI)
  - `SHA256SUMS.txt`

## [0.6.0] - 2026-12-29 (Multi-Theme Design System Reconstruction, Light/Dark/System Polarity & Apple Liquid Glass)

### Added
- **Modular Semantic Design System (`crates/anyvert-ui/src/theme/`)**: Reconstructed `theme.rs` into structured per-language modules (`tokens.rs`, `windows.rs`, `obsidian.rs`, `material.rs`, `apple_glass.rs`, `minimalist.rs`, `mod.rs`) covering palette, typography, shape, elevation, nav indicator, button, toggle, slider, card, and backdrop specs. Zero hardcoded theme colors remain outside `theme/`.
- **Independent Appearance Polarity (`AppearanceMode::Light | Dark | System`)**: Decoupled color polarity from design language selection, persisted in `settings.json` with `#[serde(default)]` backwards compatibility. Tracks live Windows appearance changes via `window.observe_window_appearance(...)`, plus a compact theme/polarity cycle pill in the sidebar.
- **Five Distinct Design Languages (Light & Dark)**:
  - **Native Windows** (new default for fresh installs): `Segoe UI Variable Text`, Win11 Mica backdrop, crisp `4px/8px` radii, left-edge vertical accent bar, outlined Fluent toggles, ringed slider thumb.
  - **Obsidian Dark**: Developer slate surfaces, restrained indigo accent, `Cascadia Code` monospace chips, hairline borders without loud glows.
  - **Material 3 You**: Borderless tonal surface ramp, full-pill buttons/nav indicators/segmented controls, chunky M3 toggle switch, dark ink on lavender dark primary buttons.
  - **Apple Liquid Glass**: Five-tier material system (*Background*, *Secondary*, *Primary*, *Floating*, *Interactive*) with GPU-native inset specular edge reflections, analytical Gaussian SDF ambient light pools, floating rounded sidebar/inspector panes, floating capsule execution dock, tactile capsule buttons, and `WindowBackgroundAppearance::Blurred`.
  - **Minimalist**: Warm paper / carbon chalk palettes, `Georgia` serif display titles, sharp `2px/4px` geometry, 2px left ink-rule nav indicator, rectangular switch, razor-thin 2px slider rail, zero shadows.
- **Settings Visual Theme Gallery**: Added a single-row 5-card visual preview gallery showing live miniature UI swatches in the active polarity alongside the **Light / Dark / System** segmented control.
- **Real Application Screenshots**: Added curated captures of all five themes, Light/Dark modes, floating dropdowns, and Settings gallery under `docs/screenshots/` and embedded them in `README.md`.

### Fixed
- Removed duplicate `insp-strip-meta` and `CONFLICT POLICY` blocks from the Inspector panel.
- Fixed `Escape` key handler to also close `open_output_mode_menu` and `open_theme_menu`.
- Stripped optional leading UTF-8 BOM (`\u{feff}`) when loading `settings.json` and `history.json`.
- Calmed Queue row selection borders so only the active/focused row carries the accent outline, widened format selector (`118px`) and status container (`104px`) to prevent clipping, and unified `"AnyVerto"` branding.

## [0.5.0] - 2026-12-29 (Phase 4A/4B Expansions, Themes, About Page, Optional CLI & Dual Distribution)

### Added
- **10 Built-in Engines, 96 Formats, 657 Directed Conversion Edges** (up from 9 / 78 / 488) — zero external executables:
  - **Images & 2D CAD (`rust-image` + `rust-vector-pdf`):** `JXL` read-only decode (`jxl-oxide 0.12.6`), pixel `crop`, `create_contact_sheet`, `split_tiff_pages` helper, and ASCII 2D `DXF` (`LINE`/`LWPOLYLINE`/`CIRCLE`/`ARC`) → `SVG` / vector `PDF`.
  - **Archives & Streams (`rust-archive`):** `TAR.BZ2` (read/list/verify/repack), `BZ2` (read via `bzip2-rs 0.1.2`), `ZSTD` (read via `ruzstd 0.9.1`), and `LZ4` (R/W via `lz4_flex 1.0.1`).
  - **Audio & Video Containers (`rust-audio` + `video_engine.rs`):** `CAF` (incl. `ALAC`), `M4V`, `MOV` audio decode; `lofty 0.26.0` tag inspection; linear sample-rate conversion (`audio_sample_rate`), mono/stereo mixdown (`audio_channels`), waveform peak extraction, and `inspect_video_container` (`MP4`/`M4V`/`MOV` ISO BMFF + `MKV`/`WebM` EBML).
  - **Data & Subtitles (`rust-data-markup`):** `MessagePack` (`rmp-serde 1.3.1`), `CBOR` (`ciborium 0.2.2`), `TTML`/`DFXP` subtitles, and MicroDVD text `.sub` (with 25 fps assumption warning).
  - **3D Meshes, GIS & Fonts (`rust-mesh3d`, `rust-gis`, `rust-font`):** `PLY` (ASCII + binary LE), `GLTF`, `GLB`, `3MF` (all ↔ `STL`/`OBJ`/`OFF`); read-only ESRI `SHP` (with `.prj` CRS sidecar warning); `TTF`/`OTF ↔ WOFF 1.0` + `unpack_ttc_faces`.
- **About Page & Cleaner Sidebar:** Removed standalone `Engines` page and the bottom `100% Offline` sidebar card; consolidated engine inventory, offline architecture summary, version (`0.5.0`), install edition badge, and `PolyForm-Noncommercial-1.0.0` license info into **`About`**.
- **5 Live-Switching Visual Themes (`Settings → Appearance & Theme`):** `Obsidian Dark`, `Native Windows` (Win11 Fluent), `Material 3 You` (Android Jetpack tonal), `Apple Glass` (translucent glassmorphism), and `Minimalist` (light paper & ink).
- **Output Destination Modes (`Settings → Output & Safety`):** Added `Same folder as source`, `Default output folder`, and `Ask every time` (prompts folder picker before each batch).
- **First-Run `"Convert to..."` Context Menu Prompt:** On first launch, asks whether to register the Explorer right-click `"Convert to..."` entry (`MultiSelectModel=Player`, multi-file import via named-pipe IPC) using Administrator elevation (UAC). Also configurable in Settings.
- **Dual Distribution & Version-Aware Uninstall:** Added `scripts/build-portable.ps1` (GUI-only portable zip by default, `-IncludeCli` optional) and `scripts/build-installer.ps1` (interactive optional CLI & user `PATH` setup, Start Menu shortcut, HKCU Uninstall entry). Settings detects `Portable` vs `Installed` and provides a two-step confirmed **`Remove / Uninstall AnyVerto`** button.
- **Optional CLI & User `PATH` Control:** `anyvert-cli.exe` is optional in both portable and installer distributions, with optional `Add to PATH` / `Remove from PATH` controls inside Settings.
- **Feasibility & R&D Report:** Added `docs/PHASE4_FEASIBILITY.md`.

### Changed
- Updated `.github/workflows/ci-release.yml` to package and upload both portable (GUI-only) and installer (optional CLI/PATH) zips alongside standalone `anyvert-ui.exe`, `anyvert-cli.exe`, and `SHA256SUMS.txt`.
- Updated `anyvert-ui` Windows `VERSIONINFO` to `0.5.0.0`.

## [0.4.0] - 2026-12-29 (Phases 1–3, RAR Read, Icon, License & Per-File Settings)

### Added
- **Independent Per-File Conversion Settings (`anyvert-core`, `anyvert-app`, `anyvert-ui`)**: Added `BatchDefaults`, `ConversionConfig`, `SessionQueueItem`, and per-file overrides (`quality`, `width`, `rotate_deg`, `flip_horizontal`, `flip_vertical`, `audio_bit_depth`, `sheet_index`, `subtitle_shift_ms`, `compression_level`, `pdf_landscape`, `strip_metadata`, `collision`). Clicking a queue card focuses it independently of batch checkboxes; customized rows show a `Custom` pill; `File Settings` displays only format-relevant controls plus `Reset file`, `Apply to N similar`, and `Reset all`. Per-file overrides persist in `%LOCALAPPDATA%\Anyvert\session.json` and `HistoryRecord::options_summary`.
- **RAR4/RAR5 & CBR Read Support (`unrar 0.5.8`)**: Statically compiled UnRAR integration (linked via Windows `advapi32.lib`, zero external executables) supporting `RAR` extract/list/verify/repack to `ZIP`, `7Z`, `TAR`, `TAR.GZ`, `TAR.XZ`, and `CBR → PDF`. Honestly marked `can_read: true, can_write: false`.
- **Custom Windows Application Icon & Version Info**: Added multi-resolution `assets/anyvert.ico` (`256/128/64/48/32/16` px rendered from `assets/anyvert.svg` via AnyVerto itself) embedded into `anyvert-ui.exe` with `VERSIONINFO` (`0.4.0.0`).
- **License**: Added `LICENSE` and switched all 7 workspace crates to `PolyForm-Noncommercial-1.0.0`.
- **Directed-Edge Compatibility Engine (`anyvert-core` + `anyvert-registry`)**: Explicit `ConversionEdgeDescriptor` graph with `OperationSemantic`, `ConversionFidelity`, and `FormatCapabilities`. Generates `docs/FORMAT_COMPATIBILITY.md` and `docs/format_matrix.json` (**78 formats, 488 directed edges, 9 engines**).
- **Automated Contract & Parallel Tests**: Added tests verifying every declared conversion edge resolves cleanly and parallel batches respect independent per-file options.
- **Image & Vector Upgrades (`rust-image` + `rust-vector-pdf`)**: Added `DDS` (read), `Farbfeld` (R/W), `SVGZ`, true vector-preserving `SVG/SVGZ → PDF` (`usvg`), animated `GIF → GIF` frame preservation, rotate/flip/background-flatten options, and `inspect_image_metadata`.
- **Archive & Stream Upgrades (`rust-archive`)**: Added `TAR.XZ`, single-stream `GZIP`/`XZ`/`LZMA`/`Brotli` (`lzma-rust2`, `brotli`), `CBT → PDF`, `Images → CBZ`, archive compression-level overrides (`ZIP`/`GZIP`/`TAR.GZ`), `list_archive_entries`, `verify_archive_integrity`, and `quick-xml` entity-aware container text extraction.
- **Audio Upgrades (`rust-audio`)**: Added `M4A`, `AIFF`, `MKV`/`WebM` audio track decoding, 24-bit WAV output, and `inspect_audio`.
- **Data, Spreadsheet, Markup & Subtitle Upgrades (`rust-data-markup`)**: RFC 4180 multiline CSV/TSV parser; `YAML`, `XML`, `JSON5`, `INI` interop; `HTML → MD/TXT`; legacy `XLS` OLE2 detection + multi-sheet export (`list_spreadsheet_sheets`); `SBV`, `LRC`, `ASS`, `SSA` subtitle interop with timestamp shift & FPS scaling; `encoding_rs` transcoding.
- **PDF & Office Writer Upgrades (`rust-office-writer` + `pdf_engine`)**: `Markdown/TXT → PDF` (A4 Portrait/Landscape Helvetica PDF 1.4), `rotate_pdf_pages`, `extract_pdf_text`, and `/Info` metadata inspection.
- **E-book & RTF Engine (`rust-ebook-doc`)**: `FB2 → TXT/MD/HTML/EPUB`, `MD/TXT/HTML → EPUB 3`, `RTF → TXT`, and `inspect_epub` with DRM detection.
- **3D Mesh, GIS & Font Tools (`rust-mesh3d` + `rust-gis`)**: `STL` (ASCII/binary) ↔ `OBJ` ↔ `OFF` + `inspect_mesh`; `GeoJSON` ↔ `GPX` ↔ `KML` ↔ `KMZ` (WGS84) + `inspect_gis`; `TTF`/`OTF`/`TTC` metadata inspection via `ttf-parser`.
- **Full CLI Parity**: Added `matrix`, `inspect-deep`, `pdf-inspect`, `pdf-merge`, `pdf-split`, `pdf-rotate`, `pdf-strip-meta`, `pdf-extract-images`, `pdf-extract-text`, `office-extract-media`, `archive-list`, `archive-verify`, `cbz-create`, `chunk-split`, `chunk-join`, and transform/audio/sheet/subtitle flags on `convert`.
- **Architecture & Coverage Docs**: Added `docs/CONVERSION_COVERAGE.md`, `docs/CONVERSION_ARCHITECTURE.md`, `docs/FORMAT_COMPATIBILITY.md`, and `docs/format_matrix.json`.

### Fixed
- Fixed Windows `CBZ`/`CBT → PDF` `Access is denied` staging collision (`NamedTempFile` overwrite).
- Fixed UTF-8 BOM handling in `GeoJSON`, `GPX`, `KML`, and `FB2` parsers (PowerShell 5.1 / Notepad exports).
- Fixed 10 previously failing over-declared registry pairs (`TOML → {TOML, JSONL, CSV, TSV}`, `JSONL → {JSONL, TOML}`, and archive self-repack pairs).
- Fixed `Base64 → Base64` so it validates and normalizes instead of decoding.
- Fixed `.m4a` extension mapping and legacy `.xls` OLE2 CFBF magic-byte detection.
- Fixed `strip_image_metadata` to inspect magic bytes instead of trusting file extensions.
- Fixed `extract_container_media` to resolve duplicate media filenames without overwriting.
- Fixed non-ASCII em-dash rendering in Windows `VERSIONINFO` `FileDescription`.

## [0.3.0] - 2026-12-28 (100% Self-Contained Native Engines)

### Added
- **Native Audio Engine (`NativeAudioEngine`)**: Pure-Rust decoding (`symphonia 0.6.1`) for `MP3`, `WAV`, `FLAC`, `OGG`, and `MP4/M4A` audio tracks with `WAV` (`hound`) and lossless `FLAC` (`flacenc`) export.
- **Native `.7z` Archive Engine**: Added `create_7z` and Zip-Slip-guarded `extract_7z_safe` (`sevenz-rust2 0.30.0`) inside `PureArchiveEngine`, supporting `ZIP ↔ 7Z ↔ TAR ↔ TAR.GZ` repacking.
- **Native Office Writer (`NativeOfficeWriter`)**: Pure-Rust `CSV/TSV/JSON → XLSX` (`rust_xlsxwriter`) and `Markdown/TXT → DOCX` (`docx-rs`).
- **PNG Optimizer & Image Metadata Stripper**: Lossless PNG shrinking (`oxipng`) and non-destructive EXIF/XMP/TIFF stripping (`little_exif`) for `JPEG`, `PNG`, `WebP`, and `TIFF`.
- **CLI & UI wiring**: Added `optimize-png` and `strip-meta` CLI subcommands, `.7z` support in `archive-create`/`archive-extract`, and `png-optimize`/`img-strip-meta` Smart Actions in GPUI.
- **Modern Obsidian UI redesign (`anyvert-ui`)**: Replaced flat table chrome with layered obsidian cards, translucent hairline borders, elevation shadows, category icon tiles, and a right contextual Inspector Panel. Replaced cycling buttons and segmented strips with real draggable sliders (quality `1–100%`, workers `1–8`) and floating anchored dropdown menus (`deferred(anchored())`) with click-outside dismiss.

### Fixed
- **Scroll clipping across views**: Added `.min_h_0()` and non-shrinking `.flex_none()` wrappers to scrollable views (`Settings`, `Engines`, `Inspector`, `Queue`, `History`) so section headings and cards never squash or clip at smaller window heights.

### Removed
- Removed all external 3rd-party CLI adapter dependencies (`FFmpeg`, `Pandoc`, `7-Zip`, `LibreOffice`).

## [0.2.0] - 2026-12-28 (Phases 2–5 Core)

### Added
- **7 built-in raster image formats** (`PNG`, `JPEG`, `WebP`, `GIF`, `BMP`, `TIFF`, `ICO`) with ICO 256×256 cap notice and alpha-flattening warnings on JPEG/BMP.
- **Parallel batch execution** (`AnyvertService::execute_batch_parallel`) with thread-safe destination path reservation across workers.
- **Pure-Rust Merge tools**: `combine_images_to_pdf` (PDF 1.4, zero extra deps), `merge_csv_files` (header dedup), `merge_text_files`.
- **Two-phase Sequential Rename** (`plan_sequential_rename`, `apply_rename_plan`, `undo_rename_plan`) with Windows-safe temp swap staging.
- **External engine discovery & adapters**: Lazy discovery for `FFmpeg`, `7-Zip`, `Pandoc`, `LibreOffice` plus process-isolated `FfmpegEngine` and `PandocEngine` adapters (`CREATE_NO_WINDOW`, argv-only).
- **Local persistence (`LocalStore`)**: Atomic JSON settings & conversion history under `%LOCALAPPDATA%\Anyvert\`.
- **`anyvert-win` crate**: Per-user single-instance named-pipe IPC + `reveal_in_explorer`.
- **Opt-in Explorer integration assets** (never run automatically): `packaging/sparse/AppxManifest.xml`, `scripts/install-context-menu.ps1`, `scripts/uninstall-context-menu.ps1`.
- **Upgraded GPUI `0.3.0` UI**: `Workspace | Engines | History | Settings` tabs, per-row format dropdown popovers, executable Smart Actions, concurrency selector (`1/2/4`), Reveal button (`Show`), Rename + Undo buttons.
- **Expanded CLI**: `external`, `merge-pdf`, `merge-csv`, `merge-text`, `rename`, and `--jobs` flag on `convert`.

## [0.1.0] - 2026-12-28 (Phase 0 & Phase 1)
- Environment scripts, Rust `1.101.0` upgrade, GPUI `0.3.0` PoC, initial 6-crate workspace, magic-byte detection, capability registry, atomic writes, PNG/JPEG/WebP engine, CLI, and initial GPUI UI.
