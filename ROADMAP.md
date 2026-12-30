# AnyVerto Roadmap

**Current Version:** `v1.1.1` (Workspace `Cargo.toml`)  
**Website:** https://trinankur002.github.io/AnyVerto/  
**Repository:** https://github.com/Trinankur002/AnyVerto  
**Target Milestone:** `v1.5.0`

**Architectural Guarantees (All Releases):** 100% offline local processing · Zero external CLI wrappers · Existing 7-crate Rust workspace · Zero telemetry · `PolyForm-Noncommercial-1.0.0` license compliance · CI binary size budget (`anyvert-ui.exe <= 45 MiB`).

---

## Status Overview

| Order | Phase | Target / Release | Status |
| :---: | :--- | :---: | :---: |
| **0** | Environment Audit & GPUI PoC | Pre-`v0.1.0` | Completed |
| **1** | Foundation & First Vertical Slice | `v0.1.0` | Completed |
| **2** | Parallel Batch Queue & Extended Raster Engine | `v0.2.0` | Completed |
| **3** | Windows 11 Integration Foundation | `v0.2.x` | Completed |
| **4** | 100% Self-Contained Native Engines | `v0.3.0` | Completed |
| **5** | Local History, Settings, Renaming & Dedup | `v0.3.x` | Completed |
| **6** | Conversion Ecosystem Audit & 9-Engine Expansion | `v0.4.0` | Completed |
| **7** | Advanced Format & Specialized Subsystem Cores | `v0.5.0` | Completed |
| **8** | Packaging, First-Run Setup & Multi-Theme Design System | `v0.6.0–v0.6.1` | Completed |
| **9** | Security, Stability & Version Hygiene | `v0.6.2` | Completed |
| **10** | Product UI/UX, Toolbox & Performance Hardening | `v0.7.0–v0.8.0` | Completed |
| **11** | Production Baseline Release & Corpus Testing | `v1.0.0–v1.0.1` | Completed |
| **12** | Quality Gate (`Q1`–`Q7`) & Official SEO Website | `v1.1.0` | Completed |
| **13** | Website & Release Polish | `v1.1.1` | Pending |
| **14** | High-ROI Format, Metadata & Media Upgrades | `v1.2.0` | Pending |
| **15** | Power-User Desktop Workflows & Measured Persistence | `v1.3.0` | Pending |
| **16** | Native Windows 11 Shell Integration & Signed Installer | `v1.4.0` | Pending |
| **17** | Ecosystem, Shareable Workflows & Production Maturity | `v1.5.0` | Pending |
| **18** | Isolated Experimental & Legally Gated Track | Post-`v1.5.0` | Pending |

---

# Part 1 — Completed History (`v0.1.0` → `v1.1.0`)

*Every item below has been verified against the current repository state on disk.*

## Phase 0 — Environment Audit & GPUI PoC
- [x] Verified Windows 11 26H2, VS 2022 Build Tools `14.44.35207`, Windows SDK `10.0.26100.0`, Developer Mode enabled.
- [x] Created `scripts/dev-shell.ps1` and `scripts/check-env.ps1`; verified Rust `1.101.0` and GPUI `0.3.0` PoC build (`17.83 MB`).

## Phase 1 — Foundation & First Vertical Slice (`v0.1.0`)
- [x] Established core modular Rust workspace (later expanded to 7 crates: `anyvert-core`, `anyvert-detect`, `anyvert-registry`, `anyvert-app`, `anyvert-win`, `anyvert-cli`, `anyvert-ui`).
- [x] Magic-byte file detection, capability registry, safe atomic writes, initial raster engine, CLI, and GPUI workspace.

## Phase 2 — Parallel Batch Queue & Extended Raster Engine (`v0.2.0`)
- [x] Expanded built-in raster engine to 7 core formats (`PNG`, `JPEG`, `WebP`, `GIF`, `BMP`, `TIFF`, `ICO` with 256px cap notice & alpha warnings).
- [x] Bounded parallel worker pool (`execute_batch_parallel`) with thread-safe destination path reservation.
- [x] Pure-Rust **Combine Images → PDF** (PDF 1.4 with embedded JPEG XObjects), **Merge CSV** (header deduplication), and **Merge Text**.
- [x] Tabbed GPUI workspace, per-row format dropdown popovers, executable Smart Actions, concurrency toggle (`1/2/4`), and Reveal in Explorer button.

