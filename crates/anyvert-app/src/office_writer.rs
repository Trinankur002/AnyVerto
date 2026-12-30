use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionEdgeDescriptor, ConversionFidelity, ConversionJob,
    ConversionWarning, DEFAULT_MAX_MEMORY_FILE_BYTES, EngineCapability, EngineDescriptor,
    FileFormat, Operation, OperationSemantic, Result, read_to_string_bounded,
};
use anyvert_registry::ConversionEngine;
use docx_rs::{Docx, Paragraph, Run};
use pulldown_cmark::{Event, HeadingLevel, Options as MdOptions, Parser, Tag, TagEnd};
use rust_xlsxwriter::{Format as XlsxFormat, Workbook};
use serde_json::Value;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

/// Pure-Rust native Office & structural PDF writer engine:
/// - `CSV / TSV / JSON -> XLSX` (via `rust_xlsxwriter`)
/// - `Markdown / TXT -> DOCX` (via `docx-rs`)
/// - `Markdown / TXT -> PDF` (built-in structural PDF 1.4 writer)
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
        let sheet_inputs = vec![FileFormat::Csv, FileFormat::Tsv, FileFormat::Json];
        let sheet_edges = sheet_inputs
            .iter()
            .map(|&src| ConversionEdgeDescriptor {
                source: src,
                target: FileFormat::Xlsx,
                semantic: OperationSemantic::StructuralConvert,
                fidelity: ConversionFidelity::Structural,
                notes: Some("Bold header row, numeric typing, auto-fit columns".to_string()),
            })
            .collect();

        let doc_inputs = vec![FileFormat::Markdown, FileFormat::Text];
        let doc_edges = vec![
            ConversionEdgeDescriptor {
                source: FileFormat::Markdown,
                target: FileFormat::Docx,
                semantic: OperationSemantic::StructuralConvert,
                fidelity: ConversionFidelity::Structural,
                notes: Some("Headings, paragraphs, bullets, bold/italic".to_string()),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Text,
                target: FileFormat::Docx,
                semantic: OperationSemantic::StructuralConvert,
                fidelity: ConversionFidelity::Structural,
                notes: Some("Line-by-line DOCX paragraphs".to_string()),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Markdown,
                target: FileFormat::Pdf,
                semantic: OperationSemantic::DocumentRender,
                fidelity: ConversionFidelity::Structural,
                notes: Some("Structural PDF 1.4 with Helvetica pagination".to_string()),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Text,
                target: FileFormat::Pdf,
                semantic: OperationSemantic::DocumentRender,
                fidelity: ConversionFidelity::Structural,
                notes: Some("Paginated plain-text PDF 1.4".to_string()),
            },
        ];

        EngineDescriptor {
            id: "rust-office-writer".to_string(),
            name: "Native Office & PDF Writer (rust_xlsxwriter + docx-rs + PDF 1.4)".to_string(),
            version: "0.2.0".to_string(),
            license: "MIT OR Apache-2.0".to_string(),
            external_dependencies: Vec::new(),
            supports_batch: true,
            supports_merge: false,
            supports_split: false,
            available: true,
            capabilities: vec![
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: sheet_inputs,
                    output_formats: vec![FileFormat::Xlsx],
                    edges: sheet_edges,
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "JSON -> XLSX expects a top-level array of flat objects.".to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: doc_inputs,
                    output_formats: vec![FileFormat::Docx, FileFormat::Pdf],
                    edges: doc_edges,
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Exports clean structural DOCX and paginated Helvetica PDF 1.4."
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
        let text = read_to_string_bounded(src, DEFAULT_MAX_MEMORY_FILE_BYTES, "Office/PDF input")?;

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
            (FileFormat::Markdown, FileFormat::Pdf) => {
                write_markdown_pdf_with_orientation(
                    &text,
                    staging_path,
                    job.options.pdf_landscape,
                )?;
            }
            (FileFormat::Text, FileFormat::Pdf) => {
                write_text_pdf_with_orientation(&text, staging_path, job.options.pdf_landscape)?;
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

/// Renders Markdown to a clean, paginated PDF 1.4 document using built-in Type1 Helvetica fonts.
pub fn write_markdown_pdf(md: &str, dest: &Path) -> Result<()> {
    write_markdown_pdf_with_orientation(md, dest, false)
}

/// Renders Markdown to a paginated PDF 1.4 document with portrait or landscape A4 pages.
pub fn write_markdown_pdf_with_orientation(md: &str, dest: &Path, landscape: bool) -> Result<()> {
    let mut blocks: Vec<(f32, bool, String)> = Vec::new();
    let parser = Parser::new_ext(md, MdOptions::ENABLE_STRIKETHROUGH);
    let mut current = String::new();
    let mut font_size = 11.0f32;
    let mut bold = false;

    for event in parser {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                current.clear();
                bold = true;
                font_size = match level {
                    HeadingLevel::H1 => 20.0,
                    HeadingLevel::H2 => 16.0,
                    HeadingLevel::H3 => 13.5,
                    _ => 12.0,
                };
            }
            Event::Start(Tag::Paragraph) => {
                current.clear();
                bold = false;
                font_size = 11.0;
            }
            Event::Start(Tag::Item) => {
                current.clear();
                current.push_str("- ");
                bold = false;
                font_size = 11.0;
            }
            Event::Text(t) | Event::Code(t) => current.push_str(&t),
            Event::SoftBreak | Event::HardBreak => current.push(' '),
            Event::End(TagEnd::Heading(_))
            | Event::End(TagEnd::Paragraph)
            | Event::End(TagEnd::Item) => {
                blocks.push((font_size, bold, std::mem::take(&mut current)));
                font_size = 11.0;
                bold = false;
            }
            _ => {}
        }
    }
    if !current.is_empty() {
        blocks.push((font_size, bold, current));
    }
    write_pdf_blocks(&blocks, dest, landscape)
}

/// Renders plain UTF-8 text (ASCII/Latin-1 mapped safely) to a paginated PDF 1.4 document.
pub fn write_text_pdf(text: &str, dest: &Path) -> Result<()> {
    write_text_pdf_with_orientation(text, dest, false)
}

/// Renders plain UTF-8 text to a paginated PDF 1.4 document with portrait or landscape A4 pages.
pub fn write_text_pdf_with_orientation(text: &str, dest: &Path, landscape: bool) -> Result<()> {
    let blocks: Vec<(f32, bool, String)> =
        text.lines().map(|l| (10.5, false, l.to_string())).collect();
    write_pdf_blocks(&blocks, dest, landscape)
}

fn write_pdf_blocks(blocks: &[(f32, bool, String)], dest: &Path, landscape: bool) -> Result<()> {
    let (page_w, page_h) = if landscape {
        (842.0f32, 595.0f32)
    } else {
        (595.0f32, 842.0f32)
    };
    const MARGIN: f32 = 54.0;
    let usable_w: f32 = page_w - MARGIN * 2.0;

    let mut pages: Vec<String> = Vec::new();
    let mut stream = String::new();
    let mut y = page_h - MARGIN;

    for (size, bold, text) in blocks {
        let chars_per_line = ((usable_w / (size * 0.52)) as usize).max(16);
        let wrapped = wrap_text(text, chars_per_line);
        let leading = size * 1.38;
        let font_ref = if *bold { "/F2" } else { "/F1" };
        for line in wrapped {
            if y - leading < MARGIN {
                pages.push(std::mem::take(&mut stream));
                y = page_h - MARGIN;
            }
            let escaped = escape_pdf_text(&line);
            stream.push_str(&format!(
                "BT {font_ref} {size:.1} Tf {MARGIN:.1} {y:.1} Td ({escaped}) Tj ET\n"
            ));
            y -= leading;
        }
        y -= size * 0.45;
    }
    if !stream.is_empty() || pages.is_empty() {
        pages.push(stream);
    }

    let file = File::create(dest).map_err(|e| AnyvertError::io(dest, e))?;
    let mut w = BufWriter::new(file);
    write_text_pdf_doc(&mut w, &pages, page_w, page_h).map_err(|e| AnyvertError::io(dest, e))?;
    w.flush().map_err(|e| AnyvertError::io(dest, e))?;
    Ok(())
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    if text.is_empty() {
        return vec![String::new()];
    }
    let limit = max_chars.max(1);
    let mut lines = Vec::new();
    let mut cur = String::new();
    let mut cur_len = 0usize;
    for word in text.split_whitespace() {
        let wlen = word.chars().count();
        if wlen > limit {
            if !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                cur_len = 0;
            }
            let mut chunk = String::new();
            let mut clen = 0usize;
            for ch in word.chars() {
                chunk.push(ch);
                clen += 1;
                if clen >= limit {
                    lines.push(std::mem::take(&mut chunk));
                    clen = 0;
                }
            }
            if !chunk.is_empty() {
                cur = chunk;
                cur_len = clen;
            }
        } else if cur.is_empty() {
            cur.push_str(word);
            cur_len = wlen;
        } else if cur_len + 1 + wlen <= limit {
            cur.push(' ');
            cur.push_str(word);
            cur_len += 1 + wlen;
        } else {
            lines.push(std::mem::take(&mut cur));
            cur.push_str(word);
            cur_len = wlen;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

fn escape_pdf_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            '—' | '–' => out.push('-'),
            '“' | '”' => out.push('"'),
            '‘' | '’' => out.push('\''),
            '•' => out.push('*'),
            _ => out.push('?'),
        }
    }
    out
}

