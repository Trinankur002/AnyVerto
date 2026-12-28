use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionJob, ConversionWarning, EngineCapability,
    EngineDescriptor, FileFormat, Operation, Result, to_extended_length_path,
};
use anyvert_registry::ConversionEngine;
use docx_rs::{Docx, Paragraph, Run};
use pulldown_cmark::{Event, HeadingLevel, Options as MdOptions, Parser, Tag, TagEnd};
use rust_xlsxwriter::{Format as XlsxFormat, Workbook};
use serde_json::Value;
use std::fs::{self, File};
use std::path::Path;

/// Pure-Rust native Office writer engine:
/// - `CSV / TSV / JSON -> XLSX` (via `rust_xlsxwriter`)
/// - `Markdown / TXT -> DOCX` (via `docx-rs`)
///
/// Zero LibreOffice or Pandoc required.
pub struct NativeOfficeWriter;

impl NativeOfficeWriter {
    pub const fn new() -> Self {
        Self
    }
}

impl Default for NativeOfficeWriter {
    fn default() -> Self {
        Self::new()
    }
}

impl ConversionEngine for NativeOfficeWriter {
    fn descriptor(&self) -> EngineDescriptor {
        EngineDescriptor {
            id: "rust-office-writer".to_string(),
            name: "Native Office Writer (rust_xlsxwriter + docx-rs)".to_string(),
            version: "0.1.0".to_string(),
            license: "MIT OR Apache-2.0".to_string(),
            external_dependencies: Vec::new(),
            supports_batch: true,
            supports_merge: false,
            supports_split: false,
            available: true,
            capabilities: vec![
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: vec![FileFormat::Csv, FileFormat::Tsv, FileFormat::Json],
                    output_formats: vec![FileFormat::Xlsx],
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "JSON -> XLSX expects a top-level array of flat objects.".to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: vec![FileFormat::Markdown, FileFormat::Text],
                    output_formats: vec![FileFormat::Docx],
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Exports clean structural DOCX (headings, paragraphs, bold/italic)."
                            .to_string(),
                    ],
                },
            ],
            limitations: vec!["100% pure Rust — zero external applications required.".to_string()],
        }
    }

    fn execute_to_stage(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
    ) -> Result<Vec<ConversionWarning>> {
        let src = &job.source_path;
        let text = fs::read_to_string(to_extended_length_path(src))
            .map_err(|e| AnyvertError::io(src, e))?;

        match (job.source_format, job.target_format) {
            (FileFormat::Csv, FileFormat::Xlsx) => {
                let rows = parse_delimited(&text, ',');
                write_xlsx_rows(&rows, staging_path)?;
            }
            (FileFormat::Tsv, FileFormat::Xlsx) => {
                let rows = parse_delimited(&text, '\t');
                write_xlsx_rows(&rows, staging_path)?;
            }
            (FileFormat::Json, FileFormat::Xlsx) => {
                let rows = json_to_rows(src, &text)?;
                write_xlsx_rows(&rows, staging_path)?;
            }
            (FileFormat::Markdown, FileFormat::Docx) => {
                write_markdown_docx(&text, staging_path)?;
            }
            (FileFormat::Text, FileFormat::Docx) => {
                write_plain_text_docx(&text, staging_path)?;
            }
            (from, to) => {
                return Err(AnyvertError::UnsupportedConversion {
                    from: from.display_name().to_string(),
                    to: to.display_name().to_string(),
                    reason: "pair not supported by native office writer".to_string(),
                });
            }
        }
        Ok(Vec::new())
    }
}

fn write_xlsx_rows(rows: &[Vec<String>], dest: &Path) -> Result<()> {
    let mut wb = Workbook::new();
    let sheet = wb.add_worksheet();
    let header_fmt = XlsxFormat::new().set_bold();

    for (r_idx, row) in rows.iter().enumerate() {
        for (c_idx, val) in row.iter().enumerate() {
            if r_idx == 0 {
                sheet
                    .write_string_with_format(r_idx as u32, c_idx as u16, val, &header_fmt)
                    .map_err(|e| AnyvertError::ImageError {
                        path: dest.to_path_buf(),
                        message: e.to_string(),
                    })?;
            } else if let Ok(num) = val.parse::<f64>() {
                sheet
                    .write_number(r_idx as u32, c_idx as u16, num)
                    .map_err(|e| AnyvertError::ImageError {
                        path: dest.to_path_buf(),
                        message: e.to_string(),
                    })?;
            } else {
                sheet
                    .write_string(r_idx as u32, c_idx as u16, val)
                    .map_err(|e| AnyvertError::ImageError {
                        path: dest.to_path_buf(),
                        message: e.to_string(),
                    })?;
            }
        }
    }
    sheet.autofit();
    wb.save(dest).map_err(|e| AnyvertError::ImageError {
        path: dest.to_path_buf(),
        message: format!("failed to write XLSX: {e}"),
    })?;
    Ok(())
}

