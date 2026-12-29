# Anyvert Roadmap

- [x] **Environment Audit** — Verified Windows 11 26H2, VS 2022 Build Tools `14.44.35207`, Windows SDK `10.0.26100.0`, Developer Mode enabled.
- [x] **Phase 0 — Verification & GPUI PoC** — `dev-shell.ps1`, `check-env.ps1`, Rust `1.101.0`, GPUI `0.3.0` PoC built cleanly (`17.83 MB`).
- [x] **Phase 1 — Foundation & First Vertical Slice** — 6-crate workspace, magic-byte detection, capability registry, safe atomic writes, initial raster engine, CLI, GPUI workspace.
- [x] **Phase 2 — Full Batch Queue, Richer UI & Extended Pure-Rust Formats**
  - [x] Expanded built-in raster engine to **7 formats** (`PNG`, `JPEG`, `WebP`, `GIF`, `BMP`, `TIFF`, `ICO` w/ 256px cap notice & alpha warnings).
  - [x] Bounded **parallel worker pool** (`execute_batch_parallel`) with thread-safe destination path reservation.
  - [x] Pure-Rust **Combine Images → PDF** (spec-compliant PDF 1.4 w/ embedded JPEG XObjects), **Merge CSV** (header deduplication), **Merge Text**.
  - [x] Tabbed GPUI workspace (`Workspace` | `Engines` | `History` | `Settings`), per-row format dropdown popovers, executable Smart Actions, concurrency toggle (`1/2/4`), Reveal in Explorer button.
- [x] **Phase 3 — Windows 11 Integration Foundation**
  - [x] `anyvert-win`: Single-instance named-pipe IPC (`\\.\pipe\Anyvert.SingleInstance.<user>`) + `reveal_in_explorer`.
  - [x] Opt-in Explorer packaging templates: `packaging/sparse/AppxManifest.xml`, `scripts/install-context-menu.ps1` (`SendTo` / per-user HKCU), `scripts/uninstall-context-menu.ps1` (NOT executed automatically).
  - [ ] Compiled `IExplorerCommand` COM DLL (`anyvert_shell_ext.dll`) + code-signing for top-level Win11 menu.
- [x] **Phase 4 — 100% Self-Contained Native Engines (Zero 3rd-Party Apps)**
  - [x] Removed external CLI wrappers (`FFmpeg`, `Pandoc`, `7-Zip`, `LibreOffice`) — all active converters compile directly into Anyvert.
  - [x] **Images & SVG**: 13 inputs × 12 raster outputs (`image 0.25.10` + `resvg 0.49.0`) + lossless PNG optimization (`oxipng`) + EXIF/XMP/TIFF stripping (`little_exif`).
  - [x] **Archives & Containers**: `ZIP ↔ 7Z ↔ TAR ↔ TAR.GZ` (`zip`, `sevenz-rust2`, `tar`, `flate2`), Zip-Slip guards, `CBZ → PDF`, Office/EPUB text & media extraction, binary split/rejoin.
  - [x] **Audio**: `MP3`, `WAV`, `FLAC`, `OGG`, `MP4` audio track decode → `WAV` / lossless `FLAC` (`symphonia`, `hound`, `flacenc`).
  - [x] **Data, Markup & Office**: `CSV ↔ TSV ↔ JSON ↔ JSONL ↔ TOML`, `XLSX/ODS → CSV/TSV/JSON`, `CSV/TSV/JSON → XLSX`, `Markdown/TXT → DOCX/HTML/TXT`, `SRT ↔ VTT ↔ TXT`, `Base64`.
  - [x] **PDF**: `Images → PDF`, merge, split, inspect, strip metadata, extract embedded images (`lopdf`).
  - [ ] Native pure-Rust lossy audio encoders (MP3/AAC/Opus), exact Office → PDF pagination, and video pipeline research.
- [x] **Phase 5 — Local History, Settings & Sequential Renaming**
  - [x] Atomic JSON persistence (`%LOCALAPPDATA%\Anyvert\history.json` & `settings.json`, pluggable for SQLite later).
  - [x] **History** tab with reveal buttons & clear; **Settings** tab with output folder reset & conflict toggle.
  - [x] Two-phase **Sequential Rename** with Windows collision safety & **Undo Rename**.
  - [x] **SHA-256 Duplicate Finder**, **EXIF/XMP/TIFF Metadata Stripping** (`little_exif`), **Deep Metadata Inspection Viewer**, and **Saved Conversion Presets** (`settings.json`).
  - [ ] SQLite backend (`rusqlite`) — deferred pending measurable JSON persistence bottleneck (tracked in [`docs/NEXT_PHASE_ROADMAP.md`](docs/NEXT_PHASE_ROADMAP.md)).
