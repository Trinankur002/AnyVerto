# Anyvert Roadmap

- [x] **Environment Audit** — Verified Windows 11 26H2, VS 2022 Build Tools `14.44.35207`, Windows SDK `10.0.26100.0`, Developer Mode enabled.
- [x] **Phase 0 — Verification & GPUI PoC**
  - [x] `scripts/dev-shell.ps1` and `scripts/check-env.ps1` (process-local MSVC + CMake/Ninja).
  - [x] Updated Rust stable `1.99.1 → 1.101.0` (required by `gpui 0.3.0`: `str::trim_prefix` & `std::mem::DropGuard`).
  - [x] Built standalone `poc_gpui.exe` cleanly on GPUI `0.3.0` (`17.83 MB` debug binary).
  - [ ] Visual interactive verification of native window, button click, and file picker (user check).
- [x] **Phase 1 — Foundation & First Vertical Slice**
  - [x] Milestone 1: Cargo workspace (`anyvert-core`, `anyvert-detect`, `anyvert-registry`, `anyvert-app`, `anyvert-cli`, `anyvert-ui`), domain types, errors, config.
  - [x] Milestone 2: Magic-byte file detection (`PNG`, `JPEG`, `WebP`, `GIF`, `BMP`, `TIFF`, `ICO`, `PDF`, `DOCX`, `ZIP`, `TAR`, `GZIP`, `ZSTD`, `7Z`, `RAR`, `MP3`, `WAV`, `FLAC`, `OGG`, `MP4`, `MKV`, `WebM`, `HTML`, text fallback) & extension mismatch reporting.
  - [x] Milestone 3: Capability-based engine registry & global compatibility count queries.
  - [x] Milestone 4: Safe output planning, Windows reserved-name sanitization, Unicode/long paths, collision avoidance, atomic temp-to-dest commit & cleanup on failure/cancel.
  - [x] Milestone 5: Pure-Rust raster image engine (`PNG ↔ JPEG ↔ WebP`, resize, JPEG quality, explicit alpha-flattened warning & lossless WebP notice).
  - [x] Milestone 6: GPUI `0.3.0` workspace wired to `AnyvertService` & `EngineRegistry` (picker, drag-and-drop, table, per-row format cycle, global compatible selector, async progress & cancel).
- [ ] **Phase 2 — Full Batch Queue & UX Polish** — Parallel worker pool, dropdown popovers, virtualized table for 500+ items, error log drawer.
- [ ] **Phase 3 — Windows 11 Explorer Integration** — Single-instance named pipe + `IExplorerCommand` Sparse Package + legacy fallback.
- [ ] **Phase 4 — External Engines & Full Smart Actions** — FFmpeg/FFprobe, 7-Zip, Pandoc, optional LibreOffice, `lopdf`, Engine Manager UI.
- [ ] **Phase 5 — Productivity Features** — SQLite settings/presets/history, metadata inspect/strip, BLAKE3 dedup, sequential rename w/ undo.
- [ ] **Phase 6 — Hardening & Release** — Fuzz/property tests, installer, code signing evaluation, third-party notice automation.
