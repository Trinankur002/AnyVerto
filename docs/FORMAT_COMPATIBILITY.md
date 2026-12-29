# AnyVerto Format Compatibility Matrix

> Generated directly from `EngineRegistry` via `anyvert-cli matrix --markdown`.
> Every conversion edge listed here corresponds to a compiled, self-contained native engine path.

## Summary

- **Registered formats:** 96
- **Active `Convert` input formats:** 94
- **Active `Convert` output formats:** 67
- **Directed `Convert` edges:** 657
- **Built-in engines (10):** rust-image, rust-vector-pdf, rust-data-markup, rust-archive, rust-audio, rust-office-writer, rust-ebook-doc, rust-mesh3d, rust-gis, rust-font

## Format Catalog

| Format | Ext | Domain | Read | Write | Inspect | Alpha | Anim | Outputs |
| :--- | :--- | :--- | :---: | :---: | :---: | :---: | :---: | :--- |
| **PNG** | `.png` | Raster Image | Yes | Yes | Yes | Yes | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **JPEG** | `.jpg` | Raster Image | Yes | Yes | Yes | No | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **WebP** | `.webp` | Raster Image | Yes | Yes | Yes | Yes | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **GIF** | `.gif` | Raster Image | Yes | Yes | No | Yes | Yes | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **BMP** | `.bmp` | Raster Image | Yes | Yes | No | No | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **TIFF** | `.tiff` | Raster Image | Yes | Yes | Yes | Yes | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **ICO** | `.ico` | Raster Image | Yes | Yes | No | Yes | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **QOI** | `.qoi` | Raster Image | Yes | Yes | No | Yes | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **TGA** | `.tga` | Raster Image | Yes | Yes | No | Yes | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **PNM** | `.ppm` | Raster Image | Yes | Yes | No | No | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **HDR** | `.hdr` | Raster Image | Yes | Yes | No | No | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **EXR** | `.exr` | Raster Image | Yes | Yes | No | Yes | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **DDS** | `.dds` | Raster Image | Yes | No | No | Yes | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **Farbfeld** | `.ff` | Raster Image | Yes | Yes | No | Yes | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **JXL** | `.jxl` | Raster Image | Yes | No | No | Yes | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PNG, PNM, QOI, TGA, TIFF, WebP |
| **SVG** | `.svg` | Vector Graphics | Yes | No | Yes | Yes | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PDF, PNG, PNM, QOI, TGA, TIFF, WebP |
| **SVGZ** | `.svgz` | Vector Graphics | Yes | No | Yes | Yes | No | BMP, EXR, Farbfeld, GIF, HDR, ICO, JPEG, PDF, PNG, PNM, QOI, TGA, TIFF, WebP |
| **DXF** | `.dxf` | 2D CAD | Yes | No | Yes | Yes | No | PDF, SVG |
| **PDF** | `.pdf` | Document | Yes | Yes | Yes | No | No | — |
| **DOCX** | `.docx` | Document | Yes | Yes | Yes | No | No | TXT |
| **PPTX** | `.pptx` | Document | Yes | No | Yes | No | No | TXT |
| **ODT** | `.odt` | Document | Yes | No | Yes | No | No | TXT |
| **RTF** | `.rtf` | Document | Yes | No | Yes | No | No | TXT |
| **EPUB** | `.epub` | E-book & Comic | Yes | Yes | Yes | No | No | TXT |
| **FB2** | `.fb2` | E-book & Comic | Yes | No | Yes | No | No | EPUB, HTML, Markdown, TXT |
| **XLSX** | `.xlsx` | Spreadsheet | Yes | Yes | Yes | No | No | CSV, JSON, TSV |
| **XLS** | `.xls` | Spreadsheet | Yes | No | Yes | No | No | CSV, JSON, TSV |
| **ODS** | `.ods` | Spreadsheet | Yes | No | Yes | No | No | CSV, JSON, TSV |
| **ZIP** | `.zip` | Archive & Compression | Yes | Yes | Yes | No | No | 7Z, TAR, TAR.GZ, TAR.XZ, ZIP |
| **CBZ** | `.cbz` | E-book & Comic | Yes | Yes | Yes | No | No | PDF |
| **CBT** | `.cbt` | E-book & Comic | Yes | No | Yes | No | No | PDF |
| **CBR** | `.cbr` | E-book & Comic | Yes | No | Yes | No | No | PDF |
| **TAR** | `.tar` | Archive & Compression | Yes | Yes | Yes | No | No | 7Z, TAR, TAR.GZ, TAR.XZ, ZIP |
| **TAR.GZ** | `.tar.gz` | Archive & Compression | Yes | Yes | Yes | No | No | 7Z, TAR, TAR.GZ, TAR.XZ, ZIP |
| **TAR.XZ** | `.tar.xz` | Archive & Compression | Yes | Yes | Yes | No | No | 7Z, TAR, TAR.GZ, TAR.XZ, ZIP |
| **TAR.BZ2** | `.tar.bz2` | Archive & Compression | Yes | No | Yes | No | No | 7Z, TAR, TAR.GZ, TAR.XZ, ZIP |
| **GZIP** | `.gz` | Archive & Compression | Yes | Yes | No | No | No | Brotli, GZIP, LZ4, LZMA, XZ |
| **XZ** | `.xz` | Archive & Compression | Yes | Yes | No | No | No | Brotli, GZIP, LZ4, LZMA, XZ |
| **BZ2** | `.bz2` | Archive & Compression | Yes | No | No | No | No | Brotli, GZIP, LZ4, LZMA, XZ |
| **LZMA** | `.lzma` | Archive & Compression | Yes | Yes | No | No | No | Brotli, GZIP, LZ4, LZMA, XZ |
| **LZ4** | `.lz4` | Archive & Compression | Yes | Yes | No | No | No | Brotli, GZIP, LZ4, LZMA, XZ |
| **Brotli** | `.br` | Archive & Compression | Yes | Yes | No | No | No | Brotli, GZIP, LZ4, LZMA, XZ |
| **ZSTD** | `.zst` | Archive & Compression | Yes | No | No | No | No | Brotli, GZIP, LZ4, LZMA, XZ |
| **7Z** | `.7z` | Archive & Compression | Yes | Yes | Yes | No | No | 7Z, TAR, TAR.GZ, TAR.XZ, ZIP |
| **RAR** | `.rar` | Archive & Compression | Yes | No | Yes | No | No | 7Z, TAR, TAR.GZ, TAR.XZ, ZIP |
| **MP3** | `.mp3` | Audio | Yes | No | Yes | No | No | FLAC, WAV |
| **WAV** | `.wav` | Audio | Yes | Yes | Yes | No | No | FLAC, WAV |
| **FLAC** | `.flac` | Audio | Yes | Yes | Yes | No | No | FLAC, WAV |
| **OGG** | `.ogg` | Audio | Yes | No | Yes | No | No | FLAC, WAV |
| **M4A** | `.m4a` | Audio | Yes | No | Yes | No | No | FLAC, WAV |
| **AIFF** | `.aiff` | Audio | Yes | No | Yes | No | No | FLAC, WAV |
| **CAF** | `.caf` | Audio | Yes | No | Yes | No | No | FLAC, WAV |
| **MP4** | `.mp4` | Video Container | Yes | No | Yes | No | No | FLAC, WAV |
| **M4V** | `.m4v` | Video Container | Yes | No | Yes | No | No | FLAC, WAV |
| **MOV** | `.mov` | Video Container | Yes | No | Yes | No | No | FLAC, WAV |
| **MKV** | `.mkv` | Video Container | Yes | No | Yes | No | No | FLAC, WAV |
| **WebM** | `.webm` | Video Container | Yes | No | Yes | No | No | FLAC, WAV |
| **SRT** | `.srt` | Subtitle | Yes | Yes | Yes | No | No | ASS, LRC, SBV, SRT, SSA, SUB, TTML, TXT, VTT |
| **VTT** | `.vtt` | Subtitle | Yes | Yes | Yes | No | No | ASS, LRC, SBV, SRT, SSA, SUB, TTML, TXT, VTT |
| **SBV** | `.sbv` | Subtitle | Yes | Yes | Yes | No | No | ASS, LRC, SBV, SRT, SSA, SUB, TTML, TXT, VTT |
| **LRC** | `.lrc` | Subtitle | Yes | Yes | Yes | No | No | ASS, LRC, SBV, SRT, SSA, SUB, TTML, TXT, VTT |
| **ASS** | `.ass` | Subtitle | Yes | Yes | Yes | No | No | ASS, LRC, SBV, SRT, SSA, SUB, TTML, TXT, VTT |
| **SSA** | `.ssa` | Subtitle | Yes | Yes | Yes | No | No | ASS, LRC, SBV, SRT, SSA, SUB, TTML, TXT, VTT |
| **TTML** | `.ttml` | Subtitle | Yes | Yes | Yes | No | No | ASS, LRC, SBV, SRT, SSA, SUB, TTML, TXT, VTT |
| **SUB** | `.sub` | Subtitle | Yes | Yes | Yes | No | No | ASS, LRC, SBV, SRT, SSA, SUB, TTML, TXT, VTT |
| **CSV** | `.csv` | Data & Markup | Yes | Yes | Yes | No | No | Base64, Brotli, CBOR, CSV, GZIP, INI, JSON, JSON5, JSONL, LZ4, LZMA, MessagePack, TOML, TSV, XLSX, XML, XZ, YAML |
| **TSV** | `.tsv` | Data & Markup | Yes | Yes | Yes | No | No | Base64, CBOR, CSV, INI, JSON, JSON5, JSONL, MessagePack, TOML, TSV, XLSX, XML, YAML |
| **JSON** | `.json` | Data & Markup | Yes | Yes | Yes | No | No | Base64, Brotli, CBOR, CSV, GZIP, INI, JSON, JSON5, JSONL, LZ4, LZMA, MessagePack, TOML, TSV, XLSX, XML, XZ, YAML |
| **JSONL** | `.jsonl` | Data & Markup | Yes | Yes | Yes | No | No | Base64, CBOR, CSV, INI, JSON, JSON5, JSONL, MessagePack, TOML, TSV, XML, YAML |
| **JSON5** | `.json5` | Data & Markup | Yes | Yes | Yes | No | No | Base64, CBOR, CSV, INI, JSON, JSON5, JSONL, MessagePack, TOML, TSV, XML, YAML |
| **TOML** | `.toml` | Data & Markup | Yes | Yes | Yes | No | No | Base64, CBOR, CSV, INI, JSON, JSON5, JSONL, MessagePack, TOML, TSV, XML, YAML |
| **YAML** | `.yaml` | Data & Markup | Yes | Yes | Yes | No | No | Base64, CBOR, CSV, INI, JSON, JSON5, JSONL, MessagePack, TOML, TSV, XML, YAML |
| **XML** | `.xml` | Data & Markup | Yes | Yes | Yes | No | No | Base64, Brotli, CBOR, CSV, GZIP, INI, JSON, JSON5, JSONL, LZ4, LZMA, MessagePack, TOML, TSV, XML, XZ, YAML |
| **INI** | `.ini` | Data & Markup | Yes | Yes | Yes | No | No | Base64, CBOR, CSV, INI, JSON, JSON5, JSONL, MessagePack, TOML, TSV, XML, YAML |
| **MessagePack** | `.msgpack` | Data & Markup | Yes | Yes | Yes | No | No | Base64, CBOR, CSV, INI, JSON, JSON5, JSONL, MessagePack, TOML, TSV, XML, YAML |
| **CBOR** | `.cbor` | Data & Markup | Yes | Yes | Yes | No | No | Base64, CBOR, CSV, INI, JSON, JSON5, JSONL, MessagePack, TOML, TSV, XML, YAML |
| **TXT** | `.txt` | Data & Markup | Yes | Yes | Yes | No | No | Base64, Brotli, DOCX, EPUB, GZIP, LZ4, LZMA, PDF, TXT, XZ |
| **Markdown** | `.md` | Data & Markup | Yes | Yes | Yes | No | No | Base64, DOCX, EPUB, HTML, PDF, TXT |
| **HTML** | `.html` | Data & Markup | Yes | Yes | Yes | No | No | Base64, EPUB, Markdown, TXT |
| **Base64** | `.b64` | Data & Markup | Yes | Yes | Yes | No | No | Base64, TXT |
| **STL** | `.stl` | 3D Mesh | Yes | Yes | Yes | No | No | 3MF, GLB, GLTF, OBJ, OFF, PLY, STL |
| **OBJ** | `.obj` | 3D Mesh | Yes | Yes | Yes | No | No | 3MF, GLB, GLTF, OBJ, OFF, PLY, STL |
| **OFF** | `.off` | 3D Mesh | Yes | Yes | Yes | No | No | 3MF, GLB, GLTF, OBJ, OFF, PLY, STL |
| **PLY** | `.ply` | 3D Mesh | Yes | Yes | Yes | No | No | 3MF, GLB, GLTF, OBJ, OFF, PLY, STL |
| **GLTF** | `.gltf` | 3D Mesh | Yes | Yes | Yes | No | No | 3MF, GLB, GLTF, OBJ, OFF, PLY, STL |
| **GLB** | `.glb` | 3D Mesh | Yes | Yes | Yes | No | No | 3MF, GLB, GLTF, OBJ, OFF, PLY, STL |
| **3MF** | `.3mf` | 3D Mesh | Yes | Yes | Yes | No | No | 3MF, GLB, GLTF, OBJ, OFF, PLY, STL |
| **GeoJSON** | `.geojson` | GIS & Geospatial | Yes | Yes | Yes | No | No | GPX, GeoJSON, KML, KMZ |
| **GPX** | `.gpx` | GIS & Geospatial | Yes | Yes | Yes | No | No | GPX, GeoJSON, KML, KMZ |
| **KML** | `.kml` | GIS & Geospatial | Yes | Yes | Yes | No | No | GPX, GeoJSON, KML, KMZ |
| **KMZ** | `.kmz` | GIS & Geospatial | Yes | Yes | Yes | No | No | GPX, GeoJSON, KML, KMZ |
| **SHP** | `.shp` | GIS & Geospatial | Yes | No | Yes | No | No | GPX, GeoJSON, KML, KMZ |
| **TTF** | `.ttf` | Font | Yes | Yes | Yes | No | No | WOFF |
| **OTF** | `.otf` | Font | Yes | Yes | Yes | No | No | WOFF |
| **TTC** | `.ttc` | Font | Yes | No | Yes | No | No | — |
| **WOFF** | `.woff` | Font | Yes | Yes | Yes | No | No | OTF, TTF |

