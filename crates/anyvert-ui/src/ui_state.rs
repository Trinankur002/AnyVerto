//! Pure, unit-tested UI view-model helpers, inspector capability rules, deep inspection
//! models, Toolbox catalog, and Ctrl+K command palette definitions.

use anyvert_app::{
    ArchiveEntryInfo, ArchiveIntegrityReport, AudioInfo, EpubInfo, FontInfo, GisInfo,
    ImageMetadataInfo, MeshInfo, PdfInfo, VideoContainerInfo,
};
use anyvert_core::{FileFormat, FormatCategory};

/// Deep metadata summary populated asynchronously from `anyvert-app` inspectors.
#[derive(Debug, Clone)]
pub enum DeepInspectData {
    Image {
        info: ImageMetadataInfo,
    },
    Audio {
        info: AudioInfo,
        waveform: Vec<f32>,
    },
    Video {
        info: VideoContainerInfo,
    },
    Pdf {
        info: PdfInfo,
        text_preview: Option<String>,
    },
    Archive {
        format_label: String,
        entries: Vec<ArchiveEntryInfo>,
        integrity: Option<ArchiveIntegrityReport>,
    },
    Epub {
        info: EpubInfo,
    },
    Mesh {
        info: MeshInfo,
    },
    Gis {
        info: GisInfo,
    },
    Font {
        info: FontInfo,
    },
    TextPreview {
        title: String,
        body: String,
    },
    Error(String),
}

/// Returns `true` when `fmt` should expose image quality/resize/transform controls in the Inspector.
/// Derived from `FormatCategory::Image` so newly added image formats (`JXL`, etc.) are never missed.
pub const fn supports_image_controls(fmt: FileFormat) -> bool {
    matches!(fmt.category(), FormatCategory::Image)
}

/// Returns `true` when `fmt` supports pixel-crop presets (raster formats).
pub const fn supports_crop_controls(fmt: FileFormat) -> bool {
    matches!(fmt.category(), FormatCategory::Image)
        && !matches!(fmt, FileFormat::Svg | FileFormat::Svgz)
}

/// Returns `true` when `fmt` is a timed-text subtitle format supporting shift/FPS adjustments.
pub const fn supports_subtitle_controls(fmt: FileFormat) -> bool {
    matches!(
        fmt,
        FileFormat::Srt
            | FileFormat::Vtt
            | FileFormat::Sbv
            | FileFormat::Lrc
            | FileFormat::Ass
            | FileFormat::Ssa
            | FileFormat::Ttml
            | FileFormat::Sub
    )
}

/// Returns `true` when `target` is a PCM/lossless audio export supporting sample rate & channel mixdown.
pub const fn supports_audio_output_controls(target: Option<FileFormat>) -> bool {
    matches!(target, Some(FileFormat::Wav | FileFormat::Flac))
}

/// Returns `true` when a file format supports deep metadata inspection in Inspector / Toolbox.
pub const fn supports_deep_inspection(fmt: FileFormat) -> bool {
    matches!(
        fmt.category(),
        FormatCategory::Image
            | FormatCategory::Audio
            | FormatCategory::Video
            | FormatCategory::Archive
    ) || matches!(
        fmt,
        FileFormat::Pdf
            | FileFormat::Epub
            | FileFormat::Stl
            | FileFormat::Obj
            | FileFormat::Off
            | FileFormat::Ply
            | FileFormat::Gltf
            | FileFormat::Glb
            | FileFormat::ThreeMf
            | FileFormat::GeoJson
            | FileFormat::Gpx
            | FileFormat::Kml
            | FileFormat::Kmz
            | FileFormat::Shp
            | FileFormat::Ttf
            | FileFormat::Otf
            | FileFormat::Ttc
            | FileFormat::Woff
    )
}

