use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FormatCategory {
    Image,
    Audio,
    Video,
    Document,
    Archive,
    Data,
    Unknown,
}

impl FormatCategory {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Image => "Image & Vector",
            Self::Audio => "Audio",
            Self::Video => "Video",
            Self::Document => "Document & E-book",
            Self::Archive => "Archive & Compression",
            Self::Data => "Data, Dev & Specialized",
            Self::Unknown => "Unknown",
        }
    }
}

/// Static capability metadata for a format across AnyVerto's self-contained engines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct FormatCapabilities {
    pub can_read: bool,
    pub can_write: bool,
    pub can_inspect: bool,
    pub can_preview: bool,
    pub can_batch: bool,
    pub preserves_metadata: bool,
    pub preserves_animation: bool,
    pub preserves_transparency: bool,
    pub multipage_or_multitrack: bool,
    pub domain: &'static str,
    pub notes: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileFormat {
    // Raster & vector images
    Png,
    Jpeg,
    WebP,
    Gif,
    Bmp,
    Tiff,
    Ico,
    Qoi,
    Tga,
    Pnm,
    Hdr,
    Exr,
    Dds,
    Farbfeld,
    Jxl,
    Svg,
    Svgz,
    Dxf,
    // Documents & Office
    Pdf,
    Docx,
    Pptx,
    Odt,
    Rtf,
    Epub,
    Fb2,
    Xlsx,
    Xls,
    Ods,
    // Archives & compression
    Zip,
    Cbz,
    Cbt,
    Cbr,
    Tar,
    TarGz,
    TarXz,
    TarBz2,
    Gzip,
    Xz,
    Bz2,
    Lzma,
    Lz4,
    Brotli,
    Zstd,
    SevenZip,
    Rar,
    // Audio / Video
    Mp3,
    Wav,
    Flac,
    Ogg,
    M4a,
    Aiff,
    Caf,
    Mp4,
    M4v,
    Mov,
    Mkv,
    Webm,
    // Subtitles
    Srt,
    Vtt,
    Sbv,
    Lrc,
    Ass,
    Ssa,
    Ttml,
    Sub,
    // Text / structured data / encoding
    Csv,
    Tsv,
    Json,
    Jsonl,
    Json5,
    Toml,
    Yaml,
    Xml,
    Ini,
    MsgPack,
    Cbor,
    Text,
    Markdown,
    Html,
    Base64,
    // 3D meshes & CAD
    Stl,
    Obj,
    Off,
    Ply,
    Gltf,
    Glb,
    ThreeMf,
    // GIS / geospatial
    GeoJson,
    Gpx,
    Kml,
    Kmz,
    Shp,
    // Fonts
    Ttf,
    Otf,
    Ttc,
    Woff,
    Unknown,
}

