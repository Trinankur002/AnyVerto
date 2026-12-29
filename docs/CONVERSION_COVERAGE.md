# AnyVerto Conversion Coverage & Gap Analysis

> **Baseline audited:** commit `f759ef8` (`v0.3.0`) on branch `main`.
> **Policy:** 100% self-contained offline processing. External runtime wrappers (FFmpeg, LibreOffice, 7-Zip, ImageMagick, Pandoc, Ghostscript, Inkscape, Calibre, HandBrake) are explicitly prohibited.
> **Scope note:** This document distinguishes *extension recognition*, *magic-byte detection*, *read*, *write*, and *real implemented conversion paths*. A format is only counted as supported when an actual compiled processing path exists.

---

## 1. Executive Baseline Summary (`v0.3.0`)

| Metric | Count | Notes |
| :--- | :---: | :--- |
| `FileFormat` variants (excl. `Unknown`) | **46** | Defined in `crates/anyvert-core/src/format.rs` |
| Recognized-only formats (no converter) | **6** | `Gzip`, `Zstd`, `Rar`, `Mkv`, `Webm`, `Html` (output-only) |
| Active `Operation::Convert` input formats | **39** | **40** including standalone `PDF` utilities |
| Active `Operation::Convert` output formats | **31** | Includes `PDF` (via `CBZ → PDF` + standalone tools) |
| Working registered `Convert` directed edges | **229** | `156` image + `41` data/markup + `17` archive/doc + `10` audio + `5` office write |
| Declared Cartesian edges that currently **fail** | **10** | See §2.3 (truthfulness bugs in `EngineRegistry`) |
| Standalone non-registry utilities | **18** | PDF ops, `oxipng`, `little_exif`, archive create/extract, chunk split/rejoin, CSV/TXT merge, SHA-256 dedup, rename/undo |
| Built-in engines | **5** | `rust-image`, `rust-data-markup`, `rust-archive`, `rust-audio`, `rust-office-writer` |
| External runtime dependencies | **0** | `libdeflate-sys` (via `oxipng`) compiles statically from C source; zero DLLs/EXEs |

### Industry Landscape Benchmark

Public web converters (CloudConvert, Convertio, Zamzar, FreeConvert, Online-Convert) and specialist desktop tools (XnConvert, HandBrake, Subtitle Edit) typically advertise 200–300+ formats and thousands of pairwise combinations. In practice, those catalogs collapse into **15 functional domains** backed by a smaller core of engines:

- **CloudConvert / Convertio / Zamzar** rely primarily on FFmpeg, ImageMagick, LibreOffice, Ghostscript, Calibre, and CAD/font utilities on server farms.
- **XnConvert** defines the desktop bar for batch raster pipelines (transforms, color management, ICC, metadata preservation, RAW read).
- **HandBrake** defines the UX benchmark for container/codec/preset video transcoding.
- **Subtitle Edit** defines the bar for timed-text conversion, timing shift, FPS sync, encoding fixes, and styling awareness.

AnyVerto should compete on **offline privacy, native speed, honest conversion semantics, and zero-bloat UX**, not on inflated Cartesian pair counts.

---

## 2. Current Engine Inventory & Exact Audit Findings

### 2.1 Active Registered Engines (`anyvert-app`)

| Engine ID | Crates | License | Inputs | Outputs | Directed Edges | Key Limitations |
| :--- | :--- | :--- | :--- | :--- | :---: | :--- |
| `rust-image` | `image 0.25.10`, `resvg 0.49.0`, `usvg 0.49.0`, `tiny-skia 0.12.0` | MIT OR Apache-2.0 / MPL-2.0 | 13 (`PNG`, `JPEG`, `WebP`, `GIF`, `BMP`, `TIFF`, `ICO`, `QOI`, `TGA`, `PNM`, `HDR`, `EXR`, `SVG`) | 12 (all above except `SVG`) | **156** | WebP encode is lossless-only; GIF/WebP export writes frame 1 only; alpha flattened to white on `JPEG`/`BMP`/`PNM`/`HDR`; EXIF & ICC profiles dropped on re-encode; ICO capped at 256×256. |
| `rust-data-markup` | `calamine 0.41.0`, `pulldown-cmark 0.13.6`, `toml 1.2.3`, `serde_json`, `base64` | MIT OR Apache-2.0 | 12 (`CSV`, `TSV`, `JSON`, `JSONL`, `TOML`, `XLSX`, `ODS`, `Markdown`, `SRT`, `VTT`, `TXT`, `Base64`) | 10 (`CSV`, `TSV`, `JSON`, `JSONL`, `TOML`, `HTML`, `TXT`, `SRT`, `VTT`, `Base64`) | **41** *(working)* | `XLSX`/`ODS` export first sheet only; `JSON → CSV/TSV` requires array of flat objects; 6 declared pairs unimplemented (see §2.3). |
| `rust-archive` | `zip 9.10.1`, `sevenz-rust2 0.30.0`, `tar 0.4.47`, `flate2 1.2.0` | MIT / Apache-2.0 | 9 (`ZIP`, `7Z`, `TAR`, `TAR.GZ`, `DOCX`, `PPTX`, `ODT`, `EPUB`, `CBZ`) | 6 (`ZIP`, `7Z`, `TAR`, `TAR.GZ`, `TXT`, `PDF`) | **17** *(working)* | Text extraction is basic XML tag stripping (misses numeric entities like `&#8217;`); 4 declared self-repack pairs unimplemented (see §2.3). |
| `rust-audio` | `symphonia 0.6.1` (`mp3`, `aac`, `isomp4` + defaults), `hound 3.5.1`, `flacenc 0.5.1` | MPL-2.0 / Apache-2.0 | 5 (`MP3`, `WAV`, `FLAC`, `OGG`, `MP4`) | 2 (`WAV`, `FLAC`) | **10** | Decode-only for lossy inputs; exports 16-bit PCM `WAV` or lossless `FLAC`; no sample-rate/channel/bitrate controls; no trimming; metadata discarded. |
| `rust-office-writer` | `rust_xlsxwriter 0.107.0`, `docx-rs 0.4.22`, `pulldown-cmark` | MIT OR Apache-2.0 | 5 (`CSV`, `TSV`, `JSON`, `Markdown`, `TXT`) | 2 (`XLSX`, `DOCX`) | **5** | `JSON → XLSX` expects flat array of objects; `Markdown → DOCX` covers headings, paragraphs, bullets, bold/italic (no tables/images/links yet). |

### 2.2 Standalone Utilities (Outside `EngineRegistry`)

