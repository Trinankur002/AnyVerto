# Changelog

All notable changes to Anyvert will be documented in this file.

## [0.1.0] - 2026-12-28 (Phase 0 & Phase 1)

### Added
- Phase 0 scripts: `scripts/dev-shell.ps1`, `scripts/check-env.ps1`, `scripts/clean-target.ps1`.
- GPUI `0.3.0` proof-of-concept (`_poc_gpui`) verified compiling & linking on Rust `1.101.0` MSVC.
- Cargo workspace with six focused crates:
  - `anyvert-core`: Formats, operations, capability models, structured `AnyvertError`, Windows filename sanitization, long-path handling, collision-safe `plan_output_path`, and atomic temp-file staging (`AtomicStage`).
  - `anyvert-detect`: Magic-byte file signature detection, MIME types, timestamps (`jiff`), Unicode path support, and extension mismatch warnings.
  - `anyvert-registry`: Capability-based `EngineRegistry` with dynamic per-file and global compatibility queries.
  - `anyvert-app`: `RasterImageEngine` (pure-Rust `image 0.25.10`: PNG/JPEG/WebP conversion, Lanczos3 resize, JPEG quality, explicit alpha-flattening warning onto white), `AnyvertService` batch runner with cooperative cancellation, and deterministic `evaluate_smart_actions`.
  - `anyvert-cli`: Headless CLI (`engines`, `inspect`, `convert`).
  - `anyvert-ui`: Native GPUI `0.3.0` desktop workspace with file picker, `ExternalPaths` drag-and-drop, metadata table, per-file format selector, global compatible format selector (`N/M`), quality/resize/conflict controls, async conversion progress bar, and cancel support.
- Unit & integration tests covering safe paths, atomic cleanup, magic-byte mismatch, Unicode filenames, registry counts, PNG/JPEG/WebP conversion, alpha warnings, resize, and cancellation.
- Documentation (`README.md`, `ARCHITECTURE.md`, `ROADMAP.md`, `CHANGELOG.md`, `THIRD_PARTY_LICENSES.md`) and `.vscode/` config.

### Changed
- Upgraded Rust stable toolchain from `1.99.1` to `1.101.0` to satisfy `gpui 0.3.0` (`str::trim_prefix` and `std::mem::DropGuard`), removing the temporary `gpui-macros` patch.
