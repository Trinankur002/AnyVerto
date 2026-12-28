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
    let media = selected
        .iter()
        .filter(|e| {
            matches!(
                e.detected_format.category(),
                FormatCategory::Audio | FormatCategory::Video
            )
        })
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
    if images >= 2 {
        actions.push(SmartAction {
            id: "images-to-pdf",
            label: "Combine Images → PDF",
            description: "Assemble selected images into one multi-page PDF document.",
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
    if pdfs >= 2 {
        actions.push(SmartAction {
            id: "pdf-merge",
            label: "Merge PDFs",
            description: "Combine selected PDF documents into one file.",
            available: false,
            requirement_note: Some("Planned (lopdf)"),
        });
    }
    if media >= 1 {
        actions.push(SmartAction {
            id: "media-convert",
            label: "Convert Media",
            description: "Convert audio/video or extract audio tracks.",
            available: false,
            requirement_note: Some("Requires FFmpeg"),
        });
    }

    actions
}
