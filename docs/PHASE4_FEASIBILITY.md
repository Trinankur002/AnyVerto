# Phase 4A / 4B Technical Feasibility & R&D Report

This report documents what was **implemented in pure Rust** in `v0.5.0` and what remains **deferred, license-gated, or infeasible** under AnyVerto's zero-external-executable policy.

## 1. Implemented in `v0.5.0` (Zero External Apps)

| Domain | Added | Implementation | License |
| :--- | :--- | :--- | :--- |
| Images | `JXL` read-only decode → 13 raster outputs, pixel `crop`, `create_contact_sheet`, `split_tiff_pages` (page 1 helper) | `jxl-oxide 0.12.6`, `image 0.25.10` | MIT OR Apache-2.0 |
| Vector / 2D CAD | `DXF` ASCII 2D subset (`LINE`/`LWPOLYLINE`/`CIRCLE`/`ARC`) → `SVG` & vector `PDF` | Built-in pure Rust + `usvg` | MIT / MPL-2.0 |
| Archives & Streams | `TAR.BZ2` (read/list/verify/repack), `BZ2` (read), `ZSTD` (read), `LZ4` (R/W) | `bzip2-rs 0.1.2`, `ruzstd 0.9.1`, `lz4_flex 1.0.1` | MIT / Apache-2.0 |
| Audio | `CAF` (incl. `ALAC`), `M4V`, `MOV` audio decode; `lofty` tag inspection; linear sample-rate conversion (`audio_sample_rate`), mono/stereo mixdown (`audio_channels`), waveform peak extraction | `symphonia 0.6.1`, `lofty 0.26.0` | MPL-2.0 / MIT OR Apache-2.0 |
| Video Containers | Dedicated `inspect_video_container` (`MP4`/`M4V`/`MOV` ISO BMFF `ftyp`/`moov`/`mvhd` + `MKV`/`WebM` EBML probe) | Built-in pure Rust + `symphonia` | MIT / MPL-2.0 |
| Subtitles | `TTML`/`DFXP` (R/W) and MicroDVD text `.sub` (R/W w/ 25 fps assumption warning) | Built-in pure Rust + `roxmltree` | MIT / Apache-2.0 |
| Structured Data | `MessagePack` (`.msgpack`/`.mpk` R/W) & `CBOR` (`.cbor` R/W) | `rmp-serde 1.3.1`, `ciborium 0.2.2` | MIT / Apache-2.0 |
| 3D Meshes | `PLY` (ASCII + binary LE R/W), `GLTF` (embedded JSON R/W), `GLB` (binary glTF 2.0 R/W), `3MF` (ZIP + XML R/W) | Built-in pure Rust + `zip` + `roxmltree` | MIT / Apache-2.0 |
| GIS | `SHP` (read-only ESRI Shapefile Point/PolyLine/Polygon → `GeoJSON`/`GPX`/`KML`/`KMZ` w/ sibling `.prj` CRS warning) | Built-in pure Rust | MIT / Apache-2.0 |
| Fonts | `TTF`/`OTF ↔ WOFF 1.0` (zlib SFNT container) + `unpack_ttc_faces` | Built-in pure Rust + `flate2` + `ttf-parser` | MIT / Apache-2.0 |

## 2. Deferred / Requires Explicit Approval or Feature-Gating

| Candidate | Status | Reason & Recommendation |
| :--- | :--- | :--- |
| **`AVIF` (`ravif` / `rav1e`)** | Deferred | Pure-Rust `rav1e` encoder adds significant compile time, binary size, and slow CPU encoding. Recommend shipping behind an optional Cargo feature or lazy build profile after measuring binary growth. |
| **`HEIC` / `HEIF`** | Deferred (Legal) | Relies on HEVC patent licensing and less mature pure-Rust decoders. Requires legal/licensing review before bundling. |
| **Camera `RAW` (`rawler`)** | Deferred (License) | `rawler` is `LGPL-2.1`. Static linking in a noncommercial/closed-redistribution product requires explicit LGPL compliance review. Never claim write-back with sensor data. |
| **Lossy `MP3` / `Opus` encoding** | R&D | Pure-Rust encoders (`shine-rs`, `mousiki`/`opus-pure`) need acoustic quality verification and RFC 7845 muxing tests before shipping. `AAC` encoding in pure Rust remains infeasible. |
| **`PDF → PNG` (`hayro`)** | R&D | Evaluate `hayro` (pure Rust) against real-world fonts, CJK glyphs, and shadings. Reject `pdfium-render` unless external `pdfium.dll` bundling is explicitly approved. |
| **`AV1` video (`rav1d` / `rav1e`)** | R&D | Patent-free codec path for a future `rust-video` subsystem. First step is `MP4`/`MKV` remuxing (zero transcoding) and `MJPEG`/`GIF` preview frames. Full `H.264`/`H.265` transcoding remains out of scope without external tools. |
| **`Parquet` / `Arrow` / `Feather`** | Deferred (Size) | Apache-2.0 pure Rust, very large compile & binary footprint. Add behind an optional Cargo feature (`--features scientific`) so standard portable builds stay lightweight. |
| **Parametric CAD (`STEP`, `IGES`, `IFC`, `DWG`)** | Long-term R&D | Closed specs (`DWG`) or heavy B-rep kernels (`truck`). Never claim editable parametric round-trips from mesh conversions. |
| **Medical / Scientific (`DICOM`, `NIfTI`, `FITS`)** | Long-term R&D | Must guarantee full preservation of patient/dimensional metadata; isolate in a dedicated engine when pursued. |
| **`WOFF2` encoding** | Deferred | Decoding is feasible in pure Rust (`wuff`), while encoding requires full glyph stream transforms. |
| **Lossy `WebP` encoding** | Deferred | `image 0.25` writes lossless WebP only; lossy WebP requires evaluating a pure-Rust VP8 intra encoder or static C `libwebp`. |
| **Multi-page `TIFF` full iteration** | Deferred | `image 0.25`'s `TiffDecoder` wrapper does not expose `seek_to_image`; switching `split_tiff_pages` directly to the `tiff` crate unlocks full multi-IFD extraction. |
