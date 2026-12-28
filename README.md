# Anyvert

**A local-first, open-source, 100% self-contained universal file conversion utility for Windows 11.**

Built in Rust with a native GPU-accelerated interface (**GPUI `0.3.0`**). Every converter, optimizer, archive tool, and audio decoder is compiled directly inside Anyvert — **zero external applications, zero cloud uploads, zero telemetry.**

![Platform](https://img.shields.io/badge/platform-Windows%2011%20x64-0078D4?style=flat-square)
![Language](https://img.shields.io/badge/built%20with-Rust%201.101%2B-dea584?style=flat-square)
![UI](https://img.shields.io/badge/UI-GPUI%200.3.0-4f7cff?style=flat-square)
![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-22c55e?style=flat-square)

---

## Highlights

- **100% Self-Contained** — No FFmpeg, 7-Zip, LibreOffice, or Pandoc installations required.
- **Privacy & Safety First** — Runs completely offline. Uses atomic temporary staging, never overwrites source files by default, and guards archive extraction against Zip-Slip traversal.
- **Magic-Byte Detection** — Identifies real file formats by content signature rather than trusting extensions alone, flagging mismatches explicitly.
- **Modern Obsidian Desktop UI** — 3-zone layout (navigation rail, rounded queue cards with category icon tiles, contextual right inspector), real draggable sliders (`1–100%` quality, `1–8` workers), floating anchored dropdowns with click-outside dismiss, and drag-and-drop import.
- **Deterministic Smart Actions** — Rule-based one-click actions derived from selected file types (e.g., *Optimize PNG*, *Strip Image Metadata*, *Combine Images → PDF*, *Merge PDFs*, *Create ZIP*).
- **Headless CLI Included** — Automate conversions, merges, deduplication, renaming, and archive operations from `anyvert-cli.exe`.

---

## Supported Formats & Native Engines

| Category | Engine / Crates | Supported Operations |
| :--- | :--- | :--- |
| **Images & SVG** | `image 0.25.10`, `resvg 0.49.0` | **13 inputs** (`PNG`, `JPEG`, `WebP`, `GIF`, `BMP`, `TIFF`, `ICO`, `QOI`, `TGA`, `PNM`, `HDR`, `EXR`, `SVG`) → **12 raster outputs**. Resize, continuous JPEG/PDF quality slider, alpha-flatten warnings, ICO 256×256 cap. |
| **Optimization & Privacy** | `oxipng 10.2.1`, `little_exif 0.6.23` | Lossless PNG optimization (never bloats output) and non-destructive EXIF/XMP/TIFF metadata stripping (`JPEG`, `PNG`, `WebP`, `TIFF`). |
| **Audio** | `symphonia 0.6.1`, `hound 3.5.1`, `flacenc 0.5.1` | Decode `MP3`, `WAV`, `FLAC`, `OGG`, and `MP4/M4A` audio tracks → export `WAV` or lossless `FLAC`. |
| **Archives & Containers** | `zip 9.10.1`, `sevenz-rust2 0.30.0`, `tar`, `flate2` | `ZIP ↔ 7Z ↔ TAR ↔ TAR.GZ` create, extract, and repack (Zip-Slip guarded), `DOCX/PPTX/ODT/EPUB → TXT` + embedded media extraction, `CBZ → PDF`, and binary split/rejoin. |
| **PDF** | `lopdf 0.48.0` + built-in writer | `Images → PDF`, merge PDFs, split pages, inspect metadata/pages, strip Info/XMP metadata, extract embedded JPEG images. |
| **Data & Markup** | `calamine 0.41.0`, `pulldown-cmark`, `toml`, `base64` | `CSV ↔ TSV ↔ JSON ↔ JSONL ↔ TOML`, `XLSX/ODS → CSV/TSV/JSON`, `Markdown → HTML/TXT`, `SRT ↔ VTT ↔ TXT`, `Base64` encode/decode. |
| **Office Writers** | `rust_xlsxwriter 0.107.0`, `docx-rs 0.4.22` | `CSV/TSV/JSON → XLSX` (bold headers, numeric typing, auto-fit columns) and `Markdown/TXT → DOCX`. |

### Additional Built-in Utilities
- Parallel batch queue (`1–8` configurable worker threads) with cooperative cancellation and collision-safe output naming.
- **Merge CSV** (with matching header deduplication) & **Merge Text**.
- **SHA-256 Duplicate Finder** (unchecks extra copies safely; never deletes files).
- **Two-phase Sequential Rename** with Windows-safe temp swaps and **Undo**.
- Local JSON history & settings stored in `%LOCALAPPDATA%\Anyvert\`.
- Single-instance named-pipe IPC and Explorer reveal (`Show`).

---

## Downloads

Prebuilt portable Windows x64 binaries (`anyvert-ui.exe` and `anyvert-cli.exe`) are published on the [Releases](https://github.com/Trinankur002/AnyVert/releases) page.

- `anyvert-ui.exe` (~24 MB) — Native desktop application
- `anyvert-cli.exe` (~16 MB) — Command-line utility

No installer or runtime dependencies are required.

---

## CLI Usage

```powershell
# List all built-in engines and capability matrices
.\anyvert-cli.exe engines

# Inspect files via magic bytes
.\anyvert-cli.exe inspect path\to\file1 path\to\file2

# Batch convert in parallel
.\anyvert-cli.exe convert --to webp --jobs 4 --out-dir output img1.png img2.jpg
.\anyvert-cli.exe convert --to jpg --quality 85 --width 1920 photo.png
.\anyvert-cli.exe convert --to flac track.mp3
.\anyvert-cli.exe convert --to xlsx report.csv

# Archives (.zip, .7z, .tar, .tar.gz)
.\anyvert-cli.exe archive-create --out bundle.7z file1.txt file2.png
.\anyvert-cli.exe archive-extract --out-dir extracted bundle.7z

# Optimization & privacy
.\anyvert-cli.exe optimize-png --out-dir optimized img1.png img2.png
.\anyvert-cli.exe strip-meta --out-dir clean photo.jpg icon.png

# Merge, deduplicate, and rename
.\anyvert-cli.exe merge-pdf --out combined.pdf img1.png img2.png
.\anyvert-cli.exe merge-csv --out merged.csv part1.csv part2.csv
.\anyvert-cli.exe merge-text --out merged.txt a.txt b.txt
.\anyvert-cli.exe dedup path\to\folder
.\anyvert-cli.exe rename --prefix photo --start 1 --apply *.jpg
```

---

## Keyboard Shortcuts (Desktop UI)

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+O` | Add files |
| `Ctrl+Shift+O` | Add folder |
| `Ctrl+A` | Select / deselect all queued files |
| `Ctrl+Enter` | Start batch conversion |
| `Delete` | Remove selected rows from queue |
| `Esc` | Close open dropdown menu / cancel active batch |

---

## Optional Windows Explorer Integration

Anyvert **never modifies the Windows registry automatically**. To add opt-in right-click launch support:

```powershell
# Safe per-user SendTo shortcut (no registry changes)
.\scripts\install-context-menu.ps1 -Mode SendTo

# Or legacy per-user HKCU context menu
.\scripts\install-context-menu.ps1 -Mode LegacyRegistry

# Remove at any time
.\scripts\uninstall-context-menu.ps1
```

---

## Building from Source

### Prerequisites
- Windows 11 x64 (tested) or Windows 10 x64 1809+ (experimental, untested)
- Rust **1.100.0+** (`stable-x86_64-pc-windows-msvc` — required by GPUI `0.3.0`)
- Visual Studio 2022 Build Tools (`Desktop development with C++`) + Windows 11 SDK

### Build & Test
```powershell
git clone https://github.com/Trinankur002/AnyVert.git
cd AnyVert

# Optional: initialize VS Build Tools in the current shell only
. .\scripts\dev-shell.ps1

cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release --workspace
```

---

## Project Structure

```text
AnyVert/
├── crates/
│   ├── anyvert-core      # Domain models, formats, safe paths, atomic staging, errors
│   ├── anyvert-detect    # Magic-byte detection & extension mismatch checks
│   ├── anyvert-registry  # Dynamic capability registry & compatibility queries
│   ├── anyvert-app       # Orchestration, native engines, dedup, rename, history
│   ├── anyvert-win       # Single-instance named-pipe IPC & Reveal in Explorer
│   ├── anyvert-cli       # Headless CLI binary (anyvert-cli.exe)
│   └── anyvert-ui        # GPUI 0.3.0 Obsidian desktop app (anyvert-ui.exe)
├── docs/
│   └── DESIGN_SYSTEM.md  # Tokens, shadows, typography, component conventions
├── packaging/            # Sparse package manifest template
├── scripts/              # Dev shell, env check, cleanup, opt-in context menu scripts
├── ARCHITECTURE.md
├── CHANGELOG.md
├── ROADMAP.md
└── THIRD_PARTY_LICENSES.md
```

---

## Documentation

- [ARCHITECTURE.md](ARCHITECTURE.md) — Crate layering and design decisions
- [docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md) — Obsidian dark UI tokens, sliders, floating dropdowns
- [ROADMAP.md](ROADMAP.md) — Completed milestones and planned native engines
- [CHANGELOG.md](CHANGELOG.md) — Version history
- [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) — Direct crate inventory and licenses

## License

Dual-licensed under **MIT OR Apache-2.0**.
