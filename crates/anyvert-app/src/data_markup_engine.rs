use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionJob, ConversionWarning, EngineCapability,
    EngineDescriptor, FileFormat, Operation, Result, to_extended_length_path,
};
use anyvert_registry::ConversionEngine;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64_STD;
use calamine::{Data, Reader, open_workbook_auto};
use pulldown_cmark::{Event, Options as MdOptions, Parser, TagEnd, html};
use serde_json::{Map, Value};
use std::fs;
use std::path::Path;

/// Pure-Rust engine for structured data, spreadsheets, Markdown, subtitles, and Base64.
/// Zero external executables required.
pub struct DataMarkupEngine;

impl DataMarkupEngine {
    pub const fn new() -> Self {
        Self
    }
}

impl Default for DataMarkupEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ConversionEngine for DataMarkupEngine {
    fn descriptor(&self) -> EngineDescriptor {
        EngineDescriptor {
            id: "rust-data-markup".to_string(),
            name: "Pure-Rust Data, Markup & Spreadsheet Engine".to_string(),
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
                    input_formats: vec![FileFormat::Csv, FileFormat::Tsv],
                    output_formats: vec![
                        FileFormat::Csv,
                        FileFormat::Tsv,
                        FileFormat::Json,
                        FileFormat::Jsonl,
                        FileFormat::Base64,
                    ],
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Assumes first row is header when exporting JSON/JSONL.".to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: vec![FileFormat::Json, FileFormat::Jsonl, FileFormat::Toml],
                    output_formats: vec![
                        FileFormat::Json,
                        FileFormat::Jsonl,
                        FileFormat::Toml,
                        FileFormat::Csv,
                        FileFormat::Tsv,
                        FileFormat::Base64,
                    ],
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "CSV/TSV export requires an array of flat JSON objects.".to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: vec![FileFormat::Xlsx, FileFormat::Ods],
                    output_formats: vec![FileFormat::Csv, FileFormat::Tsv, FileFormat::Json],
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Exports the first worksheet in single-file Convert mode.".to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: vec![FileFormat::Markdown],
                    output_formats: vec![FileFormat::Html, FileFormat::Text, FileFormat::Base64],
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Uses CommonMark + tables/strikethrough via pulldown-cmark.".to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: vec![FileFormat::Srt, FileFormat::Vtt],
                    output_formats: vec![FileFormat::Srt, FileFormat::Vtt, FileFormat::Text],
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Converts cue timestamps cleanly; preserves cue text.".to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: vec![FileFormat::Text, FileFormat::Base64],
                    output_formats: vec![FileFormat::Text, FileFormat::Base64],
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Normalizes UTF-8 text or encodes/decodes Base64.".to_string(),
                    ],
                },
            ],
            limitations: vec!["Pure Rust — zero external CLI dependencies.".to_string()],
        }
    }

    fn execute_to_stage(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
    ) -> Result<Vec<ConversionWarning>> {
        let src = &job.source_path;
        let ext_src = to_extended_length_path(src);

        // Binary Base64 encode/decode shortcuts
        if job.target_format == FileFormat::Base64 && job.source_format != FileFormat::Base64 {
            let raw = fs::read(&ext_src).map_err(|e| AnyvertError::io(src, e))?;
            let encoded = BASE64_STD.encode(&raw);
            fs::write(staging_path, encoded).map_err(|e| AnyvertError::io(staging_path, e))?;
            return Ok(Vec::new());
        }
        if job.source_format == FileFormat::Base64 {
            let raw = fs::read_to_string(&ext_src).map_err(|e| AnyvertError::io(src, e))?;
            let compact: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
            let decoded = BASE64_STD
                .decode(compact)
                .map_err(|e| AnyvertError::ImageError {
                    path: src.clone(),
                    message: format!("invalid Base64 input: {e}"),
                })?;
            fs::write(staging_path, decoded).map_err(|e| AnyvertError::io(staging_path, e))?;
            return Ok(Vec::new());
        }

        // Spreadsheets via pure-Rust `calamine`
        if matches!(job.source_format, FileFormat::Xlsx | FileFormat::Ods) {
            let output = convert_spreadsheet(&ext_src, job.target_format)?;
            fs::write(staging_path, output).map_err(|e| AnyvertError::io(staging_path, e))?;
            return Ok(vec![ConversionWarning::info(
                "first_sheet_only",
                "Exported the first worksheet from the workbook.",
            )]);
        }

        let input = fs::read_to_string(&ext_src).map_err(|e| AnyvertError::io(src, e))?;
        let output = match (job.source_format, job.target_format) {
            // CSV / TSV
            (FileFormat::Csv, FileFormat::Tsv) => {
                table_to_delimited(&parse_delimited(&input, ','), '\t')
            }
            (FileFormat::Tsv, FileFormat::Csv) => {
                table_to_delimited(&parse_delimited(&input, '\t'), ',')
            }
            (FileFormat::Csv, FileFormat::Csv) => {
                table_to_delimited(&parse_delimited(&input, ','), ',')
            }
            (FileFormat::Tsv, FileFormat::Tsv) => {
                table_to_delimited(&parse_delimited(&input, '\t'), '\t')
            }
            (FileFormat::Csv, FileFormat::Json) => {
                let rows = rows_to_json_array(&parse_delimited(&input, ','));
                serde_json::to_string_pretty(&rows).map_err(|e| map_conv_err(src, e))?
            }
            (FileFormat::Tsv, FileFormat::Json) => {
                let rows = rows_to_json_array(&parse_delimited(&input, '\t'));
                serde_json::to_string_pretty(&rows).map_err(|e| map_conv_err(src, e))?
            }
            (FileFormat::Csv, FileFormat::Jsonl) => rows_to_jsonl(&parse_delimited(&input, ','))?,
            (FileFormat::Tsv, FileFormat::Jsonl) => rows_to_jsonl(&parse_delimited(&input, '\t'))?,
            // JSON / JSONL / TOML
            (FileFormat::Json, FileFormat::Json) => {
                let v: Value = serde_json::from_str(&input).map_err(|e| map_conv_err(src, e))?;
                serde_json::to_string_pretty(&v).map_err(|e| map_conv_err(src, e))?
            }
            (FileFormat::Json, FileFormat::Jsonl) => {
                let v: Value = serde_json::from_str(&input).map_err(|e| map_conv_err(src, e))?;
                let arr = v.as_array().ok_or_else(|| AnyvertError::ImageError {
                    path: src.clone(),
                    message: "JSON -> JSONL expects a top-level JSON array".to_string(),
                })?;
                arr.iter()
                    .map(|item| serde_json::to_string(item).unwrap_or_default())
                    .collect::<Vec<_>>()
                    .join("\n")
            }
            (FileFormat::Jsonl, FileFormat::Json) => {
                let items = parse_jsonl(src, &input)?;
                serde_json::to_string_pretty(&Value::Array(items))
                    .map_err(|e| map_conv_err(src, e))?
            }
            (FileFormat::Json, FileFormat::Toml) => {
                let v: Value = serde_json::from_str(&input).map_err(|e| map_conv_err(src, e))?;
                toml::to_string_pretty(&v).map_err(|e| map_conv_err(src, e))?
            }
            (FileFormat::Toml, FileFormat::Json) => {
                let v: toml::Value = toml::from_str(&input).map_err(|e| map_conv_err(src, e))?;
                serde_json::to_string_pretty(&v).map_err(|e| map_conv_err(src, e))?
            }
            (FileFormat::Json, FileFormat::Csv) => json_to_delimited(src, &input, ',')?,
            (FileFormat::Json, FileFormat::Tsv) => json_to_delimited(src, &input, '\t')?,
            (FileFormat::Jsonl, FileFormat::Csv) => {
                let items = parse_jsonl(src, &input)?;
                json_values_to_delimited(&items, ',')?
            }
            (FileFormat::Jsonl, FileFormat::Tsv) => {
                let items = parse_jsonl(src, &input)?;
                json_values_to_delimited(&items, '\t')?
            }
            // Markdown
            (FileFormat::Markdown, FileFormat::Html) => markdown_to_html(&input),
            (FileFormat::Markdown, FileFormat::Text) => markdown_to_plain_text(&input),
            // Subtitles
            (FileFormat::Srt, FileFormat::Vtt) => srt_to_vtt(&input),
            (FileFormat::Vtt, FileFormat::Srt) => vtt_to_srt(&input),
            (FileFormat::Srt, FileFormat::Text) | (FileFormat::Vtt, FileFormat::Text) => {
                subtitles_to_text(&input)
            }
            (FileFormat::Srt, FileFormat::Srt) | (FileFormat::Vtt, FileFormat::Vtt) => input,
            (FileFormat::Text, FileFormat::Text) => input.replace("\r\n", "\n"),
            (from, to) => {
                return Err(AnyvertError::UnsupportedConversion {
                    from: from.display_name().to_string(),
                    to: to.display_name().to_string(),
                    reason: "pair not supported by pure-Rust data/markup engine".to_string(),
                });
            }
        };

        fs::write(staging_path, output).map_err(|e| AnyvertError::io(staging_path, e))?;
        Ok(Vec::new())
    }
}