## Conversion Graph by Engine & Semantic

### `rust-archive` (97 edges)

| Source | Target | Operation | Semantic | Fidelity | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| ZIP | ZIP | Convert | Archive repack | With limitations | Repacks archive safely |
| ZIP | 7Z | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| ZIP | TAR | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| ZIP | TAR.GZ | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| ZIP | TAR.XZ | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| 7Z | ZIP | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| 7Z | 7Z | Convert | Archive repack | With limitations | Repacks archive safely |
| 7Z | TAR | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| 7Z | TAR.GZ | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| 7Z | TAR.XZ | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| TAR | ZIP | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| TAR | 7Z | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| TAR | TAR | Convert | Archive repack | With limitations | Repacks archive safely |
| TAR | TAR.GZ | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| TAR | TAR.XZ | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| TAR.GZ | ZIP | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| TAR.GZ | 7Z | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| TAR.GZ | TAR | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| TAR.GZ | TAR.GZ | Convert | Archive repack | With limitations | Repacks archive safely |
| TAR.GZ | TAR.XZ | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| TAR.XZ | ZIP | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| TAR.XZ | 7Z | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| TAR.XZ | TAR | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| TAR.XZ | TAR.GZ | Convert | Archive repack | With limitations | Extracts to temp staging and re-archives (Zip-Slip guarded) |
| TAR.XZ | TAR.XZ | Convert | Archive repack | With limitations | Repacks archive safely |
| TAR.BZ2 | ZIP | Convert | Archive repack | With limitations | Read-only TAR.BZ2 extract via pure-Rust bzip2-rs, repacked safely |
| TAR.BZ2 | 7Z | Convert | Archive repack | With limitations | Read-only TAR.BZ2 extract via pure-Rust bzip2-rs, repacked safely |
| TAR.BZ2 | TAR | Convert | Archive repack | With limitations | Read-only TAR.BZ2 extract via pure-Rust bzip2-rs, repacked safely |
| TAR.BZ2 | TAR.GZ | Convert | Archive repack | With limitations | Read-only TAR.BZ2 extract via pure-Rust bzip2-rs, repacked safely |
| TAR.BZ2 | TAR.XZ | Convert | Archive repack | With limitations | Read-only TAR.BZ2 extract via pure-Rust bzip2-rs, repacked safely |
| RAR | ZIP | Convert | Archive repack | With limitations | Read-only RAR4/RAR5 extract via UnRAR, repacked safely |
| RAR | 7Z | Convert | Archive repack | With limitations | Read-only RAR4/RAR5 extract via UnRAR, repacked safely |
| RAR | TAR | Convert | Archive repack | With limitations | Read-only RAR4/RAR5 extract via UnRAR, repacked safely |
| RAR | TAR.GZ | Convert | Archive repack | With limitations | Read-only RAR4/RAR5 extract via UnRAR, repacked safely |
| RAR | TAR.XZ | Convert | Archive repack | With limitations | Read-only RAR4/RAR5 extract via UnRAR, repacked safely |
| DOCX | TXT | Convert | Text extraction | Extract only | Extracts plain text from ZIP/XML container via quick-xml |
| PPTX | TXT | Convert | Text extraction | Extract only | Extracts plain text from ZIP/XML container via quick-xml |
| ODT | TXT | Convert | Text extraction | Extract only | Extracts plain text from ZIP/XML container via quick-xml |
| EPUB | TXT | Convert | Text extraction | Extract only | Extracts plain text from ZIP/XML container via quick-xml |
| CBZ | PDF | Convert | Document rendering | With limitations | Assembles images sorted alphabetically into PDF 1.4 |
| CBT | PDF | Convert | Document rendering | With limitations | Assembles images sorted alphabetically into PDF 1.4 |
| CBR | PDF | Convert | Document rendering | With limitations | Assembles images sorted alphabetically into PDF 1.4 |
| GZIP | GZIP | Convert | Compression | Lossless | Recompresses single-file stream losslessly |
| GZIP | XZ | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| GZIP | LZMA | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| GZIP | LZ4 | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| GZIP | Brotli | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| XZ | GZIP | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| XZ | XZ | Convert | Compression | Lossless | Recompresses single-file stream losslessly |
| XZ | LZMA | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| XZ | LZ4 | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| XZ | Brotli | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| LZMA | GZIP | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| LZMA | XZ | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| LZMA | LZMA | Convert | Compression | Lossless | Recompresses single-file stream losslessly |
| LZMA | LZ4 | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| LZMA | Brotli | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| LZ4 | GZIP | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| LZ4 | XZ | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| LZ4 | LZMA | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| LZ4 | LZ4 | Convert | Compression | Lossless | Recompresses single-file stream losslessly |
| LZ4 | Brotli | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| Brotli | GZIP | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| Brotli | XZ | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| Brotli | LZMA | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| Brotli | LZ4 | Convert | Archive repack | Lossless | Recompresses single-file stream losslessly |
| Brotli | Brotli | Convert | Compression | Lossless | Recompresses single-file stream losslessly |
| ZSTD | GZIP | Convert | Archive repack | Lossless | Pure-Rust decompress and recompress losslessly |
| ZSTD | XZ | Convert | Archive repack | Lossless | Pure-Rust decompress and recompress losslessly |
| ZSTD | LZMA | Convert | Archive repack | Lossless | Pure-Rust decompress and recompress losslessly |
| ZSTD | LZ4 | Convert | Archive repack | Lossless | Pure-Rust decompress and recompress losslessly |
| ZSTD | Brotli | Convert | Archive repack | Lossless | Pure-Rust decompress and recompress losslessly |
| BZ2 | GZIP | Convert | Archive repack | Lossless | Pure-Rust decompress and recompress losslessly |
| BZ2 | XZ | Convert | Archive repack | Lossless | Pure-Rust decompress and recompress losslessly |
| BZ2 | LZMA | Convert | Archive repack | Lossless | Pure-Rust decompress and recompress losslessly |
| BZ2 | LZ4 | Convert | Archive repack | Lossless | Pure-Rust decompress and recompress losslessly |
| BZ2 | Brotli | Convert | Archive repack | Lossless | Pure-Rust decompress and recompress losslessly |
| TXT | GZIP | Convert | Compression | Lossless | Single-stream lossless compression |
| TXT | XZ | Convert | Compression | Lossless | Single-stream lossless compression |
| TXT | LZMA | Convert | Compression | Lossless | Single-stream lossless compression |
| TXT | LZ4 | Convert | Compression | Lossless | Single-stream lossless compression |
| TXT | Brotli | Convert | Compression | Lossless | Single-stream lossless compression |
| JSON | GZIP | Convert | Compression | Lossless | Single-stream lossless compression |
| JSON | XZ | Convert | Compression | Lossless | Single-stream lossless compression |
| JSON | LZMA | Convert | Compression | Lossless | Single-stream lossless compression |
| JSON | LZ4 | Convert | Compression | Lossless | Single-stream lossless compression |
| JSON | Brotli | Convert | Compression | Lossless | Single-stream lossless compression |
| CSV | GZIP | Convert | Compression | Lossless | Single-stream lossless compression |
| CSV | XZ | Convert | Compression | Lossless | Single-stream lossless compression |
| CSV | LZMA | Convert | Compression | Lossless | Single-stream lossless compression |
| CSV | LZ4 | Convert | Compression | Lossless | Single-stream lossless compression |
| CSV | Brotli | Convert | Compression | Lossless | Single-stream lossless compression |
| XML | GZIP | Convert | Compression | Lossless | Single-stream lossless compression |
| XML | XZ | Convert | Compression | Lossless | Single-stream lossless compression |
| XML | LZMA | Convert | Compression | Lossless | Single-stream lossless compression |
| XML | LZ4 | Convert | Compression | Lossless | Single-stream lossless compression |
| XML | Brotli | Convert | Compression | Lossless | Single-stream lossless compression |

