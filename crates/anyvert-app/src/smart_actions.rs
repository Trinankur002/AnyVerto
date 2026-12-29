use anyvert_core::{FileEntry, FileFormat, FormatCategory};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmartAction {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub available: bool,
    pub requirement_note: Option<&'static str>,
}

/// Deterministic, rule-based Smart Actions evaluator (zero AI/LLM dependency).
pub fn evaluate_smart_actions(entries: &[FileEntry]) -> Vec<SmartAction> {
    let selected: Vec<&FileEntry> = entries.iter().filter(|e| e.selected).collect();
    if selected.is_empty() {
        return Vec::new();
    }

    let images = selected
        .iter()
        .filter(|e| e.detected_format.category() == FormatCategory::Image)
        .count();
    let pngs = selected
        .iter()
        .filter(|e| e.detected_format == FileFormat::Png)
        .count();
    let meta_images = selected
        .iter()
        .filter(|e| {
            matches!(
                e.detected_format,
                FileFormat::Jpeg | FileFormat::Png | FileFormat::WebP | FileFormat::Tiff
            )
        })
        .count();
    let pdfs = selected
        .iter()
        .filter(|e| e.detected_format == FileFormat::Pdf)
        .count();
    let csvs = selected
        .iter()
        .filter(|e| e.detected_format == FileFormat::Csv)
        .count();
    let texts = selected
        .iter()
        .filter(|e| matches!(e.detected_format, FileFormat::Text | FileFormat::Markdown))
        .count();
    let office_containers = selected
        .iter()
        .filter(|e| {
            matches!(
                e.detected_format,
                FileFormat::Docx | FileFormat::Pptx | FileFormat::Xlsx | FileFormat::Odt
            )
        })
        .count();
    let audios = selected
        .iter()
        .filter(|e| e.detected_format.category() == FormatCategory::Audio)
        .count();
    let videos = selected
        .iter()
        .filter(|e| e.detected_format.category() == FormatCategory::Video)
        .count();

    let mut actions = Vec::new();

    if images >= 1 {
        actions.push(SmartAction {
            id: "images-convert-webp",
            label: "Optimize → WebP",
            description: "Set all selected images to lossless WebP via built-in engine.",
            available: true,
            requirement_note: None,
        });
    }
    if pngs >= 1 {
        actions.push(SmartAction {
            id: "png-optimize",
            label: "Optimize PNG",
            description: "Losslessly shrink selected PNG(s) with built-in oxipng.",
            available: true,
            requirement_note: None,
        });
    }
    if meta_images >= 1 {
        actions.push(SmartAction {
            id: "img-strip-meta",
            label: "Strip Image Metadata",
            description: "Remove EXIF/XMP/TIFF metadata from selected JPEG/PNG/WebP/TIFF.",
            available: true,
            requirement_note: None,
        });
    }
    if images >= 2 {
        actions.push(SmartAction {
            id: "images-to-pdf",
            label: "Combine Images → PDF",
            description: "Assemble selected images into one multi-page PDF document.",
            available: true,
            requirement_note: None,
        });
    }
    if pdfs >= 2 {
        actions.push(SmartAction {
            id: "pdf-merge",
            label: "Merge PDFs",
            description: "Combine selected PDF documents into one file (pure Rust).",
            available: true,
            requirement_note: None,
        });
    }
    if pdfs >= 1 {
        actions.push(SmartAction {
            id: "pdf-strip-meta",
            label: "Strip PDF Metadata",
            description: "Remove Info/XMP metadata from selected PDFs.",
            available: true,
            requirement_note: None,
        });
        actions.push(SmartAction {
            id: "pdf-split",
            label: "Split PDF Pages",
            description: "Split selected PDF(s) into individual single-page files.",
            available: true,
            requirement_note: None,
        });
    }
    if office_containers >= 1 {
        actions.push(SmartAction {
            id: "office-extract-media",
            label: "Extract Media",
            description: "Extract embedded images/media from DOCX/PPTX/XLSX/ODT.",
            available: true,
            requirement_note: None,
        });
    }
    if csvs >= 2 {
        actions.push(SmartAction {
            id: "merge-csv",
            label: "Merge CSVs",
            description: "Combine selected CSV files while deduplicating matching headers.",
            available: true,
            requirement_note: None,
        });
    }
    if texts >= 2 {
        actions.push(SmartAction {
            id: "merge-text",
            label: "Merge Text",
            description: "Concatenate selected text/markdown files into a single document.",
            available: true,
            requirement_note: None,
        });
    }
    if selected.len() >= 2 {
        actions.push(SmartAction {
            id: "zip-selected",
            label: "Create ZIP",
            description: "Bundle selected files into a single ZIP archive (pure Rust).",
            available: true,
            requirement_note: None,
        });
    }
    if audios >= 1 {
        actions.push(SmartAction {
            id: "audio-to-flac",
            label: "Audio → Lossless FLAC",
            description: "Set selected audio files to lossless FLAC via built-in encoder.",
            available: true,
            requirement_note: None,
        });
    }
    if videos >= 1 {
        actions.push(SmartAction {
            id: "video-extract-wav",
            label: "Extract Audio → WAV",
            description: "Extract audio track from selected video containers into PCM WAV.",
            available: true,
            requirement_note: None,
        });
    }

    actions
}
