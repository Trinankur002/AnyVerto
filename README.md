# Anyvert

**Anyvert** is an open-source, local-first, **100% self-contained** file conversion and transformation utility for Windows 11, written in Rust with a native GPU-accelerated interface (GPUI `0.3.0`).

> **Zero 3rd-party applications required.** Every active converter is compiled directly into `anyvert-ui.exe` and `anyvert-cli.exe`. Missing format families are built natively in Rust rather than delegating to external apps.

## Built-in Native Capabilities

- **Images & SVG** (`image 0.25.10` + `resvg 0.49.0`): `PNG`, `JPEG`, `WebP`, `GIF`, `BMP`, `TIFF`, `ICO`, `QOI`, `TGA`, `PNM`, `HDR`, `EXR`, and `SVG → all raster formats` (resize, JPEG quality, alpha-flatten warnings, ICO 256×256 cap).
- **Data, Markup & Spreadsheets** (`calamine`, `pulldown-cmark`, `toml`, `base64`): `CSV ↔ TSV ↔ JSON ↔ JSONL ↔ TOML`, `XLSX / ODS → CSV / TSV / JSON`, `Markdown → HTML / TXT`, `SRT ↔ VTT ↔ TXT`, and `Base64` encode/decode.
- **Archives & Containers** (`zip 9.10`, `sevenz-rust2 0.30`, `tar`, `flate2`): `ZIP ↔ 7Z ↔ TAR ↔ TAR.GZ` create/extract/repack (Zip-Slip guarded), `DOCX / PPTX / ODT / EPUB → TXT` + embedded media extraction, `CBZ → PDF`, and binary split/rejoin.
- **Audio** (`symphonia 0.6`, `hound`, `flacenc`): Decode `MP3`, `WAV`, `FLAC`, `OGG`, and `MP4/M4A` audio tracks → export `WAV` / lossless `FLAC`.
- **Office Writers** (`rust_xlsxwriter`, `docx-rs`): `CSV / TSV / JSON → XLSX` (auto-fit columns, bold headers, numeric typing) and `Markdown / TXT → DOCX`.
- **Optimization & Privacy** (`oxipng`, `little_exif`): Lossless PNG optimization (never bloats) and EXIF/XMP/TIFF metadata stripping for `JPEG`, `PNG`, `WebP`, and `TIFF`.
- **PDF** (`lopdf 0.48.0` + built-in PDF writer): `Images → PDF`, `Merge PDFs`, `Split PDF pages`, `Strip PDF metadata`, `Inspect PDF`, and `Extract embedded JPEG images`.
- **Utilities:** Magic-byte detection (extension mismatch warnings), Merge CSV (header dedup) & Text, SHA-256 Duplicate Finder, two-phase Sequential Rename + Undo, parallel worker pool, atomic safe writes, local JSON history & settings under `%LOCALAPPDATA%\Anyvert\`, and single-instance named-pipe IPC.

## CLI Usage

```powershell
.\target\release\anyvert-cli.exe engines
.\target\release\anyvert-cli.exe inspect path\to\file
.\target\release\anyvert-cli.exe convert --to webp --jobs 4 img1.png img2.jpg
.\target\release\anyvert-cli.exe merge-pdf --out combined.pdf img1.png img2.png
.\target\release\anyvert-cli.exe merge-csv --out merged.csv part1.csv part2.csv
.\target\release\anyvert-cli.exe merge-text --out merged.txt a.txt b.txt
.\target\release\anyvert-cli.exe archive-create --out bundle.7z file1.txt file2.png
.\target\release\anyvert-cli.exe archive-extract --out-dir extracted bundle.7z
.\target\release\anyvert-cli.exe optimize-png --out-dir optimized img1.png img2.png
.\target\release\anyvert-cli.exe strip-meta --out-dir clean photo.jpg icon.png
.\target\release\anyvert-cli.exe dedup path\to\folder
.\target\release\anyvert-cli.exe rename --prefix photo --start 1 --apply *.jpg
```

## Building & Development

```powershell
. .\scripts\dev-shell.ps1
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo run --release -p anyvert-ui
```

See [docs/DESIGN_SYSTEM.md](docs/DESIGN_SYSTEM.md), [ARCHITECTURE.md](ARCHITECTURE.md), [ROADMAP.md](ROADMAP.md), and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

## License

Dual-licensed under `MIT OR Apache-2.0`.
