# Changelog

All notable changes to Anyvert will be documented in this file.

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