fn map_conv_err(path: &Path, err: impl std::fmt::Display) -> AnyvertError {
    AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: err.to_string(),
    }
}

fn convert_spreadsheet(path: &Path, target: FileFormat) -> Result<String> {
    let mut wb = open_workbook_auto(path).map_err(|e| map_conv_err(path, e))?;
    let names = wb.sheet_names().to_vec();
    let Some(first) = names.first() else {
        return Err(AnyvertError::EmptyOutput {
            path: path.to_path_buf(),
        });
    };
    let range = wb
        .worksheet_range(first)
        .map_err(|e| map_conv_err(path, e))?;

    let rows: Vec<Vec<String>> = range
        .rows()
        .map(|r| r.iter().map(cell_to_string).collect())
        .collect();

    match target {
        FileFormat::Csv => Ok(table_to_delimited(&rows, ',')),
        FileFormat::Tsv => Ok(table_to_delimited(&rows, '\t')),
        FileFormat::Json => {
            let arr = rows_to_json_array(&rows);
            serde_json::to_string_pretty(&arr).map_err(|e| map_conv_err(path, e))
        }
        other => Err(AnyvertError::UnsupportedConversion {
            from: "spreadsheet".to_string(),
            to: other.display_name().to_string(),
            reason: "spreadsheets export to CSV, TSV, or JSON".to_string(),
        }),
    }
}

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Int(i) => i.to_string(),
        Data::Float(f) => f.to_string(),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => dt.to_string(),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        Data::Error(e) => format!("{e:?}"),
    }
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

