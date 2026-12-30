# AnyVerto

**AnyVerto is a lightweight, offline-first Windows utility toolkit that brings powerful file operations and productivity tools together in one application.**

Built in Rust with a native GPU-accelerated interface (**GPUI `0.3.0`**). Every converter, optimizer, archive tool, and audio decoder is compiled directly inside AnyVerto — **zero external applications, zero cloud uploads, zero telemetry.**

![Platform](https://img.shields.io/badge/platform-Windows%2011%20x64-0078D4?style=flat-square)
![Language](https://img.shields.io/badge/built%20with-Rust%201.101%2B-dea584?style=flat-square)
![UI](https://img.shields.io/badge/UI-GPUI%200.3.0-4f7cff?style=flat-square)
![Engines](https://img.shields.io/badge/engines-10%20pure%20Rust-22c55e?style=flat-square)
![Formats](https://img.shields.io/badge/formats-96%20%7C%20657%20edges-8b5cf6?style=flat-square)
![License](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-f59e0b?style=flat-square)
![Website](https://img.shields.io/badge/website-trinankur002.github.io%2FAnyVerto-0a84ff?style=flat-square)

**Official Website:** https://trinankur002.github.io/AnyVerto/

![AnyVerto — Apple Liquid Glass (Dark)](docs/screenshots/apple-glass-dark.png)

---

## Screenshots

### Apple Liquid Glass (Light & Dark)
A dedicated five-tier glass-material system (*Background*, *Secondary*, *Primary*, *Floating*, *Interactive*) with GPU-native inset specular edge reflections, analytical Gaussian ambient light pools, floating sidebar/inspector panes, floating capsule dock, and Windows native blur-behind (`WindowBackgroundAppearance::Blurred`).

| Queue & Audio Waveform (Dark) | Queue & Image Crop (Light) |
| :---: | :---: |
| ![Apple Liquid Glass Dark](docs/screenshots/apple-glass-dark.png) | ![Apple Liquid Glass Light](docs/screenshots/apple-glass-light.png) |

| Home Dashboard & Presets | Searchable 31-Tool Toolbox |
| :---: | :---: |
| ![Home Dashboard](docs/screenshots/home-apple-glass-dark.png) | ![Toolbox](docs/screenshots/toolbox-dark.png) |

| Ctrl+K Command Palette | Settings & 5-Card Theme Gallery |
| :---: | :---: |
| ![Ctrl+K Command Palette](docs/screenshots/command-palette-dark.png) | ![Apple Liquid Glass Settings](docs/screenshots/apple-glass-settings.png) |

### Five Distinct Design Languages + Independent Color Mode
Every theme defines its own typography, corner radii, borders, elevation, navigation indicator, toggle switch, slider geometry, and individually tuned **Light** and **Dark** palettes. Color mode (**Light** / **Dark** / **System**) switches independently and tracks Windows appearance live when set to **System**.

| Native Windows (Win11 Fluent & Mica) | Obsidian Dark (Slate & Restrained Indigo) |
| :---: | :---: |
| ![Native Windows Dark](docs/screenshots/windows-dark.png) | ![Obsidian Dark](docs/screenshots/obsidian-dark.png) |

| Material 3 You (Tonal Surfaces & Pills) | Minimalist (Paper, Ink & Ink Contrast — Light) |
| :---: | :---: |
| ![Material 3 You Dark](docs/screenshots/material3-dark.png) | ![Minimalist Light](docs/screenshots/minimalist-light.png) |

---

## Highlights

- **100% Self-Contained** — 10 built-in pure-Rust engines covering **96 formats** and **657 directed conversion edges**. No FFmpeg, 7-Zip, LibreOffice, or Pandoc installations required.
- **Privacy & Safety First** — Runs completely offline with zero telemetry, local rotating diagnostics under `%LOCALAPPDATA%\Anyvert\logs\`, atomic temporary staging, `ExtractionGuard` zip-bomb checks, and bounded `512 MiB` DOM readers.
- **Magic-Byte Detection** — Identifies real file formats by content signature rather than trusting extensions alone, flagging mismatches explicitly.
- **31-Tool Searchable Toolbox & Deep Inspectors** — Inspect EXIF tags, audio waveforms + `lofty` metadata, video container boxes, PDF pages, archive entries, EPUB DRM, 3D mesh bounds, GIS CRS/bounds, and OpenType font tables in `Home`, `Queue`, or `Toolbox`.
- **Modular Multi-Theme Design System** — Switch live between **Native Windows (Fluent & Mica)**, **Obsidian Dark**, **Material 3 You**, **Apple Liquid Glass**, and **Minimalist** with independent **Light / Dark / System** polarity, per-file inspector presets, crop/sample-rate/channel controls, and `Ctrl+K` Command Palette.
- **Optional Headless CLI** — Automate conversions, merges, deduplication, renaming, contact sheets, TIFF splitting, TTC unpacking, and archives with `anyverto-cli.exe` (with full GUI flag parity and optional `PATH` setup in Settings).
- **Dual Distribution** — Download either the **Inno Setup Windows Installer** (`AnyVerto-Setup-v1.1.2-win64.exe` — per-user, zero Admin/UAC required) or the **Portable ZIP** (`AnyVerto-v1.1.2-Portable-win64.zip`). Both launch as true GUI subsystem apps with zero unwanted console/PowerShell windows.

---

## Supported Formats & Native Engines

| Category | Engine / Crates | Supported Operations |
| :--- | :--- | :--- |
| **Images & Vector** | `image 0.25.10`, `resvg 0.49.0`, `usvg 0.49.0`, `jxl-oxide 0.12.6` | **17 inputs** (`PNG`, `JPEG`, `WebP`, `GIF`, `BMP`, `TIFF`, `ICO`, `QOI`, `TGA`, `PNM`, `HDR`, `EXR`, `DDS`, `Farbfeld`, `JXL`, `SVG`, `SVGZ`) → **13 raster outputs** + vector-preserving **`SVG/SVGZ → PDF`**. Crop, resize, rotate/flip, background flatten, animated `GIF → GIF`, contact sheet, ICO 256×256 cap. |
| **2D CAD & 3D Meshes** | Built-in pure-Rust codecs + `usvg` | ASCII 2D **`DXF`** (`LINE`/`LWPOLYLINE`/`CIRCLE`/`ARC`) → `SVG` / vector `PDF`; triangle mesh **`STL` ↔ `OBJ` ↔ `OFF` ↔ `PLY` ↔ `GLTF` ↔ `GLB` ↔ `3MF`** + mesh inspect. |
| **Optimization & Privacy** | `oxipng 10.2.1`, `little_exif 0.6.23` | Lossless PNG optimization (never bloats output), EXIF inspection, and magic-byte-verified EXIF/XMP/TIFF metadata stripping (`JPEG`, `PNG`, `WebP`, `TIFF`). |
| **Audio & Video Containers** | `symphonia 0.6.1`, `lofty 0.26.0`, `hound 3.5.1`, `flacenc 0.5.1` | Decode `MP3`, `WAV`, `FLAC`, `OGG`, `M4A`, `AIFF`, `CAF` (`ALAC`), and `MP4`/`M4V`/`MOV`/`MKV`/`WebM` audio → `16/24-bit WAV` or lossless `FLAC` with sample-rate/channel controls, waveform peak extraction, `lofty` tag inspection, and `inspect_video_container`. |
| **Archives & Streams** | `zip 9.10.1`, `sevenz-rust2 0.30.0`, `unrar 0.5.8`, `lzma-rust2`, `bzip2-rs`, `ruzstd`, `lz4_flex`, `brotli`, `tar`, `flate2` | `ZIP ↔ 7Z ↔ TAR ↔ TAR.GZ ↔ TAR.XZ` create/extract/repack/list/verify (Zip-Slip guarded), **read/extract/repack from `TAR.BZ2`, `RAR4/RAR5` & `CBR → PDF`**, single-stream `GZIP`/`XZ`/`LZMA`/`LZ4`/`Brotli` (R/W) + `ZSTD`/`BZ2` (read), `DOCX/PPTX/ODT/EPUB → TXT` + media extract, `CBZ/CBT → PDF`, `Images → CBZ`, binary split/rejoin. |
| **PDF & Office Writers** | `lopdf 0.48.0`, `rust_xlsxwriter`, `docx-rs`, built-in PDF 1.4 | `Images → PDF`, merge, split, rotate, inspect, text extract, strip metadata, extract JPEG images; `CSV/TSV/JSON → XLSX`; `Markdown/TXT → DOCX` & paginated Helvetica `PDF`. |
| **Data, Markup & Subtitles** | `calamine 0.41.0`, `pulldown-cmark`, `quick-xml`, `rmp-serde`, `ciborium`, `toml`, `encoding_rs` | RFC 4180 `CSV ↔ TSV ↔ JSON ↔ JSONL ↔ JSON5 ↔ TOML ↔ YAML ↔ XML ↔ INI ↔ MessagePack ↔ CBOR`, `XLSX/XLS/ODS` multi-sheet read, `MD ↔ HTML ↔ TXT`, `SRT/VTT/SBV/LRC/ASS/SSA/TTML/SUB` subtitles (shift & FPS scale), `Base64`, encoding transcode. |
| **E-books & RTF** | `roxmltree 0.21.3`, `zip`, `pulldown-cmark` | `FB2 → TXT/MD/HTML/EPUB`, `MD/TXT/HTML → EPUB 3`, `RTF → TXT`, non-DRM `EPUB` metadata & spine inspection. |
| **GIS & Fonts** | `ttf-parser 0.25.1`, `flate2`, built-in pure-Rust codecs | `GeoJSON ↔ GPX ↔ KML ↔ KMZ` + read-only ESRI `SHP` (with `.prj` CRS check) + GIS inspect; **`TTF`/`OTF ↔ WOFF 1.0`**, `TTC`/`OTC` face unpacking, and font metadata inspection. |

### Additional Built-in Utilities
- Parallel batch queue (`1–8` configurable worker threads) with cooperative cancellation and collision-safe output naming.
- Independent per-file settings persisted across sessions (`session.json`) with *Reset file*, *Apply to N similar*, and *Reset all*.
- **Merge CSV** (with matching header deduplication) & **Merge Text**.
- **SHA-256 Duplicate Finder** (unchecks extra copies safely; never deletes files).
- **Two-phase Sequential Rename** with Windows-safe temp swaps and **Undo**.
- Local JSON history & settings stored in `%LOCALAPPDATA%\Anyvert\` (with UTF-8 BOM-safe loading).
- Single-instance named-pipe IPC and Explorer reveal (`Show`).

---

## Downloads

Three clean, self-explanatory assets — **zero duplicates** — on the [Releases](https://github.com/Trinankur002/AnyVerto/releases) page (Windows 11 x64):

| File | Description |
| :--- | :--- |
| **`AnyVerto-Setup-v1.1.2-win64.exe`** | **Windows Installer (Inno Setup 6)** — per-user install under `%LOCALAPPDATA%\Programs\AnyVerto` (no Admin/UAC), Start Menu & optional Desktop shortcuts, proper Add/Remove Programs uninstaller, optional per-user Explorer **`Convert to...`** menu, and optional SHA-256-verified CLI download & `PATH` setup. |
| **`AnyVerto-v1.1.2-Portable-win64.zip`** | **Portable desktop app (GUI only)** — unzip and run `anyverto-ui.exe` with no installation, no registry changes, no console window, and isolated portable settings. |
| **`AnyVerto-CLI-v1.1.2-win64.exe`** | **Optional standalone CLI tool** — run directly in a terminal (`anyverto-cli --version`), or install/update/remove automatically from **Settings → Optional CLI Tool** on *either* Portable or Installed builds. |
| **`SHA256SUMS.txt`** | SHA-256 verification checksums for all three files above. |

No matter which GUI edition you choose (Portable or Setup), you can click **Install CLI**, **Add / Remove from PATH**, or **Remove CLI** anytime inside **Settings**. Both editions also include a version-aware **Remove / Uninstall AnyVerto** button under **Settings → Edition & Uninstall**.

---

## CLI Usage

```powershell
# List all built-in engines and capability matrices
.\anyverto-cli.exe engines

# Inspect files via magic bytes
.\anyverto-cli.exe inspect path\to\file1 path\to\file2

# Batch convert in parallel
.\anyverto-cli.exe convert --to webp --jobs 4 --out-dir output img1.png img2.jpg
.\anyverto-cli.exe convert --to jpg --quality 85 --width 1920 --crop 0,0,1280,720 --strip-meta photo.png
.\anyverto-cli.exe convert --to flac --sample-rate 48000 --channels stereo track.mp3
.\anyverto-cli.exe convert --to xlsx report.csv
.\anyverto-cli.exe contact-sheet --cols 4 --thumb 240 --out sheet.png *.jpg
.\anyverto-cli.exe tiff-split --out-dir pages scan.tiff
.\anyverto-cli.exe font-unpack-ttc --out-dir fonts family.ttc

# Archives (.zip, .7z, .tar, .tar.gz)
.\anyverto-cli.exe archive-create --out bundle.7z file1.txt file2.png
.\anyverto-cli.exe archive-extract --out-dir extracted bundle.7z

# Optimization & privacy
.\anyverto-cli.exe optimize-png --out-dir optimized img1.png img2.png
.\anyverto-cli.exe strip-meta --out-dir clean photo.jpg icon.png

# Merge, deduplicate, and rename
.\anyverto-cli.exe merge-pdf --out combined.pdf img1.png img2.png
.\anyverto-cli.exe merge-csv --out merged.csv part1.csv part2.csv
.\anyverto-cli.exe merge-text --out merged.txt a.txt b.txt
.\anyverto-cli.exe dedup path\to\folder
.\anyverto-cli.exe rename --prefix photo --start 1 --apply *.jpg
```

---

## Keyboard Shortcuts (Desktop UI)

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+K` | Open / close Quick-Action Command Palette |
| `Ctrl+1` … `Ctrl+6` | Switch between Home, Queue, Toolbox, History, Settings, About |
| `Tab` / `Shift+Tab` | Cycle forward / backward across application pages |
| `Up` / `Down` | Move focus in Queue (or navigate Command Palette results) |
| `Ctrl+O` / `Ctrl+Shift+O` | Add files / Import folder |
| `Ctrl+A` | Select / deselect all queued files |
| `Ctrl+Enter` | Start batch conversion |
| `Delete` | Remove selected rows from queue |
| `Esc` | Close Command Palette, close dropdown menu, or cancel active batch |

---

## Optional Windows Explorer Integration

AnyVerto **never modifies the Windows registry automatically**. To add opt-in right-click launch support:

```powershell
# Per-user Explorer "Convert to..." right-click menu (no Admin/UAC required)
.\scripts\install-context-menu.ps1 -Mode PerUserRegistry

# Safe per-user SendTo shortcut (no registry changes)
.\scripts\install-context-menu.ps1 -Mode SendTo

# Optional system-wide HKLM context menu (requires Admin / UAC)
.\scripts\install-context-menu.ps1 -Mode ElevatedRegistry

# Remove at any time
.\scripts\uninstall-context-menu.ps1
```

---

## Building from Source

### Prerequisites
- Windows 11 x64 (tested) or Windows 10 x64 1809+ (experimental, untested)
- Rust **1.101.0+** (`stable-x86_64-pc-windows-msvc` — required by GPUI `0.3.0`)
- Visual Studio 2022 Build Tools (`Desktop development with C++`) + Windows 11 SDK

### Build & Test
```powershell
git clone https://github.com/Trinankur002/AnyVerto.git
cd AnyVerto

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
AnyVerto/
├── crates/
│   ├── anyvert-core      # Domain models, formats, safe paths, atomic staging, errors
│   ├── anyvert-detect    # Magic-byte detection & extension mismatch checks
│   ├── anyvert-registry  # Dynamic capability registry & compatibility queries
│   ├── anyvert-app       # Orchestration, native engines, dedup, rename, history
│   ├── anyvert-win       # Single-instance named-pipe IPC & Reveal in Explorer
│   ├── anyvert-cli       # Headless CLI binary (anyverto-cli.exe)
│   └── anyvert-ui        # GPUI 0.3.0 multi-theme desktop app (anyverto-ui.exe)
│       └── src/theme/    # Modular design system (tokens + 5 design languages)
├── docs/
│   ├── DESIGN_SYSTEM.md
│   └── screenshots/      # Actual desktop screenshots across all 5 themes
├── packaging/            # Sparse package manifest template
├── scripts/              # Dev shell, packaging, and opt-in context menu scripts
├── website/              # Multi-theme product website & GitHub Releases portal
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
- [docs/FORMAT_COMPATIBILITY.md](docs/FORMAT_COMPATIBILITY.md) — Format & conversion edge matrix
- [docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md) — Design tokens, sliders, floating dropdowns
- [docs/BENCHMARKS.md](docs/BENCHMARKS.md) — Windows x64 release binary sizes, startup, and workload benchmarks
- [docs/KNOWN_LIMITATIONS.md](docs/KNOWN_LIMITATIONS.md) — Scope boundaries and pure-Rust engine guardrails
- [docs/TROUBLESHOOTING.md](docs/TROUBLESHOOTING.md) — Local logs, JSON recovery, and common error resolutions
- [docs/RELEASE_CHECKLIST.md](docs/RELEASE_CHECKLIST.md) — Packaging, install/uninstall, and release verification
- [CHANGELOG.md](CHANGELOG.md) — Version history
- [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) — Direct & transitive crate license audit

## License

Licensed under **PolyForm Noncommercial 1.0.0** (`SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0`). Non-commercial use, modification, and redistribution are permitted; commercial use and monetization require a separate license from the copyright holder. See [LICENSE](LICENSE) and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