- [x] **Phase 6 — Conversion Ecosystem Audit & Expansion (v0.4.0, Phases 1–3)**
  - [x] Audited 15 format domains (`docs/CONVERSION_COVERAGE.md`) and built directed-edge compatibility engine (`ConversionEdgeDescriptor`, `OperationSemantic`, `ConversionFidelity`, `FormatCapabilities`).
  - [x] Fixed 10 phantom registry pairs, `Base64 → Base64`, `.m4a`/`.xls` detection, magic-byte metadata stripping, XML entity decoding, media collision safety, and CLI parity.
  - [x] **9 native self-contained engines**: added `SVG/SVGZ → PDF` (vector), `DDS`/`Farbfeld`/`GIF` anim/transforms, `TAR.XZ`/`GZIP`/`XZ`/`LZMA`/`Brotli` + archive list/verify, `M4A`/`AIFF`/`MKV`/`WebM` audio + 24-bit WAV + audio inspect, `YAML`/`XML`/`JSON5`/`INI`/`HTML→MD`/`SBV`/`LRC`/`ASS`/`SSA`/RFC 4180 CSV/`encoding_rs`, `MD→PDF` + PDF rotate/text extract, `FB2`/`EPUB 3`/`RTF`, `STL↔OBJ↔OFF`, `GeoJSON↔GPX↔KML↔KMZ`, `TTF/OTF/TTC` inspect.
  - [x] Generated `docs/FORMAT_COMPATIBILITY.md`, `docs/format_matrix.json`, and `docs/CONVERSION_ARCHITECTURE.md`.
- [ ] **Phase 4A & 4B — Advanced Processing & Specialized Subsystems (v0.5.0)**
  - [ ] **4A — High-ROI Formats & Codecs**
    - [x] Modern Images (core): `JXL` read-only decode (`jxl-oxide`), pixel `crop`, `create_contact_sheet`, `split_tiff_pages` helper, and feasibility audit for `AVIF`, `HEIC`, and Camera `RAW` (`rawler` LGPL-2.1) in `docs/PHASE4_FEASIBILITY.md`.
    - [ ] Modern Images (remaining): Full multi-page `TIFF` iteration/create (switching directly to the `tiff` crate) and ICC/EXIF preservation across re-encoding.
    - [x] Audio (core): `CAF`/`ALAC` decode (`symphonia`), sample-rate conversion (`audio_sample_rate`), mono/stereo channel mixdown (`audio_channels`), `lofty` tag inspection, `extract_audio_waveform` peak extraction, and feasibility audit for pure-Rust `MP3`/`Opus` encoding.
    - [ ] Audio (remaining): Trim/split/merge (`supports_merge`/`supports_split`) and audio tag preservation on write.
    - [x] Archives & Streams (core): `ZSTD` read (`ruzstd`), `TAR.BZ2`/`BZ2` read (`bzip2-rs`), and `LZ4` R/W (`lz4_flex`).
    - [ ] Archives & Streams (remaining): `CAB` extract, archive password support, and batch extract-to-subfolders.
    - [x] Data, Docs, Subtitles & Fonts (core): `MessagePack` (`rmp-serde`), `CBOR` (`ciborium`), `TTML`/`DFXP` & MicroDVD `.sub` subtitles, `TTF/OTF ↔ WOFF 1.0` + `unpack_ttc_faces`, and `hayro` pure-Rust PDF rasterization audit.
    - [ ] Data, Docs, Subtitles & Fonts (remaining): `SAMI` subtitles and `PDF` page reordering.
  - [ ] **4B — Specialized Subsystems**
    - [x] **CAD & 3D (`rust-mesh3d`, core):** `PLY` (ASCII/binary LE), `GLTF ↔ GLB`, `OBJ/STL/PLY ↔ GLB`, `3MF` (ZIP+XML), and ASCII 2D `DXF → SVG/PDF` subset. Parametric B-rep (`STEP`/`IGES`/`DWG`) remains separate R&D.
    - [ ] **CAD & 3D (remaining):** Direct `DXF → PNG` conversion edge.
    - [x] **GIS (`rust-gis`, core):** Read-only ESRI `SHP` geometry convert with explicit sibling `.prj` CRS sidecar warnings.
    - [ ] **GIS (remaining):** `SHX` index and `DBF` attribute import.
    - [x] **Video (`rust-video`):** Container metadata/stream inspection (`MP4`, `MKV`, `WebM`, `MOV`, `M4V`) and audio-track extraction; R&D report for pure-Rust remuxing and `AV1` (`rav1d`/`rav1e`) in `docs/PHASE4_FEASIBILITY.md`. *(Zero FFmpeg wrappers.)*
    - [ ] **Scientific / Columnar (feature-gated):** `Parquet`/`Arrow`/`Feather` → `CSV`/`JSON` behind an optional Cargo feature or lazy engine to keep binary size tight.