## Phase 3 — Windows 11 Integration Foundation (`v0.2.x`)
- [x] `anyvert-win`: Single-instance named-pipe IPC (`\\.\pipe\Anyvert.SingleInstance.<user>`) + `reveal_in_explorer`.
- [x] Opt-in Explorer packaging templates: `packaging/sparse/AppxManifest.xml`, `scripts/install-context-menu.ps1` (`SendTo` / per-user HKCU), and `scripts/uninstall-context-menu.ps1` (never executed automatically).

## Phase 4 — 100% Self-Contained Native Engines (`v0.3.0`)
- [x] Removed all external CLI wrappers (`FFmpeg`, `Pandoc`, `7-Zip`, `LibreOffice`) — all active converters compile directly into AnyVerto.
- [x] **Images & SVG** (`image_engine.rs`, `vector_engine.rs`, `optimize_engine.rs`): 13 inputs × 12 raster outputs (`image 0.25.10` + `resvg 0.49.0`) + lossless PNG optimization (`oxipng`) + EXIF/XMP/TIFF stripping (`little_exif`).
- [x] **Archives & Containers** (`archive_engine.rs`): `ZIP ↔ 7Z ↔ TAR ↔ TAR.GZ` (`zip`, `sevenz-rust2`, `tar`, `flate2`), Zip-Slip guards, `CBZ → PDF`, Office/EPUB text & media extraction, binary split/rejoin.
- [x] **Audio** (`audio_engine.rs`): `MP3`, `WAV`, `FLAC`, `OGG`, `MP4` audio decode → `WAV` / lossless `FLAC` (`symphonia`, `hound`, `flacenc`).
- [x] **Data, Markup & Office** (`data_markup_engine.rs`, `office_writer.rs`, `text_engine.rs`): `CSV ↔ TSV ↔ JSON ↔ JSONL ↔ TOML`, `XLSX/ODS → CSV/TSV/JSON`, `CSV/TSV/JSON → XLSX`, `Markdown/TXT → DOCX/HTML/TXT`, `SRT ↔ VTT ↔ TXT`, `Base64`.
- [x] **PDF** (`pdf_engine.rs`, `pdf_merge.rs`): `Images → PDF`, merge, split, inspect, strip metadata, extract embedded images (`lopdf`).

## Phase 5 — Local History, Settings, Renaming & Dedup (`v0.3.x`)
- [x] Atomic JSON persistence (`%LOCALAPPDATA%\Anyvert\history.json` & `settings.json` in `history.rs`).
- [x] **History** tab with reveal buttons & clear; **Settings** tab with output folder reset & conflict toggle.
- [x] Two-phase **Sequential Rename** (`rename.rs`) with Windows collision safety & **Undo Rename**.
- [x] **SHA-256 Duplicate Finder** (`dedup.rs`), **EXIF/XMP/TIFF Metadata Stripping** (`little_exif`), **Deep Metadata Inspection Viewer**, and **Saved Conversion Presets**.

## Phase 6 — Conversion Ecosystem Audit & 9-Engine Expansion (`v0.4.0`)
- [x] Audited 15 format domains (`docs/CONVERSION_COVERAGE.md`) and built directed-edge compatibility engine (`ConversionEdgeDescriptor`, `OperationSemantic`, `ConversionFidelity`, `FormatCapabilities`).
- [x] Fixed 10 phantom registry pairs, `Base64 → Base64`, `.m4a`/`.xls` detection, magic-byte metadata stripping, XML entity decoding, media collision safety, and CLI parity.
- [x] Added vector `SVG/SVGZ → PDF`, `DDS`/`Farbfeld`/`GIF` anim/transforms, `TAR.XZ`/`GZIP`/`XZ`/`LZMA`/`Brotli` + archive list/verify, `M4A`/`AIFF`/`MKV`/`WebM` audio + 24-bit WAV + audio inspect, `YAML`/`XML`/`JSON5`/`INI`/`HTML→MD`/`SBV`/`LRC`/`ASS`/`SSA`/RFC 4180 CSV/`encoding_rs`, `MD→PDF` + PDF rotate/text extract, `FB2`/`EPUB 3`/`RTF` (`ebook_engine.rs`), `STL↔OBJ↔OFF`, `GeoJSON↔GPX↔KML↔KMZ`, and `TTF/OTF/TTC` inspect (`mesh_gis_font_engine.rs`).
- [x] Generated `docs/FORMAT_COMPATIBILITY.md`, `docs/format_matrix.json`, and `docs/CONVERSION_ARCHITECTURE.md`.