fn write_plain_text_docx(text: &str, dest: &Path) -> Result<()> {
    let mut docx = Docx::new();
    for line in text.lines() {
        docx = docx.add_paragraph(Paragraph::new().add_run(Run::new().add_text(line)));
    }
    let file = File::create(dest).map_err(|e| AnyvertError::io(dest, e))?;
    docx.build()
        .pack(file)
        .map_err(|e| AnyvertError::ImageError {
            path: dest.to_path_buf(),
            message: format!("failed to write DOCX: {e}"),
        })?;
    Ok(())
}

fn write_markdown_docx(md: &str, dest: &Path) -> Result<()> {
    let mut opts = MdOptions::empty();
    opts.insert(MdOptions::ENABLE_STRIKETHROUGH);
    let parser = Parser::new_ext(md, opts);

    let mut docx = Docx::new();
    let mut current_para: Option<Paragraph> = None;
    let mut heading_size: Option<usize> = None;
    let mut bold = false;
    let mut italic = false;

    for event in parser {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                heading_size = Some(match level {
                    HeadingLevel::H1 => 36,
                    HeadingLevel::H2 => 30,
                    HeadingLevel::H3 => 26,
                    _ => 24,
                });
                current_para = Some(Paragraph::new());
            }
            Event::Start(Tag::Paragraph) => {
                current_para = Some(Paragraph::new());
            }
            Event::Start(Tag::Item) => {
                current_para = Some(Paragraph::new().add_run(Run::new().add_text("• ")));
            }
            Event::Start(Tag::Strong) => bold = true,
            Event::End(TagEnd::Strong) => bold = false,
            Event::Start(Tag::Emphasis) => italic = true,
            Event::End(TagEnd::Emphasis) => italic = false,
            Event::Text(t) | Event::Code(t) => {
                let mut run = Run::new().add_text(t.as_ref());
                if bold || heading_size.is_some() {
                    run = run.bold();
                }
                if italic {
                    run = run.italic();
                }
                if let Some(sz) = heading_size {
                    run = run.size(sz);
                }
                let p = current_para.take().unwrap_or_default().add_run(run);
                current_para = Some(p);
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(p) = current_para.take() {
                    docx = docx.add_paragraph(p);
                }
                heading_size = None;
            }
            Event::End(TagEnd::Paragraph) | Event::End(TagEnd::Item) => {
                if let Some(p) = current_para.take() {
                    docx = docx.add_paragraph(p);
                }
            }
            _ => {}
        }
    }
    if let Some(p) = current_para {
        docx = docx.add_paragraph(p);
    }

    let file = File::create(dest).map_err(|e| AnyvertError::io(dest, e))?;
    docx.build()
        .pack(file)
        .map_err(|e| AnyvertError::ImageError {
            path: dest.to_path_buf(),
            message: format!("failed to write DOCX: {e}"),
        })?;
    Ok(())
}

fn parse_delimited(input: &str, delim: char) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    for line in input.lines() {
        if line.is_empty() {
            continue;
        }
        let mut fields = Vec::new();
        let mut current = String::new();
        let mut in_quotes = false;
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '"' {
                if in_quotes && chars.peek() == Some(&'"') {
                    current.push('"');
                    chars.next();
                } else {
                    in_quotes = !in_quotes;
                }
            } else if c == delim && !in_quotes {
                fields.push(std::mem::take(&mut current));
            } else {
                current.push(c);
            }
        }
        fields.push(current);
        rows.push(fields);
    }
    rows
}

fn json_to_rows(src: &Path, input: &str) -> Result<Vec<Vec<String>>> {
    let val: Value = serde_json::from_str(input).map_err(|e| AnyvertError::ImageError {
        path: src.to_path_buf(),
        message: e.to_string(),
    })?;
    let arr = val.as_array().ok_or_else(|| AnyvertError::ImageError {
        path: src.to_path_buf(),
        message: "JSON -> XLSX expects a top-level array of objects".to_string(),
    })?;
    let mut headers: Vec<String> = Vec::new();
    for item in arr {
        if let Some(obj) = item.as_object() {
            for k in obj.keys() {
                if !headers.contains(k) {
                    headers.push(k.clone());
                }
            }
        }
    }
    let mut rows = vec![headers.clone()];
    for item in arr {
        let obj = item.as_object();
        rows.push(
            headers
                .iter()
                .map(|h| match obj.and_then(|m| m.get(h)) {
                    Some(Value::String(s)) => s.clone(),
                    Some(Value::Null) | None => String::new(),
                    Some(other) => other.to_string(),
                })
                .collect(),
        );
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_xlsx_and_docx_natively() {
        let dir = tempfile::tempdir().unwrap();
        let xlsx = dir.path().join("out.xlsx");
        write_xlsx_rows(
            &[
                vec!["Name".to_string(), "Score".to_string()],
                vec!["Alice".to_string(), "98.5".to_string()],
            ],
            &xlsx,
        )
        .unwrap();
        assert!(fs::metadata(&xlsx).unwrap().len() > 1000);

        let docx = dir.path().join("out.docx");
        write_markdown_docx("# Title\n\nHello **world**!\n\n- item 1\n", &docx).unwrap();
        let bytes = fs::read(&docx).unwrap();
        assert!(bytes.starts_with(b"PK\x03\x04"));
    }
}