impl FileFormat {
    pub const ALL: &'static [Self] = &[
        Self::Png,
        Self::Jpeg,
        Self::WebP,
        Self::Gif,
        Self::Bmp,
        Self::Tiff,
        Self::Ico,
        Self::Qoi,
        Self::Tga,
        Self::Pnm,
        Self::Hdr,
        Self::Exr,
        Self::Dds,
        Self::Farbfeld,
        Self::Jxl,
        Self::Svg,
        Self::Svgz,
        Self::Dxf,
        Self::Pdf,
        Self::Docx,
        Self::Pptx,
        Self::Odt,
        Self::Rtf,
        Self::Epub,
        Self::Fb2,
        Self::Xlsx,
        Self::Xls,
        Self::Ods,
        Self::Zip,
        Self::Cbz,
        Self::Cbt,
        Self::Cbr,
        Self::Tar,
        Self::TarGz,
        Self::TarXz,
        Self::TarBz2,
        Self::Gzip,
        Self::Xz,
        Self::Bz2,
        Self::Lzma,
        Self::Lz4,
        Self::Brotli,
        Self::Zstd,
        Self::SevenZip,
        Self::Rar,
        Self::Mp3,
        Self::Wav,
        Self::Flac,
        Self::Ogg,
        Self::M4a,
        Self::Aiff,
        Self::Caf,
        Self::Mp4,
        Self::M4v,
        Self::Mov,
        Self::Mkv,
        Self::Webm,
        Self::Srt,
        Self::Vtt,
        Self::Sbv,
        Self::Lrc,
        Self::Ass,
        Self::Ssa,
        Self::Ttml,
        Self::Sub,
        Self::Csv,
        Self::Tsv,
        Self::Json,
        Self::Jsonl,
        Self::Json5,
        Self::Toml,
        Self::Yaml,
        Self::Xml,
        Self::Ini,
        Self::MsgPack,
        Self::Cbor,
        Self::Text,
        Self::Markdown,
        Self::Html,
        Self::Base64,
        Self::Stl,
        Self::Obj,
        Self::Off,
        Self::Ply,
        Self::Gltf,
        Self::Glb,
        Self::ThreeMf,
        Self::GeoJson,
        Self::Gpx,
        Self::Kml,
        Self::Kmz,
        Self::Shp,
        Self::Ttf,
        Self::Otf,
        Self::Ttc,
        Self::Woff,
    ];

    pub const fn category(self) -> FormatCategory {
        match self {
            Self::Png
            | Self::Jpeg
            | Self::WebP
            | Self::Gif
            | Self::Bmp
            | Self::Tiff
            | Self::Ico
            | Self::Qoi
            | Self::Tga
            | Self::Pnm
            | Self::Hdr
            | Self::Exr
            | Self::Dds
            | Self::Farbfeld
            | Self::Jxl
            | Self::Svg
            | Self::Svgz
            | Self::Dxf => FormatCategory::Image,
            Self::Pdf
            | Self::Docx
            | Self::Pptx
            | Self::Odt
            | Self::Rtf
            | Self::Epub
            | Self::Fb2 => FormatCategory::Document,
            Self::Zip
            | Self::Cbz
            | Self::Cbt
            | Self::Cbr
            | Self::Tar
            | Self::TarGz
            | Self::TarXz
            | Self::TarBz2
            | Self::Gzip
            | Self::Xz
            | Self::Bz2
            | Self::Lzma
            | Self::Lz4
            | Self::Brotli
            | Self::Zstd
            | Self::SevenZip
            | Self::Rar => FormatCategory::Archive,
            Self::Mp3 | Self::Wav | Self::Flac | Self::Ogg | Self::M4a | Self::Aiff | Self::Caf => {
                FormatCategory::Audio
            }
            Self::Mp4 | Self::M4v | Self::Mov | Self::Mkv | Self::Webm => FormatCategory::Video,
            Self::Xlsx
            | Self::Xls
            | Self::Ods
            | Self::Csv
            | Self::Tsv
            | Self::Json
            | Self::Jsonl
            | Self::Json5
            | Self::Toml
            | Self::Yaml
            | Self::Xml
            | Self::Ini
            | Self::MsgPack
            | Self::Cbor
            | Self::Text
            | Self::Markdown
            | Self::Html
            | Self::Srt
            | Self::Vtt
            | Self::Sbv
            | Self::Lrc
            | Self::Ass
            | Self::Ssa
            | Self::Ttml
            | Self::Sub
            | Self::Base64
            | Self::Stl
            | Self::Obj
            | Self::Off
            | Self::Ply
            | Self::Gltf
            | Self::Glb
            | Self::ThreeMf
            | Self::GeoJson
            | Self::Gpx
            | Self::Kml
            | Self::Kmz
            | Self::Shp
            | Self::Ttf
            | Self::Otf
            | Self::Ttc
            | Self::Woff => FormatCategory::Data,
            Self::Unknown => FormatCategory::Unknown,
        }
    }

    pub const fn domain_label(self) -> &'static str {
        match self {
            Self::Png
            | Self::Jpeg
            | Self::WebP
            | Self::Gif
            | Self::Bmp
            | Self::Tiff
            | Self::Ico
            | Self::Qoi
            | Self::Tga
            | Self::Pnm
            | Self::Hdr
            | Self::Exr
            | Self::Dds
            | Self::Farbfeld
            | Self::Jxl => "Raster Image",
            Self::Svg | Self::Svgz => "Vector Graphics",
            Self::Dxf => "2D CAD",
            Self::Pdf | Self::Docx | Self::Pptx | Self::Odt | Self::Rtf => "Document",
            Self::Epub | Self::Fb2 | Self::Cbz | Self::Cbt | Self::Cbr => "E-book & Comic",
            Self::Xlsx | Self::Xls | Self::Ods => "Spreadsheet",
            Self::Zip
            | Self::Tar
            | Self::TarGz
            | Self::TarXz
            | Self::TarBz2
            | Self::Gzip
            | Self::Xz
            | Self::Bz2
            | Self::Lzma
            | Self::Lz4
            | Self::Brotli
            | Self::Zstd
            | Self::SevenZip
            | Self::Rar => "Archive & Compression",
            Self::Mp3 | Self::Wav | Self::Flac | Self::Ogg | Self::M4a | Self::Aiff | Self::Caf => {
                "Audio"
            }
            Self::Mp4 | Self::M4v | Self::Mov | Self::Mkv | Self::Webm => "Video Container",
            Self::Srt
            | Self::Vtt
            | Self::Sbv
            | Self::Lrc
            | Self::Ass
            | Self::Ssa
            | Self::Ttml
            | Self::Sub => "Subtitle",
            Self::Csv
            | Self::Tsv
            | Self::Json
            | Self::Jsonl
            | Self::Json5
            | Self::Toml
            | Self::Yaml
            | Self::Xml
            | Self::Ini
            | Self::MsgPack
            | Self::Cbor
            | Self::Text
            | Self::Markdown
            | Self::Html
            | Self::Base64 => "Data & Markup",
            Self::Stl
            | Self::Obj
            | Self::Off
            | Self::Ply
            | Self::Gltf
            | Self::Glb
            | Self::ThreeMf => "3D Mesh",
            Self::GeoJson | Self::Gpx | Self::Kml | Self::Kmz | Self::Shp => "GIS & Geospatial",
            Self::Ttf | Self::Otf | Self::Ttc | Self::Woff => "Font",
            Self::Unknown => "Unknown",
        }
    }

    pub const fn capabilities(self) -> FormatCapabilities {
        let domain = self.domain_label();
        match self {
            Self::Png | Self::Tiff | Self::Qoi | Self::Tga | Self::Farbfeld => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: matches!(self, Self::Png | Self::Tiff),
                can_preview: true,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: true,
                multipage_or_multitrack: matches!(self, Self::Tiff),
                domain,
                notes: "Full pure-Rust raster read/write.",
            },
            Self::WebP => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: true,
                can_preview: true,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: true,
                multipage_or_multitrack: false,
                domain,
                notes: "Built-in encoder writes lossless WebP.",
            },
            Self::Gif => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: false,
                can_preview: true,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: true,
                preserves_transparency: true,
                multipage_or_multitrack: true,
                domain,
                notes: "GIF -> GIF preserves animation frames when no resize/lossy step conflicts.",
            },
            Self::Ico => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: false,
                can_preview: true,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: true,
                multipage_or_multitrack: false,
                domain,
                notes: "Output capped at 256x256 px.",
            },
            Self::Jpeg | Self::Bmp | Self::Pnm | Self::Hdr => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: matches!(self, Self::Jpeg),
                can_preview: true,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "Alpha flattened onto configured background color (default white).",
            },
            Self::Exr => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: false,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: true,
                multipage_or_multitrack: false,
                domain,
                notes: "OpenEXR 32-bit float RGBA.",
            },
            Self::Dds | Self::Jxl => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: false,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: true,
                multipage_or_multitrack: false,
                domain,
                notes: "Read-only decoding (DDS via image-rs, JPEG XL via pure-Rust jxl-oxide).",
            },
            Self::Dxf => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: true,
                multipage_or_multitrack: false,
                domain,
                notes: "2D CAD subset (LINE/POLYLINE/LWPOLYLINE/CIRCLE/ARC) -> SVG/PDF; no 3D ACIS or full AutoCAD fidelity.",
            },
            Self::Svg | Self::Svgz => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: true,
                can_preview: true,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: true,
                multipage_or_multitrack: false,
                domain,
                notes: "Rasterizes to 13 raster formats or exports vector paths to PDF.",
            },
            Self::Pdf => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: true,
                domain,
                notes: "Merge, split, rotate, inspect, strip metadata, extract JPEG; built from images/CBZ/CBT/SVG/MD.",
            },
            Self::Docx => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "Structural DOCX write (headings/paragraphs/styles) and text/media extraction.",
            },
            Self::Pptx | Self::Odt | Self::Rtf => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "Text (and embedded media for PPTX/ODT) extraction only.",
            },
            Self::Epub => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: true,
                domain,
                notes: "Non-DRM EPUB metadata/spine inspect, text extract, and MD/TXT/HTML/FB2 -> EPUB3.",
            },
            Self::Fb2 => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "FictionBook XML read -> TXT, HTML, Markdown, EPUB.",
            },
            Self::Xlsx => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: true,
                domain,
                notes: "Multi-sheet read via calamine; single-sheet write via rust_xlsxwriter.",
            },
            Self::Xls | Self::Ods => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: true,
                domain,
                notes: "Read-only workbook extraction via calamine.",
            },
            Self::Cbz => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: true,
                domain,
                notes: "Comic ZIP: convert to PDF, extract, inspect, or bundle images into CBZ.",
            },
            Self::Cbt => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: true,
                domain,
                notes: "Comic TAR: convert to PDF, extract, and inspect.",
            },
            Self::Zip | Self::SevenZip | Self::Tar | Self::TarGz | Self::TarXz => {
                FormatCapabilities {
                    can_read: true,
                    can_write: true,
                    can_inspect: true,
                    can_preview: false,
                    can_batch: true,
                    preserves_metadata: false,
                    preserves_animation: false,
                    preserves_transparency: false,
                    multipage_or_multitrack: true,
                    domain,
                    notes: "Zip-Slip guarded create/extract/repack/list/verify.",
                }
            }
            Self::Gzip | Self::Xz | Self::Lzma | Self::Lz4 | Self::Brotli => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: false,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "Single-stream lossless compression/decompression.",
            },
            Self::Zstd | Self::Bz2 => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: false,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "Pure-Rust single-stream decompression (ruzstd / bzip2-rs); re-pack to GZIP/XZ/LZMA/LZ4/Brotli.",
            },
            Self::TarBz2 => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: true,
                domain,
                notes: "Read-only TAR.BZ2 (bzip2-rs + tar): extract, list, verify, or repack to ZIP/7Z/TAR/TAR.GZ/TAR.XZ.",
            },
            Self::Cbr => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: true,
                domain,
                notes: "Read-only Comic RAR (via statically compiled UnRAR): convert to PDF, extract, and list.",
            },
            Self::Rar => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: true,
                domain,
                notes: "Read-only RAR4/RAR5 (via statically compiled UnRAR): extract, list, verify, or repack to ZIP/7Z/TAR/TAR.GZ/TAR.XZ. RAR creation is proprietary.",
            },
            Self::Wav | Self::Flac => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "Pure-Rust decode/encode (16/24-bit WAV, lossless FLAC).",
            },
            Self::Mp3 | Self::Ogg | Self::M4a | Self::Aiff | Self::Caf => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "Pure-Rust decode to WAV/FLAC via symphonia (incl. ALAC in CAF/M4A); tag inspect via lofty.",
            },
            Self::Mp4 | Self::M4v | Self::Mov | Self::Mkv | Self::Webm => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: true,
                domain,
                notes: "Video container inspect + extracts primary audio stream to WAV/FLAC; video transcoding is future R&D.",
            },
            Self::Srt
            | Self::Vtt
            | Self::Sbv
            | Self::Lrc
            | Self::Ass
            | Self::Ssa
            | Self::Ttml
            | Self::Sub => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "Pure-Rust timed text conversion with optional timestamp shift & FPS scale (MicroDVD .sub is text-only, not VobSub).",
            },
            Self::Csv
            | Self::Tsv
            | Self::Json
            | Self::Jsonl
            | Self::Json5
            | Self::Toml
            | Self::Yaml
            | Self::Xml
            | Self::Ini
            | Self::MsgPack
            | Self::Cbor
            | Self::Text
            | Self::Markdown
            | Self::Html
            | Self::Base64 => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "Pure-Rust structured data/markup conversion.",
            },
            Self::Stl
            | Self::Obj
            | Self::Off
            | Self::Ply
            | Self::Gltf
            | Self::Glb
            | Self::ThreeMf => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "Pure-Rust triangle mesh conversion; materials/textures/animations dropped.",
            },
            Self::GeoJson | Self::Gpx | Self::Kml | Self::Kmz => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "WGS84 (EPSG:4326) geospatial vector conversion.",
            },
            Self::Shp => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "Read-only ESRI Shapefile geometry -> GeoJSON/GPX/KML/KMZ with .prj CRS sidecar check.",
            },
            Self::Ttf | Self::Otf => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: true,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "Font metadata inspect + TTF/OTF <-> WOFF 1.0 conversion.",
            },
            Self::Woff => FormatCapabilities {
                can_read: true,
                can_write: true,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: true,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "Pure-Rust WOFF 1.0 <-> TTF/OTF table container conversion.",
            },
            Self::Ttc => FormatCapabilities {
                can_read: true,
                can_write: false,
                can_inspect: true,
                can_preview: false,
                can_batch: true,
                preserves_metadata: true,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: true,
                domain,
                notes: "Font collection metadata inspect + face unpacking to individual TTF/OTF files.",
            },
            Self::Unknown => FormatCapabilities {
                can_read: false,
                can_write: false,
                can_inspect: false,
                can_preview: false,
                can_batch: false,
                preserves_metadata: false,
                preserves_animation: false,
                preserves_transparency: false,
                multipage_or_multitrack: false,
                domain,
                notes: "Unrecognized format.",
            },
        }
    }

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::WebP => "webp",
            Self::Gif => "gif",
            Self::Bmp => "bmp",
            Self::Tiff => "tiff",
            Self::Ico => "ico",
            Self::Qoi => "qoi",
            Self::Tga => "tga",
            Self::Pnm => "ppm",
            Self::Hdr => "hdr",
            Self::Exr => "exr",
            Self::Dds => "dds",
            Self::Farbfeld => "ff",
            Self::Jxl => "jxl",
            Self::Svg => "svg",
            Self::Svgz => "svgz",
            Self::Dxf => "dxf",
            Self::Pdf => "pdf",
            Self::Docx => "docx",
            Self::Pptx => "pptx",
            Self::Odt => "odt",
            Self::Rtf => "rtf",
            Self::Epub => "epub",
            Self::Fb2 => "fb2",
            Self::Xlsx => "xlsx",
            Self::Xls => "xls",
            Self::Ods => "ods",
            Self::Zip => "zip",
            Self::Cbz => "cbz",
            Self::Cbt => "cbt",
            Self::Cbr => "cbr",
            Self::Tar => "tar",
            Self::TarGz => "tar.gz",
            Self::TarXz => "tar.xz",
            Self::TarBz2 => "tar.bz2",
            Self::Gzip => "gz",
            Self::Xz => "xz",
            Self::Bz2 => "bz2",
            Self::Lzma => "lzma",
            Self::Lz4 => "lz4",
            Self::Brotli => "br",
            Self::Zstd => "zst",
            Self::SevenZip => "7z",
            Self::Rar => "rar",
            Self::Mp3 => "mp3",
            Self::Wav => "wav",
            Self::Flac => "flac",
            Self::Ogg => "ogg",
            Self::M4a => "m4a",
            Self::Aiff => "aiff",
            Self::Caf => "caf",
            Self::Mp4 => "mp4",
            Self::M4v => "m4v",
            Self::Mov => "mov",
            Self::Mkv => "mkv",
            Self::Webm => "webm",
            Self::Srt => "srt",
            Self::Vtt => "vtt",
            Self::Sbv => "sbv",
            Self::Lrc => "lrc",
            Self::Ass => "ass",
            Self::Ssa => "ssa",
            Self::Ttml => "ttml",
            Self::Sub => "sub",
            Self::Csv => "csv",
            Self::Tsv => "tsv",
            Self::Json => "json",
            Self::Jsonl => "jsonl",
            Self::Json5 => "json5",
            Self::Toml => "toml",
            Self::Yaml => "yaml",
            Self::Xml => "xml",
            Self::Ini => "ini",
            Self::MsgPack => "msgpack",
            Self::Cbor => "cbor",
            Self::Text => "txt",
            Self::Markdown => "md",
            Self::Html => "html",
            Self::Base64 => "b64",
            Self::Stl => "stl",
            Self::Obj => "obj",
            Self::Off => "off",
            Self::Ply => "ply",
            Self::Gltf => "gltf",
            Self::Glb => "glb",
            Self::ThreeMf => "3mf",
            Self::GeoJson => "geojson",
            Self::Gpx => "gpx",
            Self::Kml => "kml",
            Self::Kmz => "kmz",
            Self::Shp => "shp",
            Self::Ttf => "ttf",
            Self::Otf => "otf",
            Self::Ttc => "ttc",
            Self::Woff => "woff",
            Self::Unknown => "",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpeg => "JPEG",
            Self::WebP => "WebP",
            Self::Gif => "GIF",
            Self::Bmp => "BMP",
            Self::Tiff => "TIFF",
            Self::Ico => "ICO",
            Self::Qoi => "QOI",
            Self::Tga => "TGA",
            Self::Pnm => "PNM",
            Self::Hdr => "HDR",
            Self::Exr => "EXR",
            Self::Dds => "DDS",
            Self::Farbfeld => "Farbfeld",
            Self::Jxl => "JXL",
            Self::Svg => "SVG",
            Self::Svgz => "SVGZ",
            Self::Dxf => "DXF",
            Self::Pdf => "PDF",
            Self::Docx => "DOCX",
            Self::Pptx => "PPTX",
            Self::Odt => "ODT",
            Self::Rtf => "RTF",
            Self::Epub => "EPUB",
            Self::Fb2 => "FB2",
            Self::Xlsx => "XLSX",
            Self::Xls => "XLS",
            Self::Ods => "ODS",
            Self::Zip => "ZIP",
            Self::Cbz => "CBZ",
            Self::Cbt => "CBT",
            Self::Cbr => "CBR",
            Self::Tar => "TAR",
            Self::TarGz => "TAR.GZ",
            Self::TarXz => "TAR.XZ",
            Self::TarBz2 => "TAR.BZ2",
            Self::Gzip => "GZIP",
            Self::Xz => "XZ",
            Self::Bz2 => "BZ2",
            Self::Lzma => "LZMA",
            Self::Lz4 => "LZ4",
            Self::Brotli => "Brotli",
            Self::Zstd => "ZSTD",
            Self::SevenZip => "7Z",
            Self::Rar => "RAR",
            Self::Mp3 => "MP3",
            Self::Wav => "WAV",
            Self::Flac => "FLAC",
            Self::Ogg => "OGG",
            Self::M4a => "M4A",
            Self::Aiff => "AIFF",
            Self::Caf => "CAF",
            Self::Mp4 => "MP4",
            Self::M4v => "M4V",
            Self::Mov => "MOV",
            Self::Mkv => "MKV",
            Self::Webm => "WebM",
            Self::Srt => "SRT",
            Self::Vtt => "VTT",
            Self::Sbv => "SBV",
            Self::Lrc => "LRC",
            Self::Ass => "ASS",
            Self::Ssa => "SSA",
            Self::Ttml => "TTML",
            Self::Sub => "SUB",
            Self::Csv => "CSV",
            Self::Tsv => "TSV",
            Self::Json => "JSON",
            Self::Jsonl => "JSONL",
            Self::Json5 => "JSON5",
            Self::Toml => "TOML",
            Self::Yaml => "YAML",
            Self::Xml => "XML",
            Self::Ini => "INI",
            Self::MsgPack => "MessagePack",
            Self::Cbor => "CBOR",
            Self::Text => "TXT",
            Self::Markdown => "Markdown",
            Self::Html => "HTML",
            Self::Base64 => "Base64",
            Self::Stl => "STL",
            Self::Obj => "OBJ",
            Self::Off => "OFF",
            Self::Ply => "PLY",
            Self::Gltf => "GLTF",
            Self::Glb => "GLB",
            Self::ThreeMf => "3MF",
            Self::GeoJson => "GeoJSON",
            Self::Gpx => "GPX",
            Self::Kml => "KML",
            Self::Kmz => "KMZ",
            Self::Shp => "SHP",
            Self::Ttf => "TTF",
            Self::Otf => "OTF",
            Self::Ttc => "TTC",
            Self::Woff => "WOFF",
            Self::Unknown => "Unknown",
        }
    }

    pub const fn mime_type(self) -> Option<&'static str> {
        match self {
            Self::Png => Some("image/png"),
            Self::Jpeg => Some("image/jpeg"),
            Self::WebP => Some("image/webp"),
            Self::Gif => Some("image/gif"),
            Self::Bmp => Some("image/bmp"),
            Self::Tiff => Some("image/tiff"),
            Self::Ico => Some("image/x-icon"),
            Self::Qoi => Some("image/qoi"),
            Self::Tga => Some("image/x-tga"),
            Self::Pnm => Some("image/x-portable-anymap"),
            Self::Hdr => Some("image/vnd.radiance"),
            Self::Exr => Some("image/aces"),
            Self::Dds => Some("image/vnd.ms-dds"),
            Self::Farbfeld => Some("image/x-farbfeld"),
            Self::Jxl => Some("image/jxl"),
            Self::Svg | Self::Svgz => Some("image/svg+xml"),
            Self::Dxf => Some("image/vnd.dxf"),
            Self::Pdf => Some("application/pdf"),
            Self::Docx => {
                Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document")
            }
            Self::Pptx => {
                Some("application/vnd.openxmlformats-officedocument.presentationml.presentation")
            }
            Self::Odt => Some("application/vnd.oasis.opendocument.text"),
            Self::Rtf => Some("application/rtf"),
            Self::Epub => Some("application/epub+zip"),
            Self::Fb2 => Some("application/x-fictionbook+xml"),
            Self::Xlsx => Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
            Self::Xls => Some("application/vnd.ms-excel"),
            Self::Ods => Some("application/vnd.oasis.opendocument.spreadsheet"),
            Self::Zip => Some("application/zip"),
            Self::Cbz => Some("application/vnd.comicbook+zip"),
            Self::Cbt => Some("application/x-cbt"),
            Self::Cbr => Some("application/vnd.comicbook-rar"),
            Self::Tar => Some("application/x-tar"),
            Self::TarGz | Self::Gzip => Some("application/gzip"),
            Self::TarXz | Self::Xz => Some("application/x-xz"),
            Self::TarBz2 | Self::Bz2 => Some("application/x-bzip2"),
            Self::Lzma => Some("application/x-lzma"),
            Self::Lz4 => Some("application/x-lz4"),
            Self::Brotli => Some("application/x-brotli"),
            Self::Zstd => Some("application/zstd"),
            Self::SevenZip => Some("application/x-7z-compressed"),
            Self::Rar => Some("application/vnd.rar"),
            Self::Mp3 => Some("audio/mpeg"),
            Self::Wav => Some("audio/wav"),
            Self::Flac => Some("audio/flac"),
            Self::Ogg => Some("audio/ogg"),
            Self::M4a => Some("audio/mp4"),
            Self::Aiff => Some("audio/aiff"),
            Self::Caf => Some("audio/x-caf"),
            Self::Mp4 | Self::M4v => Some("video/mp4"),
            Self::Mov => Some("video/quicktime"),
            Self::Mkv => Some("video/x-matroska"),
            Self::Webm => Some("video/webm"),
            Self::Srt => Some("application/x-subrip"),
            Self::Vtt => Some("text/vtt"),
            Self::Sbv => Some("text/plain"),
            Self::Lrc => Some("text/plain"),
            Self::Ass | Self::Ssa => Some("text/x-ssa"),
            Self::Ttml => Some("application/ttml+xml"),
            Self::Sub => Some("text/plain"),
            Self::Csv => Some("text/csv"),
            Self::Tsv => Some("text/tab-separated-values"),
            Self::Json => Some("application/json"),
            Self::Jsonl => Some("application/x-ndjson"),
            Self::Json5 => Some("application/json5"),
            Self::Toml => Some("application/toml"),
            Self::Yaml => Some("application/yaml"),
            Self::Xml => Some("application/xml"),
            Self::Ini => Some("text/plain"),
            Self::MsgPack => Some("application/msgpack"),
            Self::Cbor => Some("application/cbor"),
            Self::Text => Some("text/plain"),
            Self::Markdown => Some("text/markdown"),
            Self::Html => Some("text/html"),
            Self::Base64 => Some("text/plain"),
            Self::Stl => Some("model/stl"),
            Self::Obj => Some("model/obj"),
            Self::Off => Some("model/off"),
            Self::Ply => Some("model/ply"),
            Self::Gltf => Some("model/gltf+json"),
            Self::Glb => Some("model/gltf-binary"),
            Self::ThreeMf => Some("model/3mf"),
            Self::GeoJson => Some("application/geo+json"),
            Self::Gpx => Some("application/gpx+xml"),
            Self::Kml => Some("application/vnd.google-earth.kml+xml"),
            Self::Kmz => Some("application/vnd.google-earth.kmz"),
            Self::Shp => Some("application/x-esri-shapefile"),
            Self::Ttf => Some("font/ttf"),
            Self::Otf => Some("font/otf"),
            Self::Ttc => Some("font/collection"),
            Self::Woff => Some("font/woff"),
            Self::Unknown => None,
        }
    }

    /// Returns whether this format natively preserves an alpha (transparency) channel.
    pub const fn supports_alpha(self) -> bool {
        matches!(
            self,
            Self::Png
                | Self::WebP
                | Self::Gif
                | Self::Tiff
                | Self::Ico
                | Self::Qoi
                | Self::Tga
                | Self::Exr
                | Self::Dds
                | Self::Farbfeld
                | Self::Jxl
                | Self::Svg
                | Self::Svgz
                | Self::Dxf
        )
    }

    pub fn from_extension(ext: &str) -> Self {
        match ext
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase()
            .as_str()
        {
            "png" => Self::Png,
            "jpg" | "jpeg" | "jpe" | "jfif" => Self::Jpeg,
            "webp" => Self::WebP,
            "gif" => Self::Gif,
            "bmp" | "dib" => Self::Bmp,
            "tif" | "tiff" => Self::Tiff,
            "ico" => Self::Ico,
            "qoi" => Self::Qoi,
            "tga" => Self::Tga,
            "ppm" | "pgm" | "pbm" | "pnm" | "pam" => Self::Pnm,
            "hdr" => Self::Hdr,
            "exr" => Self::Exr,
            "dds" => Self::Dds,
            "ff" | "farbfeld" => Self::Farbfeld,
            "jxl" => Self::Jxl,
            "svg" => Self::Svg,
            "svgz" => Self::Svgz,
            "dxf" => Self::Dxf,
            "pdf" => Self::Pdf,
            "docx" => Self::Docx,
            "pptx" => Self::Pptx,
            "odt" => Self::Odt,
            "rtf" => Self::Rtf,
            "epub" => Self::Epub,
            "fb2" => Self::Fb2,
            "xlsx" | "xlsm" | "xlsb" => Self::Xlsx,
            "xls" => Self::Xls,
            "ods" => Self::Ods,
            "zip" => Self::Zip,
            "cbz" => Self::Cbz,
            "cbt" => Self::Cbt,
            "cbr" => Self::Cbr,
            "tar" => Self::Tar,
            "tgz" | "tar.gz" => Self::TarGz,
            "txz" | "tar.xz" => Self::TarXz,
            "tbz2" | "tar.bz2" => Self::TarBz2,
            "gz" | "gzip" => Self::Gzip,
            "xz" => Self::Xz,
            "bz2" | "bzip2" => Self::Bz2,
            "lzma" => Self::Lzma,
            "lz4" => Self::Lz4,
            "br" | "brotli" => Self::Brotli,
            "zst" | "zstd" => Self::Zstd,
            "7z" => Self::SevenZip,
            "rar" => Self::Rar,
            "mp3" => Self::Mp3,
            "wav" | "wave" => Self::Wav,
            "flac" => Self::Flac,
            "ogg" | "oga" => Self::Ogg,
            "m4a" | "m4b" | "aac" => Self::M4a,
            "aif" | "aiff" | "aifc" => Self::Aiff,
            "caf" => Self::Caf,
            "mp4" => Self::Mp4,
            "m4v" => Self::M4v,
            "mov" | "qt" => Self::Mov,
            "mkv" => Self::Mkv,
            "webm" => Self::Webm,
            "srt" => Self::Srt,
            "vtt" => Self::Vtt,
            "sbv" => Self::Sbv,
            "lrc" => Self::Lrc,
            "ass" => Self::Ass,
            "ssa" => Self::Ssa,
            "ttml" | "dfxp" => Self::Ttml,
            "sub" => Self::Sub,
            "csv" => Self::Csv,
            "tsv" => Self::Tsv,
            "json" => Self::Json,
            "jsonl" | "ndjson" => Self::Jsonl,
            "json5" => Self::Json5,
            "toml" => Self::Toml,
            "yaml" | "yml" => Self::Yaml,
            "xml" => Self::Xml,
            "ini" | "cfg" => Self::Ini,
            "msgpack" | "mpk" => Self::MsgPack,
            "cbor" => Self::Cbor,
            "txt" | "log" => Self::Text,
            "md" | "markdown" => Self::Markdown,
            "html" | "htm" | "xhtml" => Self::Html,
            "b64" | "base64" => Self::Base64,
            "stl" => Self::Stl,
            "obj" => Self::Obj,
            "off" => Self::Off,
            "ply" => Self::Ply,
            "gltf" => Self::Gltf,
            "glb" => Self::Glb,
            "3mf" => Self::ThreeMf,
            "geojson" => Self::GeoJson,
            "gpx" => Self::Gpx,
            "kml" => Self::Kml,
            "kmz" => Self::Kmz,
            "shp" => Self::Shp,
            "ttf" => Self::Ttf,
            "otf" => Self::Otf,
            "ttc" | "otc" => Self::Ttc,
            "woff" => Self::Woff,
            _ => Self::Unknown,
        }
    }

    pub fn from_mime(mime: &str) -> Self {
        match mime.trim().to_ascii_lowercase().as_str() {
            "image/png" => Self::Png,
            "image/jpeg" => Self::Jpeg,
            "image/webp" => Self::WebP,
            "image/gif" => Self::Gif,
            "image/bmp" | "image/x-ms-bmp" => Self::Bmp,
            "image/tiff" => Self::Tiff,
            "image/x-icon" | "image/vnd.microsoft.icon" => Self::Ico,
            "image/qoi" => Self::Qoi,
            "image/x-tga" => Self::Tga,
            "image/x-portable-anymap" => Self::Pnm,
            "image/vnd.radiance" => Self::Hdr,
            "image/aces" => Self::Exr,
            "image/vnd.ms-dds" => Self::Dds,
            "image/x-farbfeld" => Self::Farbfeld,
            "image/jxl" => Self::Jxl,
            "image/svg+xml" => Self::Svg,
            "image/vnd.dxf" => Self::Dxf,
            "application/pdf" => Self::Pdf,
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => Self::Docx,
            "application/vnd.openxmlformats-officedocument.presentationml.presentation" => {
                Self::Pptx
            }
            "application/vnd.oasis.opendocument.text" => Self::Odt,
            "application/rtf" | "text/rtf" => Self::Rtf,
            "application/epub+zip" => Self::Epub,
            "application/x-fictionbook+xml" => Self::Fb2,
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => Self::Xlsx,
            "application/vnd.ms-excel" => Self::Xls,
            "application/vnd.oasis.opendocument.spreadsheet" => Self::Ods,
            "application/zip" => Self::Zip,
            "application/vnd.comicbook+zip" => Self::Cbz,
            "application/x-cbt" => Self::Cbt,
            "application/vnd.comicbook-rar" => Self::Cbr,
            "application/x-tar" => Self::Tar,
            "application/gzip" => Self::Gzip,
            "application/x-xz" => Self::Xz,
            "application/x-bzip2" => Self::Bz2,
            "application/x-lzma" => Self::Lzma,
            "application/x-lz4" => Self::Lz4,
            "application/x-brotli" => Self::Brotli,
            "application/zstd" => Self::Zstd,
            "application/x-7z-compressed" => Self::SevenZip,
            "application/vnd.rar" | "application/x-rar-compressed" => Self::Rar,
            "audio/mpeg" => Self::Mp3,
            "audio/wav" | "audio/x-wav" => Self::Wav,
            "audio/flac" => Self::Flac,
            "audio/ogg" => Self::Ogg,
            "audio/mp4" | "audio/x-m4a" => Self::M4a,
            "audio/aiff" | "audio/x-aiff" => Self::Aiff,
            "audio/x-caf" => Self::Caf,
            "video/mp4" => Self::Mp4,
            "video/quicktime" => Self::Mov,
            "video/x-matroska" => Self::Mkv,
            "video/webm" => Self::Webm,
            "application/x-subrip" => Self::Srt,
            "text/vtt" => Self::Vtt,
            "text/x-ssa" => Self::Ass,
            "application/ttml+xml" => Self::Ttml,
            "text/csv" => Self::Csv,
            "text/tab-separated-values" => Self::Tsv,
            "application/json" => Self::Json,
            "application/x-ndjson" => Self::Jsonl,
            "application/json5" => Self::Json5,
            "application/toml" => Self::Toml,
            "application/yaml" | "text/yaml" => Self::Yaml,
            "application/xml" | "text/xml" => Self::Xml,
            "application/msgpack" => Self::MsgPack,
            "application/cbor" => Self::Cbor,
            "text/plain" => Self::Text,
            "text/markdown" => Self::Markdown,
            "text/html" => Self::Html,
            "model/stl" => Self::Stl,
            "model/obj" => Self::Obj,
            "model/off" => Self::Off,
            "model/ply" => Self::Ply,
            "model/gltf+json" => Self::Gltf,
            "model/gltf-binary" => Self::Glb,
            "model/3mf" => Self::ThreeMf,
            "application/geo+json" => Self::GeoJson,
            "application/gpx+xml" => Self::Gpx,
            "application/vnd.google-earth.kml+xml" => Self::Kml,
            "application/vnd.google-earth.kmz" => Self::Kmz,
            "application/x-esri-shapefile" => Self::Shp,
            "font/ttf" => Self::Ttf,
            "font/otf" => Self::Otf,
            "font/collection" => Self::Ttc,
            "font/woff" => Self::Woff,
            _ => Self::Unknown,
        }
    }
}

impl fmt::Display for FileFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display_name())
    }
}