## Phase 7 — Advanced Format & Specialized Subsystem Cores (`v0.5.0`)
- [x] **Modern Images (core):** `JXL` read-only decode (`jxl-oxide`), pixel `crop`, `create_contact_sheet`, `split_tiff_pages` helper, and feasibility audit (`docs/PHASE4_FEASIBILITY.md`).
- [x] **Audio (core):** `CAF`/`ALAC` decode (`symphonia`), sample-rate conversion (`audio_sample_rate`), mono/stereo channel mixdown (`audio_channels`), `lofty` tag inspection, and `extract_audio_waveform` peak extraction.
- [x] **Archives & Streams (core):** `ZSTD` read (`ruzstd`), `TAR.BZ2`/`BZ2` read (`bzip2-rs`), and `LZ4` R/W (`lz4_flex`).
- [x] **Data, Docs, Subtitles & Fonts (core):** `MessagePack` (`rmp-serde`), `CBOR` (`ciborium`), `TTML`/`DFXP` & MicroDVD `.sub` subtitles, `TTF/OTF ↔ WOFF 1.0`, and `unpack_ttc_faces`.
- [x] **CAD & 3D (`rust-mesh3d`, core):** `PLY` (ASCII/binary LE), `GLTF ↔ GLB`, `OBJ/STL/PLY ↔ GLB`, `3MF` (ZIP+XML), and ASCII 2D `DXF → SVG/PDF` subset.
- [x] **GIS (`rust-gis`, core):** Read-only ESRI `SHP` geometry convert with sibling `.prj` CRS sidecar warnings.
- [x] **Video (`video_engine.rs`, `rust-video`):** Container metadata/stream inspection (`MP4`, `MKV`, `WebM`, `MOV`, `M4V`) and audio-track extraction. *(Zero FFmpeg wrappers.)*

## Phase 8 — Packaging, First-Run Setup & Multi-Theme Design System (`v0.6.0–v0.6.1`)
- [x] Ships both **Portable** (`.zip`, GUI-only by default) and **Installed** Windows Setup (`.zip` + PowerShell setup with optional CLI & user `PATH`), with version-aware **`Remove / Uninstall AnyVerto`** (`InstallKind::Portable` vs `Installed`).
- [x] First-run Windows right-click **`Convert to...`** context menu prompt with UAC elevation and single-instance named-pipe IPC import.
- [x] Output Destination Modes (`Ask every time`, `Default output folder`, `Same folder as source`) and dedicated **`About`** page.
- [x] Modular 5-theme design system in `crates/anyvert-ui/src/theme/` (**Apple Glass**, **Native Windows**, **Obsidian Dark**, **Material 3 You**, **Minimalist**) with independent **Light / Dark / System** polarity tracking Windows appearance live.

## Phase 9 — Security, Stability & Version Hygiene (`v0.6.2`)
- [x] SHA-256 download verification against `SHA256SUMS.txt` + bounded PE header check.
- [x] Eliminated unsafe PowerShell/CMD string interpolation (`-EncodedCommand` UTF-16LE Base64) and fixed `uninstall.ps1` shared CLI/user data preservation.
- [x] Safe LZMA memory limit (`256 MiB`) and ZIP/7Z/TAR/RAR zip-bomb guards (`100k` entries, `10 GiB`, `200:1` ratio).
- [x] Protected current-user-only named-pipe DACL, `PIPE_REJECT_REMOTE_CLIENTS`, and per-user `SingleInstanceGuard` mutex.
- [x] Atomic pre-commit `strip_image_metadata`, UTF-8 BOM recovery + `.corrupt` JSON backups, batched deferred history writes, synchronized single workspace version (`Cargo.toml` + `VERSIONINFO`), and non-blocking Settings CLI actions.