- [ ] **Phase 5 — Complete Toolbox Experience & Packaging (v0.6.0)**
  - [x] **Distribution & Lifecycle:** Ships both a **portable** build (`.zip`, GUI-only by default) and an **installable** Windows package (`.zip` + interactive PowerShell setup with optional CLI & user `PATH`), with version-aware **`Remove / Uninstall AnyVert`** in Settings (`InstallKind::Portable` vs `Installed`).
  - [x] **First-Run Context Menu Setup:** On first launch, prompts the user whether to add the Windows right-click **`Convert to...`** context menu entry; if accepted, runs registration with **Administrator elevation** (UAC) and imports single or multiple files via single-instance named-pipe IPC.
  - [x] **Output Destination Modes (Settings):** Added **`Ask every time`**, **`Default output folder`**, and **`Same folder as source`** (`OutputMode`).
  - [x] **Navigation Cleanup & About Page:** Removed the dedicated **`Engines`** sidebar page and **`100% Offline`** sidebar card; moved engine inventory, offline architecture info, version, edition, license, and credits into **`About`**.
  - [ ] **Installer Format Upgrade:** Optional native `.msi` or standalone setup `.exe` wrapper (currently PowerShell installer inside `.zip`).
  - [x] **Searchable Toolbox & Deep Inspectors (`v0.7.0–v1.0.1`):** Expanded navigation to `Home`, `Queue`, `Toolbox`, `History`, `Settings`, `About`; wired all deep inspectors (PDF, EXIF, audio waveform + `lofty` tags, video container, archive entries, EPUB DRM, 3D mesh bounds, GIS CRS/bounds, font tables) + 31 Toolbox tools and `Ctrl+K` Command Palette.
  - [ ] **Recipes, Previews & Watch Folders (`v1.3.0+`):** Multi-step conversion recipes, before/after previews with labeled size estimates, opt-in watch folders, and benchmark-gated SQLite persistence (`rusqlite`).
- [x] **Phase 6 — Multi-Theme Design System & Baseline Release (`v0.6.0–v1.0.1`)**
  - [x] **Selectable Visual Themes / Design Languages:** Live-switching themes implemented in `crates/anyvert-ui/src/theme/`:
    - **Obsidian Dark** (signature dark slate & indigo)
    - **Native Windows** (Fluent / WinUI-inspired)
    - **Android Jetpack Material 3 You** (tonal surfaces & expressive violet accent)
    - **Apple Glassmorphism** (five-tier frosted glass materials + native blur-behind)
    - **Minimalist** (clean paper & ink layout)
  - [x] **Appearance Polarity:** Independent **Light / Dark / System** polarity toggle per theme tracking Windows appearance live.
  - [x] **Baseline Benchmarks & Corpus Tests (`v0.8.0–v1.0.0`):** Multi-domain valid/malformed corpus (`conversion_corpus.rs`), CLI E2E suite (`cli_e2e.rs`), and Windows x64 benchmarks (`docs/BENCHMARKS.md`).
