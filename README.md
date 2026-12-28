# Anyvert

**Anyvert** is an open-source, local-first, lightweight universal file conversion and transformation utility for Windows 11, written in Rust with a native GPU-accelerated interface (GPUI `0.3.0`).

> **Status:** Active development — Phases 0–5 core implemented & verified (`20/20` tests, strict `clippy -D warnings`, `rustfmt`).

## Features

- **Magic-byte detection** (`anyvert-detect`): detects PNG, JPEG, WebP, GIF, BMP, TIFF, ICO, PDF, DOCX, ZIP, TAR, GZ, ZSTD, 7Z, RAR, MP3, WAV, FLAC, OGG, MP4, MKV, WebM, HTML, and UTF-8 text formats — flags extension mismatches.
- **Capability-based engine registry** (`anyvert-registry`): UI & CLI dynamically query available outputs and global compatibility counts (`compatible / total_selected`).
- **Safe atomic writes** (`anyvert-core`): never overwrites originals by default, handles Unicode/long paths (`\\?\`) and Windows reserved device names (`CON`, `PRN`, `AUX`, `NUL`, etc.), stages to temporary files, rejects 0-byte outputs, and cleans up on failure/cancellation.
- **Built-in pure-Rust engines** (`anyvert-app`):
  - **7 raster image formats:** `PNG`, `JPEG`, `WebP`, `GIF`, `BMP`, `TIFF`, `ICO` (with alpha-flattening warnings onto white for JPEG/BMP, lossless WebP note, and ICO 256×256 cap notice).
  - **Combine Images → PDF** (spec-compliant PDF 1.4, zero extra deps).
  - **Merge CSV** (header deduplication) & **Merge Text**.
  - **Two-phase Sequential Rename + Undo** (Windows-safe temp-swap staging).
  - **Exact Duplicate Detection** (size bucket → 64 KiB SHA-256 → full SHA-256, pure Rust).
  - **Parallel batch execution** with thread-safe output path reservation.
- **Unbundled External CLI Adapters** (lazy discovery, `CREATE_NO_WINDOW`, argv-only):
  - **FFmpeg** (audio/video conversion & audio extraction)
  - **7-Zip** (ZIP/7Z/TAR creation/repack & ZIP/7Z/RAR/TAR/GZ extraction — RAR is extract-only)
  - **Pandoc** (Markdown/HTML/TXT/structural DOCX conversion)
  - **LibreOffice** (Office/HTML/TXT → PDF with isolated temp user profile; PDF → DOCX intentionally omitted)
- **Native GPUI `0.3.0` Desktop UI** (`anyvert-ui`): `Workspace | Engines | History | Settings` tabs, drag-and-drop, native pickers, per-row format dropdown popovers, global compatible format selector, executable Smart Actions, `Find Dupes`, `Rename 001..` + `Undo Rename`, `Show` (Reveal in Explorer), local JSON history & settings under `%LOCALAPPDATA%\Anyvert\`, and single-instance named-pipe IPC.

## CLI Usage

```powershell
.\target\debug\anyvert-cli.exe engines
.\target\debug\anyvert-cli.exe external
.\target\debug\anyvert-cli.exe inspect path\to\image.png
.\target\debug\anyvert-cli.exe convert --to webp --jobs 4 img1.png img2.jpg
.\target\debug\anyvert-cli.exe merge-pdf --out combined.pdf img1.png img2.png
.\target\debug\anyvert-cli.exe merge-csv --out merged.csv part1.csv part2.csv
.\target\debug\anyvert-cli.exe merge-text --out merged.txt a.txt b.txt
.\target\debug\anyvert-cli.exe dedup path\to\folder
.\target\debug\anyvert-cli.exe rename --prefix photo --start 1 --apply *.jpg
.\target\debug\anyvert-cli.exe archive-create --out bundle.7z file1.txt file2.png
.\target\debug\anyvert-cli.exe archive-extract --out-dir extracted bundle.7z
```

## Building & Development

```powershell
. .\scripts\dev-shell.ps1
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo run -p anyvert-ui
```

Optional Explorer integration (opt-in, never run automatically):

```powershell
.\scripts\install-context-menu.ps1 -Mode SendTo
.\scripts\install-context-menu.ps1 -Mode LegacyRegistry
.\scripts\uninstall-context-menu.ps1
```

## License

Dual-licensed under `MIT OR Apache-2.0`. See [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