| Module | Function(s) | Formats / Scope | UI | CLI |
| :--- | :--- | :--- | :---: | :---: |
| `pdf_merge.rs` | `combine_images_to_pdf` | Raster images → PDF 1.4 (`DCTDecode` JPEG streams) | Yes | Yes (`merge-pdf`) |
| `pdf_engine.rs` | `inspect_pdf`, `merge_pdfs`, `split_pdf_pages`, `strip_pdf_metadata`, `extract_pdf_images` | PDF (`lopdf 0.48.0`); JPEG-only embedded image extraction | Partial (Smart Actions) | No |
| `optimize_engine.rs` | `optimize_png_lossless` | PNG (`oxipng 10.2.1` preset 3, `zopfli`, `libdeflate`) | Yes | Yes (`optimize-png`) |
| `optimize_engine.rs` | `strip_image_metadata` | `JPEG`, `PNG`, `WebP`, `TIFF` (`little_exif 0.6.23`) | Yes | Yes (`strip-meta`) |
| `archive_engine.rs` | `create_*`, `extract_*_safe` | `ZIP`, `7Z`, `TAR`, `TAR.GZ` (Zip-Slip guarded) | Create ZIP only | Yes (`archive-create`, `archive-extract`) |
| `archive_engine.rs` | `extract_container_media` | `DOCX`, `PPTX`, `XLSX`, `ODT` embedded media | Yes (Smart Action) | No |
| `archive_engine.rs` | `split_file_chunks`, `rejoin_file_chunks` | Any binary file (`.part001`…) | No | No |
| `text_engine.rs` | `merge_csv_files`, `merge_text_files` | `CSV` (header dedup), `TXT`/`MD` | Yes | Yes (`merge-csv`, `merge-text`) |
| `dedup.rs` | `find_duplicates`, `sha256_file` | Any files (size → 64 KiB SHA-256 → full SHA-256) | Yes | Yes (`dedup`) |
| `rename.rs` | `plan_sequential_rename`, `apply_rename_plan`, `undo_rename_plan` | Any files (2-phase Windows-safe temp swap) | Yes | Yes (`rename`) |

### 2.3 Concrete Truthfulness & Detection Bugs Found in Audit

These should be fixed **first** in Phase 1 before adding new formats:

1. **Over-declared `EngineCapability` Cartesian pairs (10 failing pairs):**
   - `DataMarkupEngine`: declares `TOML → {TOML, JSONL, CSV, TSV}` and `JSONL → {JSONL, TOML}`, all 6 fail in `execute_to_stage()` with `UnsupportedConversion`.
   - `PureArchiveEngine`: declares `ZIP → ZIP`, `7Z → 7Z`, `TAR → TAR`, `TAR.GZ → TAR.GZ`, all 4 fail in `execute_to_stage()`.
2. **Semantic bug on `Base64 → Base64`:** `execute_to_stage()` runs the `source_format == Base64` decode branch instead of validating/normalizing Base64.
3. **`.m4a` missing from `FileFormat::from_extension`:** `README` advertises `MP4/M4A` audio decoding and `symphonia` (`isomp4`) supports it, yet `.m4a` maps to `Unknown` and triggers `extension_mismatch` warnings when sniffed as `ftyp` (`Mp4`).
4. **Legacy `.xls` detection gap:** `FileFormat::from_extension("xls")` maps to `Xlsx` (which `calamine` reads), yet `anyvert-detect` has no OLE2 CFBF signature (`D0 CF 11 E0 A1 B1 1A E1`), so `.xls` is flagged `Unknown`.
5. **`strip_image_metadata` relies on file extension** instead of magic-byte `FileFormat`.
6. **`extract_container_media` lacks collision handling** when two subfolders hold identically named media files.
7. **`extract_container_text` misses numeric XML entities** (`&#39;`, `&#x2019;`) and does not handle quoted `>` inside XML attributes.
8. **UI vs CLI skew:** `pdf-merge`, `pdf-split`, `pdf-strip-meta`, `office-extract-media`, `split_file_chunks`, and `rejoin_file_chunks` are missing from `anyvert-cli`.
9. **Single-model registry limitation:** `EngineRegistry` has no directed-edge graph, no operation semantic enum (e.g., `Rasterize` vs `VectorConvert` vs `TextExtract` vs `ArchiveRepack` vs `Transcode`), no lossless/lossy annotation per edge, and no per-format capability flags (`can_read`, `can_write`, `can_inspect`, `can_preview`, `preserves_metadata`, `preserves_animation`, `preserves_alpha`, `multipage_or_multitrack`).

---

## 3. Complexity & Priority Legend

**Complexity Classification**
- **Easy:** Pure-Rust crate already in workspace or mature/tiny pure-Rust crate, clean read/write API, low memory/build impact.
- **Moderate:** Requires new pure-Rust dependency, format-specific options, careful edge-case handling, or non-trivial UI/schema work.
- **Complex:** Substantial format complexity, lossy encoder tuning, multi-page/multi-frame pipelines, or C-source compilation / patent / licensing review.
- **Specialized Project:** Requires a dedicated subsystem/engine (video transcoding, parametric CAD, 3D rendering, Office layout engine, medical/scientific viewers).
- **Not Feasible (Current Constraints):** Proprietary undocumented formats, DRM-protected formats, or no viable self-contained non-external implementation.

**Priority**
- **P0:** Immediate bug fix / architecture foundation (Phase 1 / v0.4.0).
- **P1:** High user value, practical pure-Rust path (Phase 2).
- **P2:** Specialized high-value tools (Phase 3).
- **P3:** Long-term subsystem R&D (Phase 4).
- **P4:** Low priority / niche / deferred / infeasible.

---

## 4. Category-by-Category Format Coverage Matrix (A–O)