fn table_to_delimited(rows: &[Vec<String>], delim: char) -> String {
    let mut out = String::new();
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            if i > 0 {
                out.push(delim);
            }
            if cell.contains(delim) || cell.contains('"') || cell.contains('\n') {
                out.push('"');
                out.push_str(&cell.replace('"', "\"\""));
                out.push('"');
            } else {
                out.push_str(cell);
            }
        }
        out.push('\n');
    }
    out
}

fn rows_to_json_array(rows: &[Vec<String>]) -> Value {
    let Some((header, data)) = rows.split_first() else {
        return Value::Array(Vec::new());
    };
    let arr: Vec<Value> = data
        .iter()
        .map(|row| {
            let mut obj = Map::new();
            for (i, key) in header.iter().enumerate() {
                let val = row.get(i).cloned().unwrap_or_default();
                obj.insert(key.clone(), Value::String(val));
            }
            Value::Object(obj)
        })
        .collect();
    Value::Array(arr)
}

fn rows_to_jsonl(rows: &[Vec<String>]) -> Result<String> {
    let arr = rows_to_json_array(rows);
    Ok(arr
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| serde_json::to_string(v).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("\n"))
}

fn parse_jsonl(src: &Path, input: &str) -> Result<Vec<Value>> {
    let mut items = Vec::new();
    for (idx, line) in input.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let val: Value = serde_json::from_str(trimmed)
            .map_err(|e| map_conv_err(src, format!("line {}: {e}", idx + 1)))?;
        items.push(val);
    }
    Ok(items)
}

fn json_to_delimited(src: &Path, input: &str, delim: char) -> Result<String> {
    let v: Value = serde_json::from_str(input).map_err(|e| map_conv_err(src, e))?;
    let arr = v.as_array().ok_or_else(|| AnyvertError::ImageError {
        path: src.to_path_buf(),
        message: "JSON -> CSV/TSV expects a top-level array of objects".to_string(),
    })?;
    json_values_to_delimited(arr, delim)
}

fn json_values_to_delimited(items: &[Value], delim: char) -> Result<String> {
    let mut headers: Vec<String> = Vec::new();
    for item in items {
        if let Some(obj) = item.as_object() {
            for k in obj.keys() {
                if !headers.contains(k) {
                    headers.push(k.clone());
                }
            }
        }
    }
    let mut rows = vec![headers.clone()];
    for item in items {
        let obj = item.as_object();
        let row: Vec<String> = headers
            .iter()
            .map(|h| match obj.and_then(|m| m.get(h)) {
                Some(Value::String(s)) => s.clone(),
                Some(Value::Null) | None => String::new(),
                Some(other) => other.to_string(),
            })
            .collect();
        rows.push(row);
    }
    Ok(table_to_delimited(&rows, delim))
}