## Phase 10 — Product UI/UX, Toolbox & Performance Hardening (`v0.7.0–v0.8.0`)
- [x] Expanded navigation (`Home`, `Queue`, `Toolbox`, `History`, `Settings`, `About`), `Home` dashboard, `Ctrl+K` Command Palette, `Ctrl+1..=6`, and keyboard queue navigation.
- [x] Searchable **Toolbox** wired to built-in utilities + Inspector format parity (`JXL`, `TTML`, `SUB`), audio sample-rate/channel controls, dimension-aware center crop, and per-file presets.
- [x] Streaming `CSV ↔ TSV`, `CSV/TSV → JSONL`, two-pass `JSONL → CSV/TSV`, streaming `merge_text_files`, and bounded `512 MiB` reads across non-streaming engines.
- [x] Cooperative `&AtomicBool` cancellation inside archive/audio/image/data loops, `HashSet` `O(1)` batch reservation, zero `.tmp` leaks, and local rotating logs (`%LOCALAPPDATA%\Anyvert\logs\anyvert.log`, `logging.rs`) with panic hook and **Open Logs Folder**.
- [x] Recorded Windows 11 x64 release benchmarks in [`docs/BENCHMARKS.md`](docs/BENCHMARKS.md) (`anyvert-ui.exe` `36.42 MiB`, `360 ms` cold start, `~90 MiB` idle RAM).

## Phase 11 — Production Baseline Release & CLI–GUI Parity (`v1.0.0–v1.0.1`)
- [x] **`v1.0.0` Published Release:** Multi-domain conversion corpus (`conversion_corpus.rs`), CLI E2E suite (`cli_e2e.rs`), 690-crate transitive SPDX audit (`THIRD_PARTY_LICENSES.md`), `docs/KNOWN_LIMITATIONS.md`, `docs/TROUBLESHOOTING.md`, `docs/RELEASE_CHECKLIST.md`, and GitHub Release assets with `SHA256SUMS.txt`.
- [x] **`v1.0.1` Polish & Parity:** Removed redundant Home KPI strip, added `.occlude()` + `.on_scroll()` backdrop scroll lock and `FocusHandle` `Esc` routing, added `--crop`/`--strip-meta`/`--sample-rate`/`--channels` + `contact-sheet`/`tiff-split`/`font-unpack-ttc` to CLI, expanded GUI Toolbox to `31` tools, refreshed 10 screenshots in `docs/screenshots/`, and synced `README.md`/`CHANGELOG.md`.