### A. Raster Images

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `PNG` (`.png`) | Lossless raster + alpha | Yes | Yes | **Supported** + `oxipng` + `little_exif` strip | Existing (`image`, `oxipng`, `little_exif`) | Preserve EXIF/ICC optional in v0.4 | — | — |
| `JPG`/`JPEG` (`.jpg`, `.jpeg`, `.jpe`, `.jfif`) | Lossy photo raster | Yes | Yes | **Supported** + `little_exif` strip | Existing (`image`, `little_exif`) | No alpha; EXIF dropped on re-encode | — | — |
| `WebP` (`.webp`) | Modern web raster | Yes | Lossless only | **Supported** + `little_exif` strip | `webp` / `libwebp-sys`? Evaluate lossy pure-Rust vs static C | `image 0.25` writes lossless WebP only; animation single-frame | Moderate (lossy/anim) | P1 |
| `GIF` (`.gif`) | Indexed animation raster | Frame 1 | Frame 1 | **Supported** (static) | Existing `image` `GifDecoder`/`GifEncoder` frames API | Add multi-frame animation preservation | Easy–Moderate | P1 |
| `BMP` (`.bmp`, `.dib`) | Windows bitmap | Yes | Yes | **Supported** | Existing (`image`) | No alpha in encoder | — | — |
| `TIFF`/`TIF` (`.tif`, `.tiff`) | Print/archival raster | Page 1 | Page 1 | **Supported** + `little_exif` strip | Existing `tiff` crate (multi-page API) | Add multi-page TIFF split/extract/create | Moderate | P2 |
| `ICO` (`.ico`) | Windows icon | Yes | Yes (≤256px) | **Supported** | Existing (`image`) | Multi-size icon packing enhancement possible | Easy | P2 |
| `CUR` (`.cur`) | Windows cursor | No | No | Missing | Custom header around `ICO` (hotspot bytes) | Very small format extension | Easy | P4 |
| `TGA` (`.tga`) | Truevision Targa | Yes | Yes | **Supported** | Existing (`image`) | Weak magic signature (footer-based) | — | — |
| `QOI` (`.qoi`) | Quite OK Image | Yes | Yes | **Supported** | Existing (`image`) | Complete | — | — |
| `PNM` (`.pnm`, `.pbm`, `.pgm`, `.ppm`, `.pam`) | Netpbm family | Yes | PPM binary | **Supported** (`.pam` missing ext) | Existing (`image` `pnm` codec) | Add `.pam` ext + subtype options | Easy | P4 |
| `HDR` (`.hdr`) | Radiance RGBE HDR | Yes | Yes | **Supported** | Existing (`image`) | Tone-mapping missing for LDR export | Moderate (tonemap) | P2 |
| `EXR` (`.exr`) | OpenEXR HDR | Yes | Yes | **Supported** | Existing (`image` / `exr`) | Tone-mapping & multi-layer missing | Moderate (tonemap) | P2 |
| `DDS` (`.dds`) | DirectDraw Surface (GPU) | No | No | Missing | `image` `dds` feature (decode-only) / `ddsfile` | BCn block compression write is complex | Easy (read) | P2 |
| `AVIF` (`.avif`) | AV1 still image | No | No | Missing | `ravif` (pure Rust, MIT/BSD) + `avif-decode` / `avif-parse` / `image` `avif-native` | `rav1e` encode is slow/heavy CPU; lazy option + binary size check required | Complex | P1 |
| `HEIC`/`HEIF` (`.heic`, `.heif`) | Apple/MPEG still image | No | No | Missing | `heic-decoder` / `heic-rs` (decode), `heifer` (check maturity & HEVC patents) | Patent licensing & crate maturity require careful review before adoption | Complex / Legal | P1 |
| `JXL` (`.jxl`) | JPEG XL | No | No | Missing | `jxl-oxide` (mature pure-Rust decoder, MIT/Apache-2.0); `jxl-encoder` (newer) | Decode is ready; encode still maturing | Moderate (read) / Complex (write) | P1 |
| `PCX`/`DCX`, `FAX`/`G3`/`G4`, `WBMP`, `SGI`/`SUN`/`RAS` | Legacy/fax rasters | No | No | Missing | Custom small decoders or `image` `farbfeld` | Low modern demand; `fax` crate exists for CCITT G3/G4 | Moderate | P4 |
| Camera RAW (`DNG`, `CR2`, `CR3`, `CRW`, `NEF`, `NRW`, `ARW`, `SRF`, `SR2`, `RAF`, `ORF`, `RW2`, `PEF`, `ERF`, `MRW`, `3FR`, `DCR`, `RAW`) | Sensor RAW | No | **No** (never claim write-back) | Missing | `rawler` (pure Rust, LGPL-2.1 — verify dynamic/license acceptability!) | LGPL-2.1 licensing & demosaicing/color matrices; decode-to-raster only | Complex | P2 |

**Missing image operations:** crop, rotate (90/180/270 + EXIF orient), flip, background flatten color picker, ICC profile preserve/convert, contact sheet generation, metadata viewer (read EXIF/XMP/IPTC, not just strip).

---

### B. Vector Graphics

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `SVG` (`.svg`) | Scalable Vector Graphics | Yes (rasterize) | No | **Rasterize only** (`resvg` → 12 raster formats) | Add `svg2pdf` (pure Rust, MIT/Apache-2.0, uses existing `usvg`) | `svg2pdf` preserves true vectors in PDF! | Easy | P1 |
| `SVGZ` (`.svgz`) | Gzip-compressed SVG | No | No | Missing | Existing `flate2` + `usvg` + `svg2pdf` | Trivial decompress-then-parse wrapper | Easy | P1 |
| `PDF` (vector pages → raster) | Render PDF pages to images | No | No | Missing | `hayro` (pure Rust PDF rasterizer; evaluate maturity) or `pdfium-render` (requires bundling `pdfium.dll` — avoid external DLL unless explicitly approved) | Pure-Rust rendering is active R&D; test real-world font/shading fidelity | Complex | P2 |
| `DXF` (`.dxf`) | AutoCAD Drawing Exchange | No | No | Missing | `dxf` crate (pure Rust, MIT) or `caddyrust` | `DXF → SVG/PDF/PNG` subset achievable; full hatch/text/block fidelity is hard | Moderate–Complex | P2 |
| `EMF`/`WMF` (`.emf`, `.wmf`) | Windows Metafiles | No | No | Missing | `emf-core` / `wmf-core` (`metafile-rs`, pure Rust) → SVG | Legacy Office graphics; verify fidelity | Moderate | P3 |
| `EPS`/`PS` (`.eps`, `.ps`) | Encapsulated PostScript / PS | No | No | Missing | Basic vector SVG→EPS writer is feasible; full PS **reader** is a full PostScript VM | PostScript interpreter without Ghostscript is massive | Easy (SVG→EPS) / Not Feasible (full PS read) | P4 |
| `AI` (`.ai`) | Adobe Illustrator | No | No | Missing | Modern `.ai` often embeds a PDF stream (`lopdf`/`hayro` partial) | Proprietary legacy AI8 and editing features unsupported | Not Feasible (full) | P4 |
| `CDR`, `CGM`, `ODG` | CorelDRAW / CGM / OpenDocument Graphics | No | No | Missing | `ODG` is ZIP+XML (partial text/inspect); `CDR`/`CGM` proprietary/legacy | No mature pure-Rust renderers | Not Feasible / P4 | P4 |

---