### `rust-audio` (24 edges)

| Source | Target | Operation | Semantic | Fidelity | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| MP3 | WAV | Convert | Codec transcode | With limitations | Exports 16-bit or 24-bit PCM WAV |
| MP3 | FLAC | Convert | Codec transcode | With limitations | Exports lossless 16-bit FLAC |
| WAV | WAV | Convert | Codec transcode | Lossless | Exports 16-bit or 24-bit PCM WAV |
| WAV | FLAC | Convert | Codec transcode | Lossless | Exports lossless 16-bit FLAC |
| FLAC | WAV | Convert | Codec transcode | Lossless | Exports 16-bit or 24-bit PCM WAV |
| FLAC | FLAC | Convert | Codec transcode | Lossless | Exports lossless 16-bit FLAC |
| OGG | WAV | Convert | Codec transcode | With limitations | Exports 16-bit or 24-bit PCM WAV |
| OGG | FLAC | Convert | Codec transcode | With limitations | Exports lossless 16-bit FLAC |
| M4A | WAV | Convert | Codec transcode | With limitations | Exports 16-bit or 24-bit PCM WAV |
| M4A | FLAC | Convert | Codec transcode | With limitations | Exports lossless 16-bit FLAC |
| AIFF | WAV | Convert | Codec transcode | Lossless | Exports 16-bit or 24-bit PCM WAV |
| AIFF | FLAC | Convert | Codec transcode | Lossless | Exports lossless 16-bit FLAC |
| CAF | WAV | Convert | Codec transcode | Lossless | Exports 16-bit or 24-bit PCM WAV |
| CAF | FLAC | Convert | Codec transcode | Lossless | Exports lossless 16-bit FLAC |
| MP4 | WAV | Convert | Codec transcode | With limitations | Extracts and decodes primary audio stream |
| MP4 | FLAC | Convert | Codec transcode | With limitations | Extracts and decodes primary audio stream |
| M4V | WAV | Convert | Codec transcode | With limitations | Extracts and decodes primary audio stream |
| M4V | FLAC | Convert | Codec transcode | With limitations | Extracts and decodes primary audio stream |
| MOV | WAV | Convert | Codec transcode | With limitations | Extracts and decodes primary audio stream |
| MOV | FLAC | Convert | Codec transcode | With limitations | Extracts and decodes primary audio stream |
| MKV | WAV | Convert | Codec transcode | With limitations | Extracts and decodes primary audio stream |
| MKV | FLAC | Convert | Codec transcode | With limitations | Extracts and decodes primary audio stream |
| WebM | WAV | Convert | Codec transcode | With limitations | Extracts and decodes primary audio stream |
| WebM | FLAC | Convert | Codec transcode | With limitations | Extracts and decodes primary audio stream |

