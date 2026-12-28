# Anyvert

**A local-first, open-source, 100% self-contained universal file conversion utility for Windows 11.**

Built in Rust with a native GPU-accelerated interface (**GPUI `0.3.0`**). Every converter, optimizer, archive tool, and audio decoder is compiled directly inside Anyvert — **zero external applications, zero cloud uploads, zero telemetry.**

![Platform](https://img.shields.io/badge/platform-Windows%2011%20x64-0078D4?style=flat-square)
![Language](https://img.shields.io/badge/built%20with-Rust%201.101%2B-dea584?style=flat-square)
![UI](https://img.shields.io/badge/UI-GPUI%200.3.0-4f7cff?style=flat-square)
![License](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-f59e0b?style=flat-square)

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
| **Images & Vector** | `image 0.25.10`, `resvg 0.49.0`, `usvg 0.49.0` | **16 inputs** (`PNG`, `JPEG`, `WebP`, `GIF`, `BMP`, `TIFF`, `ICO`, `QOI`, `TGA`, `PNM`, `HDR`, `EXR`, `DDS`, `Farbfeld`, `SVG`, `SVGZ`) → **13 raster outputs** + vector-preserving **`SVG/SVGZ → PDF`**. Resize, rotate/flip, custom background flatten, animated `GIF → GIF` preservation, ICO 256×256 cap. |
| **Optimization & Privacy** | `oxipng 10.2.1`, `little_exif 0.6.23` | Lossless PNG optimization (never bloats output), EXIF inspection, and magic-byte-verified EXIF/XMP/TIFF metadata stripping (`JPEG`, `PNG`, `WebP`, `TIFF`). |
| **Audio** | `symphonia 0.6.1`, `hound 3.5.1`, `flacenc 0.5.1` | Decode `MP3`, `WAV`, `FLAC`, `OGG`, `M4A`, `AIFF`, and `MP4`/`MKV`/`WebM` audio tracks → export `16/24-bit WAV` or lossless `FLAC` + `inspect_audio`. |
| **Archives & Streams** | `zip 9.10.1`, `sevenz-rust2 0.30.0`, `unrar 0.5.8`, `lzma-rust2 0.27.0`, `brotli`, `tar`, `flate2` | `ZIP ↔ 7Z ↔ TAR ↔ TAR.GZ ↔ TAR.XZ` create/extract/repack/list/verify (Zip-Slip guarded), **read/extract/repack from `RAR4/RAR5` & `CBR → PDF`** (statically compiled UnRAR, read-only), single-stream `GZIP`/`XZ`/`LZMA`/`Brotli`, `DOCX/PPTX/ODT/EPUB → TXT` (`quick-xml`) + collision-safe media extract, `CBZ/CBT → PDF`, `Images → CBZ`, binary split/rejoin. |
| **PDF & Office Writers** | `lopdf 0.48.0`, `rust_xlsxwriter`, `docx-rs`, built-in PDF 1.4 | `Images → PDF`, merge, split, rotate, inspect, text extract, strip metadata, extract JPEG images; `CSV/TSV/JSON → XLSX`; `Markdown/TXT → DOCX` & paginated Helvetica `PDF`. |
| **Data, Markup & Subtitles** | `calamine 0.41.0`, `pulldown-cmark`, `quick-xml`, `toml`, `encoding_rs` | RFC 4180 `CSV ↔ TSV ↔ JSON ↔ JSONL ↔ JSON5 ↔ TOML ↔ YAML ↔ XML ↔ INI`, `XLSX/XLS/ODS` multi-sheet read, `MD ↔ HTML ↔ TXT`, `SRT/VTT/SBV/LRC/ASS/SSA` subtitles (shift & FPS scale), `Base64`, encoding transcode. |
| **E-books & RTF** | `roxmltree 0.21.3`, `zip`, `pulldown-cmark` | `FB2 → TXT/MD/HTML/EPUB`, `MD/TXT/HTML → EPUB 3`, `RTF → TXT`, non-DRM `EPUB` metadata & spine inspection. |
| **3D Meshes, GIS & Fonts** | `ttf-parser 0.25.1`, built-in pure-Rust codecs | `STL` (ASCII/binary) ↔ `OBJ` ↔ `OFF` + mesh inspect; `GeoJSON ↔ GPX ↔ KML ↔ KMZ` (WGS84) + GIS inspect; `TTF`/`OTF`/`TTC` metadata & table inspection. |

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

- `anyvert-ui.exe` (~26.2 MB) — Native desktop application
- `anyvert-cli.exe` (~19.8 MB) — Command-line utility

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
- [docs/CONVERSION_COVERAGE.md](docs/CONVERSION_COVERAGE.md) — 15-category gap analysis & Rust-native feasibility audit
- [docs/CONVERSION_ARCHITECTURE.md](docs/CONVERSION_ARCHITECTURE.md) — Directed-edge capability graph & engine architecture
- [docs/FORMAT_COMPATIBILITY.md](docs/FORMAT_COMPATIBILITY.md) — Auto-generated format & edge matrix (`78` formats, `488` directed edges)
- [docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md) — Obsidian dark UI tokens, sliders, floating dropdowns
- [ROADMAP.md](ROADMAP.md) — Completed milestones and planned native engines
- [CHANGELOG.md](CHANGELOG.md) — Version history
- [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) — Direct crate inventory and licenses

## License

Licensed under **PolyForm Noncommercial 1.0.0** (`SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0`). Non-commercial use, modification, and redistribution are permitted; commercial use and monetization require a separate license from the copyright holder. See [LICENSE](LICENSE) and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