/// Computes a centered `[x, y, width, height]` pixel crop rectangle bounded cleanly inside `img_w × img_h`.
pub fn compute_center_crop(
    img_w: u32,
    img_h: u32,
    aspect_w: u32,
    aspect_h: u32,
    scale_pct: u32,
) -> Option<[u32; 4]> {
    if img_w == 0 || img_h == 0 || aspect_w == 0 || aspect_h == 0 {
        return None;
    }
    let scale = (scale_pct.clamp(10, 100) as f64) / 100.0;
    let target_ratio = aspect_w as f64 / aspect_h as f64;
    let img_ratio = img_w as f64 / img_h as f64;

    let (base_w, base_h) = if img_ratio > target_ratio {
        let h = img_h as f64;
        (h * target_ratio, h)
    } else {
        let w = img_w as f64;
        (w, w / target_ratio)
    };

    let cw = ((base_w * scale).round() as u32).clamp(1, img_w);
    let ch = ((base_h * scale).round() as u32).clamp(1, img_h);
    let x = (img_w.saturating_sub(cw)) / 2;
    let y = (img_h.saturating_sub(ch)) / 2;
    Some([x, y, cw, ch])
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolboxCategory {
    All,
    Images,
    Audio,
    Video,
    Documents,
    Archives,
    Ebooks,
    ThreeD,
    Gis,
    Fonts,
    FileUtilities,
}

impl ToolboxCategory {
    pub const ALL: &'static [Self] = &[
        Self::All,
        Self::Images,
        Self::Audio,
        Self::Video,
        Self::Documents,
        Self::Archives,
        Self::Ebooks,
        Self::ThreeD,
        Self::Gis,
        Self::Fonts,
        Self::FileUtilities,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All Tools",
            Self::Images => "Images",
            Self::Audio => "Audio",
            Self::Video => "Video",
            Self::Documents => "Documents",
            Self::Archives => "Archives",
            Self::Ebooks => "eBooks",
            Self::ThreeD => "3D",
            Self::Gis => "GIS",
            Self::Fonts => "Fonts",
            Self::FileUtilities => "File Utilities",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolboxToolSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub category: ToolboxCategory,
    pub accepted_hint: &'static str,
    pub is_multi_file: bool,
}

pub const TOOLBOX_TOOLS: &[ToolboxToolSpec] = &[
    ToolboxToolSpec {
        id: "img-inspect",
        title: "Image & EXIF Inspector",
        subtitle: "View exact pixel dimensions, format, and embedded EXIF tags.",
        category: ToolboxCategory::Images,
        accepted_hint: "PNG, JPEG, WebP, TIFF, JXL, GIF, BMP…",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "img-contact-sheet",
        title: "Create Contact Sheet",
        subtitle: "Assemble multiple images into a crisp tiled PNG proof sheet.",
        category: ToolboxCategory::Images,
        accepted_hint: "2+ raster images",
        is_multi_file: true,
    },
    ToolboxToolSpec {
        id: "img-tiff-split",
        title: "Split TIFF Pages",
        subtitle: "Extract TIFF frame(s) into standalone PNG files.",
        category: ToolboxCategory::Images,
        accepted_hint: ".tif / .tiff",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "img-optimize-png",
        title: "Lossless PNG Optimizer",
        subtitle: "Shrink PNG size with oxipng without losing a single pixel.",
        category: ToolboxCategory::Images,
        accepted_hint: ".png",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "img-strip-meta",
        title: "Strip Image Metadata",
        subtitle: "Remove EXIF, XMP, and TIFF tags safely via magic bytes.",
        category: ToolboxCategory::Images,
        accepted_hint: "JPEG, PNG, WebP, TIFF",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "img-merge-pdf",
        title: "Combine Images into PDF",
        subtitle: "Assemble multiple raster images into a single clean PDF document.",
        category: ToolboxCategory::Images,
        accepted_hint: "2+ PNG/JPEG/WebP images",
        is_multi_file: true,
    },
    ToolboxToolSpec {
        id: "audio-inspect",
        title: "Audio & Waveform Inspector",
        subtitle: "Inspect codec, sample rate, channels, tags (lofty), and waveform peaks.",
        category: ToolboxCategory::Audio,
        accepted_hint: "MP3, WAV, FLAC, OGG, M4A, AIFF, CAF",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "video-inspect",
        title: "Video Container Inspector",
        subtitle: "Probe ISO BMFF (MP4/M4V/MOV) & EBML (MKV/WebM) streams and boxes.",
        category: ToolboxCategory::Video,
        accepted_hint: "MP4, M4V, MOV, MKV, WebM",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "pdf-inspect",
        title: "PDF Inspector",
        subtitle: "Inspect PDF version, page count, encryption status, and /Info metadata.",
        category: ToolboxCategory::Documents,
        accepted_hint: ".pdf",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "pdf-extract-text",
        title: "Extract PDF Text",
        subtitle: "Extract readable plain text from PDF pages using pure-Rust lopdf.",
        category: ToolboxCategory::Documents,
        accepted_hint: ".pdf",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "pdf-rotate",
        title: "Rotate PDF Pages (90° CW)",
        subtitle: "Atomically rotate all pages in a PDF clockwise by 90 degrees.",
        category: ToolboxCategory::Documents,
        accepted_hint: ".pdf",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "pdf-split",
        title: "Split PDF Pages",
        subtitle: "Save each page of a PDF into individual numbered files.",
        category: ToolboxCategory::Documents,
        accepted_hint: ".pdf",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "pdf-extract-images",
        title: "Extract PDF Images",
        subtitle: "Extract embedded JPEG XObject images directly from a PDF.",
        category: ToolboxCategory::Documents,
        accepted_hint: ".pdf",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "pdf-merge",
        title: "Merge PDF Documents",
        subtitle: "Combine multiple PDFs into a single merged document.",
        category: ToolboxCategory::Documents,
        accepted_hint: "2+ .pdf files",
        is_multi_file: true,
    },
    ToolboxToolSpec {
        id: "pdf-strip-meta",
        title: "Strip PDF Metadata",
        subtitle: "Remove /Info author, producer, and XMP streams from a PDF.",
        category: ToolboxCategory::Documents,
        accepted_hint: ".pdf",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "office-extract-media",
        title: "Extract Office / EPUB Media",
        subtitle: "Unpack embedded images and media from DOCX, PPTX, XLSX, ODT, or EPUB.",
        category: ToolboxCategory::Documents,
        accepted_hint: "DOCX, PPTX, XLSX, ODT, EPUB",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "archive-list",
        title: "List Archive Entries",
        subtitle: "Browse archived files, paths, and uncompressed/compressed sizes.",
        category: ToolboxCategory::Archives,
        accepted_hint: "ZIP, 7Z, TAR, TAR.GZ, TAR.XZ, TAR.BZ2, RAR",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "archive-verify",
        title: "Verify Archive Integrity",
        subtitle: "Test archive headers and Zip-Slip path safety without extracting.",
        category: ToolboxCategory::Archives,
        accepted_hint: "ZIP, 7Z, TAR, TAR.GZ, TAR.XZ, TAR.BZ2, RAR",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "archive-extract",
        title: "Extract Archive Safely",
        subtitle: "Extract archive safely into a destination folder (Zip-Slip & bomb guarded).",
        category: ToolboxCategory::Archives,
        accepted_hint: "ZIP, 7Z, TAR, TAR.GZ, TAR.XZ, TAR.BZ2, RAR",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "archive-create",
        title: "Create ZIP Archive",
        subtitle: "Package one or more selected files cleanly into a compressed ZIP archive.",
        category: ToolboxCategory::Archives,
        accepted_hint: "Any files",
        is_multi_file: true,
    },
    ToolboxToolSpec {
        id: "cbz-create",
        title: "Create Comic Book Archive (CBZ)",
        subtitle: "Bundle sorted images into a standard .cbz comic archive.",
        category: ToolboxCategory::Archives,
        accepted_hint: "2+ PNG/JPEG/WebP images",
        is_multi_file: true,
    },
    ToolboxToolSpec {
        id: "epub-inspect",
        title: "EPUB Inspector",
        subtitle: "Inspect OPF title, author, language, chapters, and DRM status.",
        category: ToolboxCategory::Ebooks,
        accepted_hint: ".epub",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "mesh-inspect",
        title: "3D Mesh Inspector",
        subtitle: "Inspect vertex count, triangle count, and 3D bounding box.",
        category: ToolboxCategory::ThreeD,
        accepted_hint: "STL, OBJ, OFF, PLY, GLTF, GLB, 3MF",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "gis-inspect",
        title: "GIS Vector Inspector",
        subtitle: "Inspect CRS, .prj sidecar status, feature counts, and lon/lat bounds.",
        category: ToolboxCategory::Gis,
        accepted_hint: "GeoJSON, GPX, KML, KMZ, SHP",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "font-inspect",
        title: "Font Metadata Inspector",
        subtitle: "Inspect font family, glyph count, OpenType tables, and variable axes.",
        category: ToolboxCategory::Fonts,
        accepted_hint: "TTF, OTF, TTC, WOFF",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "font-unpack-ttc",
        title: "Unpack TTC Font Collection",
        subtitle: "Extract individual TTF/OTF font faces from a TrueType Collection.",
        category: ToolboxCategory::Fonts,
        accepted_hint: ".ttc / .otc",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "file-split-chunks",
        title: "Split File into Chunks",
        subtitle: "Split any large file into 10 MiB lossless .part001 segments.",
        category: ToolboxCategory::FileUtilities,
        accepted_hint: "Any file",
        is_multi_file: false,
    },
    ToolboxToolSpec {
        id: "file-rejoin-chunks",
        title: "Rejoin File Chunks",
        subtitle: "Reassemble .part001, .part002… chunks back into the original file.",
        category: ToolboxCategory::FileUtilities,
        accepted_hint: "Select all .partXXX files",
        is_multi_file: true,
    },
    ToolboxToolSpec {
        id: "data-merge-csv",
        title: "Merge CSV Files",
        subtitle: "Concatenate CSV tables while deduplicating matching header rows.",
        category: ToolboxCategory::FileUtilities,
        accepted_hint: "2+ .csv files",
        is_multi_file: true,
    },
    ToolboxToolSpec {
        id: "data-merge-text",
        title: "Merge Text Files",
        subtitle: "Stream-concatenate plain text or log files cleanly into one file.",
        category: ToolboxCategory::FileUtilities,
        accepted_hint: "2+ text files",
        is_multi_file: true,
    },
    ToolboxToolSpec {
        id: "file-dedup",
        title: "Find SHA-256 Duplicates",
        subtitle: "Scan selected files and report exact byte-identical duplicates without deleting anything.",
        category: ToolboxCategory::FileUtilities,
        accepted_hint: "2+ files",
        is_multi_file: true,
    },
];

pub fn filter_toolbox_tools(
    category: ToolboxCategory,
    query: &str,
) -> Vec<&'static ToolboxToolSpec> {
    let q = query.trim().to_ascii_lowercase();
    TOOLBOX_TOOLS
        .iter()
        .filter(|tool| {
            (category == ToolboxCategory::All || tool.category == category)
                && (q.is_empty()
                    || tool.title.to_ascii_lowercase().contains(&q)
                    || tool.subtitle.to_ascii_lowercase().contains(&q)
                    || tool.category.label().to_ascii_lowercase().contains(&q)
                    || tool.accepted_hint.to_ascii_lowercase().contains(&q))
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteCommand {
    pub id: String,
    pub title: String,
    pub group: String,
    pub shortcut: Option<&'static str>,
}

pub fn filter_palette_commands(commands: &[PaletteCommand], query: &str) -> Vec<PaletteCommand> {
    let q = query.trim().to_ascii_lowercase();
    commands
        .iter()
        .filter(|c| {
            q.is_empty()
                || c.title.to_ascii_lowercase().contains(&q)
                || c.group.to_ascii_lowercase().contains(&q)
        })
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspector_covers_jxl_ttml_and_sub_formats() {
        assert!(supports_image_controls(FileFormat::Jxl));
        assert!(supports_image_controls(FileFormat::Png));
        assert!(supports_image_controls(FileFormat::Svg));
        assert!(!supports_crop_controls(FileFormat::Svg));
        assert!(supports_crop_controls(FileFormat::Jxl));

        assert!(supports_subtitle_controls(FileFormat::Ttml));
        assert!(supports_subtitle_controls(FileFormat::Sub));
        assert!(supports_subtitle_controls(FileFormat::Srt));
        assert!(!supports_subtitle_controls(FileFormat::Json));

        assert!(supports_audio_output_controls(Some(FileFormat::Wav)));
        assert!(supports_audio_output_controls(Some(FileFormat::Flac)));
        assert!(!supports_audio_output_controls(Some(FileFormat::Png)));
    }

    #[test]
    fn center_crop_stays_within_image_bounds() {
        let crop = compute_center_crop(1920, 1080, 1, 1, 100).unwrap();
        assert_eq!(crop, [420, 0, 1080, 1080]);
        let half = compute_center_crop(1000, 1000, 16, 9, 50).unwrap();
        assert!(half[0] + half[2] <= 1000);
        assert!(half[1] + half[3] <= 1000);
        assert!(compute_center_crop(0, 100, 1, 1, 100).is_none());
    }

    #[test]
    fn toolbox_filter_matches_category_and_search_query() {
        let all = filter_toolbox_tools(ToolboxCategory::All, "");
        assert_eq!(all.len(), TOOLBOX_TOOLS.len());
        let pdfs = filter_toolbox_tools(ToolboxCategory::Documents, "rotate");
        assert_eq!(pdfs.len(), 1);
        assert_eq!(pdfs[0].id, "pdf-rotate");
        let waveform = filter_toolbox_tools(ToolboxCategory::All, "waveform");
        assert_eq!(waveform.len(), 1);
        assert_eq!(waveform[0].id, "audio-inspect");
    }

    #[test]
    fn palette_filtering_and_inspector_categories_work_consistently() {
        let cmds = vec![
            PaletteCommand {
                id: "nav:home".into(),
                title: "Go to Home".into(),
                group: "Navigate".into(),
                shortcut: Some("Ctrl+1"),
            },
            PaletteCommand {
                id: "act:open-logs".into(),
                title: "Open Local Diagnostic Logs Folder".into(),
                group: "Diagnostics".into(),
                shortcut: None,
            },
        ];
        assert_eq!(filter_palette_commands(&cmds, "").len(), 2);
        let log_hits = filter_palette_commands(&cmds, "diagnostic");
        assert_eq!(log_hits.len(), 1);
        assert_eq!(log_hits[0].id, "act:open-logs");

        assert!(supports_deep_inspection(FileFormat::Pdf));
        assert!(supports_deep_inspection(FileFormat::SevenZip));
        assert!(supports_deep_inspection(FileFormat::Glb));
        assert!(supports_deep_inspection(FileFormat::GeoJson));
        assert!(supports_deep_inspection(FileFormat::Ttf));
        assert!(!supports_deep_inspection(FileFormat::Csv));

        let mut seen = std::collections::HashSet::new();
        for tool in TOOLBOX_TOOLS {
            assert!(seen.insert(tool.id), "duplicate toolbox id: {}", tool.id);
        }
        assert!(TOOLBOX_TOOLS.len() >= 30);
    }

    #[test]
    fn q5_inspector_controls_and_palette_filters_behave_consistently_across_all_formats() {
        for fmt in FileFormat::ALL {
            let is_img = matches!(fmt.category(), FormatCategory::Image);
            assert_eq!(supports_image_controls(*fmt), is_img);
            if matches!(fmt, FileFormat::Svg | FileFormat::Svgz) {
                assert!(!supports_crop_controls(*fmt));
            }
        }

        let cmds = vec![
            PaletteCommand {
                id: "t1".into(),
                title: "Switch Theme: Apple Glass".into(),
                group: "Theme".into(),
                shortcut: None,
            },
            PaletteCommand {
                id: "t2".into(),
                title: "Open Local Diagnostic Logs Folder".into(),
                group: "Diagnostics".into(),
                shortcut: None,
            },
        ];
        assert_eq!(filter_palette_commands(&cmds, "  GLASS ").len(), 1);
        assert!(filter_palette_commands(&cmds, "nonexistent-cmd-xyz").is_empty());
    }
}
