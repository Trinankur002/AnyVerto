use anyvert_core::{FileEntry, FormatCategory};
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
        .filter(|e| e.detected_format == anyvert_core::FileFormat::Pdf)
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
            label: "Optimize Images → WebP",
            description: "Convert selected images to lossless WebP via built-in engine.",
            available: true,
            requirement_note: None,
        });
    }
    if images >= 2 {
        actions.push(SmartAction {
            id: "images-to-pdf",
            label: "Combine Images → PDF",
            description: "Assemble multiple images into a single PDF document.",
            available: false,
            requirement_note: Some("Planned for Phase 4 (PDF engine)"),
        });
    }
    if pdfs >= 2 {
        actions.push(SmartAction {
            id: "pdf-merge",
            label: "Merge PDFs",
            description: "Combine selected PDF documents into one file.",
            available: false,
            requirement_note: Some("Planned for Phase 4 (lopdf)"),
        });
    }
    if media >= 1 {
        actions.push(SmartAction {
            id: "media-convert",
            label: "Convert / Extract Media",
            description: "Convert audio/video or extract audio tracks.",
            available: false,
            requirement_note: Some("Requires FFmpeg (deferred to Phase 4)"),
        });
    }

    actions
}