- [x] **Post-`v1.0` Hardening & Website Foundation (`v1.0.1`–`v1.1.0`)**
  - [x] **`v1.0.1` UI Polish & CLI–GUI Parity** — Removed redundant Home KPI strip, added `.occlude()` + `.on_scroll()` backdrop scroll lock & `FocusHandle` `Esc` routing, added `--crop`/`--strip-meta`/`--sample-rate`/`--channels` to CLI, `31` Toolbox tools, refreshed 10 screenshots, synced `README.md`/`CHANGELOG.md`.
  - [x] **`v1.1.0` Quality Suite (`Q1`–`Q7`)** — Crash recovery/partial-JSON/rename rollback (`reliability_security.rs`), 520 MiB bounded GLB rejection + `#[ignore]` 600 MiB CSV stress, 1,200-iter parser mutator fuzzing, ZIP/TAR Zip-Slip & extended-length path guards, WCAG AA contrast across all 5 themes × Light/Dark, CLI↔GUI parity test, PowerShell AST + coexistence installer tests.
  - [x] **Phase 7 — Product Showcase & Download Website (`website/`)** — Multi-theme static site mirroring AnyVert's 5 design languages × Light/Dark, live GitHub Releases download picker & SHA-256 verification snippet, custom accessible theme dropdown, compact searchable 96-format explorer, theme-synced automated animated screenshot carousel, direct GitHub repo links, technical SEO (`sitemap.xml`, `robots.txt`, Open Graph, Twitter Card, `SoftwareApplication` + `FAQPage` JSON-LD, `favicon.svg`), live at https://trinankur002.github.io/AnyVert/.

---

## Roadmap to `v1.5.0`

**Architectural Guarantees (All Releases):** 100% offline local processing · Zero external CLI wrappers · Existing 7-crate Rust workspace · Zero telemetry · `PolyForm-Noncommercial-1.0.0` license compliance · CI binary size budget (`anyvert-ui.exe <= 45 MiB`).

### Release `v1.1.1` — Website & Release Polish *(Immediate Follow-Up)*
- [ ] Per-theme desktop screenshot captures for secondary views (Toolbox, Command Palette, Settings across all 5 themes × Light/Dark) so every carousel slide uses a native theme capture.
- [ ] Complete `WEB-5` responsive visual QA (`375px` mobile, `768px` tablet, `1440px` desktop) in live browser.
- [ ] Submit `https://trinankur002.github.io/AnyVert/sitemap.xml` to Google Search Console & Bing Webmaster Tools; add website URL & topics in GitHub repo About settings; link live website from `README.md`.
- [ ] Confirm `v1.1.0` GitHub Release binaries and publish release notes.

### Release `v1.2.0` — High-ROI Format, Metadata & Media Upgrades
*Every format addition requires the 4-part test contract: compatibility matrix assertion, valid + corrupt round-trip validation, performance/memory bound check, and metadata-preservation test.*
- [ ] **`V120-1` Multi-Page TIFF & EXIF/ICC Preservation** — Direct `tiff` crate multi-IFD split/create (`>= 3`-page fixtures) and EXIF/ICC preservation across `JPEG`/`PNG`/`WebP`/`TIFF` re-encodes when `strip_metadata == false`.
- [ ] **`V120-2` Audio Trim, Split, Merge & Tag Write-Back** — `--start-ms`/`--end-ms` trim, split, multi-file audio merge (`supports_merge`/`supports_split`) with sample-rate/channel alignment warnings, and `lofty` core tag write-back (`FLAC` `VorbisComment`, `WAV` `RIFF INFO`).
- [ ] **`V120-3` PDF Page Reordering & Direct `DXF → PNG`** — 1-indexed page reorder (`1,3,2`) across core/CLI/Toolbox; connect `DXF → SVG → resvg` pipeline for direct `DXF → PNG`.
- [ ] **`V120-4` Archive Passwords, Subfolder Batch Extract & `SAMI`** — Encrypted `ZIP`/`7Z` extraction (`--password` / GUI modal with zero-log password hygiene), batch `"extract each archive into its own subfolder"`, and `SAMI` (`.smi`) subtitle read/write.
- [ ] **`V120-5` ESRI `.shx` & `.dbf` GIS Attribute Import** — Import sibling `.shx`/`.dbf` sidecars alongside `.shp` and preserve feature attributes inside `GeoJSON` `properties` (`encoding_rs` safe decoding).