### C. Audio

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `MP3` (`.mp3`) | MPEG Layer III | Yes | No | **Read only** (`symphonia` → `WAV`/`FLAC`) | `shine-rs` (pure Rust MP3 encoder) or `rusty_mp3` — evaluate audio quality & license | Check quality vs reference LAME before shipping | Moderate–Complex | P1 |
| `WAV` (`.wav`) | RIFF PCM | Yes | Yes (16-bit) | **Supported** | Existing `hound`; extend to 24/32-bit float/int, resample (`rubato`), channel mix | Add trim/split/merge & waveform peak extraction | Easy | P1 |
| `FLAC` (`.flac`) | Free Lossless Audio | Yes | Yes (16-bit) | **Supported** | Existing `flacenc`; add 24-bit & Vorbis comment tags | Currently strips tags | Easy | P1 |
| `OGG` / `OGA` (`.ogg`, `.oga`) | Ogg Vorbis container | Yes | No | **Read only** | Investigate pure-Rust Vorbis encoders (immature) | Prefer Opus in Ogg first | Complex | P2 |
| `OPUS` (`.opus`) | Modern speech/music codec | No | No | Missing | `symphonia` `opus` feature (read); `mousiki` or `opus-pure` (pure-Rust encode — audit maturity!) | Test quality, RFC 7845 muxing, Windows build | Complex | P1 |
| `AAC` / `M4A` (`.aac`, `.m4a`) | Advanced Audio Coding | Partial (`Mp4` only!) | No | **`.m4a` ext bug**; `symphonia` decodes AAC-LC | Fix `.m4a` mapping first; pure-Rust AAC **encoder** essentially unavailable | Honest gap: AAC encode remains not yet feasible in pure Rust | Easy (read fix) / Not Feasible (pure-Rust encode) | P0 (fix) / P4 (enc) |
| `AIFF` / `AIF` (`.aiff`, `.aif`) | Apple Interchange Audio | No | No | Missing | Enable `symphonia` `aiff` feature; simple PCM writer | Clean low-effort expansion | Easy | P1 |
| `CAF` (`.caf`) | Apple Core Audio Format | No | No | Missing | Enable `symphonia` `caf` feature | Decode-only | Easy | P2 |
| `ALAC` (in `.m4a`/`.caf`) | Apple Lossless | No | No | Missing | Enable `symphonia` `alac` feature | Decode-only | Easy | P2 |
| `WMA`, `AMR`, `AC3`, `MP2`, `APE`, `WV`, `TTA`, `TAK`, `MPC`, `RA`, `SPX`, legacy (`VOC`, `VOX`, `8SVX`, `AVR`, `CVSD`, `NIST`, `IRCAM`, `PAF`, `PVF`, `W64`, `WVE`, `GSM`, `XA`, etc.) | Legacy / specialized codecs | No | No | Missing | `symphonia` covers `mp2` (`mpa`), `adpcm`; `au` & `w64` are trivial PCM containers; others lack pure-Rust codecs | Focus on `AU`/`W64`/`MP2` only after core codecs | Easy (`AU`/`W64`) / Not Feasible (proprietary) | P4 |

**Missing audio operations:** audio metadata inspection (`lofty` pure-Rust crate for ID3/Vorbis/MP4/FLAC tags), sample-rate conversion (`rubato`), mono/stereo mixdown, 16/24/32-bit selection, trim/split/merge, waveform preview.

---

### D. Video

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `MP4` / `M4V` (`.mp4`, `.m4v`) | ISOBMFF container | Audio track only | No | **Audio extract only** (`symphonia`) | `mp4` / `muxide` / `mp4e` (pure-Rust muxing) | Remuxing feasible before transcoding | Specialized | P3 |
| `MKV` (`.mkv`) | Matroska container | Detected only | No | **Recognized only** | `matroska-demuxer` / `symphonia` `mkv` | Container inspection & audio extract feasible | Moderate (audio) / Specialized (video) | P2–P3 |
| `WebM` (`.webm`) | VP8/VP9/AV1 in EBML | Detected only | No | **Recognized only** | Same as MKV | Audio extract (Opus/Vorbis) feasible | Moderate (audio) / Specialized (video) | P2–P3 |
| `MOV`, `AVI`, `WMV`, `FLV`, `MPG`/`MPEG`, `3GP`, `3G2`, `TS`/`MTS`/`M2TS`, `VOB`, `OGV`, `ASF`, `MXF`, `RM`/`RMVB`, `F4V`, `MOD`, `TOD`, `WTV` | Video containers | No | No | Missing | No unified pure-Rust demuxer covering all | Focus strictly on `MP4`/`MKV`/`WebM` first | Specialized / Not Feasible (proprietary) | P3–P4 |
| Codecs: `AV1` | Royalty-free video codec | No | No | Missing | `rav1e` (pure-Rust encode, very slow), `rav1d` (Rust port of `dav1d` decode, check Windows build/asm) | Patent-free; high CPU & binary size impact | Specialized Project | P3 |
| Codecs: `H.264`/`AVC`, `H.265`/`HEVC`, `VP8`, `VP9`, `MPEG-2/4`, `Theora`, `MJPEG`, `ProRes`, `DNxHD/HR`, `Xvid` | Video codecs | No | No | Missing | `openh264` (C++ wrapper, patent/license considerations); `VP9`/`HEVC` lack mature pure-Rust encoders | Patent royalties (`HEVC`, `H.264`) and lack of pure-Rust codecs make full HandBrake parity impractical without external tools | Specialized / Not Feasible | P3–P4 |

**Honest recommendation:** Keep Video as an **isolated future subsystem (`P3`)**: start with metadata/stream inspection, audio-track extraction (`MKV`/`WebM`/`MOV` in addition to `MP4`), and MP4/MKV container remuxing, then evaluate `rav1d` + `rav1e` (or MJPEG/GIF export) independently. Never wrap `ffmpeg.exe`.

---