fn write_text_pdf_doc<W: Write>(
    w: &mut W,
    pages: &[String],
    page_w: f32,
    page_h: f32,
) -> std::io::Result<()> {
    // 1=Catalog, 2=Pages, 3=Helvetica, 4=Helvetica-Bold
    // per page i: page = 5+i*2, content = 6+i*2
    let total_objs = 4 + pages.len() * 2;
    let mut offsets = vec![0usize; total_objs + 1];
    let mut pos = 0usize;
    let write_b = |w: &mut W, pos: &mut usize, data: &[u8]| -> std::io::Result<()> {
        w.write_all(data)?;
        *pos += data.len();
        Ok(())
    };

    write_b(w, &mut pos, b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n")?;
    offsets[1] = pos;
    write_b(
        w,
        &mut pos,
        b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
    )?;

    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", 5 + i * 2))
        .collect();
    offsets[2] = pos;
    write_b(
        w,
        &mut pos,
        format!(
            "2 0 obj\n<< /Type /Pages /Kids [{}] /Count {} >>\nendobj\n",
            kids.join(" "),
            pages.len()
        )
        .as_bytes(),
    )?;

    offsets[3] = pos;
    write_b(
        w,
        &mut pos,
        b"3 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n",
    )?;
    offsets[4] = pos;
    write_b(
        w,
        &mut pos,
        b"4 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>\nendobj\n",
    )?;

    for (i, content) in pages.iter().enumerate() {
        let p_id = 5 + i * 2;
        let c_id = 6 + i * 2;
        offsets[p_id] = pos;
        write_b(
            w,
            &mut pos,
            format!(
                "{p_id} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {page_w:.0} {page_h:.0}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {c_id} 0 R >>\nendobj\n"
            )
            .as_bytes(),
        )?;
        offsets[c_id] = pos;
        write_b(
            w,
            &mut pos,
            format!(
                "{c_id} 0 obj\n<< /Length {} >>\nstream\n{content}endstream\nendobj\n",
                content.len()
            )
            .as_bytes(),
        )?;
    }

    let xref = pos;
    write_b(
        w,
        &mut pos,
        format!("xref\n0 {}\n0000000000 65535 f \n", total_objs + 1).as_bytes(),
    )?;
    for off in offsets.iter().skip(1) {
        write_b(w, &mut pos, format!("{off:010} 00000 n \n").as_bytes())?;
    }
    write_b(
        w,
        &mut pos,
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            total_objs + 1
        )
        .as_bytes(),
    )?;
    Ok(())
}

