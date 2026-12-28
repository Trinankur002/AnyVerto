# Changelog

All notable changes to Anyvert will be documented in this file.

## [0.4.0] - 2026-12-29 (Phases 1–3, RAR Read, Icon, License & Per-File Settings)

### Added
- **Independent Per-File Conversion Settings (`anyvert-core`, `anyvert-app`, `anyvert-ui`)**: Added `BatchDefaults`, `ConversionConfig`, `SessionQueueItem`, and per-file overrides (`quality`, `width`, `rotate_deg`, `flip_horizontal`, `flip_vertical`, `audio_bit_depth`, `sheet_index`, `subtitle_shift_ms`, `compression_level`, `pdf_landscape`, `strip_metadata`, `collision`). Clicking a queue card focuses it independently of batch checkboxes; customized rows show a `Custom` pill; `File Settings` displays only format-relevant controls plus `Reset file`, `Apply to N similar`, and `Reset all`. Per-file overrides persist in `%LOCALAPPDATA%\Anyvert\session.json` and `HistoryRecord::options_summary`.
- **RAR4/RAR5 & CBR Read Support (`unrar 0.5.8`)**: Statically compiled UnRAR integration (linked via Windows `advapi32.lib`, zero external executables) supporting `RAR` extract/list/verify/repack to `ZIP`, `7Z`, `TAR`, `TAR.GZ`, `TAR.XZ`, and `CBR → PDF`. Honestly marked `can_read: true, can_write: false`.
- **Custom Windows Application Icon & Version Info**: Added multi-resolution `assets/anyvert.ico` (`256/128/64/48/32/16` px rendered from `assets/anyvert.svg` via AnyVert itself) embedded into `anyvert-ui.exe` with `VERSIONINFO` (`0.4.0.0`).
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
