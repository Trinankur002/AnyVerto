# AnyVerto `v1.1.2` — Known Limitations

AnyVerto is 100% self-contained and offline-first (no external FFmpeg, 7-Zip, LibreOffice, or Pandoc downloads). As a pure-Rust implementation, several inherent scope boundaries apply:

## Media, Audio & Video
- **Lossy Audio Encoding**: AnyVerto decodes `MP3`, `WAV`, `FLAC`, `OGG/Vorbis`, `AAC`/`M4A`, `AIFF`, and `ALAC/CAF`, and exports lossless **WAV** (`16/24-bit`) and **FLAC**. Lossy `MP3`/`Opus` encoding is intentionally omitted pending post-`v1.0` acoustic QA.
- **Video Containers**: Video files (`MP4`, `MKV`, `WebM`, `MOV`, `AVI`) support container box/track inspection and native audio track extraction (`-> WAV / FLAC`), not full video stream transcoding.

## Archives & Documents
- **RAR Creation Unsupported**: AnyVerto extracts `.rar` (RAR4/RAR5) safely via statically linked UnRAR, but cannot create `.rar` archives due to RARLAB's proprietary compression license.
- **Multi-Page TIFF**: AnyVerto splits multi-page `.tiff` files into individual PNG pages in the **Toolbox** and CLI (`tiff-split`), while single conversion jobs operate on the primary frame.
- **PDF Rendering**: PDF workflows focus on structural creation (`Markdown`/`TXT`/`Images -> PDF`), page merging/splitting/rotation, metadata inspection/stripping, text extraction, and embedded image extraction rather than full rasterized `PDF -> PNG` rendering.
- **Office Writer Scope**: Native `CSV/TSV/JSON -> XLSX` and `Markdown/TXT -> DOCX/PDF` emit clean structural spreadsheets and styled text documents without complex spreadsheet formulas or macro preservation.
- **MicroDVD `.sub`**: Subtitle conversions treat `.sub` as frame-based text MicroDVD (default 25 fps), not binary DVD VobSub `.idx`/`.sub`.

## Large-File & Resource Guardrails
- **512 MiB In-Memory Cap**: Non-streaming formats (3D meshes, GIS files, fonts, eBooks, Office/DOM formats, SVG/SVGZ) enforce a `512 MiB` read ceiling so oversized files fail cleanly instead of crashing with an out-of-memory panic. Streaming engines (`CSV <-> TSV <-> JSONL`, single-stream `GZip`/`XZ`/`LZMA`/`LZ4`/`Brotli`, `text merge`) handle multi-hundred-megabyte files in bounded RAM.
- **Archive & LZMA Guards**: Extraction enforces a `256 MiB` LZMA dictionary cap, `100,000` entry limit, `10 GiB` total extracted cap, `200:1` compression ratio bomb threshold (above `10 MiB`), and strict Zip-Slip path sanitization.
- **`oxipng` Mid-Stage Cancellation**: Cooperatively cancels between queue items and inside archive/audio/GIF/CSV/stream loops; `oxipng` itself runs per-image synchronously without mid-deflate interruption.

## Windows Packaging & UI
- **Windows Appearance & Glass**: Under GPUI `0.3.0` on Windows 11, *Apple Glass* composes five-tier translucent surfaces over Windows native window blur-behind (`Mica`/`Acrylic`); per-widget optical refraction blur is not exposed by Windows compositor APIs.
- **Windows 11 Classic Context Menu**: Per-user `HKCU\Software\Classes\*\shell\AnyVertoConvert` static verbs require zero Admin/UAC and zero shell extension DLLs, and appear under **Show more options** (`Shift+F10`) on Windows 11. Top-level modern Windows 11 menu placement requires a signed MSIX Sparse Package + COM `IExplorerCommand` DLL (`packaging/sparse/AppxManifest.xml` is kept as a template).
- **Authenticode Code Signing**: GitHub Releases artifacts are SHA-256 checksummed via `SHA256SUMS.txt` (both the Inno Setup installer and in-app CLI install verify every byte against it). Binaries are not Authenticode-signed by a commercial EV certificate, so Windows SmartScreen may prompt `"More info -> Run anyway"` on first launch.