### `rust-data-markup` (223 edges)

| Source | Target | Operation | Semantic | Fidelity | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| JSON | JSON | Convert | Data serialization | Lossless | — |
| JSON | JSONL | Convert | Data serialization | Lossless | — |
| JSON | JSON5 | Convert | Data serialization | Lossless | — |
| JSON | TOML | Convert | Data serialization | Lossless | — |
| JSON | YAML | Convert | Data serialization | Lossless | — |
| JSON | XML | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| JSON | INI | Convert | Data serialization | With limitations | Flattens 1-2 level mappings |
| JSON | CSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| JSON | TSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| JSON | MessagePack | Convert | Data serialization | Lossless | — |
| JSON | CBOR | Convert | Data serialization | Lossless | — |
| JSON | Base64 | Convert | Data serialization | Lossless | Base64-encodes file bytes |
| JSONL | JSON | Convert | Data serialization | Lossless | — |
| JSONL | JSONL | Convert | Data serialization | Lossless | — |
| JSONL | JSON5 | Convert | Data serialization | Lossless | — |
| JSONL | TOML | Convert | Data serialization | Lossless | — |
| JSONL | YAML | Convert | Data serialization | Lossless | — |
| JSONL | XML | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| JSONL | INI | Convert | Data serialization | With limitations | Flattens 1-2 level mappings |
| JSONL | CSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| JSONL | TSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| JSONL | MessagePack | Convert | Data serialization | Lossless | — |
| JSONL | CBOR | Convert | Data serialization | Lossless | — |
| JSONL | Base64 | Convert | Data serialization | Lossless | Base64-encodes file bytes |
| JSON5 | JSON | Convert | Data serialization | With limitations | Comments stripped on export |
| JSON5 | JSONL | Convert | Data serialization | With limitations | Comments stripped on export |
| JSON5 | JSON5 | Convert | Data serialization | Lossless | Comments stripped on export |
| JSON5 | TOML | Convert | Data serialization | With limitations | Comments stripped on export |
| JSON5 | YAML | Convert | Data serialization | With limitations | Comments stripped on export |
| JSON5 | XML | Convert | Data serialization | With limitations | Comments stripped on export |
| JSON5 | INI | Convert | Data serialization | With limitations | Comments stripped on export |
| JSON5 | CSV | Convert | Data serialization | With limitations | Comments stripped on export |
| JSON5 | TSV | Convert | Data serialization | With limitations | Comments stripped on export |
| JSON5 | MessagePack | Convert | Data serialization | With limitations | Comments stripped on export |
| JSON5 | CBOR | Convert | Data serialization | With limitations | Comments stripped on export |
| JSON5 | Base64 | Convert | Data serialization | Lossless | Base64-encodes file bytes |
| TOML | JSON | Convert | Data serialization | Lossless | — |
| TOML | JSONL | Convert | Data serialization | Lossless | — |
| TOML | JSON5 | Convert | Data serialization | Lossless | — |
| TOML | TOML | Convert | Data serialization | Lossless | — |
| TOML | YAML | Convert | Data serialization | Lossless | — |
| TOML | XML | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| TOML | INI | Convert | Data serialization | With limitations | Flattens 1-2 level mappings |
| TOML | CSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| TOML | TSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| TOML | MessagePack | Convert | Data serialization | Lossless | — |
| TOML | CBOR | Convert | Data serialization | Lossless | — |
| TOML | Base64 | Convert | Data serialization | Lossless | Base64-encodes file bytes |
| YAML | JSON | Convert | Data serialization | With limitations | — |
| YAML | JSONL | Convert | Data serialization | With limitations | — |
| YAML | JSON5 | Convert | Data serialization | With limitations | — |
| YAML | TOML | Convert | Data serialization | With limitations | — |
| YAML | YAML | Convert | Data serialization | Lossless | — |
| YAML | XML | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| YAML | INI | Convert | Data serialization | With limitations | Flattens 1-2 level mappings |
| YAML | CSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| YAML | TSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| YAML | MessagePack | Convert | Data serialization | With limitations | — |
| YAML | CBOR | Convert | Data serialization | With limitations | — |
| YAML | Base64 | Convert | Data serialization | Lossless | Base64-encodes file bytes |
| XML | JSON | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| XML | JSONL | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| XML | JSON5 | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| XML | TOML | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| XML | YAML | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| XML | XML | Convert | Data serialization | Lossless | Maps XML elements/@attrs/#text cleanly |
| XML | INI | Convert | Data serialization | With limitations | Flattens 1-2 level mappings |
| XML | CSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| XML | TSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| XML | MessagePack | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| XML | CBOR | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| XML | Base64 | Convert | Data serialization | Lossless | Base64-encodes file bytes |
| INI | JSON | Convert | Data serialization | Lossless | — |
| INI | JSONL | Convert | Data serialization | Lossless | — |
| INI | JSON5 | Convert | Data serialization | Lossless | — |
| INI | TOML | Convert | Data serialization | Lossless | — |
| INI | YAML | Convert | Data serialization | Lossless | — |
| INI | XML | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| INI | INI | Convert | Data serialization | Lossless | Flattens 1-2 level mappings |
| INI | CSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| INI | TSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| INI | MessagePack | Convert | Data serialization | Lossless | — |
| INI | CBOR | Convert | Data serialization | Lossless | — |
| INI | Base64 | Convert | Data serialization | Lossless | Base64-encodes file bytes |
| CSV | JSON | Convert | Data serialization | Lossless | — |
| CSV | JSONL | Convert | Data serialization | Lossless | — |
| CSV | JSON5 | Convert | Data serialization | Lossless | — |
| CSV | TOML | Convert | Data serialization | Lossless | — |
| CSV | YAML | Convert | Data serialization | Lossless | — |
| CSV | XML | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| CSV | INI | Convert | Data serialization | With limitations | Flattens 1-2 level mappings |
| CSV | CSV | Convert | Data serialization | Lossless | Tabular array of flat objects |
| CSV | TSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| CSV | MessagePack | Convert | Data serialization | Lossless | — |
| CSV | CBOR | Convert | Data serialization | Lossless | — |
| CSV | Base64 | Convert | Data serialization | Lossless | Base64-encodes file bytes |
| TSV | JSON | Convert | Data serialization | Lossless | — |
| TSV | JSONL | Convert | Data serialization | Lossless | — |
| TSV | JSON5 | Convert | Data serialization | Lossless | — |
| TSV | TOML | Convert | Data serialization | Lossless | — |
| TSV | YAML | Convert | Data serialization | Lossless | — |
| TSV | XML | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| TSV | INI | Convert | Data serialization | With limitations | Flattens 1-2 level mappings |
| TSV | CSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| TSV | TSV | Convert | Data serialization | Lossless | Tabular array of flat objects |
| TSV | MessagePack | Convert | Data serialization | Lossless | — |
| TSV | CBOR | Convert | Data serialization | Lossless | — |
| TSV | Base64 | Convert | Data serialization | Lossless | Base64-encodes file bytes |
| MessagePack | JSON | Convert | Data serialization | Lossless | — |
| MessagePack | JSONL | Convert | Data serialization | Lossless | — |
| MessagePack | JSON5 | Convert | Data serialization | Lossless | — |
| MessagePack | TOML | Convert | Data serialization | Lossless | — |
| MessagePack | YAML | Convert | Data serialization | Lossless | — |
| MessagePack | XML | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| MessagePack | INI | Convert | Data serialization | With limitations | Flattens 1-2 level mappings |
| MessagePack | CSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| MessagePack | TSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| MessagePack | MessagePack | Convert | Data serialization | Lossless | — |
| MessagePack | CBOR | Convert | Data serialization | Lossless | — |
| MessagePack | Base64 | Convert | Data serialization | Lossless | Base64-encodes file bytes |
| CBOR | JSON | Convert | Data serialization | Lossless | — |
| CBOR | JSONL | Convert | Data serialization | Lossless | — |
| CBOR | JSON5 | Convert | Data serialization | Lossless | — |
| CBOR | TOML | Convert | Data serialization | Lossless | — |
| CBOR | YAML | Convert | Data serialization | Lossless | — |
| CBOR | XML | Convert | Data serialization | With limitations | Maps XML elements/@attrs/#text cleanly |
| CBOR | INI | Convert | Data serialization | With limitations | Flattens 1-2 level mappings |
| CBOR | CSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| CBOR | TSV | Convert | Data serialization | With limitations | Tabular array of flat objects |
| CBOR | MessagePack | Convert | Data serialization | Lossless | — |
| CBOR | CBOR | Convert | Data serialization | Lossless | — |
| CBOR | Base64 | Convert | Data serialization | Lossless | Base64-encodes file bytes |
| XLSX | CSV | Convert | Structural conversion | With limitations | Exports selected worksheet (default sheet 0) |
| XLSX | TSV | Convert | Structural conversion | With limitations | Exports selected worksheet (default sheet 0) |
| XLSX | JSON | Convert | Structural conversion | With limitations | Exports selected worksheet (default sheet 0) |
| XLS | CSV | Convert | Structural conversion | With limitations | Exports selected worksheet (default sheet 0) |
| XLS | TSV | Convert | Structural conversion | With limitations | Exports selected worksheet (default sheet 0) |
| XLS | JSON | Convert | Structural conversion | With limitations | Exports selected worksheet (default sheet 0) |
| ODS | CSV | Convert | Structural conversion | With limitations | Exports selected worksheet (default sheet 0) |
| ODS | TSV | Convert | Structural conversion | With limitations | Exports selected worksheet (default sheet 0) |
| ODS | JSON | Convert | Structural conversion | With limitations | Exports selected worksheet (default sheet 0) |
| Markdown | HTML | Convert | Structural conversion | Structural | CommonMark + tables/strikethrough/tasklists |
| Markdown | TXT | Convert | Text extraction | Extract only | — |
| Markdown | Base64 | Convert | Data serialization | Lossless | — |
| HTML | Markdown | Convert | Structural conversion | With limitations | Best-effort HTML -> Markdown |
| HTML | TXT | Convert | Text extraction | Extract only | — |
| HTML | Base64 | Convert | Data serialization | Lossless | — |
| SRT | SRT | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SRT | VTT | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SRT | SBV | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SRT | LRC | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SRT | ASS | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SRT | SSA | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SRT | TTML | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SRT | SUB | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SRT | TXT | Convert | Text extraction | Extract only | Extracts cue dialogue text |
| VTT | SRT | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| VTT | VTT | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| VTT | SBV | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| VTT | LRC | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| VTT | ASS | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| VTT | SSA | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| VTT | TTML | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| VTT | SUB | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| VTT | TXT | Convert | Text extraction | Extract only | Extracts cue dialogue text |
| SBV | SRT | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SBV | VTT | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SBV | SBV | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SBV | LRC | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SBV | ASS | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SBV | SSA | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SBV | TTML | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SBV | SUB | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SBV | TXT | Convert | Text extraction | Extract only | Extracts cue dialogue text |
| LRC | SRT | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| LRC | VTT | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| LRC | SBV | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| LRC | LRC | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| LRC | ASS | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| LRC | SSA | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| LRC | TTML | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| LRC | SUB | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| LRC | TXT | Convert | Text extraction | Extract only | Extracts cue dialogue text |
| ASS | SRT | Convert | Structural conversion | With limitations | Supports optional timestamp shift & FPS scaling |
| ASS | VTT | Convert | Structural conversion | With limitations | Supports optional timestamp shift & FPS scaling |
| ASS | SBV | Convert | Structural conversion | With limitations | Supports optional timestamp shift & FPS scaling |
| ASS | LRC | Convert | Structural conversion | With limitations | Supports optional timestamp shift & FPS scaling |
| ASS | ASS | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| ASS | SSA | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| ASS | TTML | Convert | Structural conversion | With limitations | Supports optional timestamp shift & FPS scaling |
| ASS | SUB | Convert | Structural conversion | With limitations | Supports optional timestamp shift & FPS scaling |
| ASS | TXT | Convert | Text extraction | Extract only | Extracts cue dialogue text |
| SSA | SRT | Convert | Structural conversion | With limitations | Supports optional timestamp shift & FPS scaling |
| SSA | VTT | Convert | Structural conversion | With limitations | Supports optional timestamp shift & FPS scaling |
| SSA | SBV | Convert | Structural conversion | With limitations | Supports optional timestamp shift & FPS scaling |
| SSA | LRC | Convert | Structural conversion | With limitations | Supports optional timestamp shift & FPS scaling |
| SSA | ASS | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SSA | SSA | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SSA | TTML | Convert | Structural conversion | With limitations | Supports optional timestamp shift & FPS scaling |
| SSA | SUB | Convert | Structural conversion | With limitations | Supports optional timestamp shift & FPS scaling |
| SSA | TXT | Convert | Text extraction | Extract only | Extracts cue dialogue text |
| TTML | SRT | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| TTML | VTT | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| TTML | SBV | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| TTML | LRC | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| TTML | ASS | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| TTML | SSA | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| TTML | TTML | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| TTML | SUB | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| TTML | TXT | Convert | Text extraction | Extract only | Extracts cue dialogue text |
| SUB | SRT | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SUB | VTT | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SUB | SBV | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SUB | LRC | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SUB | ASS | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SUB | SSA | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SUB | TTML | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SUB | SUB | Convert | Structural conversion | Lossless | Supports optional timestamp shift & FPS scaling |
| SUB | TXT | Convert | Text extraction | Extract only | Extracts cue dialogue text |
| TXT | TXT | Convert | Data serialization | Lossless | Normalizes line endings to LF |
| TXT | Base64 | Convert | Data serialization | Lossless | Encodes bytes to Base64 |
| Base64 | TXT | Convert | Data serialization | Lossless | Decodes Base64 payload |
| Base64 | Base64 | Convert | Data serialization | Lossless | Validates and normalizes Base64 |