## Phase 12 — Quality Gate (`Q1`–`Q7`) & Official SEO Website (`v1.1.0`)
- [x] **`Q1`–`Q7` Reliability & Security Suite:** Crash recovery/partial-JSON/rename rollback (`reliability_security.rs`), `520 MiB` bounded GLB rejection + `#[ignore]` `600 MiB` CSV stress, 1,200-iter parser mutator fuzzing, ZIP/TAR Zip-Slip & extended-length path guards, WCAG AA contrast across all 5 themes × Light/Dark, CLI↔GUI parity test (`cli_e2e.rs`), and PowerShell AST + coexistence installer tests (`installer_e2e.rs`).
- [x] **Official Product Website (`website/`):** Live on GitHub Pages (https://trinankur002.github.io/AnyVerto/) via `.github/workflows/pages.yml` — mirrors all 5 themes × Light/Dark, custom accessible theme dropdown, live GitHub Releases download picker & SHA-256 snippet, compact searchable 96-format explorer, theme-synced automated animated screenshot carousel, direct GitHub repo links, and technical SEO (`robots.txt`, `sitemap.xml`, Open Graph, Twitter Card, `SoftwareApplication` + `FAQPage` JSON-LD, `favicon.svg`, visible `#faq`).

---

# Part 2 — Remaining Roadmap (`v1.1.1` → `v1.5.0` + Experimental)

## Phase 13 — Website & Release Polish (`v1.1.1`, Next)
- [ ] Capture per-theme desktop screenshots for secondary views (Toolbox, Command Palette, Settings across all 5 themes × Light/Dark) so every carousel slide uses a native theme capture *(requires interactive Windows desktop capture of `anyverto-ui.exe`; 10 captures currently present in `docs/screenshots/` and `website/assets/screenshots/`)*.
- [ ] Complete `WEB-5` responsive visual QA (`375px` mobile, `768px` tablet, `1440px` desktop) in live browser *(CSS responsive fixes applied and JS/asset/matrix checks passed; live Chrome QA pending remote debugging activation)*.
- [ ] Submit `https://trinankur002.github.io/AnyVerto/sitemap.xml` to Google Search Console & Bing Webmaster Tools and add GitHub repo topics *(GitHub `homepageUrl` and `README.md` website link completed)*.
- [x] Release `v1.1.1` tag with audit remediation, AnyVerto binary rebrand, Toolbox search overhaul, inline-input focus fixes, and weekly CI stress/audit workflow *(automated build & GitHub Release attachment via `.github/workflows/ci-release.yml`)*.
- [x] Add periodic CI workflow (`.github/workflows/nightly-stress-audit.yml` + `deny.toml`) for the ignored `600 MiB` streaming CSV release stress test, `cargo-audit`, and `cargo-deny`.

## Phase 14 — High-ROI Format, Metadata & Media Upgrades (`v1.2.0`)
*Every format addition requires the 4-part test contract: compatibility matrix assertion, valid + corrupt round-trip validation, performance/memory bound check, and metadata-preservation test.*
- [ ] **`V120-1` Full Multi-Page TIFF & EXIF/ICC Preservation** — Direct `tiff` crate multi-IFD split/create (`>= 3`-page fixtures) and EXIF/ICC preservation across `JPEG`/`PNG`/`WebP`/`TIFF` re-encodes when `strip_metadata == false`.
- [ ] **`V120-2` Audio Trim, Split, Merge & Tag Write-Back** — `--start-ms`/`--end-ms` trim, split, multi-file audio merge (`supports_merge`/`supports_split`) with sample-rate/channel alignment warnings, and `lofty` core tag write-back (`FLAC` `VorbisComment`, `WAV` `RIFF INFO`).
- [ ] **`V120-3` PDF Page Reordering & Direct `DXF → PNG`** — 1-indexed page reorder (`1,3,2`) across core/CLI/Toolbox; connect `DXF → SVG → resvg` pipeline for direct `DXF → PNG`.
- [ ] **`V120-4` Archive Passwords, Subfolder Batch Extract & `SAMI`** — Encrypted `ZIP`/`7Z` extraction (`--password` / GUI modal with zero-log password hygiene), batch `"extract each archive into its own subfolder"`, and `SAMI` (`.smi`) subtitle read/write.
- [ ] **`V120-5` ESRI `.shx` & `.dbf` GIS Attribute Import** — Import sibling `.shx`/`.dbf` sidecars alongside `.shp` and preserve feature attributes inside `GeoJSON` `properties` (`encoding_rs` safe decoding).

## Phase 15 — Power-User Desktop Workflows & Measured Persistence (`v1.3.0`)
- [ ] **`V130-1` Multi-Step Conversion Recipes** — Declarative JSON transform chains (e.g., *Center Crop 16:9 → Resize 1920px → Strip EXIF → WebP*) runnable from Home, Queue, `Ctrl+K`, and CLI `--recipe`.
- [ ] **`V130-2` Before/After Inspector Previews & Size Estimates** — Async cropped thumbnail/text preview (LRU-bounded `<= 16` entries) and lightweight format-aware size estimate pill in `Inspector`.
- [ ] **`V130-3` Opt-In Watch Folders** — Background `notify` watcher routing incoming files through chosen recipes with write-debounce and destination loop prevention.
- [ ] **`V130-4` Persistence Benchmark Gate (`rusqlite` Evaluation)** — Benchmark `LocalStore` JSON with `5,000` history records + `100` recipes; only migrate to `rusqlite` if measured save/load exceeds `50 ms`.

## Phase 16 — Native Windows 11 Integration & Signed Installer (`v1.4.0`)
- [ ] **`V140-1` Compiled `IExplorerCommand` COM Shell Extension** — Minimal Win32 `cdylib` (`anyvert_shell_ext.dll`) for top-level Windows 11 right-click verbs (*Convert to…*, *Inspect*, *Optimize*, *Extract*), forwarding paths via hardened current-user named-pipe IPC; finalize `packaging/sparse/AppxManifest.xml` (real version & GUIDs).
- [ ] **`V140-2` Native WiX v4 `.msi` / Standalone Setup `.exe`** — Evaluate WiX v4 on `windows-2022` CI alongside Portable `.zip` with silent `/quiet`, upgrade from `v1.0.x`, and clean uninstall verification.
- [ ] **`V140-3` Authenticode CI Signing Pipeline** — Integrate Azure Trusted Signing or EV certificate secrets in `.github/workflows/ci-release.yml` (conditional on secrets, preserving `SHA256SUMS.txt` fallback).

## Phase 17 — Ecosystem, Shareable Workflows & Production Maturity (`v1.5.0`)
- [ ] **`V150-1` Shareable Recipe & Preset Library** — Import/export validated `.anyvert-recipe.json` bundles plus built-in starter packs (*Web Assets*, *Print PDF*, *Archive Cleanup*, *Podcast Audio*, *GIS Prep*).
- [ ] **`V150-2` Batch Conversion Reports & Audit Exports** — Optional CSV/JSON summary export (input, output, bytes saved, duration, warnings, SHA-256) from Queue/History and CLI `--report`.
- [ ] **`V150-3` Accessibility, UIA & High-DPI Polish** — Keyboard-only walkthrough, Windows Narrator/UIA labeling across core controls, `100%–200%` DPI scaling check, and string externalization prep for future localization.
- [ ] **`V150-4` Hardened CI Release Gate** — Automated binary-size budget check (`anyvert-ui.exe <= 45 MiB`), scheduled heavy stress/fuzz workflow (`>= 600 MiB` CSV + extended parser mutator), and automated `format_matrix.json` sync to `website/data/` on release.
- [ ] **`V150-5` Website Deep-Links & `v1.5.0` Benchmarks** — Deep-linkable format explorer URLs (`#format=<id>`) for search traffic, refreshed `docs/BENCHMARKS.md` against `v1.5.0` release binaries, and updated full-theme screenshot showcase.

## Phase 18 — Isolated Experimental Track *(Post-`v1.5.0` / Excluded from Default Stable Builds)*
- [ ] **`EXP-1` Scientific / Columnar (`--features scientific`)** — `Parquet`/`Arrow`/`Feather` → `CSV`/`JSON` behind an optional Cargo feature to avoid bloating default Portable builds.
- [ ] **`EXP-2` Pure-Rust Lossy Audio & PDF Rasterization** — `MP3`/`Opus` encoding and `hayro` `PDF → PNG` gated on acoustic/PSNR quality suites.
- [ ] **`EXP-3` Extended Formats R&D** — Lossy `WebP`, `CAB` extraction, `WOFF2` encode, and exact Office → PDF pagination.
- [ ] **`EXP-4` Video Remuxing & `AV1`** — Pure-Rust `MP4`/`MKV` remuxing and `rav1d`/`rav1e` benchmark evaluation.
- [ ] **`EXP-5` Patent/License-Gated Formats** — `HEIC` and Camera `RAW` (`rawler`, `LGPL-2.1`) strictly pending legal/licensing clearance.

---

> Detailed task governance, acceptance criteria, and historical audit records are tracked in [`docs/NEXT_PHASE_ROADMAP.md`](docs/NEXT_PHASE_ROADMAP.md).