### E. Documents & PDF

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `PDF` (`.pdf`) | Portable Document Format | Inspect / merge / split / strip / extract JPEG | From images / merge / split | **Standalone tools** (not in `EngineRegistry`) | Existing `lopdf`; evaluate `pdf-extract` / `lopdf` text extract, page rotation/reorder, `hayro` rasterize | No PDF→DOCX layout reconstruction; no encrypted PDF bypass | Easy–Moderate | P1 |
| `TXT` (`.txt`, `.log`) | Plain text | Yes | Yes | **Supported** | Existing | Add encoding conversion (`encoding_rs`: UTF-8/UTF-16/Windows-1252/Shift-JIS) | Easy | P1 |
| `Markdown` (`.md`, `.markdown`) | Lightweight markup | Yes | No | **Supported** (`→ HTML, TXT, DOCX, B64`) | `htmd` / `html2md` for `HTML → MD`; `pdf-writer` / `genpdf` for `MD → PDF` | Structural `MD → PDF` feasible without LibreOffice | Easy | P1 |
| `HTML` / `HTM` (`.html`, `.htm`) | Web document | No | Output only | **Output only** (`MD → HTML`) | `scraper`/`html5ever` + `htmd` (`HTML → MD`/`TXT`) | CSS layout rendering to PDF is a browser engine project | Easy (`→ MD/TXT`) | P1 |
| `XHTML` (`.xhtml`) | XML HTML | No | No | Missing | Same as `HTML` / `quick-xml` | Used inside EPUB | Easy | P2 |
| `DOCX` (`.docx`) | Word OpenXML | Text + media extract | Structural write (`MD`/`TXT`) | **Supported** (basic) | Existing `docx-rs`; upgrade XML reader (`quick-xml`) & table/link writer | Does **not** preserve Word layout/pagination | Easy–Moderate | P1 |
| `ODT` (`.odt`) | OpenDocument Text | Text + media extract | No | **Extract only** | `quick-xml` reader; `lo_odf` / `ferrodoc_odt` | Check crate maturity before write | Moderate | P2 |
| `RTF` (`.rtf`) | Rich Text Format | No | No | Missing | `rtf-parser` / `scrivener_rtf` (pure Rust) | Plain text/Markdown extract first | Moderate | P2 |
| `DOC`, `DOT`, `DOTX`, `DOCM`, `OTT`, `SXW`, `WPS`, `ABW`, `AW`, `KWD`, `DBK`, `XPS`, `OXPS`, `DjVu` | Legacy / macro / specialized docs | No | No | Missing | `XPS`/`OXPS` is ZIP+XML; `DOC` is OLE2 CFBF (complex); `DjVu` niche | Do not promise high-fidelity Office→PDF without a layout engine | Not Feasible / P4 | P4 |

**Note:** Expose existing PDF operations (`merge`, `split`, `strip-meta`, `inspect`, `extract-images`, plus new `rotate`/`reorder`/`extract-text`) through **both** `EngineRegistry` and `anyvert-cli`.

---

### F. Spreadsheets & Tabular Data

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `CSV` (`.csv`) | Comma-separated values | Yes | Yes | **Supported** | Existing; replace naive line parser with `csv` crate (handles quoted newlines, custom delimiters, BOM) | Current parser breaks on embedded newlines inside quotes! | Easy | P1 |
| `TSV` (`.tsv`) | Tab-separated values | Yes | Yes | **Supported** | Same `csv` crate with `\t` | Same | Easy | P1 |
| `XLSX` (`.xlsx`) | Excel OpenXML | Sheet 1 | Yes | **Supported** (`calamine` + `rust_xlsxwriter`) | Add multi-sheet selection & batch sheet export | Formulas/macros/charts not evaluated or round-tripped | Easy | P1 |
| `XLSM`, `XLSB`, `XLS` | Macro / binary / legacy Excel | Mapped to `Xlsx` | No | **`.xls` magic bug** | Fix OLE2 magic detect for `.xls`; `calamine` reads all three | Read-only (no write) | Easy | P0/P1 |
| `ODS` (`.ods`) | OpenDocument Spreadsheet | Sheet 1 | No | **Read only** (`calamine`) | Add multi-sheet selection; write via XML zip template | Write requires ODF template | Moderate | P2 |
| `JSON` / `JSONL` (`.json`, `.jsonl`, `.ndjson`) | Structured tabular JSON | Yes | Yes | **Supported** | Existing (fix declared-vs-implemented bugs!) | Add type inference toggle for `CSV → JSON` | Easy | P0 |
| `FODS`, `DIF`, `SYLK`, `PRN`, `DBF`, `Numbers` | Legacy / niche tabular | No | No | Missing | `dbase` crate exists for `DBF`; `FODS` is XML | Apple `Numbers` is proprietary protobuf+snappy | Moderate (`DBF`/`FODS`) / P4 | P4 |

---

### G. Presentations

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `PPTX` (`.pptx`) | PowerPoint OpenXML | Text + media extract | No | **Extract only** | `quick-xml` for per-slide text/speaker notes/metadata; `ppt-rs` (check maturity) | No layout/animation/transition rendering to PDF/images | Moderate | P2 |
| `PPT`, `PPTM`, `PPS`, `PPSX`, `POT`, `POTX`, `ODP`, `FODP`, `ODG`, `Keynote` | Legacy / OpenDoc / Apple slides | No | No | Missing | `ODP`/`PPSX`/`POTX`/`PPTM` are ZIP+XML (text/media extract easy) | Full visual slide rendering is a Specialized Project | Easy (extract) / Not Feasible (full render) | P2–P4 |

---

### H. E-Books & Comic Archives

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `EPUB` (`.epub`, v2/v3) | Open e-book container | Text extract only | No | **Basic extract** | `epub` / `rbook` (metadata, spine order, chapters, cover); `epub-builder` (`MD/TXT/HTML → EPUB`) | Respect DRM (reject encrypted EPUB gracefully) | Easy–Moderate | P2 |
| `CBZ` (`.cbz`) | Comic Book ZIP | Yes (`→ PDF`) | No | **Supported** | Existing (`zip` + `combine_images_to_pdf`); add `Images → CBZ` & `CBZ` extract/inspect | Easy win | Easy | P2 |
| `CBR` (`.cbr`) | Comic Book RAR | No | No | Missing | Blocked on RAR codec licensing (no pure-Rust RAR5 write/unrar) | Same constraint as `.rar` | Complex / Legal | P4 |
| `CBT` (`.cbt`) | Comic Book TAR | No | No | Missing | Existing `tar` crate + `combine_images_to_pdf` | Trivial addition | Easy | P2 |
| `MOBI` / `AZW` / `AZW3` | Mobipocket / Kindle | No | No | Missing | `mobi` crate (pure Rust, metadata + non-DRM text extract) | Never bypass DRM | Moderate | P3 |
| `FB2` / `FB3` | FictionBook XML | No | No | Missing | `quick-xml` parser (`FB2 → EPUB/HTML/TXT/MD`) | Open XML spec | Easy–Moderate | P3 |
| `KFX`, `LIT`, `LRF`, `PDB`, `RB`, `TCR`, `SNB`, `OEB`, `CBC` | Legacy / proprietary e-books | No | No | Missing | Niche / DRM-heavy | Low demand | Not Feasible / P4 | P4 |

---

