# Third-Party Licenses

AnyVerto itself is licensed under `PolyForm-Noncommercial-1.0.0` (source-available, non-commercial use only; see `LICENSE`).

AnyVerto ships **zero external third-party applications**. All active functionality is compiled directly from the Rust crates listed below.

## Direct Workspace Dependencies

| Crate | Version | Purpose | License |
| :--- | :--- | :--- | :--- |
| `gpui` / `gpui_platform` | `=0.3.0` | GPU-accelerated native desktop UI | Apache-2.0 |
| `image` | `=0.25.10` | Pure-Rust raster images (`png`, `jpeg`, `webp`, `gif`, `bmp`, `tiff`, `ico`, `qoi`, `tga`, `pnm`, `hdr`, `exr`, `dds`, `ff`) | MIT OR Apache-2.0 |
| `jxl-oxide` | `=0.12.6` | Pure-Rust JPEG XL (`.jxl`) decoder | MIT OR Apache-2.0 |
| `resvg` / `usvg` / `tiny-skia` | `=0.49.0` / `=0.12.0` | Pure-Rust SVG rasterization & vector path extraction | MPL-2.0 / MIT |
| `zip` | `=9.10.1` | Pure-Rust ZIP (`deflate-flate2-zlib-rs`), Office/EPUB/CBZ/KMZ/3MF containers | MIT |
| `sevenz-rust2` | `=0.30.0` | Pure-Rust `.7z` archive compression & extraction (LZMA2) | Apache-2.0 |
| `unrar` / `unrar_sys` | `=0.5.8` | Statically compiled RAR4/RAR5 **read/extract only** (RARLAB UnRAR source; **not** open-source creation) | MIT OR Apache-2.0 (wrapper) / RARLAB UnRAR license (C++ source) |
| `lzma-rust2` | `=0.27.0` | Pure-Rust XZ / LZMA / TAR.XZ compression & extraction | Apache-2.0 |
| `bzip2-rs` | `=0.1.2` | Pure-Rust Bzip2 (`.bz2` / `.tar.bz2`) decompression | MIT/Apache-2.0 |
| `ruzstd` | `=0.9.1` | Pure-Rust Zstandard (`.zst`) decompression | MIT |
| `lz4_flex` | `=1.0.1` | Pure-Rust LZ4 frame compression & decompression | MIT |
| `brotli` | `=8.0.4` | Pure-Rust Brotli single-stream compression & extraction | BSD-3-Clause / MIT |
| `tar` / `flate2` | `=0.4.47` / `=1.2.0` | Pure-Rust TAR / TAR.GZ / GZIP / SVGZ / CBT / WOFF 1.0 | MIT OR Apache-2.0 |
| `symphonia` | `=0.6.1` | Pure-Rust audio decoding (`MP3`, `WAV`, `FLAC`, `OGG`, `AAC`/`MP4`/`M4A`, `AIFF`, `CAF`/`ALAC`, `M4V`/`MOV`/`MKV`/`WebM` audio) | MPL-2.0 |
| `lofty` | `=0.26.0` | Pure-Rust audio metadata tag inspection (ID3v1/v2, Vorbis, MP4, RIFF, AIFF) | MIT OR Apache-2.0 |
| `hound` / `flacenc` | `=3.5.1` / `=0.5.1` | Pure-Rust 16/24-bit WAV & lossless FLAC encoding | Apache-2.0 |
| `rust_xlsxwriter` | `=0.107.0` | Pure-Rust `CSV/TSV/JSON → XLSX` writer | MIT OR Apache-2.0 |
| `docx-rs` | `=0.4.22` | Pure-Rust `Markdown/TXT → DOCX` writer | MIT |
| `oxipng` | `=10.2.1` | Lossless PNG optimization (statically compiled with `zopfli` & `libdeflate`) | MIT |
| `little_exif` | `=0.6.23` | EXIF/XMP/TIFF metadata inspection & stripping (`JPEG`, `PNG`, `WebP`, `TIFF`) | MIT OR Apache-2.0 |
| `lopdf` | `=0.48.0` | Pure-Rust PDF merge, split, rotate, inspect, text extract, metadata strip, image extract | MIT |
| `calamine` | `=0.41.0` | Pure-Rust XLSX / XLSM / XLSB / XLS / ODS spreadsheet reading | MIT |
| `pulldown-cmark` | `=0.13.6` | Pure-Rust Markdown → HTML / TXT / PDF / EPUB | MIT |
| `quick-xml` | `=0.42.0` | Pure-Rust XML streaming parser (XML ↔ JSON, Office/EPUB text extraction) | MIT |
| `roxmltree` | `=0.21.3` | Pure-Rust XML DOM parser (FB2, EPUB OPF, GPX, KML, TTML, 3MF) | MIT OR Apache-2.0 |
| `ttf-parser` | `=0.25.1` | Pure-Rust TTF / OTF / TTC font metadata inspection | MIT OR Apache-2.0 |
| `rmp-serde` | `=1.3.1` | Pure-Rust MessagePack serialization/deserialization | MIT |
| `ciborium` | `=0.2.2` | Pure-Rust CBOR serialization/deserialization | Apache-2.0 |
| `encoding_rs` | `=0.8.44` | Pure-Rust character encoding transcoding (UTF-8/16, Windows-1252, Shift-JIS) | (Apache-2.0 OR MIT) AND BSD-3-Clause |
| `base64` | `=0.23.1` | Base64 encoding & decoding | MIT OR Apache-2.0 |
| `toml` / `serde` / `serde_json` | `=1.2.3` / `=1.0.230` / `=1.0.157` | Data serialization, JSON/JSONL/TOML conversion, config/history | MIT OR Apache-2.0 |
| `jiff` | `=0.2.46` | Local timestamp formatting | MIT OR Unlicense |
| `tempfile` | `=3.27.0` | Atomic temporary staging files | MIT OR Apache-2.0 |
| `thiserror` | `=2.0.27` | Structured error types | MIT OR Apache-2.0 |
| `windows-sys` | `=0.61.2` | Single-instance named-pipe IPC | MIT OR Apache-2.0 |
| `embed-resource` | `=3.0.12` | Build-script Windows `.rc` application icon & `VERSIONINFO` embedding | MIT |

## Transitive Dependency Audit (`cargo metadata`, 690 External Packages)

Resolved across `Cargo.lock` for `windows-x64`:
- **Total third-party crates**: **690** external packages (`697` including the 7 workspace crates).
- **License breakdown**: Permissive / weak-copyleft SPDX expressions (`MIT OR Apache-2.0`: 320, `MIT`: 125, `Apache-2.0 OR MIT`: 60, `Apache-2.0`: 34, `MIT/Apache-2.0`: 26, `Unicode-3.0`: 22, `MPL-2.0`: 17, `Zlib`/`BSD`/`ISC`/`Unlicense`/`CC0`: 85, dual `Apache-2.0 OR GPL-2.0-only`: 1 chosen under Apache-2.0).
- **No unexpected copyleft-only crates**: Zero GPL-only or missing-license crates; `unrar`/`unrar_sys` remains extract-only under RARLAB's UnRAR license as noted above.