### `rust-ebook-doc` (8 edges)

| Source | Target | Operation | Semantic | Fidelity | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| FB2 | TXT | Convert | Text extraction | Extract only | Extracts FictionBook paragraphs |
| FB2 | Markdown | Convert | Structural conversion | Structural | Preserves title, sections, and paragraphs |
| FB2 | HTML | Convert | Structural conversion | Structural | — |
| FB2 | EPUB | Convert | Structural conversion | Structural | Packages non-DRM FB2 content as EPUB 3 |
| Markdown | EPUB | Convert | Structural conversion | Structural | Builds valid EPUB 3 container (nav + OPF + XHTML) |
| TXT | EPUB | Convert | Structural conversion | Structural | — |
| HTML | EPUB | Convert | Structural conversion | Structural | — |
| RTF | TXT | Convert | Text extraction | Extract only | Best-effort RTF control-word/hex/Unicode text extraction |

### `rust-font` (4 edges)

| Source | Target | Operation | Semantic | Fidelity | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| TTF | WOFF | Convert | Compression | Lossless | Wraps SFNT tables in WOFF 1.0 with zlib compression |
| OTF | WOFF | Convert | Compression | Lossless | Wraps OpenType/CFF tables in WOFF 1.0 with zlib compression |
| WOFF | TTF | Convert | Decompression | Lossless | Unwraps WOFF 1.0 SFNT tables to TTF |
| WOFF | OTF | Convert | Decompression | Lossless | Unwraps WOFF 1.0 SFNT tables to OTF |