### Release `v1.3.0` — Power-User Desktop Workflows & Measured Persistence
- [ ] **`V130-1` Multi-Step Conversion Recipes** — Declarative JSON transform chains (e.g., *Center Crop 16:9 → Resize 1920px → Strip EXIF → WebP*) runnable from Home, Queue, `Ctrl+K`, and CLI `--recipe`.
- [ ] **`V130-2` Before/After Inspector Previews & Size Estimates** — Async cropped thumbnail/text preview (LRU-bounded `<= 16` entries) and lightweight format-aware size estimate pill in `Inspector`.
- [ ] **`V130-3` Opt-In Watch Folders** — Background `notify` watcher routing incoming files through chosen recipes with write-debounce and destination loop prevention.
- [ ] **`V130-4` Persistence Benchmark Gate** — Benchmark `LocalStore` JSON with `5,000` history records + `100` recipes; only migrate to `rusqlite` if measured save/load exceeds `50 ms`.

### Release `v1.4.0` — Native Windows 11 Integration & Signed Installer
- [ ] **`V140-1` Compiled `IExplorerCommand` COM Shell Extension** — Minimal Win32 `cdylib` (`anyvert_shell_ext.dll`) for top-level Windows 11 right-click verbs (*Convert to…*, *Inspect*, *Optimize*, *Extract*), forwarding paths via hardened current-user named-pipe IPC; finalize `packaging/sparse/AppxManifest.xml` (real version & GUIDs).
- [ ] **`V140-2` Native WiX v4 `.msi` / Standalone Setup `.exe`** — Evaluate WiX v4 on `windows-2022` CI alongside Portable `.zip` with silent `/quiet`, upgrade from `v1.0.x`, and clean uninstall verification.
- [ ] **`V140-3` Authenticode CI Signing Pipeline** — Integrate Azure Trusted Signing or EV certificate secrets in `.github/workflows/ci-release.yml` (conditional on secrets, preserving `SHA256SUMS.txt` fallback).

### Release `v1.5.0` — Ecosystem, Shareable Workflows & Production Maturity
- [ ] **`V150-1` Shareable Recipe & Preset Library** — Import/export validated `.anyvert-recipe.json` bundles plus built-in starter packs (*Web Assets*, *Print PDF*, *Archive Cleanup*, *Podcast Audio*, *GIS Prep*).
- [ ] **`V150-2` Batch Conversion Reports & Audit Exports** — Optional CSV/JSON summary export (input, output, bytes saved, duration, warnings, SHA-256) from Queue/History and CLI `--report`.
- [ ] **`V150-3` Accessibility, UIA & High-DPI Polish** — Keyboard-only walkthrough, Windows Narrator/UIA labeling across core controls, `100%–200%` DPI scaling check, and string externalization prep for future localization.
- [ ] **`V150-4` Hardened CI Release Gate** — Automated binary-size budget check (`anyvert-ui.exe <= 45 MiB`), scheduled heavy stress/fuzz workflow (`>= 600 MiB` CSV + extended parser mutator), and automated `format_matrix.json` sync to `website/data/` on release.
- [ ] **`V150-5` Website Deep-Links & `v1.5.0` Benchmarks** — Deep-linkable format explorer URLs (`#format=<id>`) for search traffic, refreshed `docs/BENCHMARKS.md` against `v1.5.0` release binaries, and updated full-theme screenshot showcase.

### Isolated Experimental Track *(Post-`v1.5.0` / Excluded from Default Stable Builds)*
- [ ] **`EXP-1` Scientific / Columnar (`--features scientific`)** — `Parquet`/`Arrow`/`Feather` → `CSV`/`JSON` behind an optional Cargo feature to avoid bloating default Portable builds.
- [ ] **`EXP-2` Pure-Rust Lossy Audio & PDF Rasterization** — `MP3`/`Opus` encoding and `hayro` `PDF → PNG` gated on acoustic/PSNR quality suites.
- [ ] **`EXP-3` Extended Formats R&D** — Lossy `WebP`, `CAB` extraction, `WOFF2` encode, and exact Office → PDF pagination.
- [ ] **`EXP-4` Video Remuxing & `AV1`** — Pure-Rust `MP4`/`MKV` remuxing and `rav1d`/`rav1e` benchmark evaluation.
- [ ] **`EXP-5` Patent/License-Gated Formats** — `HEIC` and Camera `RAW` (`rawler`, `LGPL-2.1`) strictly pending legal/licensing clearance.

> Detailed task IDs, dependencies, complexity ratings, and technical risk register are tracked in [`docs/NEXT_PHASE_ROADMAP.md`](docs/NEXT_PHASE_ROADMAP.md).
