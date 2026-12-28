# Changelog

All notable changes to Anyvert will be documented in this file.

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