### `rust-gis` (20 edges)

| Source | Target | Operation | Semantic | Fidelity | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| GeoJSON | GeoJSON | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| GeoJSON | GPX | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| GeoJSON | KML | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| GeoJSON | KMZ | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| GPX | GeoJSON | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| GPX | GPX | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| GPX | KML | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| GPX | KMZ | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| KML | GeoJSON | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| KML | GPX | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| KML | KML | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| KML | KMZ | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| KMZ | GeoJSON | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| KMZ | GPX | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| KMZ | KML | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| KMZ | KMZ | Convert | Geospatial conversion | With limitations | WGS84 (EPSG:4326) points & linestrings/tracks |
| SHP | GeoJSON | Convert | Geospatial conversion | With limitations | Read-only ESRI Shapefile geometry; checks sibling .prj sidecar |
| SHP | GPX | Convert | Geospatial conversion | With limitations | Read-only ESRI Shapefile geometry; checks sibling .prj sidecar |
| SHP | KML | Convert | Geospatial conversion | With limitations | Read-only ESRI Shapefile geometry; checks sibling .prj sidecar |
| SHP | KMZ | Convert | Geospatial conversion | With limitations | Read-only ESRI Shapefile geometry; checks sibling .prj sidecar |

### `rust-image` (221 edges)