### I. Archives & Compressed Files

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `ZIP` (`.zip`) | DEFLATE archive | Yes | Yes | **Supported** (Zip-Slip guarded) | Existing `zip 9.10.1` (can enable `bzip2`/`lzma`/`zstd` methods + password read & inspect) | Add archive contents preview & password support | Easy | P1 |
| `7Z` (`.7z`) | 7-Zip LZMA2 archive | Yes | Yes | **Supported** (`sevenz-rust2`) | Existing `sevenz-rust2` (check password feature & compression level config) | Add contents preview | Easy | P1 |
| `TAR` (`.tar`) | POSIX tape archive | Yes | Yes | **Supported** | Existing `tar` | Add contents preview | Easy | P1 |
| `TAR.GZ` / `TGZ` | Gzipped tar | Yes | Yes | **Supported** | Existing `tar` + `flate2` | Complete | — | — |
| `GZIP` (`.gz`) | Single-file gzip | Detected only | No | **Recognized only** | Existing `flate2` (`gz` decompress/compress single files!) | Trivial gap — crate already in workspace | Easy | P1 |
| `TAR.BZ2` / `TBZ2` / `BZ2` | Bzip2 compression | No | No | Missing | `bzip2-rs` (pure Rust decoder) or `bzip2` (C-compiled static) | Verify pure-Rust encode availability | Easy–Moderate | P1 |
| `TAR.XZ` / `TXZ` / `XZ` / `LZMA` | XZ / LZMA2 | No | No | Missing | `lzma-rust` / `lzma-rust2` (pure Rust) — check if already pulled transitively by `sevenz-rust2`! | Likely zero extra deps! | Easy | P1 |
| `ZST` / `ZSTD` (`.zst`) | Zstandard | Detected only | No | **Recognized only** | `ruzstd` (pure-Rust decode); `zstd` (static C) for encode | Fast modern compression | Easy | P1 |
| `LZ4` (`.lz4`) | LZ4 fast compression | No | No | Missing | `lz4_flex` (pure Rust, MIT) | Great read/write | Easy | P2 |
| `CAB` (`.cab`) | Microsoft Cabinet | No | No | Missing | `cab` crate (pure Rust, MIT) | Read/extract Windows installers | Easy–Moderate | P2 |
| `JAR` / `WAR` / `EAR` | Java ZIP archives | Partial (as `ZIP`) | No | Implicit via ZIP magic | Inspect manifest (`META-INF/MANIFEST.MF`) | Add extension recognition + inspect | Easy | P4 |
| `RAR` (`.rar`) | RAR / RAR5 archive | Detected only | No | **Recognized only** | No complete pure-Rust RAR5 decoder; `unrar` has restrictive license (cannot create RAR) | Explicitly document read-only/unsupported status | Complex / Legal | P3 |
| `CPIO` / `ISO` / `IMG` | Disk / Unix archives | No | No | Missing | `iso9660` / `cpio` crates (read/inspect) | Read-only extract | Moderate | P3 |
| `Z`, `LZ`, `LZO`, `ARJ`, `LHA`/`LZH`, `ACE`, `ARC`, `RPM`, `DEB` | Legacy / OS packages | No | No | Missing | `deb`/`rpm` are `ar`/`cpio`+compressed tar; `unarc-rs` covers several retro formats | Low Windows demand | Moderate / P4 | P4 |

**Missing archive operations:** archive contents preview (list entries, sizes, ratios, timestamps without extracting), compression-level slider, batch extract (each archive → subfolder), integrity test (CRC/checksum verification), password-protected archive handling, split-archive UI wiring.

---

### J. Subtitles & Captions

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `SRT` (`.srt`) | SubRip | Yes | Yes | **Supported** | Existing | Add timestamp shift, FPS retime, encoding fix, merge/split | Easy | P1 |
| `VTT` (`.vtt`) | WebVTT | Yes | Yes | **Supported** | Existing | Preserve cue settings/styling tags where applicable | Easy | P1 |
| `ASS` / `SSA` (`.ass`, `.ssa`) | SubStation Alpha | No | No | Missing | `subtitler` or `ass_parser` (pure Rust) | Report styling drop when exporting to SRT/TXT | Easy–Moderate | P2 |
| `SBV` (`.sbv`) | YouTube SubViewer | No | No | Missing | Simple custom parser/writer (pure Rust, zero deps) | Very clean text format | Easy | P2 |
| `LRC` (`.lrc`) | Synced lyrics | No | No | Missing | Simple custom parser/writer (pure Rust, zero deps) | Popular for audio files | Easy | P2 |
| `TTML` / `DFXP` (`.ttml`, `.dfxp`) | W3C Timed Text XML | No | No | Missing | `quick-xml` / `subtitler` | Broadcast/streaming captions | Moderate | P2 |
| `SUB` (MicroDVD text), `SAMI` (`.smi`), `SCC`, `STL` / `EBU STL`, `PAC` | Legacy / broadcast text subs | No | No | Missing | MicroDVD & SAMI are easy text parsers; `EBU STL`/`PAC` binary | Distinguish text `.sub` from VobSub `.idx/.sub`! | Moderate | P3–P4 |
| `IDX`/`SUB` (VobSub), `SUP` (PGS) | Image-based bitmap subtitles | No | No | Missing | Inspect/extract bitmap frames only; text conversion requires OCR | Never pretend bitmap subs convert cleanly to SRT without OCR | Complex (OCR) | P4 |

---

### K. Fonts

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `TTF` / `OTF` (`.ttf`, `.otf`) | TrueType / OpenType | No | No | Missing | `ttf-parser` / `read-fonts` (metadata, tables, glyphs, names, license flags) | Inspect + preview first; check embedding/fsType license flags! | Easy (inspect) | P2 |
| `TTC` / `OTC` (`.ttc`, `.otc`) | Font collections | No | No | Missing | `ttf-parser` (indexed faces) + extract individual faces | Useful Windows system font utility | Easy–Moderate | P2 |
| `WOFF` (`.woff`) | Web Open Font v1 | No | No | Missing | `wuff` (pure Rust) or zlib wrapper (`flate2`) | `TTF/OTF ↔ WOFF` is feasible in pure Rust (table wrap + zlib) | Moderate | P2 |
| `WOFF2` (`.woff2`) | Web Open Font v2 (Brotli) | No | No | Missing | `wuff` (decode to TTF/OTF) + `brotli` (pure Rust) | Encode requires full glyph transform; decode-first | Complex (encode) | P2–P3 |
| `EOT`, `PFB`, `PFA`, `CFF`, `SFD`, `UFO`, `DFONT` | Legacy / source fonts | No | No | Missing | `norad` (for `UFO`); others niche | Low demand | P4 | P4 |

---