fn parse_safe_xlsx_number(val: &str) -> Option<f64> {
    if val.is_empty() || val != val.trim() {
        return None;
    }
    // Preserve leading-zero identifiers (e.g. ZIP codes "00501", IDs "0123") as text.
    let digits_part = val.strip_prefix('-').unwrap_or(val);
    if digits_part.len() > 1
        && digits_part.starts_with('0')
        && digits_part.as_bytes()[1].is_ascii_digit()
    {
        return None;
    }
    let num = val.parse::<f64>().ok()?;
    num.is_finite().then_some(num)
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
            } else if let Some(num) = parse_safe_xlsx_number(val) {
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
    crate::data_markup_engine::parse_csv_rfc4180(input, delim)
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
    use std::fs;

    #[test]
    fn writes_xlsx_docx_and_pdf_natively() {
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

        let pdf = dir.path().join("doc.pdf");
        write_markdown_pdf(
            "# Report\n\nParagraph text with — dash.\n\n- Bullet one\n",
            &pdf,
        )
        .unwrap();
        let pdf_bytes = fs::read(&pdf).unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-1.4"));
        assert!(pdf_bytes.windows(5).any(|w| w == b"%%EOF"));
    }

    #[test]
    fn guards_non_finite_and_leading_zero_xlsx_numbers_and_wraps_long_words() {
        assert_eq!(parse_safe_xlsx_number("42.5"), Some(42.5));
        assert_eq!(parse_safe_xlsx_number("0"), Some(0.0));
        assert_eq!(parse_safe_xlsx_number("0.25"), Some(0.25));
        assert_eq!(parse_safe_xlsx_number("00501"), None);
        assert_eq!(parse_safe_xlsx_number("NaN"), None);
        assert_eq!(parse_safe_xlsx_number("inf"), None);
        assert_eq!(parse_safe_xlsx_number("-inf"), None);

        let wrapped = wrap_text("supercalifragilisticexpialidocious", 10);
        assert_eq!(wrapped.len(), 4);
        assert!(wrapped.iter().all(|l| l.chars().count() <= 10));
    }
}