| Source | Target | Operation | Semantic | Fidelity | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| PNG | PNG | Convert | Format conversion | Lossless | — |
| PNG | JPEG | Convert | Format conversion | Lossy | Alpha flattened onto background color |
| PNG | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| PNG | GIF | Convert | Format conversion | Lossy | — |
| PNG | BMP | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| PNG | TIFF | Convert | Format conversion | Lossless | — |
| PNG | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| PNG | QOI | Convert | Format conversion | Lossless | — |
| PNG | TGA | Convert | Format conversion | Lossless | — |
| PNG | PNM | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| PNG | HDR | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| PNG | EXR | Convert | Format conversion | Lossless | — |
| PNG | Farbfeld | Convert | Format conversion | Lossless | — |
| JPEG | PNG | Convert | Format conversion | Lossless | — |
| JPEG | JPEG | Convert | Format conversion | Lossy | — |
| JPEG | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| JPEG | GIF | Convert | Format conversion | Lossy | — |
| JPEG | BMP | Convert | Format conversion | Lossless | — |
| JPEG | TIFF | Convert | Format conversion | Lossless | — |
| JPEG | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| JPEG | QOI | Convert | Format conversion | Lossless | — |
| JPEG | TGA | Convert | Format conversion | Lossless | — |
| JPEG | PNM | Convert | Format conversion | Lossless | — |
| JPEG | HDR | Convert | Format conversion | Lossless | — |
| JPEG | EXR | Convert | Format conversion | Lossless | — |
| JPEG | Farbfeld | Convert | Format conversion | Lossless | — |
| WebP | PNG | Convert | Format conversion | Lossless | — |
| WebP | JPEG | Convert | Format conversion | Lossy | Alpha flattened onto background color |
| WebP | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| WebP | GIF | Convert | Format conversion | Lossy | — |
| WebP | BMP | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| WebP | TIFF | Convert | Format conversion | Lossless | — |
| WebP | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| WebP | QOI | Convert | Format conversion | Lossless | — |
| WebP | TGA | Convert | Format conversion | Lossless | — |
| WebP | PNM | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| WebP | HDR | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| WebP | EXR | Convert | Format conversion | Lossless | — |
| WebP | Farbfeld | Convert | Format conversion | Lossless | — |
| GIF | PNG | Convert | Format conversion | Lossless | — |
| GIF | JPEG | Convert | Format conversion | Lossy | Alpha flattened onto background color |
| GIF | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| GIF | GIF | Convert | Format conversion | Lossy | Preserves animation frames when untransformed |
| GIF | BMP | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| GIF | TIFF | Convert | Format conversion | Lossless | — |
| GIF | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| GIF | QOI | Convert | Format conversion | Lossless | — |
| GIF | TGA | Convert | Format conversion | Lossless | — |
| GIF | PNM | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| GIF | HDR | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| GIF | EXR | Convert | Format conversion | Lossless | — |
| GIF | Farbfeld | Convert | Format conversion | Lossless | — |
| BMP | PNG | Convert | Format conversion | Lossless | — |
| BMP | JPEG | Convert | Format conversion | Lossy | — |
| BMP | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| BMP | GIF | Convert | Format conversion | Lossy | — |
| BMP | BMP | Convert | Format conversion | Lossless | — |
| BMP | TIFF | Convert | Format conversion | Lossless | — |
| BMP | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| BMP | QOI | Convert | Format conversion | Lossless | — |
| BMP | TGA | Convert | Format conversion | Lossless | — |
| BMP | PNM | Convert | Format conversion | Lossless | — |
| BMP | HDR | Convert | Format conversion | Lossless | — |
| BMP | EXR | Convert | Format conversion | Lossless | — |
| BMP | Farbfeld | Convert | Format conversion | Lossless | — |
| TIFF | PNG | Convert | Format conversion | Lossless | — |
| TIFF | JPEG | Convert | Format conversion | Lossy | Alpha flattened onto background color |
| TIFF | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| TIFF | GIF | Convert | Format conversion | Lossy | — |
| TIFF | BMP | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| TIFF | TIFF | Convert | Format conversion | Lossless | — |
| TIFF | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| TIFF | QOI | Convert | Format conversion | Lossless | — |
| TIFF | TGA | Convert | Format conversion | Lossless | — |
| TIFF | PNM | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| TIFF | HDR | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| TIFF | EXR | Convert | Format conversion | Lossless | — |
| TIFF | Farbfeld | Convert | Format conversion | Lossless | — |
| ICO | PNG | Convert | Format conversion | Lossless | — |
| ICO | JPEG | Convert | Format conversion | Lossy | Alpha flattened onto background color |
| ICO | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| ICO | GIF | Convert | Format conversion | Lossy | — |
| ICO | BMP | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| ICO | TIFF | Convert | Format conversion | Lossless | — |
| ICO | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| ICO | QOI | Convert | Format conversion | Lossless | — |
| ICO | TGA | Convert | Format conversion | Lossless | — |
| ICO | PNM | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| ICO | HDR | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| ICO | EXR | Convert | Format conversion | Lossless | — |
| ICO | Farbfeld | Convert | Format conversion | Lossless | — |
| QOI | PNG | Convert | Format conversion | Lossless | — |
| QOI | JPEG | Convert | Format conversion | Lossy | Alpha flattened onto background color |
| QOI | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| QOI | GIF | Convert | Format conversion | Lossy | — |
| QOI | BMP | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| QOI | TIFF | Convert | Format conversion | Lossless | — |
| QOI | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| QOI | QOI | Convert | Format conversion | Lossless | — |
| QOI | TGA | Convert | Format conversion | Lossless | — |
| QOI | PNM | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| QOI | HDR | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| QOI | EXR | Convert | Format conversion | Lossless | — |
| QOI | Farbfeld | Convert | Format conversion | Lossless | — |
| TGA | PNG | Convert | Format conversion | Lossless | — |
| TGA | JPEG | Convert | Format conversion | Lossy | Alpha flattened onto background color |
| TGA | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| TGA | GIF | Convert | Format conversion | Lossy | — |
| TGA | BMP | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| TGA | TIFF | Convert | Format conversion | Lossless | — |
| TGA | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| TGA | QOI | Convert | Format conversion | Lossless | — |
| TGA | TGA | Convert | Format conversion | Lossless | — |
| TGA | PNM | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| TGA | HDR | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| TGA | EXR | Convert | Format conversion | Lossless | — |
| TGA | Farbfeld | Convert | Format conversion | Lossless | — |
| PNM | PNG | Convert | Format conversion | Lossless | — |
| PNM | JPEG | Convert | Format conversion | Lossy | — |
| PNM | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| PNM | GIF | Convert | Format conversion | Lossy | — |
| PNM | BMP | Convert | Format conversion | Lossless | — |
| PNM | TIFF | Convert | Format conversion | Lossless | — |
| PNM | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| PNM | QOI | Convert | Format conversion | Lossless | — |
| PNM | TGA | Convert | Format conversion | Lossless | — |
| PNM | PNM | Convert | Format conversion | Lossless | — |
| PNM | HDR | Convert | Format conversion | Lossless | — |
| PNM | EXR | Convert | Format conversion | Lossless | — |
| PNM | Farbfeld | Convert | Format conversion | Lossless | — |
| HDR | PNG | Convert | Format conversion | Lossless | — |
| HDR | JPEG | Convert | Format conversion | Lossy | — |
| HDR | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| HDR | GIF | Convert | Format conversion | Lossy | — |
| HDR | BMP | Convert | Format conversion | Lossless | — |
| HDR | TIFF | Convert | Format conversion | Lossless | — |
| HDR | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| HDR | QOI | Convert | Format conversion | Lossless | — |
| HDR | TGA | Convert | Format conversion | Lossless | — |
| HDR | PNM | Convert | Format conversion | Lossless | — |
| HDR | HDR | Convert | Format conversion | Lossless | — |
| HDR | EXR | Convert | Format conversion | Lossless | — |
| HDR | Farbfeld | Convert | Format conversion | Lossless | — |
| EXR | PNG | Convert | Format conversion | Lossless | — |
| EXR | JPEG | Convert | Format conversion | Lossy | Alpha flattened onto background color |
| EXR | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| EXR | GIF | Convert | Format conversion | Lossy | — |
| EXR | BMP | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| EXR | TIFF | Convert | Format conversion | Lossless | — |
| EXR | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| EXR | QOI | Convert | Format conversion | Lossless | — |
| EXR | TGA | Convert | Format conversion | Lossless | — |
| EXR | PNM | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| EXR | HDR | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| EXR | EXR | Convert | Format conversion | Lossless | — |
| EXR | Farbfeld | Convert | Format conversion | Lossless | — |
| DDS | PNG | Convert | Format conversion | Lossless | — |
| DDS | JPEG | Convert | Format conversion | Lossy | Alpha flattened onto background color |
| DDS | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| DDS | GIF | Convert | Format conversion | Lossy | — |
| DDS | BMP | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| DDS | TIFF | Convert | Format conversion | Lossless | — |
| DDS | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| DDS | QOI | Convert | Format conversion | Lossless | — |
| DDS | TGA | Convert | Format conversion | Lossless | — |
| DDS | PNM | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| DDS | HDR | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| DDS | EXR | Convert | Format conversion | Lossless | — |
| DDS | Farbfeld | Convert | Format conversion | Lossless | — |
| Farbfeld | PNG | Convert | Format conversion | Lossless | — |
| Farbfeld | JPEG | Convert | Format conversion | Lossy | Alpha flattened onto background color |
| Farbfeld | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| Farbfeld | GIF | Convert | Format conversion | Lossy | — |
| Farbfeld | BMP | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| Farbfeld | TIFF | Convert | Format conversion | Lossless | — |
| Farbfeld | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| Farbfeld | QOI | Convert | Format conversion | Lossless | — |
| Farbfeld | TGA | Convert | Format conversion | Lossless | — |
| Farbfeld | PNM | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| Farbfeld | HDR | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| Farbfeld | EXR | Convert | Format conversion | Lossless | — |
| Farbfeld | Farbfeld | Convert | Format conversion | Lossless | — |
| JXL | PNG | Convert | Format conversion | Lossless | — |
| JXL | JPEG | Convert | Format conversion | Lossy | Alpha flattened onto background color |
| JXL | WebP | Convert | Format conversion | Lossless | Lossless WebP output |
| JXL | GIF | Convert | Format conversion | Lossy | — |
| JXL | BMP | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| JXL | TIFF | Convert | Format conversion | Lossless | — |
| JXL | ICO | Convert | Format conversion | With limitations | Capped at 256x256 px |
| JXL | QOI | Convert | Format conversion | Lossless | — |
| JXL | TGA | Convert | Format conversion | Lossless | — |
| JXL | PNM | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| JXL | HDR | Convert | Format conversion | With limitations | Alpha flattened onto background color |
| JXL | EXR | Convert | Format conversion | Lossless | — |
| JXL | Farbfeld | Convert | Format conversion | Lossless | — |
| SVG | PNG | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVG | JPEG | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVG | WebP | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVG | GIF | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVG | BMP | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVG | TIFF | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVG | ICO | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVG | QOI | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVG | TGA | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVG | PNM | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVG | HDR | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVG | EXR | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVG | Farbfeld | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVGZ | PNG | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVGZ | JPEG | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVGZ | WebP | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVGZ | GIF | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVGZ | BMP | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVGZ | TIFF | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVGZ | ICO | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVGZ | QOI | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVGZ | TGA | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVGZ | PNM | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVGZ | HDR | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVGZ | EXR | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |
| SVGZ | Farbfeld | Convert | Rasterization | Lossy | Rasterized via pure-Rust resvg |

### `rust-mesh3d` (49 edges)