### L. CAD & 3D Models

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `STL` (`.stl`) | Stereolithography mesh | No | No | Missing | `stl_io` (pure Rust, MIT/Apache-2.0, ASCII + binary) | Triangles only — no colors/materials/units metadata | Easy | P2 |
| `OBJ` (`.obj` + `.mtl`) | Wavefront mesh | No | No | Missing | `tobj` (pure Rust, MIT) + custom writer | Preserve normals/UVs/materials | Easy | P2 |
| `PLY` (`.ply`) | Polygon File Format | No | No | Missing | `ply-rs` (pure Rust) | Mesh + point cloud | Easy–Moderate | P2 |
| `GLTF` / `GLB` (`.gltf`, `.glb`) | glTF 2.0 PBR scene | No | No | Missing | `gltf` crate (read) + `gltf-json` (write) | `GLB ↔ GLTF` pack/unpack + `OBJ/STL ↔ GLB` | Moderate | P2 |
| `3MF` (`.3mf`) | 3D Manufacturing Format | No | No | Missing | ZIP + XML (`zip` + `quick-xml` / `threemf`) | Modern 3D printing format | Moderate | P3 |
| `OFF`, `AMF`, `WRL`/`VRML`, `X3D`, `DAE` (COLLADA), `3DS`, `FBX` | Legacy / exchange meshes | No | No | Missing | `OFF` trivial; `FBX` binary proprietary & complex (`fbxcel` read-only) | `FBX` write infeasible without SDK | Complex / P4 | P3–P4 |
| `STEP`/`STP`, `IGES`/`IGS`, `BREP`, `SAT`/`SAB`, `X_T`/`X_B`, `3DM`, `IFC`, `USD`/`USDA`/`USDC`/`USDZ` | Parametric B-rep CAD / BIM / USD | No | No | Missing | Active R&D (`truck`, `cadr`, `opencascade-rs` C++); never claim editable parametric round-trip | Treat as dedicated isolated CAD subsystem | Specialized Project | P4 |
| `DWG` / `DGN` | Proprietary 2D CAD | No | No | Missing | `acadrust` / `caddyrust` (experimental); full DWG spec is closed | Very risky fidelity; avoid promising parity | Specialized / Not Feasible (full) | P4 |
| Game / niche (`BLEND`, `LWO`, `LWS`, `VOX`, `MD2/3/5`, `SMD`, `PMX`, `BVH`, `GCODE`) | Game/slicer assets | No | No | Missing | `dot_vox` (tiny pure Rust); `GCODE` text inspect | Out of core scope | P4 | P4 |

---

### M. GIS & Geospatial Data

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `GeoJSON` (`.geojson`) | RFC 7946 vector JSON | No | No | Missing | `geojson` (GeoRust, pure Rust, MIT/Apache-2.0) | CRS always WGS84 (RFC 7946) | Easy | P2 |
| `GPX` (`.gpx`) | GPS Exchange XML | No | No | Missing | `gpx` (GeoRust, pure Rust, MIT) | Tracks/routes/waypoints | Easy | P2 |
| `KML` / `KMZ` (`.kml`, `.kmz`) | Keyhole Markup (KMZ = ZIP) | No | No | Missing | `kml` (GeoRust, pure Rust) + `zip` | Easy `GeoJSON ↔ KML ↔ GPX` hub | Easy | P2 |
| `SHP`/`SHX`/`DBF` | ESRI Shapefile | No | No | Missing | `shapefile` (GeoRust, pure Rust, BSD-3) | Must warn on `.prj` CRS sidecar handling | Moderate | P3 |
| `TopoJSON`, `GML`, `GeoTIFF`, `MBTiles`, `GeoPackage`, `LAS`/`LAZ` | Raster/DB/LiDAR GIS | No | No | Missing | `las` (`las_rs`, pure Rust); `mbtiles`/`gpkg` use SQLite | Never silently discard CRS/projection | Moderate–Complex | P3–P4 |

---

### N. Scientific & Specialized Data

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `Parquet` (`.parquet`) | Apache columnar format | No | No | Missing | `parquet` / `arrow` (pure Rust, Apache-2.0) | Huge compile weight — feature-gate or lazy engine! | Moderate (binary bloat!) | P2 |
| `Feather` / `Arrow` (`.arrow`, `.feather`) | Arrow IPC | No | No | Missing | `arrow-ipc` (same ecosystem as `parquet`) | `Parquet ↔ Arrow ↔ CSV/JSON` | Moderate | P2 |
| `Avro` (`.avro`) | Apache row binary | No | No | Missing | `apache-avro` (pure Rust) | Schema-aware CSV/JSON export | Moderate | P3 |
| `FITS`, `DICOM` (`.dcm`), `NIfTI` (`.nii`/`.nii.gz`), `NRRD`, `PCD`, `VTK`/`VTP`, `XYZ` | Scientific/medical imaging & point clouds | No | No | Missing | `dicom-object`, `nifti`, `fitsio-pure`, `pcd-rs`, `vtkio` (all pure Rust) | Medical formats must **never** silently strip patient/dimensional metadata | Specialized Project | P3–P4 |
| `HDF5`, `NetCDF`, `GRIB`, `ORC`, `MSH`, `H5AD`, `MAT` | Heavy scientific containers | No | No | Missing | `rustyhdf5`, `hdf5` pure-Rust forks (audit maturity) | High spec complexity | Specialized / P4 | P4 |

---

### O. Structured Data & Developer Formats

| Format / Extensions | Description | Read | Write | AnyVerto Status | Rust-Native Options | Limitations / Notes | Class | Priority |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :---: | :---: |
| `JSON` (`.json`) | JavaScript Object Notation | Yes | Yes | **Supported** | Existing `serde_json` | Add minify/prettify/validate action | Easy | P1 |
| `JSONL` / `NDJSON` | Line-delimited JSON | Yes | Yes | **Supported** (2 bugs) | Fix `JSONL→JSONL`, `JSONL→TOML` | Easy fix | Easy | P0 |
| `TOML` (`.toml`) | TOML config | Yes | Yes | **Supported** (4 bugs) | Fix `TOML→{TOML, JSONL, CSV, TSV}` | Easy fix | Easy | P0 |
| `YAML` (`.yaml`, `.yml`) | YAML config | No | No | Missing | `yaml-serde` / `serde_yaml_ng` (`serde_yaml` is archived!) | High demand for dev workflows | Easy | P1 |
| `XML` (`.xml`) | Extensible Markup | No | No | Missing | `quick-xml` (pure Rust, MIT) | Document attribute/text mapping rules on `XML ↔ JSON` | Easy–Moderate | P1 |
| `JSON5` (`.json5`) | Extended JSON (comments) | No | No | Missing | `json5` (pure Rust, ISC) | Comments dropped on export to strict JSON (warn!) | Easy | P1 |
| `INI` (`.ini`, `.cfg`) | Windows INI config | No | No | Missing | `rust-ini` (pure Rust, MIT) | Great fit for Windows toolbox | Easy | P1 |
| `MessagePack` (`.msgpack`), `CBOR` (`.cbor`) | Compact binary serde | No | No | Missing | `rmp-serde` (MIT), `ciborium` (Apache-2.0) | Clean serde bridges (`↔ JSON/YAML/TOML`) | Easy | P2 |
| `Markdown` / `HTML` / `XHTML` | Markup | `MD` only | `HTML` only | **Partial** | Add `HTML → MD/TXT` (`htmd`) | Easy | Easy | P1 |
| `RSS` / `Atom` | Syndication XML feeds | No | No | Missing | `quick-xml` / `feed-rs` (`→ JSON/CSV/TXT`) | Useful inspect/extract | Easy | P3 |
| `SQL`, `BSON`, `Protobuf` | DB/schema formats | No | No | Missing | `sqlparser` (inspect/format); `bson` (pure Rust); Protobuf needs `.proto` schema | Never guess Protobuf schema | Moderate–Complex | P3–P4 |