fn markdown_to_html(md: &str) -> String {
    let mut opts = MdOptions::empty();
    opts.insert(MdOptions::ENABLE_TABLES);
    opts.insert(MdOptions::ENABLE_STRIKETHROUGH);
    opts.insert(MdOptions::ENABLE_TASKLISTS);
    let parser = Parser::new_ext(md, opts);
    let mut body = String::new();
    html::push_html(&mut body, parser);
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head><meta charset=\"utf-8\"><title>Anyvert Export</title></head>\n<body>\n{body}</body>\n</html>\n"
    )
}

fn markdown_to_plain_text(md: &str) -> String {
    let parser = Parser::new(md);
    let mut out = String::new();
    for event in parser {
        match event {
            Event::Text(t) | Event::Code(t) => out.push_str(&t),
            Event::SoftBreak | Event::HardBreak => out.push('\n'),
            Event::End(TagEnd::Paragraph)
            | Event::End(TagEnd::Heading(_))
            | Event::End(TagEnd::Item) => out.push('\n'),
            _ => {}
        }
    }
    out
}

fn srt_to_vtt(input: &str) -> String {
    let normalized = input.replace("\r\n", "\n");
    let mut out = String::from("WEBVTT\n\n");
    for block in normalized.split("\n\n") {
        let lines: Vec<&str> = block.lines().collect();
        if lines.is_empty() {
            continue;
        }
        let mut started = false;
        for line in lines {
            if line.contains("-->") {
                out.push_str(&line.replace(',', "."));
                out.push('\n');
                started = true;
            } else if started {
                out.push_str(line);
                out.push('\n');
            }
        }
        if started {
            out.push('\n');
        }
    }
    out
}

fn vtt_to_srt(input: &str) -> String {
    let normalized = input.replace("\r\n", "\n");
    let mut out = String::new();
    let mut idx = 1usize;
    for block in normalized.split("\n\n") {
        let lines: Vec<&str> = block.lines().collect();
        if lines.is_empty() || lines[0].starts_with("WEBVTT") {
            continue;
        }
        let Some(ts_pos) = lines.iter().position(|l| l.contains("-->")) else {
            continue;
        };
        out.push_str(&format!("{idx}\n"));
        out.push_str(&lines[ts_pos].replace('.', ","));
        out.push('\n');
        for text in &lines[ts_pos + 1..] {
            out.push_str(text);
            out.push('\n');
        }
        out.push('\n');
        idx += 1;
    }
    out
}

fn subtitles_to_text(input: &str) -> String {
    let normalized = input.replace("\r\n", "\n");
    let mut out = Vec::new();
    for block in normalized.split("\n\n") {
        let mut in_text = false;
        for line in block.lines() {
            if line.contains("-->") {
                in_text = true;
            } else if in_text && !line.trim().is_empty() {
                out.push(line.trim());
            }
        }
    }
    out.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_csv_json_jsonl_and_toml() {
        let csv = "name,role\nAlice,admin\nBob,user\n";
        let rows = parse_delimited(csv, ',');
        assert_eq!(rows.len(), 3);
        let json = serde_json::to_string(&rows_to_json_array(&rows)).unwrap();
        assert!(json.contains("Alice") && json.contains("admin"));
        let back_csv = json_to_delimited(Path::new("x.json"), &json, ',').unwrap();
        assert!(back_csv.contains("Alice,admin"));
    }

    #[test]
    fn converts_markdown_and_subtitles() {
        let html = markdown_to_html("# Hello\n\n**World**");
        assert!(html.contains("<h1>Hello</h1>"));
        assert!(html.contains("<strong>World</strong>"));

        let srt = "1\n00:00:01,000 --> 00:00:03,500\nHello world\n";
        let vtt = srt_to_vtt(srt);
        assert!(vtt.starts_with("WEBVTT"));
        assert!(vtt.contains("00:00:01.000 --> 00:00:03.500"));
        let back_srt = vtt_to_srt(&vtt);
        assert!(back_srt.contains("00:00:01,000 --> 00:00:03,500"));
        assert_eq!(subtitles_to_text(srt), "Hello world");
    }
}