| Source | Target | Operation | Semantic | Fidelity | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| STL | STL | Convert | 3D geometry conversion | Lossless | Exports binary STL triangle mesh (no materials/UVs) |
| STL | OBJ | Convert | 3D geometry conversion | Lossless | Pure-Rust triangle mesh conversion |
| STL | OFF | Convert | 3D geometry conversion | Lossless | Pure-Rust triangle mesh conversion |
| STL | PLY | Convert | 3D geometry conversion | Lossless | Pure-Rust triangle mesh conversion |
| STL | GLTF | Convert | 3D geometry conversion | Lossless | Exports embedded glTF 2.0 JSON triangle mesh |
| STL | GLB | Convert | 3D geometry conversion | Lossless | Exports binary glTF 2.0 triangle mesh |
| STL | 3MF | Convert | 3D geometry conversion | Lossless | Exports 3MF (ZIP + XML) triangle mesh |
| OBJ | STL | Convert | 3D geometry conversion | With limitations | Exports binary STL triangle mesh (no materials/UVs) |
| OBJ | OBJ | Convert | 3D geometry conversion | Lossless | Pure-Rust triangle mesh conversion |
| OBJ | OFF | Convert | 3D geometry conversion | With limitations | Pure-Rust triangle mesh conversion |
| OBJ | PLY | Convert | 3D geometry conversion | With limitations | Pure-Rust triangle mesh conversion |
| OBJ | GLTF | Convert | 3D geometry conversion | With limitations | Exports embedded glTF 2.0 JSON triangle mesh |
| OBJ | GLB | Convert | 3D geometry conversion | With limitations | Exports binary glTF 2.0 triangle mesh |
| OBJ | 3MF | Convert | 3D geometry conversion | With limitations | Exports 3MF (ZIP + XML) triangle mesh |
| OFF | STL | Convert | 3D geometry conversion | Lossless | Exports binary STL triangle mesh (no materials/UVs) |
| OFF | OBJ | Convert | 3D geometry conversion | Lossless | Pure-Rust triangle mesh conversion |
| OFF | OFF | Convert | 3D geometry conversion | Lossless | Pure-Rust triangle mesh conversion |
| OFF | PLY | Convert | 3D geometry conversion | Lossless | Pure-Rust triangle mesh conversion |
| OFF | GLTF | Convert | 3D geometry conversion | Lossless | Exports embedded glTF 2.0 JSON triangle mesh |
| OFF | GLB | Convert | 3D geometry conversion | Lossless | Exports binary glTF 2.0 triangle mesh |
| OFF | 3MF | Convert | 3D geometry conversion | Lossless | Exports 3MF (ZIP + XML) triangle mesh |
| PLY | STL | Convert | 3D geometry conversion | Lossless | Exports binary STL triangle mesh (no materials/UVs) |
| PLY | OBJ | Convert | 3D geometry conversion | Lossless | Pure-Rust triangle mesh conversion |
| PLY | OFF | Convert | 3D geometry conversion | Lossless | Pure-Rust triangle mesh conversion |
| PLY | PLY | Convert | 3D geometry conversion | Lossless | Pure-Rust triangle mesh conversion |
| PLY | GLTF | Convert | 3D geometry conversion | Lossless | Exports embedded glTF 2.0 JSON triangle mesh |
| PLY | GLB | Convert | 3D geometry conversion | Lossless | Exports binary glTF 2.0 triangle mesh |
| PLY | 3MF | Convert | 3D geometry conversion | Lossless | Exports 3MF (ZIP + XML) triangle mesh |
| GLTF | STL | Convert | 3D geometry conversion | With limitations | Exports binary STL triangle mesh (no materials/UVs) |
| GLTF | OBJ | Convert | 3D geometry conversion | With limitations | Pure-Rust triangle mesh conversion |
| GLTF | OFF | Convert | 3D geometry conversion | With limitations | Pure-Rust triangle mesh conversion |
| GLTF | PLY | Convert | 3D geometry conversion | With limitations | Pure-Rust triangle mesh conversion |
| GLTF | GLTF | Convert | 3D geometry conversion | Lossless | Exports embedded glTF 2.0 JSON triangle mesh |
| GLTF | GLB | Convert | 3D geometry conversion | With limitations | Exports binary glTF 2.0 triangle mesh |
| GLTF | 3MF | Convert | 3D geometry conversion | With limitations | Exports 3MF (ZIP + XML) triangle mesh |
| GLB | STL | Convert | 3D geometry conversion | With limitations | Exports binary STL triangle mesh (no materials/UVs) |
| GLB | OBJ | Convert | 3D geometry conversion | With limitations | Pure-Rust triangle mesh conversion |
| GLB | OFF | Convert | 3D geometry conversion | With limitations | Pure-Rust triangle mesh conversion |
| GLB | PLY | Convert | 3D geometry conversion | With limitations | Pure-Rust triangle mesh conversion |
| GLB | GLTF | Convert | 3D geometry conversion | With limitations | Exports embedded glTF 2.0 JSON triangle mesh |
| GLB | GLB | Convert | 3D geometry conversion | Lossless | Exports binary glTF 2.0 triangle mesh |
| GLB | 3MF | Convert | 3D geometry conversion | With limitations | Exports 3MF (ZIP + XML) triangle mesh |
| 3MF | STL | Convert | 3D geometry conversion | With limitations | Exports binary STL triangle mesh (no materials/UVs) |
| 3MF | OBJ | Convert | 3D geometry conversion | With limitations | Pure-Rust triangle mesh conversion |
| 3MF | OFF | Convert | 3D geometry conversion | With limitations | Pure-Rust triangle mesh conversion |
| 3MF | PLY | Convert | 3D geometry conversion | With limitations | Pure-Rust triangle mesh conversion |
| 3MF | GLTF | Convert | 3D geometry conversion | With limitations | Exports embedded glTF 2.0 JSON triangle mesh |
| 3MF | GLB | Convert | 3D geometry conversion | With limitations | Exports binary glTF 2.0 triangle mesh |
| 3MF | 3MF | Convert | 3D geometry conversion | Lossless | Exports 3MF (ZIP + XML) triangle mesh |

### `rust-office-writer` (7 edges)

| Source | Target | Operation | Semantic | Fidelity | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| CSV | XLSX | Convert | Structural conversion | Structural | Bold header row, numeric typing, auto-fit columns |
| TSV | XLSX | Convert | Structural conversion | Structural | Bold header row, numeric typing, auto-fit columns |
| JSON | XLSX | Convert | Structural conversion | Structural | Bold header row, numeric typing, auto-fit columns |
| Markdown | DOCX | Convert | Structural conversion | Structural | Headings, paragraphs, bullets, bold/italic |
| TXT | DOCX | Convert | Structural conversion | Structural | Line-by-line DOCX paragraphs |
| Markdown | PDF | Convert | Document rendering | Structural | Structural PDF 1.4 with Helvetica pagination |
| TXT | PDF | Convert | Document rendering | Structural | Paginated plain-text PDF 1.4 |

### `rust-vector-pdf` (4 edges)

| Source | Target | Operation | Semantic | Fidelity | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- |
| SVG | PDF | Convert | Vector conversion | Structural | Preserves vector paths, solid fills, and strokes in PDF 1.4 |
| SVGZ | PDF | Convert | Vector conversion | Structural | Decompresses SVGZ and writes native vector paths to PDF 1.4 |
| DXF | SVG | Convert | Vector conversion | With limitations | Converts 2D DXF subset (LINE/LWPOLYLINE/CIRCLE/ARC) to SVG |
| DXF | PDF | Convert | Vector conversion | With limitations | Converts 2D DXF subset to SVG then native PDF 1.4 vector paths |