---

## 5. Summary of Missing Capabilities Ranked by Tier

### Easy Additions (high ROI, minimal risk)
- Fix existing `DataMarkupEngine`, `PureArchiveEngine`, `Base64`, `.m4a`, `.xls`, `strip_image_metadata` bugs.
- Add `YAML` (`yaml-serde`), `JSON5`, `INI`, `XML` (`quick-xml`), `HTML → MD/TXT` (`htmd`).
- Upgrade CSV/TSV parser to `csv` crate (RFC 4180 multiline quotes & custom delimiters).
- Enable `GZIP` (`.gz`), `XZ`/`LZMA` (`lzma-rust`), `ZSTD` (`ruzstd`), `LZ4` (`lz4_flex`), `TAR.BZ2`/`BZ2`.
- Add `SVGZ → raster/PDF` and true vector `SVG → PDF` (`svg2pdf`).
- Add `AIFF`, `CAF`, `ALAC` decoding in `symphonia`; add `24-bit WAV/FLAC` + audio metadata inspect (`lofty`).
- Add `SBV`, `LRC`, `ASS/SSA` subtitles + timestamp shift / FPS retime / encoding conversion.
- Add `CBT → PDF`, `Images → CBZ`, multi-sheet `XLSX/ODS` export, `Markdown → PDF`.
- Add `MessagePack`/`CBOR`, `GeoJSON ↔ KML ↔ GPX`, `STL ↔ OBJ`, `TTF/OTF` metadata inspect (`ttf-parser`).
- Expose existing PDF & archive utilities in `anyvert-cli`.

### Moderate Additions
- Lossy `WebP` & animated `GIF` multi-frame preservation.
- Multi-page `TIFF` split/extract/create.
- Image transform pipeline (crop, rotate, flip, background color flatten, ICC & EXIF preservation toggle).
- `JXL` decode (`jxl-oxide`).
- Archive contents preview, integrity verify, password-protected extraction, compression-level slider.
- `EPUB` reader/metadata/writer & `ODT`/`RTF`/`PPTX` richer extraction.
- `GLB ↔ GLTF`, `OBJ/STL ↔ GLB`, `PLY`, `3MF`.
- `SHP` (Shapefile) inspect/convert with CRS sidecar warnings.
- `Parquet`/`Arrow` (lazy / compile-size gated).
- `WOFF` (`TTF/OTF ↔ WOFF`) and `TTC/OTC` unpacking.
- `DXF → SVG/PDF/PNG` subset.

### Complex Additions
- `AVIF` encode/decode (`ravif` / `avif-decode`) — CPU & binary size impact.
- `HEIC`/`HEIF` decode (`heic-decoder` / `heic-rs`) — patent & maturity review.
- `MP3` pure-Rust encode (`shine-rs` / `rusty_mp3`) — acoustic quality verification.
- `Opus` pure-Rust encode (`mousiki` / `opus-pure`) — RFC 7845 muxing & maturity check.
- Camera `RAW` decode (`rawler`) — LGPL-2.1 licensing review.
- Pure-Rust `PDF` rasterization (`hayro`) — font/shading fidelity validation.
- `WOFF2` encode & `EMF`/`WMF` conversion.

### Specialized Engineering Projects
- Native Video engine (`MKV`/`WebM`/`MP4` remux → `rav1d`/`rav1e` research).
- Parametric 3D CAD (`STEP`/`IGES`/`BREP`/`IFC`/`USD`/`DWG`).
- Visual Office / Presentation layout & pagination (`DOCX`/`PPTX`/`XLSX → exact PDF`).
- Scientific & medical imaging suite (`DICOM`, `NIfTI`, `FITS`, `HDF5`, `VTK`, `PCD`).

### Not Feasible Under Current Self-Contained Constraints
- Full `AAC` encoding in pure Rust (no mature crate; patent complexity).
- Full `RAR5` writing (proprietary) & reliable pure-Rust `RAR5` extraction without UnRAR licensing constraints.
- Full `PostScript` / legacy `AI` / `CDR` / `CGM` / `DOC` / `Keynote` / `Numbers` rendering.
- DRM-protected e-books (`KFX`, DRM `AZW3`/`EPUB`/`MOBI`).
- Image-based subtitles (`PGS .sup`, VobSub `.idx/.sub`) → text without an OCR engine.
- Lossless sensor-preserving Camera RAW writing.

---

## 6. Dependency & Licensing Risk Flags

| Crate / Format | License / Risk | Action Required |
| :--- | :--- | :--- |
| `rawler` (Camera RAW) | `LGPL-2.1` | Verify compliance requirements for static Rust linking vs alternative MIT/Apache crates before adding. |
| `unrar` / RAR5 | Proprietary RARLAB UnRAR license | Do NOT add without explicit legal/licensing approval. |
| `HEIC` / `H.264` / `H.265` / `AAC` | Patent-encumbered codecs | Legal review required before shipping encoders (and check distribution jurisdiction for decoders). |
| `oxipng` (`libdeflate-sys`) | MIT, compiles C source statically | Already permitted and working; zero runtime DLLs. |
| `symphonia`, `resvg`, `usvg` | `MPL-2.0` | Already in workspace; document cleanly in `THIRD_PARTY_LICENSES.md`. |
| `parquet` / `arrow` | Apache-2.0, large compile footprint | Measure binary size impact & consider optional Cargo feature / lazy initialization. |
| `rav1e` / `ravif` | BSD-2-Clause / BSD-3-Clause, heavy CPU + binary size | Benchmark binary growth and release build time before committing. |
| `serde_yaml` | **Archived / unmaintained** | Use actively maintained pure-Rust `yaml-serde` (or `serde_yaml_ng`) instead. |
| `pdfium-render` | Requires shipping external `pdfium.dll` | **Rejected** unless user explicitly approves bundled DLL; prefer pure-Rust `hayro` evaluation. |
