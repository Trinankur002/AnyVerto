# AnyVerto Conversion Architecture

This document defines the capability-driven conversion architecture introduced in `v0.4.0` (Phases 1–3).

## 1. Design Principles

1. **100% self-contained processing:** Every codec, parser, archive engine, XML/data serializer, PDF tool, vector emitter, 3D mesh converter, GIS converter, and font inspector is compiled directly into AnyVerto from pure-Rust crates (plus `libdeflate-sys` statically compiled via `oxipng`). Zero external runtime executables (`FFmpeg`, `LibreOffice`, `7-Zip`, `Pandoc`, `Ghostscript`, `Inkscape`, `Calibre`, `HandBrake`).
2. **Magic-byte detection first:** `anyvert-detect` inspects up to 16 KiB of leading content bytes before trusting file extensions, explicitly surfacing extension mismatches.
3. **Explicit directed conversion edges:** `EngineCapability::edges` enumerates real `(source, target, semantic, fidelity)` directed pairs instead of assuming the Cartesian product `input_formats × output_formats`. Both the GPUI UI and `anyvert-cli` derive valid targets dynamically from `EngineRegistry`.
4. **Honest operation semantics & fidelity:**
   - `OperationSemantic`: `Convert`, `Remux`, `Transcode`, `Rasterize`, `VectorConvert`, `TextExtract`, `DocumentRender`, `Serialize`, `ArchiveRepack`, `Compress`, `Decompress`, `MetadataTransform`, `StructuralConvert`, `GeometryConvert`, `GeospatialConvert`.
   - `ConversionFidelity`: `Lossless`, `Lossy`, `Structural`, `ExtractOnly`, `WithLimitations`, `Unsupported`, `NotMeaningful`.
5. **No silent data loss:** Non-obvious transformations (alpha flattening, single-frame GIF fallback on resize, JSON5 comment stripping, ASS/SSA tag stripping, OBJ geometry-only export, WGS84 CRS assumption, complex SVG paints omitted in vector PDF) emit explicit `ConversionWarning` messages.
6. **Zero phantom conversions:** An automated contract test (`every_declared_convert_edge_resolves_and_matrix_is_consistent`) guarantees every edge in `CompatibilityMatrix` resolves to an available engine.
7. **Atomic safe output planning:** Collision handling (`AutoRename`, `Skip`, `Overwrite`), source protection, Windows reserved device name sanitization, extended-length `\\?\` paths, temporary staging on the destination volume, and automatic cleanup on error or cancellation.

## 2. Layered Crate Structure

```text
anyvert-core      FileFormat (96 formats), FormatCapabilities,
                  OperationSemantic, ConversionFidelity, ConversionEdgeDescriptor,
                  ConversionOptions, safety/atomic staging, errors
anyvert-detect    Magic-byte sniffing (raster, vector, 2D CAD, Office, OLE2, archives,
                  XZ/GZIP/BZ2/LZ4/ZSTD/RAR, audio/video, fonts, GIS, e-books, subtitles)
anyvert-registry  Dynamic EngineRegistry, directed-edge resolution,
                  CompatibilityMatrix (JSON & Markdown generator)
anyvert-app       10 native engines + deep inspectors + video container probe + PDF/archive/dedup/rename tools
anyvert-win       Single-instance named-pipe IPC & Reveal in Explorer
anyvert-cli       Headless CLI with full tool parity + `matrix` & `inspect-deep`
anyvert-ui        GPUI 0.3.0 multi-theme desktop interface (5 design languages,
                  Light/Dark/System polarity, searchable Toolbox, deep inspectors,
                  per-file presets, Ctrl+K Command Palette)
```

## 3. Built-in Native Engines (10)

| Engine ID | Responsibility |
| :--- | :--- |
| `rust-image` | 17 raster/vector inputs (`JXL`, `DDS`, `Farbfeld`, `SVGZ`, ...) × 13 raster outputs (`image-rs` + `resvg` + `jxl-oxide`), animated `GIF`, crop/rotate/flip/bg-flatten |
| `rust-vector-pdf` | True vector-preserving `SVG` / `SVGZ` → PDF 1.4 via `usvg`, plus ASCII 2D `DXF` → `SVG` / `PDF` |
| `rust-data-markup` | RFC 4180 `CSV`/`TSV`, `JSON`, `JSONL`, `JSON5`, `TOML`, `YAML`, `XML`, `INI`, `MessagePack`, `CBOR`, `Base64`; `XLSX`/`XLS`/`ODS` multi-sheet read; `MD ↔ HTML ↔ TXT`; `SRT`/`VTT`/`SBV`/`LRC`/`ASS`/`SSA`/`TTML`/`SUB` subtitles |
| `rust-archive` | `ZIP`, `7Z`, `TAR`, `TAR.GZ`, `TAR.XZ`, `TAR.BZ2` (read), `RAR` (read) create/extract/repack/list/verify; `GZIP`/`XZ`/`LZMA`/`LZ4`/`Brotli` (R/W), `ZSTD`/`BZ2` (read); `DOCX`/`PPTX`/`ODT`/`EPUB` extract; `CBZ`/`CBT`/`CBR → PDF` |
| `rust-audio` | `MP3`, `WAV`, `FLAC`, `OGG`, `M4A`, `AIFF`, `CAF` (`ALAC`), and `MP4`/`M4V`/`MOV`/`MKV`/`WebM` audio → 16/24-bit `WAV` or lossless `FLAC` + `lofty` tag inspect + resample/channel mix/waveform |
| `rust-office-writer` | `CSV`/`TSV`/`JSON` → `XLSX`; `MD`/`TXT` → `DOCX` & paginated Helvetica PDF 1.4 |
| `rust-ebook-doc` | `FB2` → `TXT`/`MD`/`HTML`/`EPUB`; `MD`/`TXT`/`HTML` → `EPUB 3`; `RTF` → `TXT`; `inspect_epub` (with DRM detection) |
| `rust-mesh3d` | Triangle mesh `STL` ↔ `OBJ` ↔ `OFF` ↔ `PLY` ↔ `GLTF` ↔ `GLB` ↔ `3MF` + `inspect_mesh` |
| `rust-gis` | Geospatial vector `GeoJSON` ↔ `GPX` ↔ `KML` ↔ `KMZ` + read-only ESRI `SHP` (with `.prj` CRS check) + `inspect_gis` |
| `rust-font` | Pure-Rust `TTF`/`OTF ↔ WOFF 1.0` conversion + `TTC`/`OTC` face unpacking + `inspect_font` (`ttf-parser`) |

## 4. Deep Inspectors (Shared CLI & Backend)

- **PDF:** `inspect_pdf` (pages, version, encryption, Info metadata)
- **Images:** `inspect_image_metadata` (dimensions + EXIF tag summary via `little_exif`)
- **Audio / Video containers:** `inspect_audio` (codec, sample rate, channels, duration, tags)
- **Archives:** `list_archive_entries` & `verify_archive_integrity`
- **Spreadsheets:** `list_spreadsheet_sheets`
- **E-books:** `inspect_epub` (title, creator, language, identifier, chapters, DRM flag)
- **3D Meshes:** `inspect_mesh` (vertices, triangles, bounding box)
- **GIS:** `inspect_gis` (CRS, point/line counts, lon/lat bounds)
- **Fonts:** `inspect_font` (`ttf-parser` — faces, family, version, copyright, glyph count, tables, variable flag)

## 5. Regenerating the Compatibility Matrix

```powershell
.\anyverto-cli.exe matrix --markdown --out docs\FORMAT_COMPATIBILITY.md
.\anyverto-cli.exe matrix --json --out docs\format_matrix.json
```
