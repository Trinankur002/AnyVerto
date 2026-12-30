use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionEdgeDescriptor, ConversionFidelity, ConversionJob,
    ConversionWarning, DEFAULT_MAX_MEMORY_FILE_BYTES, EngineCapability, EngineDescriptor,
    FileFormat, Operation, OperationSemantic, Result, read_file_bounded, read_to_string_bounded,
    to_extended_length_path,
};
use anyvert_registry::ConversionEngine;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64_STD;
use calamine::{Data, Reader, open_workbook_auto};
use pulldown_cmark::{Event, Options as MdOptions, Parser, TagEnd, html};
use quick_xml::Reader as XmlReader;
use quick_xml::events::Event as XmlEvent;
use serde_json::{Map, Number, Value};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

/// Pure-Rust engine for structured data (`CSV`, `TSV`, `JSON`, `JSONL`, `JSON5`, `TOML`,
/// `YAML`, `XML`, `INI`), spreadsheets (`XLSX`, `XLS`, `ODS`), markup (`Markdown`, `HTML`),
/// subtitles (`SRT`, `VTT`, `SBV`, `LRC`, `ASS`, `SSA`), and `Base64`.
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

const STRUCTURED_FORMATS: &[FileFormat] = &[
    FileFormat::Json,
    FileFormat::Jsonl,
    FileFormat::Json5,
    FileFormat::Toml,
    FileFormat::Yaml,
    FileFormat::Xml,
    FileFormat::Ini,
    FileFormat::Csv,
    FileFormat::Tsv,
    FileFormat::MsgPack,
    FileFormat::Cbor,
];

const SUBTITLE_FORMATS: &[FileFormat] = &[
    FileFormat::Srt,
    FileFormat::Vtt,
    FileFormat::Sbv,
    FileFormat::Lrc,
    FileFormat::Ass,
    FileFormat::Ssa,
    FileFormat::Ttml,
    FileFormat::Sub,
];

impl ConversionEngine for DataMarkupEngine {
    fn descriptor(&self) -> EngineDescriptor {
        let mut data_edges = Vec::new();
        for &src in STRUCTURED_FORMATS {
            for &dst in STRUCTURED_FORMATS {
                let fidelity = if src == dst {
                    ConversionFidelity::Lossless
                } else if matches!(
                    dst,
                    FileFormat::Csv | FileFormat::Tsv | FileFormat::Ini | FileFormat::Xml
                ) || matches!(src, FileFormat::Json5 | FileFormat::Yaml | FileFormat::Xml)
                {
                    ConversionFidelity::WithLimitations
                } else {
                    ConversionFidelity::Lossless
                };
                let notes = match (src, dst) {
                    (FileFormat::Json5, _) => Some("Comments stripped on export".to_string()),
                    (_, FileFormat::Csv | FileFormat::Tsv) => {
                        Some("Tabular array of flat objects".to_string())
                    }
                    (_, FileFormat::Ini) => Some("Flattens 1-2 level mappings".to_string()),
                    (FileFormat::Xml, _) | (_, FileFormat::Xml) => {
                        Some("Maps XML elements/@attrs/#text cleanly".to_string())
                    }
                    _ => None,
                };
                data_edges.push(ConversionEdgeDescriptor {
                    source: src,
                    target: dst,
                    semantic: OperationSemantic::Serialize,
                    fidelity,
                    notes,
                });
            }
            data_edges.push(ConversionEdgeDescriptor {
                source: src,
                target: FileFormat::Base64,
                semantic: OperationSemantic::Serialize,
                fidelity: ConversionFidelity::Lossless,
                notes: Some("Base64-encodes file bytes".to_string()),
            });
        }

        let sheet_inputs = vec![FileFormat::Xlsx, FileFormat::Xls, FileFormat::Ods];
        let sheet_outputs = vec![FileFormat::Csv, FileFormat::Tsv, FileFormat::Json];
        let mut sheet_edges = Vec::new();
        for &src in &sheet_inputs {
            for &dst in &sheet_outputs {
                sheet_edges.push(ConversionEdgeDescriptor {
                    source: src,
                    target: dst,
                    semantic: OperationSemantic::StructuralConvert,
                    fidelity: ConversionFidelity::WithLimitations,
                    notes: Some("Exports selected worksheet (default sheet 0)".to_string()),
                });
            }
        }

        let markup_edges = vec![
            ConversionEdgeDescriptor {
                source: FileFormat::Markdown,
                target: FileFormat::Html,
                semantic: OperationSemantic::StructuralConvert,
                fidelity: ConversionFidelity::Structural,
                notes: Some("CommonMark + tables/strikethrough/tasklists".to_string()),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Markdown,
                target: FileFormat::Text,
                semantic: OperationSemantic::TextExtract,
                fidelity: ConversionFidelity::ExtractOnly,
                notes: None,
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Markdown,
                target: FileFormat::Base64,
                semantic: OperationSemantic::Serialize,
                fidelity: ConversionFidelity::Lossless,
                notes: None,
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Html,
                target: FileFormat::Markdown,
                semantic: OperationSemantic::StructuralConvert,
                fidelity: ConversionFidelity::WithLimitations,
                notes: Some("Best-effort HTML -> Markdown".to_string()),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Html,
                target: FileFormat::Text,
                semantic: OperationSemantic::TextExtract,
                fidelity: ConversionFidelity::ExtractOnly,
                notes: None,
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Html,
                target: FileFormat::Base64,
                semantic: OperationSemantic::Serialize,
                fidelity: ConversionFidelity::Lossless,
                notes: None,
            },
        ];

        let mut sub_edges = Vec::new();
        for &src in SUBTITLE_FORMATS {
            for &dst in SUBTITLE_FORMATS {
                let fidelity = if src == dst {
                    ConversionFidelity::Lossless
                } else if matches!(src, FileFormat::Ass | FileFormat::Ssa)
                    && !matches!(dst, FileFormat::Ass | FileFormat::Ssa)
                {
                    ConversionFidelity::WithLimitations
                } else {
                    ConversionFidelity::Lossless
                };
                sub_edges.push(ConversionEdgeDescriptor {
                    source: src,
                    target: dst,
                    semantic: OperationSemantic::StructuralConvert,
                    fidelity,
                    notes: Some("Supports optional timestamp shift & FPS scaling".to_string()),
                });
            }
            sub_edges.push(ConversionEdgeDescriptor {
                source: src,
                target: FileFormat::Text,
                semantic: OperationSemantic::TextExtract,
                fidelity: ConversionFidelity::ExtractOnly,
                notes: Some("Extracts cue dialogue text".to_string()),
            });
        }

        let text_b64_edges = vec![
            ConversionEdgeDescriptor {
                source: FileFormat::Text,
                target: FileFormat::Text,
                semantic: OperationSemantic::Serialize,
                fidelity: ConversionFidelity::Lossless,
                notes: Some("Normalizes line endings to LF".to_string()),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Text,
                target: FileFormat::Base64,
                semantic: OperationSemantic::Serialize,
                fidelity: ConversionFidelity::Lossless,
                notes: Some("Encodes bytes to Base64".to_string()),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Base64,
                target: FileFormat::Text,
                semantic: OperationSemantic::Serialize,
                fidelity: ConversionFidelity::Lossless,
                notes: Some("Decodes Base64 payload".to_string()),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Base64,
                target: FileFormat::Base64,
                semantic: OperationSemantic::Serialize,
                fidelity: ConversionFidelity::Lossless,
                notes: Some("Validates and normalizes Base64".to_string()),
            },
        ];

        let mut data_outs = STRUCTURED_FORMATS.to_vec();
        data_outs.push(FileFormat::Base64);
        let mut sub_outs = SUBTITLE_FORMATS.to_vec();
        sub_outs.push(FileFormat::Text);

        EngineDescriptor {
            id: "rust-data-markup".to_string(),
            name: "Pure-Rust Data, Spreadsheet, Markup & Subtitle Engine".to_string(),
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
                    input_formats: STRUCTURED_FORMATS.to_vec(),
                    output_formats: data_outs,
                    edges: data_edges,
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "CSV/TSV uses RFC 4180 multiline quoting.".to_string(),
                        "YAML/JSON5/INI/XML conversion targets clean config and data subsets."
                            .to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: sheet_inputs,
                    output_formats: sheet_outputs,
                    edges: sheet_edges,
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Exports one worksheet per job (default sheet 0); formulas evaluated as cached values."
                            .to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: vec![FileFormat::Markdown, FileFormat::Html],
                    output_formats: vec![
                        FileFormat::Html,
                        FileFormat::Markdown,
                        FileFormat::Text,
                        FileFormat::Base64,
                    ],
                    edges: markup_edges,
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "HTML -> Markdown preserves headings, paragraphs, links, lists, and code."
                            .to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: SUBTITLE_FORMATS.to_vec(),
                    output_formats: sub_outs,
                    edges: sub_edges,
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "ASS/SSA styling tags are stripped when exporting to plain/SRT/VTT/SBV/LRC."
                            .to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: vec![FileFormat::Text, FileFormat::Base64],
                    output_formats: vec![FileFormat::Text, FileFormat::Base64],
                    edges: text_b64_edges,
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec!["Validates/normalizes Base64 and UTF-8 text.".to_string()],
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
        let never = AtomicBool::new(false);
        self.execute_to_stage_cancellable(job, staging_path, &never)
    }

    fn execute_to_stage_cancellable(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
        cancel: &AtomicBool,
    ) -> Result<Vec<ConversionWarning>> {
        let src = &job.source_path;
        let ext_src = to_extended_length_path(src);

        // Streaming line/record fast paths for large tabular and JSONL datasets (bounded O(row) RAM).
        match (job.source_format, job.target_format) {
            (FileFormat::Csv, FileFormat::Tsv) => {
                stream_delimited_transcode(src, staging_path, ',', '\t', Some(cancel))?;
                return Ok(Vec::new());
            }
            (FileFormat::Tsv, FileFormat::Csv) => {
                stream_delimited_transcode(src, staging_path, '\t', ',', Some(cancel))?;
                return Ok(Vec::new());
            }
            (FileFormat::Csv, FileFormat::Jsonl) => {
                stream_delimited_to_jsonl(src, staging_path, ',', Some(cancel))?;
                return Ok(Vec::new());
            }
            (FileFormat::Tsv, FileFormat::Jsonl) => {
                stream_delimited_to_jsonl(src, staging_path, '\t', Some(cancel))?;
                return Ok(Vec::new());
            }
            (FileFormat::Jsonl, FileFormat::Csv) => {
                stream_jsonl_to_delimited(src, staging_path, ',', Some(cancel))?;
                return Ok(Vec::new());
            }
            (FileFormat::Jsonl, FileFormat::Tsv) => {
                stream_jsonl_to_delimited(src, staging_path, '\t', Some(cancel))?;
                return Ok(Vec::new());
            }
            (FileFormat::Jsonl, FileFormat::Jsonl) => {
                stream_normalize_jsonl(src, staging_path, Some(cancel))?;
                return Ok(Vec::new());
            }
            _ => {}
        }

        // Base64 encode/decode/normalize (fixes Base64 -> Base64 semantic bug!)
        if job.source_format == FileFormat::Base64 {
            let raw = read_to_string_bounded(src, DEFAULT_MAX_MEMORY_FILE_BYTES, "Base64 input")?;
            let compact: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
            let decoded = BASE64_STD
                .decode(&compact)
                .map_err(|e| AnyvertError::ImageError {
                    path: src.clone(),
                    message: format!("invalid Base64 input: {e}"),
                })?;
            if job.target_format == FileFormat::Base64 {
                let normalized = BASE64_STD.encode(&decoded);
                fs::write(staging_path, normalized)
                    .map_err(|e| AnyvertError::io(staging_path, e))?;
            } else {
                fs::write(staging_path, decoded).map_err(|e| AnyvertError::io(staging_path, e))?;
            }
            return Ok(Vec::new());
        }
        if job.target_format == FileFormat::Base64 {
            let raw = read_file_bounded(src, DEFAULT_MAX_MEMORY_FILE_BYTES, "Base64 encode input")?;
            let encoded = BASE64_STD.encode(&raw);
            fs::write(staging_path, encoded).map_err(|e| AnyvertError::io(staging_path, e))?;
            return Ok(Vec::new());
        }

        // Spreadsheets via pure-Rust `calamine`
        if matches!(
            job.source_format,
            FileFormat::Xlsx | FileFormat::Xls | FileFormat::Ods
        ) {
            let idx = job.options.sheet_index.unwrap_or(0);
            let (output, sheet_name) = convert_spreadsheet(&ext_src, job.target_format, idx)?;
            fs::write(staging_path, output).map_err(|e| AnyvertError::io(staging_path, e))?;
            return Ok(vec![ConversionWarning::info(
                "worksheet_exported",
                format!("Exported worksheet '{sheet_name}' (index {idx})."),
            )]);
        }

        // Binary serde formats (`MessagePack` / `CBOR`) bypass UTF-8 read_to_string.
        if matches!(job.source_format, FileFormat::MsgPack | FileFormat::Cbor)
            || matches!(job.target_format, FileFormat::MsgPack | FileFormat::Cbor)
        {
            let val = if job.source_format == FileFormat::MsgPack {
                let bytes =
                    read_file_bounded(src, DEFAULT_MAX_MEMORY_FILE_BYTES, "MessagePack file")?;
                rmp_serde::from_slice::<Value>(&bytes).map_err(|e| map_conv_err(src, e))?
            } else if job.source_format == FileFormat::Cbor {
                let bytes = read_file_bounded(src, DEFAULT_MAX_MEMORY_FILE_BYTES, "CBOR file")?;
                ciborium::from_reader::<Value, _>(bytes.as_slice())
                    .map_err(|e| map_conv_err(src, e))?
            } else {
                let txt =
                    read_to_string_bounded(src, DEFAULT_MAX_MEMORY_FILE_BYTES, "structured text")?;
                parse_structured(src, &txt, job.source_format)?
            };

            match job.target_format {
                FileFormat::MsgPack => {
                    let bytes = rmp_serde::to_vec(&val).map_err(|e| map_conv_err(src, e))?;
                    fs::write(staging_path, bytes)
                        .map_err(|e| AnyvertError::io(staging_path, e))?;
                }
                FileFormat::Cbor => {
                    let mut bytes = Vec::new();
                    ciborium::into_writer(&val, &mut bytes).map_err(|e| map_conv_err(src, e))?;
                    fs::write(staging_path, bytes)
                        .map_err(|e| AnyvertError::io(staging_path, e))?;
                }
                other => {
                    let text = serialize_structured(src, &val, other)?;
                    fs::write(staging_path, text).map_err(|e| AnyvertError::io(staging_path, e))?;
                }
            }
            return Ok(Vec::new());
        }

        let input =
            read_to_string_bounded(src, DEFAULT_MAX_MEMORY_FILE_BYTES, "text/structured input")?;
        let mut warnings = Vec::new();

        // Structured data hub via serde_json::Value
        let output = if STRUCTURED_FORMATS.contains(&job.source_format)
            && STRUCTURED_FORMATS.contains(&job.target_format)
        {
            if job.source_format == FileFormat::Json5 && job.target_format != FileFormat::Json5 {
                warnings.push(ConversionWarning::info(
                    "json5_comments_stripped",
                    "JSON5 comments and trailing commas are not preserved in the target format.",
                ));
            }
            let val = parse_structured(src, &input, job.source_format)?;
            serialize_structured(src, &val, job.target_format)?
        } else if SUBTITLE_FORMATS.contains(&job.source_format)
            && (SUBTITLE_FORMATS.contains(&job.target_format)
                || job.target_format == FileFormat::Text)
        {
            let mut cues = parse_subtitles(&input, job.source_format);
            let shift = job.options.subtitle_shift_ms.unwrap_or(0);
            let scale = job.options.subtitle_fps_scale.unwrap_or(1.0);
            if shift != 0 || (scale - 1.0).abs() > f64::EPSILON {
                transform_cues(&mut cues, shift, scale);
            }
            if matches!(job.source_format, FileFormat::Ass | FileFormat::Ssa)
                && !matches!(job.target_format, FileFormat::Ass | FileFormat::Ssa)
            {
                warnings.push(ConversionWarning::info(
                    "subtitle_styles_stripped",
                    "ASS/SSA override tags were stripped for the target subtitle format.",
                ));
            }
            if job.source_format == FileFormat::Sub || job.target_format == FileFormat::Sub {
                warnings.push(ConversionWarning::info(
                    "microdvd_text_sub",
                    "MicroDVD .sub uses text frame timings (assuming 25 fps by default); binary VobSub .idx/.sub is not supported.",
                ));
            }
            format_subtitles(&cues, job.target_format)
        } else {
            match (job.source_format, job.target_format) {
                (FileFormat::Markdown, FileFormat::Html) => markdown_to_html(&input),
                (FileFormat::Markdown, FileFormat::Text) => markdown_to_plain_text(&input),
                (FileFormat::Html, FileFormat::Markdown) => html_to_markdown(&input),
                (FileFormat::Html, FileFormat::Text) => html_to_plain_text(&input),
                (FileFormat::Text, FileFormat::Text) => input.replace("\r\n", "\n"),
                (from, to) => {
                    return Err(AnyvertError::UnsupportedConversion {
                        from: from.display_name().to_string(),
                        to: to.display_name().to_string(),
                        reason: "pair not supported by pure-Rust data/markup engine".to_string(),
                    });
                }
            }
        };

        fs::write(staging_path, output).map_err(|e| AnyvertError::io(staging_path, e))?;
        Ok(warnings)
    }
}

fn map_conv_err(path: &Path, err: impl std::fmt::Display) -> AnyvertError {
    AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: err.to_string(),
    }
}

/// Lists worksheet names in an XLSX, XLSM, XLSB, XLS, or ODS workbook.
pub fn list_spreadsheet_sheets(path: &Path) -> Result<Vec<String>> {
    let wb =
        open_workbook_auto(to_extended_length_path(path)).map_err(|e| map_conv_err(path, e))?;
    Ok(wb.sheet_names().to_vec())
}

/// Transcodes text bytes between character encodings (`utf-8`, `utf-16le`, `utf-16be`,
/// `windows-1252`, `iso-8859-1`, `shift_jis`, etc.) using `encoding_rs`.
pub fn transcode_text_encoding(bytes: &[u8], from_label: &str, to_label: &str) -> Result<Vec<u8>> {
    let src_enc = encoding_rs::Encoding::for_label(from_label.as_bytes()).ok_or_else(|| {
        AnyvertError::InvalidOption {
            name: "from_encoding".to_string(),
            reason: format!("unknown encoding '{from_label}'"),
        }
    })?;
    let dst_enc = encoding_rs::Encoding::for_label(to_label.as_bytes()).ok_or_else(|| {
        AnyvertError::InvalidOption {
            name: "to_encoding".to_string(),
            reason: format!("unknown encoding '{to_label}'"),
        }
    })?;
    let (decoded, _, _) = src_enc.decode(bytes);
    let (encoded, _, _) = dst_enc.encode(&decoded);
    Ok(encoded.into_owned())
}

fn convert_spreadsheet(
    path: &Path,
    target: FileFormat,
    sheet_index: usize,
) -> Result<(String, String)> {
    let mut wb = open_workbook_auto(path).map_err(|e| map_conv_err(path, e))?;
    let names = wb.sheet_names().to_vec();
    let Some(sheet_name) = names.get(sheet_index) else {
        return Err(AnyvertError::InvalidOption {
            name: "sheet_index".to_string(),
            reason: format!(
                "worksheet index {sheet_index} out of range ({} sheet(s))",
                names.len()
            ),
        });
    };
    let range = wb
        .worksheet_range(sheet_name)
        .map_err(|e| map_conv_err(path, e))?;

    let rows: Vec<Vec<String>> = range
        .rows()
        .map(|r| r.iter().map(cell_to_string).collect())
        .collect();

    let out = match target {
        FileFormat::Csv => table_to_delimited(&rows, ','),
        FileFormat::Tsv => table_to_delimited(&rows, '\t'),
        FileFormat::Json => {
            let arr = rows_to_json_array(&rows);
            serde_json::to_string_pretty(&arr).map_err(|e| map_conv_err(path, e))?
        }
        other => {
            return Err(AnyvertError::UnsupportedConversion {
                from: "spreadsheet".to_string(),
                to: other.display_name().to_string(),
                reason: "spreadsheets export to CSV, TSV, or JSON".to_string(),
            });
        }
    };
    Ok((out, sheet_name.clone()))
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

// ---------- Structured Data Hub ----------

fn parse_structured(src: &Path, input: &str, fmt: FileFormat) -> Result<Value> {
    let cleaned = input.strip_prefix('\u{feff}').unwrap_or(input);
    match fmt {
        FileFormat::Json => serde_json::from_str(cleaned).map_err(|e| map_conv_err(src, e)),
        FileFormat::Jsonl => Ok(Value::Array(parse_jsonl(src, cleaned)?)),
        FileFormat::Json5 => {
            let stripped = json5_to_json(cleaned);
            serde_json::from_str(&stripped).map_err(|e| map_conv_err(src, e))
        }
        FileFormat::Toml => {
            let tv: toml::Value = toml::from_str(cleaned).map_err(|e| map_conv_err(src, e))?;
            serde_json::to_value(tv).map_err(|e| map_conv_err(src, e))
        }
        FileFormat::Yaml => parse_simple_yaml(cleaned).map_err(|e| map_conv_err(src, e)),
        FileFormat::Xml => xml_to_json(cleaned).map_err(|e| map_conv_err(src, e)),
        FileFormat::Ini => Ok(parse_ini(cleaned)),
        FileFormat::Csv => Ok(rows_to_json_array(&parse_csv_rfc4180(cleaned, ','))),
        FileFormat::Tsv => Ok(rows_to_json_array(&parse_csv_rfc4180(cleaned, '\t'))),
        other => Err(AnyvertError::UnsupportedConversion {
            from: other.display_name().to_string(),
            to: "structured value".to_string(),
            reason: "not a structured data format".to_string(),
        }),
    }
}

fn serialize_structured(src: &Path, val: &Value, fmt: FileFormat) -> Result<String> {
    match fmt {
        FileFormat::Json | FileFormat::Json5 => {
            serde_json::to_string_pretty(val).map_err(|e| map_conv_err(src, e))
        }
        FileFormat::Jsonl => {
            let arr = match val {
                Value::Array(a) => a.as_slice(),
                single => std::slice::from_ref(single),
            };
            Ok(arr
                .iter()
                .map(|item| serde_json::to_string(item).unwrap_or_default())
                .collect::<Vec<_>>()
                .join("\n"))
        }
        FileFormat::Toml => {
            let tv = match val {
                Value::Object(_) => val.clone(),
                Value::Array(arr) => {
                    let mut m = Map::new();
                    m.insert("items".to_string(), Value::Array(arr.clone()));
                    Value::Object(m)
                }
                other => {
                    let mut m = Map::new();
                    m.insert("value".to_string(), other.clone());
                    Value::Object(m)
                }
            };
            toml::to_string_pretty(&tv).map_err(|e| map_conv_err(src, e))
        }
        FileFormat::Yaml => Ok(to_yaml(val, 0)),
        FileFormat::Xml => Ok(json_to_xml(val, "root")),
        FileFormat::Ini => Ok(to_ini(val)),
        FileFormat::Csv => value_to_delimited(src, val, ','),
        FileFormat::Tsv => value_to_delimited(src, val, '\t'),
        other => Err(AnyvertError::UnsupportedConversion {
            from: "structured value".to_string(),
            to: other.display_name().to_string(),
            reason: "not a structured output format".to_string(),
        }),
    }
}

fn value_to_delimited(src: &Path, val: &Value, delim: char) -> Result<String> {
    match val {
        Value::Array(items) => json_values_to_delimited(items, delim),
        Value::Object(_) => json_values_to_delimited(std::slice::from_ref(val), delim),
        _ => Err(AnyvertError::ImageError {
            path: src.to_path_buf(),
            message: "CSV/TSV export expects an object or array of objects".to_string(),
        }),
    }
}

/// Full RFC 4180 CSV/TSV parser supporting embedded newlines inside quoted fields.
pub fn parse_csv_rfc4180(input: &str, delim: char) -> Vec<Vec<String>> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = input.chars().peekable();
    let mut had_content = false;

    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
            had_content = true;
        } else if c == '"' && field.is_empty() {
            in_quotes = true;
            had_content = true;
        } else if c == delim {
            row.push(std::mem::take(&mut field));
            had_content = true;
        } else if c == '\r' || c == '\n' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            if had_content || !row.is_empty() || !field.is_empty() {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
                had_content = false;
            }
        } else {
            field.push(c);
            had_content = true;
        }
    }
    if had_content || !row.is_empty() || !field.is_empty() {
        row.push(field);
        rows.push(row);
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
            if cell.contains(delim)
                || cell.contains('"')
                || cell.contains('\n')
                || cell.contains('\r')
            {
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

// ---------- JSON5 -> strict JSON preprocessor ----------

fn json5_to_json(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    let mut in_str: Option<char> = None;

    while i < chars.len() {
        let c = chars[i];
        if let Some(q) = in_str {
            if c == '\\' && i + 1 < chars.len() {
                let next = chars[i + 1];
                if next == '\'' && q == '\'' {
                    out.push('\'');
                } else {
                    out.push('\\');
                    out.push(next);
                }
                i += 2;
                continue;
            }
            if c == q {
                in_str = None;
                out.push('"');
            } else if c == '"' && q == '\'' {
                out.push_str("\\\"");
            } else {
                out.push(c);
            }
            i += 1;
            continue;
        }
        // Comments
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i += 2;
            continue;
        }
        if c == '"' || c == '\'' {
            in_str = Some(c);
            out.push('"');
            i += 1;
            continue;
        }
        // Unquoted identifier object keys: foo:
        if c.is_ascii_alphabetic() || c == '_' || c == '$' {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_alphanumeric() || chars[i] == '_' || chars[i] == '$')
            {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            let mut j = i;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && chars[j] == ':' {
                out.push('"');
                out.push_str(&ident);
                out.push('"');
            } else {
                out.push_str(&ident);
            }
            continue;
        }
        out.push(c);
        i += 1;
    }

    // Remove trailing commas before `}` or `]`
    let mut final_out = String::with_capacity(out.len());
    let out_chars: Vec<char> = out.chars().collect();
    let mut in_dq = false;
    let mut k = 0;
    while k < out_chars.len() {
        let ch = out_chars[k];
        if in_dq {
            if ch == '\\' && k + 1 < out_chars.len() {
                final_out.push(ch);
                final_out.push(out_chars[k + 1]);
                k += 2;
                continue;
            }
            if ch == '"' {
                in_dq = false;
            }
            final_out.push(ch);
            k += 1;
            continue;
        }
        if ch == '"' {
            in_dq = true;
            final_out.push(ch);
            k += 1;
            continue;
        }
        if ch == ',' {
            let mut j = k + 1;
            while j < out_chars.len() && out_chars[j].is_whitespace() {
                j += 1;
            }
            if j < out_chars.len() && (out_chars[j] == '}' || out_chars[j] == ']') {
                k += 1;
                continue;
            }
        }
        final_out.push(ch);
        k += 1;
    }
    final_out
}

// ---------- YAML subset parser/serializer (pure Rust, zero extra deps) ----------

fn parse_simple_yaml(input: &str) -> std::result::Result<Value, String> {
    let lines: Vec<(usize, &str)> = input
        .lines()
        .filter_map(|raw| {
            let stripped = strip_yaml_comment(raw);
            let trimmed = stripped.trim();
            if trimmed.is_empty() || trimmed == "---" || trimmed == "..." {
                None
            } else {
                let indent = stripped.chars().take_while(|&c| c == ' ').count();
                Some((indent, trimmed))
            }
        })
        .collect();
    if lines.is_empty() {
        return Ok(Value::Null);
    }
    let mut idx = 0;
    Ok(parse_yaml_node(&lines, &mut idx, lines[0].0))
}

fn strip_yaml_comment(line: &str) -> &str {
    let mut in_s = false;
    let mut in_d = false;
    for (i, c) in line.char_indices() {
        match c {
            '\'' if !in_d => in_s = !in_s,
            '"' if !in_s => in_d = !in_d,
            '#' if !in_s && !in_d && (i == 0 || line[..i].ends_with(' ')) => {
                return &line[..i];
            }
            _ => {}
        }
    }
    line
}

fn parse_yaml_node(lines: &[(usize, &str)], idx: &mut usize, min_indent: usize) -> Value {
    if *idx >= lines.len() {
        return Value::Null;
    }
    let (_, first) = lines[*idx];
    if first.starts_with("- ") || first == "-" {
        let mut arr = Vec::new();
        while *idx < lines.len() {
            let (indent, text) = lines[*idx];
            if indent < min_indent || !(text.starts_with("- ") || text == "-") {
                break;
            }
            *idx += 1;
            let rest = text.strip_prefix('-').unwrap_or("").trim();
            if rest.is_empty() {
                if *idx < lines.len() && lines[*idx].0 > indent {
                    arr.push(parse_yaml_node(lines, idx, lines[*idx].0));
                } else {
                    arr.push(Value::Null);
                }
            } else if let Some((k, v)) = split_yaml_kv(rest) {
                let mut map = Map::new();
                if v.is_empty() {
                    if *idx < lines.len() && lines[*idx].0 > indent {
                        map.insert(k, parse_yaml_node(lines, idx, lines[*idx].0));
                    } else {
                        map.insert(k, Value::Null);
                    }
                } else {
                    map.insert(k, parse_yaml_scalar(v));
                }
                while *idx < lines.len() && lines[*idx].0 > indent {
                    let (ci, ct) = lines[*idx];
                    if let Some((ck, cv)) = split_yaml_kv(ct) {
                        *idx += 1;
                        if cv.is_empty() {
                            if *idx < lines.len() && lines[*idx].0 > ci {
                                map.insert(ck, parse_yaml_node(lines, idx, lines[*idx].0));
                            } else {
                                map.insert(ck, Value::Null);
                            }
                        } else {
                            map.insert(ck, parse_yaml_scalar(cv));
                        }
                    } else {
                        break;
                    }
                }
                arr.push(Value::Object(map));
            } else {
                arr.push(parse_yaml_scalar(rest));
            }
        }
        Value::Array(arr)
    } else if split_yaml_kv(first).is_some() {
        let mut map = Map::new();
        while *idx < lines.len() {
            let (indent, text) = lines[*idx];
            if indent < min_indent {
                break;
            }
            let Some((k, v)) = split_yaml_kv(text) else {
                break;
            };
            *idx += 1;
            if v.is_empty() {
                if *idx < lines.len() && lines[*idx].0 > indent {
                    map.insert(k, parse_yaml_node(lines, idx, lines[*idx].0));
                } else {
                    map.insert(k, Value::Null);
                }
            } else {
                map.insert(k, parse_yaml_scalar(v));
            }
        }
        Value::Object(map)
    } else {
        *idx += 1;
        parse_yaml_scalar(first)
    }
}

fn split_yaml_kv(line: &str) -> Option<(String, &str)> {
    let pos = line.find(':')?;
    let after = &line[pos + 1..];
    if !after.is_empty() && !after.starts_with(' ') {
        return None;
    }
    let key = line[..pos].trim().trim_matches('"').trim_matches('\'');
    if key.is_empty() {
        return None;
    }
    Some((key.to_string(), after.trim()))
}

fn parse_yaml_scalar(s: &str) -> Value {
    if (s.starts_with('"') && s.ends_with('"') && s.len() >= 2)
        || (s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2)
    {
        return Value::String(s[1..s.len() - 1].to_string());
    }
    match s {
        "null" | "~" | "" => Value::Null,
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        _ => {
            if let Ok(i) = s.parse::<i64>() {
                Value::Number(i.into())
            } else if let Ok(f) = s.parse::<f64>()
                && let Some(n) = Number::from_f64(f)
            {
                Value::Number(n)
            } else {
                Value::String(s.to_string())
            }
        }
    }
}

fn to_yaml(val: &Value, indent: usize) -> String {
    let pad = "  ".repeat(indent);
    match val {
        Value::Null => "null\n".to_string(),
        Value::Bool(b) => format!("{b}\n"),
        Value::Number(n) => format!("{n}\n"),
        Value::String(s) => format!("{}\n", yaml_quote(s)),
        Value::Array(arr) if arr.is_empty() => "[]\n".to_string(),
        Value::Array(arr) => {
            let mut out = String::new();
            for item in arr {
                match item {
                    Value::Object(_) | Value::Array(_) => {
                        out.push_str(&format!(
                            "{pad}-\n{}",
                            indent_block(&to_yaml(item, indent + 1), 0)
                        ));
                    }
                    scalar => {
                        out.push_str(&format!("{pad}- {}", to_yaml(scalar, 0)));
                    }
                }
            }
            out
        }
        Value::Object(map) if map.is_empty() => "{}\n".to_string(),
        Value::Object(map) => {
            let mut out = String::new();
            for (k, v) in map {
                match v {
                    Value::Object(m) if !m.is_empty() => {
                        out.push_str(&format!("{pad}{k}:\n{}", to_yaml(v, indent + 1)));
                    }
                    Value::Array(a) if !a.is_empty() => {
                        out.push_str(&format!("{pad}{k}:\n{}", to_yaml(v, indent + 1)));
                    }
                    scalar => {
                        out.push_str(&format!("{pad}{k}: {}", to_yaml(scalar, 0)));
                    }
                }
            }
            out
        }
    }
}

fn indent_block(s: &str, _extra: usize) -> String {
    s.to_string()
}

fn yaml_quote(s: &str) -> String {
    if s.is_empty()
        || s.contains([':', '#', '\n', '"'])
        || matches!(s, "true" | "false" | "null" | "~")
        || s.parse::<f64>().is_ok()
    {
        format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        s.to_string()
    }
}

// ---------- XML <-> JSON via quick-xml ----------

fn xml_to_json(xml: &str) -> std::result::Result<Value, String> {
    let mut reader = XmlReader::from_str(xml);
    let mut stack: Vec<(String, Map<String, Value>, String)> = Vec::new();
    let mut root: Option<(String, Value)> = None;

    loop {
        match reader.read_event() {
            Ok(XmlEvent::Start(e)) => {
                let name = e.name().as_ref().to_string();
                let mut map = Map::new();
                for attr in e.attributes().flatten() {
                    let k = format!("@{}", attr.key.as_ref());
                    let v = attr.value.into_owned();
                    map.insert(k, Value::String(v));
                }
                stack.push((name, map, String::new()));
            }
            Ok(XmlEvent::Empty(e)) => {
                let name = e.name().as_ref().to_string();
                let mut map = Map::new();
                for attr in e.attributes().flatten() {
                    let k = format!("@{}", attr.key.as_ref());
                    let v = attr.value.into_owned();
                    map.insert(k, Value::String(v));
                }
                let node = if map.is_empty() {
                    Value::Null
                } else {
                    Value::Object(map)
                };
                if let Some((_, parent_map, _)) = stack.last_mut() {
                    insert_xml_child(parent_map, name, node);
                } else {
                    root = Some((name, node));
                }
            }
            Ok(XmlEvent::Text(e)) => {
                let t = e.xml_content(quick_xml::XmlVersion::Implicit1_0);
                if let Some((_, _, text_buf)) = stack.last_mut() {
                    text_buf.push_str(&t);
                }
            }
            Ok(XmlEvent::End(_)) => {
                if let Some((name, mut map, text)) = stack.pop() {
                    let trimmed = text.trim();
                    let node = if map.is_empty() {
                        Value::String(trimmed.to_string())
                    } else {
                        if !trimmed.is_empty() {
                            map.insert("#text".to_string(), Value::String(trimmed.to_string()));
                        }
                        Value::Object(map)
                    };
                    if let Some((_, parent_map, _)) = stack.last_mut() {
                        insert_xml_child(parent_map, name, node);
                    } else {
                        root = Some((name, node));
                    }
                }
            }
            Ok(XmlEvent::Eof) => break,
            Err(e) => return Err(format!("XML parse error: {e}")),
            _ => {}
        }
    }

    match root {
        Some((name, val)) => {
            let mut m = Map::new();
            m.insert(name, val);
            Ok(Value::Object(m))
        }
        None => Ok(Value::Null),
    }
}

fn insert_xml_child(map: &mut Map<String, Value>, key: String, val: Value) {
    match map.remove(&key) {
        None => {
            map.insert(key, val);
        }
        Some(Value::Array(mut arr)) => {
            arr.push(val);
            map.insert(key, Value::Array(arr));
        }
        Some(existing) => {
            map.insert(key, Value::Array(vec![existing, val]));
        }
    }
}

fn json_to_xml(val: &Value, tag: &str) -> String {
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    write_xml_node(&mut out, tag, val, 0);
    out
}

fn write_xml_node(out: &mut String, tag: &str, val: &Value, depth: usize) {
    let pad = "  ".repeat(depth);
    let safe_tag = sanitize_xml_tag(tag);
    match val {
        Value::Object(map) => {
            let attrs: Vec<String> = map
                .iter()
                .filter_map(|(k, v)| {
                    k.strip_prefix('@').map(|ak| {
                        format!(
                            " {}=\"{}\"",
                            sanitize_xml_tag(ak),
                            escape_xml(&value_as_str(v))
                        )
                    })
                })
                .collect();
            out.push_str(&format!("{pad}<{safe_tag}{}>\n", attrs.join("")));
            for (k, v) in map {
                if k.starts_with('@') {
                    continue;
                }
                if k == "#text" {
                    out.push_str(&format!("{pad}  {}\n", escape_xml(&value_as_str(v))));
                } else {
                    write_xml_node(out, k, v, depth + 1);
                }
            }
            out.push_str(&format!("{pad}</{safe_tag}>\n"));
        }
        Value::Array(arr) => {
            for item in arr {
                write_xml_node(out, &safe_tag, item, depth);
            }
        }
        Value::Null => out.push_str(&format!("{pad}<{safe_tag} />\n")),
        scalar => out.push_str(&format!(
            "{pad}<{safe_tag}>{}</{safe_tag}>\n",
            escape_xml(&value_as_str(scalar))
        )),
    }
}

fn sanitize_xml_tag(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | ':') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() || cleaned.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        format!("item_{cleaned}")
    } else {
        cleaned
    }
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn value_as_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

// ---------- INI parser/serializer ----------

fn parse_ini(input: &str) -> Value {
    let mut root = Map::new();
    let mut section: Option<String> = None;
    for raw in input.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            let name = line[1..line.len() - 1].trim().to_string();
            root.entry(name.clone())
                .or_insert_with(|| Value::Object(Map::new()));
            section = Some(name);
        } else if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_string();
            let val = Value::String(v.trim().to_string());
            if let Some(sec) = &section {
                if let Some(Value::Object(m)) = root.get_mut(sec) {
                    m.insert(key, val);
                }
            } else {
                root.insert(key, val);
            }
        }
    }
    Value::Object(root)
}

fn to_ini(val: &Value) -> String {
    let mut out = String::new();
    match val {
        Value::Object(map) => {
            // Top-level scalars first
            for (k, v) in map {
                if !v.is_object() {
                    out.push_str(&format!("{k}={}\n", value_as_str(v)));
                }
            }
            for (k, v) in map {
                if let Value::Object(sec) = v {
                    if !out.is_empty() {
                        out.push('\n');
                    }
                    out.push_str(&format!("[{k}]\n"));
                    for (sk, sv) in sec {
                        out.push_str(&format!("{sk}={}\n", value_as_str(sv)));
                    }
                }
            }
        }
        Value::Array(arr) => {
            for (i, item) in arr.iter().enumerate() {
                if !out.is_empty() {
                    out.push('\n');
                }
                out.push_str(&format!("[item_{i}]\n"));
                if let Value::Object(sec) = item {
                    for (sk, sv) in sec {
                        out.push_str(&format!("{sk}={}\n", value_as_str(sv)));
                    }
                } else {
                    out.push_str(&format!("value={}\n", value_as_str(item)));
                }
            }
        }
        scalar => out.push_str(&format!("value={}\n", value_as_str(scalar))),
    }
    out
}

// ---------- Markdown & HTML ----------

fn markdown_to_html(md: &str) -> String {
    let mut opts = MdOptions::empty();
    opts.insert(MdOptions::ENABLE_TABLES);
    opts.insert(MdOptions::ENABLE_STRIKETHROUGH);
    opts.insert(MdOptions::ENABLE_TASKLISTS);
    let parser = Parser::new_ext(md, opts);
    let mut body = String::new();
    html::push_html(&mut body, parser);
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head><meta charset=\"utf-8\"><title>AnyVerto Export</title></head>\n<body>\n{body}</body>\n</html>\n"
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

pub fn html_to_markdown(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    let mut tag = String::new();
    let mut skip_depth = 0usize;
    let mut href: Option<String> = None;

    for c in html.chars() {
        match c {
            '<' => {
                in_tag = true;
                tag.clear();
            }
            '>' => {
                in_tag = false;
                let t = tag.trim();
                let lower = t.to_ascii_lowercase();
                if lower.starts_with("script") || lower.starts_with("style") {
                    skip_depth += 1;
                } else if lower.starts_with("/script") || lower.starts_with("/style") {
                    skip_depth = skip_depth.saturating_sub(1);
                } else if skip_depth == 0 {
                    if lower.starts_with("h1") {
                        out.push_str("\n# ");
                    } else if lower.starts_with("h2") {
                        out.push_str("\n## ");
                    } else if lower.starts_with("h3") {
                        out.push_str("\n### ");
                    } else if lower.starts_with("/h1")
                        || lower.starts_with("/h2")
                        || lower.starts_with("/h3")
                        || lower == "/p"
                        || lower == "br"
                        || lower == "br/"
                        || lower == "br /"
                    {
                        out.push('\n');
                    } else if lower.starts_with("li") {
                        out.push_str("\n- ");
                    } else if lower == "strong"
                        || lower == "b"
                        || lower == "/strong"
                        || lower == "/b"
                    {
                        out.push_str("**");
                    } else if lower == "em" || lower == "i" || lower == "/em" || lower == "/i" {
                        out.push('*');
                    } else if lower == "code" || lower == "/code" {
                        out.push('`');
                    } else if lower.starts_with("a ") {
                        if let Some(h) = extract_attr(t, "href") {
                            href = Some(h);
                            out.push('[');
                        }
                    } else if lower == "/a"
                        && let Some(h) = href.take()
                    {
                        out.push_str(&format!("]({h})"));
                    }
                }
            }
            ch if in_tag => tag.push(ch),
            ch if skip_depth == 0 => out.push(ch),
            _ => {}
        }
    }
    decode_html_entities(out.trim())
}

pub fn html_to_plain_text(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    let mut tag = String::new();
    let mut skip_depth = 0usize;
    for c in html.chars() {
        match c {
            '<' => {
                in_tag = true;
                tag.clear();
            }
            '>' => {
                in_tag = false;
                let lower = tag.trim().to_ascii_lowercase();
                if lower.starts_with("script") || lower.starts_with("style") {
                    skip_depth += 1;
                } else if lower.starts_with("/script") || lower.starts_with("/style") {
                    skip_depth = skip_depth.saturating_sub(1);
                } else if skip_depth == 0
                    && matches!(
                        lower.as_str(),
                        "/p" | "/div" | "/h1" | "/h2" | "/h3" | "/li" | "br" | "br/" | "br /"
                    )
                {
                    out.push('\n');
                }
            }
            ch if in_tag => tag.push(ch),
            ch if skip_depth == 0 => out.push(ch),
            _ => {}
        }
    }
    decode_html_entities(out.trim())
}

fn extract_attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let key = format!("{name}=");
    let pos = lower.find(&key)?;
    let rest = &tag[pos + key.len()..];
    if let Some(q) = rest.chars().next().filter(|&c| c == '"' || c == '\'') {
        let end = rest[1..].find(q)?;
        Some(rest[1..1 + end].to_string())
    } else {
        Some(rest.split_whitespace().next()?.to_string())
    }
}

fn decode_html_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
}

// ---------- Subtitle Hub (SRT, VTT, SBV, LRC, ASS, SSA) ----------

#[derive(Debug, Clone)]
pub struct SubtitleCue {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

pub fn parse_subtitles(input: &str, fmt: FileFormat) -> Vec<SubtitleCue> {
    let norm = input.replace("\r\n", "\n");
    let norm = norm.strip_prefix('\u{feff}').unwrap_or(&norm);
    match fmt {
        FileFormat::Srt | FileFormat::Vtt => parse_arrow_subs(norm),
        FileFormat::Sbv => parse_sbv(norm),
        FileFormat::Lrc => parse_lrc(norm),
        FileFormat::Ass | FileFormat::Ssa => parse_ass(norm),
        FileFormat::Ttml => parse_ttml(norm),
        FileFormat::Sub => parse_microdvd(norm, 25.0),
        _ => Vec::new(),
    }
}

fn parse_ttml(xml: &str) -> Vec<SubtitleCue> {
    let Ok(doc) = roxmltree::Document::parse(xml) else {
        return Vec::new();
    };
    let mut cues = Vec::new();
    for node in doc.descendants().filter(|n| n.has_tag_name("p")) {
        let Some(begin) = node.attribute("begin").and_then(parse_timestamp_ms) else {
            continue;
        };
        let end = node
            .attribute("end")
            .and_then(parse_timestamp_ms)
            .unwrap_or(begin + 2000);
        let mut text = String::new();
        for child in node.descendants() {
            if child.is_text() {
                if let Some(t) = child.text() {
                    text.push_str(t);
                }
            } else if child.has_tag_name("br") {
                text.push('\n');
            }
        }
        let trimmed = text.trim().to_string();
        if !trimmed.is_empty() {
            cues.push(SubtitleCue {
                start_ms: begin,
                end_ms: end,
                text: trimmed,
            });
        }
    }
    cues
}

fn parse_microdvd(input: &str, fps: f64) -> Vec<SubtitleCue> {
    let mut cues = Vec::new();
    let fps = if fps.is_finite() && fps > 0.0 {
        fps
    } else {
        25.0
    };
    for line in input.lines() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix('{') else {
            continue;
        };
        let Some((s_str, rest)) = rest.split_once("}{") else {
            continue;
        };
        let Some((e_str, text)) = rest.split_once('}') else {
            continue;
        };
        let (Ok(s_frame), Ok(e_frame)) = (s_str.parse::<u64>(), e_str.parse::<u64>()) else {
            continue;
        };
        let start_ms = ((s_frame as f64 / fps) * 1000.0).round() as u64;
        let end_ms = ((e_frame as f64 / fps) * 1000.0).round() as u64;
        let cleaned = text.replace('|', "\n").trim().to_string();
        if !cleaned.is_empty() {
            cues.push(SubtitleCue {
                start_ms,
                end_ms: end_ms.max(start_ms + 200),
                text: cleaned,
            });
        }
    }
    cues
}

fn parse_arrow_subs(input: &str) -> Vec<SubtitleCue> {
    let mut cues = Vec::new();
    for block in input.split("\n\n") {
        let lines: Vec<&str> = block.lines().collect();
        if lines.is_empty() || lines[0].starts_with("WEBVTT") {
            continue;
        }
        let Some(pos) = lines.iter().position(|l| l.contains("-->")) else {
            continue;
        };
        let parts: Vec<&str> = lines[pos].split("-->").collect();
        if parts.len() < 2 {
            continue;
        }
        let start = parse_timestamp_ms(parts[0].trim()).unwrap_or(0);
        let end_tok = parts[1].split_whitespace().next().unwrap_or("");
        let end = parse_timestamp_ms(end_tok).unwrap_or(start + 2000);
        let text = lines[pos + 1..].join("\n").trim().to_string();
        if !text.is_empty() {
            cues.push(SubtitleCue {
                start_ms: start,
                end_ms: end,
                text,
            });
        }
    }
    cues
}

fn parse_sbv(input: &str) -> Vec<SubtitleCue> {
    let mut cues = Vec::new();
    for block in input.split("\n\n") {
        let mut lines = block.lines();
        let Some(ts) = lines.next() else {
            continue;
        };
        let Some((s, e)) = ts.split_once(',') else {
            continue;
        };
        let (Some(start_ms), Some(end_ms)) = (parse_timestamp_ms(s), parse_timestamp_ms(e)) else {
            continue;
        };
        let text = lines.collect::<Vec<_>>().join("\n").trim().to_string();
        if !text.is_empty() {
            cues.push(SubtitleCue {
                start_ms,
                end_ms,
                text,
            });
        }
    }
    cues
}

fn parse_lrc(input: &str) -> Vec<SubtitleCue> {
    let mut raw: Vec<(u64, String)> = Vec::new();
    for line in input.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix('[')
            && let Some((ts, txt)) = rest.split_once(']')
            && let Some(ms) = parse_timestamp_ms(ts)
        {
            let text = txt.trim().to_string();
            if !text.is_empty() {
                raw.push((ms, text));
            }
        }
    }
    raw.sort_by_key(|(ms, _)| *ms);
    let mut cues = Vec::new();
    for i in 0..raw.len() {
        let start_ms = raw[i].0;
        let end_ms = raw
            .get(i + 1)
            .map(|(next, _)| (*next).max(start_ms + 500))
            .unwrap_or(start_ms + 3000);
        cues.push(SubtitleCue {
            start_ms,
            end_ms,
            text: raw[i].1.clone(),
        });
    }
    cues
}

fn parse_ass(input: &str) -> Vec<SubtitleCue> {
    let mut cues = Vec::new();
    for line in input.lines() {
        if let Some(rest) = line.strip_prefix("Dialogue:") {
            let fields: Vec<&str> = rest.splitn(10, ',').collect();
            if fields.len() == 10 {
                let start_ms = parse_timestamp_ms(fields[1].trim()).unwrap_or(0);
                let end_ms = parse_timestamp_ms(fields[2].trim()).unwrap_or(start_ms + 2000);
                let text = strip_ass_tags(&fields[9].replace("\\N", "\n").replace("\\n", "\n"));
                cues.push(SubtitleCue {
                    start_ms,
                    end_ms,
                    text: text.trim().to_string(),
                });
            }
        }
    }
    cues
}

fn strip_ass_tags(s: &str) -> String {
    let mut out = String::new();
    let mut in_brace = false;
    for c in s.chars() {
        match c {
            '{' => in_brace = true,
            '}' => in_brace = false,
            ch if !in_brace => out.push(ch),
            _ => {}
        }
    }
    out
}

pub fn transform_cues(cues: &mut [SubtitleCue], shift_ms: i64, fps_scale: f64) {
    let scale = if fps_scale.is_finite() && fps_scale > 0.0 {
        fps_scale
    } else {
        1.0
    };
    for cue in cues {
        let s = (cue.start_ms as f64 * scale).round() as i64 + shift_ms;
        let e = (cue.end_ms as f64 * scale).round() as i64 + shift_ms;
        cue.start_ms = s.max(0) as u64;
        cue.end_ms = e.max(cue.start_ms as i64) as u64;
    }
}

pub fn format_subtitles(cues: &[SubtitleCue], fmt: FileFormat) -> String {
    match fmt {
        FileFormat::Srt => cues
            .iter()
            .enumerate()
            .map(|(i, c)| {
                format!(
                    "{}\n{} --> {}\n{}\n",
                    i + 1,
                    fmt_ts_hms(c.start_ms, ','),
                    fmt_ts_hms(c.end_ms, ','),
                    c.text
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
        FileFormat::Vtt => {
            let mut out = String::from("WEBVTT\n\n");
            for c in cues {
                out.push_str(&format!(
                    "{} --> {}\n{}\n\n",
                    fmt_ts_hms(c.start_ms, '.'),
                    fmt_ts_hms(c.end_ms, '.'),
                    c.text
                ));
            }
            out
        }
        FileFormat::Sbv => cues
            .iter()
            .map(|c| {
                format!(
                    "{},{}\n{}\n",
                    fmt_ts_hms(c.start_ms, '.'),
                    fmt_ts_hms(c.end_ms, '.'),
                    c.text
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
        FileFormat::Lrc => cues
            .iter()
            .map(|c| {
                let mins = c.start_ms / 60_000;
                let secs = (c.start_ms % 60_000) / 1000;
                let cs = (c.start_ms % 1000) / 10;
                format!(
                    "[{mins:02}:{secs:02}.{cs:02}] {}\n",
                    c.text.replace('\n', " ")
                )
            })
            .collect(),
        FileFormat::Ass | FileFormat::Ssa => {
            let mut out = String::from(
                "[Script Info]\nScriptType: v4.00+\n\n[V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\nStyle: Default,Arial,20,&H00FFFFFF,&H000000FF,&H00000000,&H00000000,0,0,0,0,100,100,0,0,1,2,2,2,10,10,10,1\n\n[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n",
            );
            for c in cues {
                out.push_str(&format!(
                    "Dialogue: 0,{},{},Default,,0,0,0,,{}\n",
                    fmt_ts_ass(c.start_ms),
                    fmt_ts_ass(c.end_ms),
                    c.text.replace('\n', "\\N")
                ));
            }
            out
        }
        FileFormat::Ttml => {
            let mut out = String::from(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<tt xmlns=\"http://www.w3.org/ns/ttml\" xml:lang=\"en\">\n  <body>\n    <div>\n",
            );
            for c in cues {
                let body = c
                    .text
                    .replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
                    .replace('\n', "<br/>");
                out.push_str(&format!(
                    "      <p begin=\"{}\" end=\"{}\">{body}</p>\n",
                    fmt_ts_hms(c.start_ms, '.'),
                    fmt_ts_hms(c.end_ms, '.')
                ));
            }
            out.push_str("    </div>\n  </body>\n</tt>\n");
            out
        }
        FileFormat::Sub => {
            let fps = 25.0;
            cues.iter()
                .map(|c| {
                    let s = ((c.start_ms as f64 / 1000.0) * fps).round() as u64;
                    let e = ((c.end_ms as f64 / 1000.0) * fps).round() as u64;
                    format!("{{{s}}}{{{e}}}{}\n", c.text.replace('\n', "|"))
                })
                .collect()
        }
        FileFormat::Text => cues
            .iter()
            .map(|c| c.text.as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

fn parse_timestamp_ms(raw: &str) -> Option<u64> {
    let norm = raw.trim().replace(',', ".");
    let parts: Vec<&str> = norm.split(':').collect();
    match parts.len() {
        3 => {
            let h: u64 = parts[0].parse().ok()?;
            let m: u64 = parts[1].parse().ok()?;
            let s_f: f64 = parts[2].parse().ok()?;
            Some((h * 3600 + m * 60) * 1000 + (s_f * 1000.0).round() as u64)
        }
        2 => {
            let m: u64 = parts[0].parse().ok()?;
            let s_f: f64 = parts[1].parse().ok()?;
            Some(m * 60 * 1000 + (s_f * 1000.0).round() as u64)
        }
        _ => None,
    }
}

fn fmt_ts_hms(ms: u64, sep: char) -> String {
    let h = ms / 3_600_000;
    let m = (ms % 3_600_000) / 60_000;
    let s = (ms % 60_000) / 1000;
    let rem = ms % 1000;
    format!("{h:02}:{m:02}:{s:02}{sep}{rem:03}")
}

fn fmt_ts_ass(ms: u64) -> String {
    let h = ms / 3_600_000;
    let m = (ms % 3_600_000) / 60_000;
    let s = (ms % 60_000) / 1000;
    let cs = (ms % 1000) / 10;
    format!("{h}:{m:02}:{s:02}.{cs:02}")
}

fn write_delimited_row<W: Write>(
    writer: &mut W,
    row: &[String],
    delim: char,
) -> std::io::Result<()> {
    for (i, cell) in row.iter().enumerate() {
        if i > 0 {
            writer.write_all(delim.encode_utf8(&mut [0; 4]).as_bytes())?;
        }
        if cell.contains(delim) || cell.contains('"') || cell.contains('\n') || cell.contains('\r')
        {
            writer.write_all(b"\"")?;
            writer.write_all(cell.replace('"', "\"\"").as_bytes())?;
            writer.write_all(b"\"")?;
        } else {
            writer.write_all(cell.as_bytes())?;
        }
    }
    writer.write_all(b"\n")
}

fn stream_csv_records<R: BufRead, F: FnMut(Vec<String>) -> Result<()>>(
    src: &Path,
    reader: &mut R,
    delim: char,
    cancel: Option<&AtomicBool>,
    mut on_row: F,
) -> Result<()> {
    let mut row = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut had_content = false;
    let mut first_line = true;
    let mut line = String::new();
    let mut row_idx = 0usize;

    loop {
        if row_idx.is_multiple_of(256) && cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(AnyvertError::Cancelled);
        }
        line.clear();
        let n = reader
            .read_line(&mut line)
            .map_err(|e| AnyvertError::io(src, e))?;
        if n == 0 {
            break;
        }
        let chunk = if first_line {
            first_line = false;
            line.strip_prefix('\u{feff}').unwrap_or(&line)
        } else {
            &line
        };

        let mut chars = chunk.chars().peekable();
        while let Some(c) = chars.next() {
            if in_quotes {
                if c == '"' {
                    if chars.peek() == Some(&'"') {
                        field.push('"');
                        chars.next();
                    } else {
                        in_quotes = false;
                    }
                } else {
                    field.push(c);
                }
                had_content = true;
            } else if c == '"' && field.is_empty() {
                in_quotes = true;
                had_content = true;
            } else if c == delim {
                row.push(std::mem::take(&mut field));
                had_content = true;
            } else if c == '\r' || c == '\n' {
                if c == '\r' && chars.peek() == Some(&'\n') {
                    chars.next();
                }
                if had_content || !row.is_empty() || !field.is_empty() {
                    row.push(std::mem::take(&mut field));
                    on_row(std::mem::take(&mut row))?;
                    row_idx += 1;
                    had_content = false;
                }
            } else {
                field.push(c);
                had_content = true;
            }
        }
    }
    if had_content || !row.is_empty() || !field.is_empty() {
        row.push(field);
        on_row(row)?;
    }
    Ok(())
}

fn stream_delimited_transcode(
    src: &Path,
    dst: &Path,
    src_delim: char,
    dst_delim: char,
    cancel: Option<&AtomicBool>,
) -> Result<()> {
    let file = File::open(to_extended_length_path(src)).map_err(|e| AnyvertError::io(src, e))?;
    let mut reader = BufReader::with_capacity(128 * 1024, file);
    let out = File::create(dst).map_err(|e| AnyvertError::io(dst, e))?;
    let mut writer = BufWriter::with_capacity(128 * 1024, out);
    stream_csv_records(src, &mut reader, src_delim, cancel, |row| {
        write_delimited_row(&mut writer, &row, dst_delim).map_err(|e| AnyvertError::io(dst, e))
    })?;
    writer.flush().map_err(|e| AnyvertError::io(dst, e))
}

fn stream_delimited_to_jsonl(
    src: &Path,
    dst: &Path,
    src_delim: char,
    cancel: Option<&AtomicBool>,
) -> Result<()> {
    let file = File::open(to_extended_length_path(src)).map_err(|e| AnyvertError::io(src, e))?;
    let mut reader = BufReader::with_capacity(128 * 1024, file);
    let out = File::create(dst).map_err(|e| AnyvertError::io(dst, e))?;
    let mut writer = BufWriter::with_capacity(128 * 1024, out);
    let mut headers: Option<Vec<String>> = None;

    stream_csv_records(src, &mut reader, src_delim, cancel, |row| {
        if let Some(hdr) = &headers {
            let mut obj = Map::new();
            for (i, key) in hdr.iter().enumerate() {
                let val = row.get(i).cloned().unwrap_or_default();
                obj.insert(key.clone(), Value::String(val));
            }
            serde_json::to_writer(&mut writer, &Value::Object(obj))
                .map_err(|e| map_conv_err(src, e))?;
            writer
                .write_all(b"\n")
                .map_err(|e| AnyvertError::io(dst, e))?;
        } else {
            headers = Some(row);
        }
        Ok(())
    })?;
    writer.flush().map_err(|e| AnyvertError::io(dst, e))
}

fn stream_jsonl_to_delimited(
    src: &Path,
    dst: &Path,
    dst_delim: char,
    cancel: Option<&AtomicBool>,
) -> Result<()> {
    // Pass 1: discover header keys in order without keeping all parsed JSON values in memory.
    let mut headers: Vec<String> = Vec::new();
    let f1 = File::open(to_extended_length_path(src)).map_err(|e| AnyvertError::io(src, e))?;
    let r1 = BufReader::with_capacity(128 * 1024, f1);
    for (idx, line_res) in r1.lines().enumerate() {
        if idx.is_multiple_of(256) && cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(AnyvertError::Cancelled);
        }
        let raw = line_res.map_err(|e| AnyvertError::io(src, e))?;
        let trimmed = raw.strip_prefix('\u{feff}').unwrap_or(&raw).trim();
        if trimmed.is_empty() {
            continue;
        }
        let val: Value = serde_json::from_str(trimmed)
            .map_err(|e| map_conv_err(src, format!("line {}: {e}", idx + 1)))?;
        if let Some(obj) = val.as_object() {
            for k in obj.keys() {
                if !headers.contains(k) {
                    headers.push(k.clone());
                }
            }
        }
    }

    // Pass 2: stream delimited rows directly to disk.
    let out = File::create(dst).map_err(|e| AnyvertError::io(dst, e))?;
    let mut writer = BufWriter::with_capacity(128 * 1024, out);
    write_delimited_row(&mut writer, &headers, dst_delim).map_err(|e| AnyvertError::io(dst, e))?;

    let f2 = File::open(to_extended_length_path(src)).map_err(|e| AnyvertError::io(src, e))?;
    let r2 = BufReader::with_capacity(128 * 1024, f2);
    for (idx, line_res) in r2.lines().enumerate() {
        if idx.is_multiple_of(256) && cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(AnyvertError::Cancelled);
        }
        let raw = line_res.map_err(|e| AnyvertError::io(src, e))?;
        let trimmed = raw.strip_prefix('\u{feff}').unwrap_or(&raw).trim();
        if trimmed.is_empty() {
            continue;
        }
        let val: Value = serde_json::from_str(trimmed)
            .map_err(|e| map_conv_err(src, format!("line {}: {e}", idx + 1)))?;
        let obj = val.as_object();
        let row: Vec<String> = headers
            .iter()
            .map(|h| match obj.and_then(|m| m.get(h)) {
                Some(Value::String(s)) => s.clone(),
                Some(Value::Null) | None => String::new(),
                Some(other) => other.to_string(),
            })
            .collect();
        write_delimited_row(&mut writer, &row, dst_delim).map_err(|e| AnyvertError::io(dst, e))?;
    }
    writer.flush().map_err(|e| AnyvertError::io(dst, e))
}

fn stream_normalize_jsonl(src: &Path, dst: &Path, cancel: Option<&AtomicBool>) -> Result<()> {
    let file = File::open(to_extended_length_path(src)).map_err(|e| AnyvertError::io(src, e))?;
    let reader = BufReader::with_capacity(128 * 1024, file);
    let out = File::create(dst).map_err(|e| AnyvertError::io(dst, e))?;
    let mut writer = BufWriter::with_capacity(128 * 1024, out);
    for (idx, line_res) in reader.lines().enumerate() {
        if idx.is_multiple_of(256) && cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(AnyvertError::Cancelled);
        }
        let raw = line_res.map_err(|e| AnyvertError::io(src, e))?;
        let trimmed = raw.strip_prefix('\u{feff}').unwrap_or(&raw).trim();
        if trimmed.is_empty() {
            continue;
        }
        let val: Value = serde_json::from_str(trimmed)
            .map_err(|e| map_conv_err(src, format!("line {}: {e}", idx + 1)))?;
        serde_json::to_writer(&mut writer, &val).map_err(|e| map_conv_err(src, e))?;
        writer
            .write_all(b"\n")
            .map_err(|e| AnyvertError::io(dst, e))?;
    }
    writer.flush().map_err(|e| AnyvertError::io(dst, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_csv_rfc4180_json_jsonl_toml_yaml_xml_json5_and_ini() {
        let csv = "name,note\nAlice,\"hello\nworld\"\nBob,\"a \"\"b\"\"\"\n";
        let rows = parse_csv_rfc4180(csv, ',');
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1][1], "hello\nworld");
        assert_eq!(rows[2][1], "a \"b\"");

        // YAML round-trip
        let yaml = "name: AnyVert\nport: 8080\nenabled: true\ntags:\n  - rust\n  - offline\n";
        let v = parse_simple_yaml(yaml).unwrap();
        assert_eq!(v["name"], "AnyVert");
        assert_eq!(v["port"], 8080);
        let y_out = to_yaml(&v, 0);
        assert!(y_out.contains("name: AnyVert"));

        // JSON5
        let j5 = "{ // comment\n  foo: 'bar', num: 42, }";
        let parsed = parse_structured(Path::new("a.json5"), j5, FileFormat::Json5).unwrap();
        assert_eq!(parsed["foo"], "bar");
        assert_eq!(parsed["num"], 42);

        // XML round-trip
        let xml = r#"<book id="1"><title>Rust</title><author>Ada</author></book>"#;
        let xv = xml_to_json(xml).unwrap();
        assert_eq!(xv["book"]["title"], "Rust");
        let xback = json_to_xml(&xv, "root");
        assert!(xback.contains("<title>Rust</title>"));

        // INI
        let ini = "[app]\nname=AnyVert\n";
        let iv = parse_ini(ini);
        assert_eq!(iv["app"]["name"], "AnyVert");
        assert!(to_ini(&iv).contains("[app]"));

        // TOML <-> JSONL <-> CSV bug fix verification
        let toml_in = "name = \"Ada\"\nrole = \"eng\"\n";
        let tv = parse_structured(Path::new("a.toml"), toml_in, FileFormat::Toml).unwrap();
        assert!(
            serialize_structured(Path::new("a.toml"), &tv, FileFormat::Csv)
                .unwrap()
                .contains("Ada")
        );
        assert!(
            serialize_structured(Path::new("a.toml"), &tv, FileFormat::Jsonl)
                .unwrap()
                .contains("Ada")
        );
        assert!(
            serialize_structured(Path::new("a.toml"), &tv, FileFormat::Toml)
                .unwrap()
                .contains("Ada")
        );
    }

    #[test]
    fn converts_markdown_html_and_all_subtitle_formats() {
        let html = markdown_to_html("# Hello\n\n**World**");
        assert!(html.contains("<h1>Hello</h1>"));
        let md = html_to_markdown("<h1>Title</h1><p>Visit <a href=\"https://x.test\">Site</a></p>");
        assert!(md.contains("# Title"));
        assert!(md.contains("[Site](https://x.test)"));

        let srt = "1\n00:00:01,000 --> 00:00:03,500\nHello world\n";
        let mut cues = parse_subtitles(srt, FileFormat::Srt);
        assert_eq!(cues.len(), 1);
        for fmt in [
            FileFormat::Vtt,
            FileFormat::Sbv,
            FileFormat::Lrc,
            FileFormat::Ass,
            FileFormat::Ssa,
            FileFormat::Ttml,
            FileFormat::Sub,
            FileFormat::Srt,
        ] {
            let encoded = format_subtitles(&cues, fmt);
            let reparsed = parse_subtitles(&encoded, fmt);
            assert_eq!(reparsed.len(), 1, "failed subtitle round-trip for {fmt}");
            assert_eq!(reparsed[0].text, "Hello world");
        }
        transform_cues(&mut cues, 1000, 1.0);
        assert_eq!(cues[0].start_ms, 2000);
        assert_eq!(cues[0].end_ms, 4500);
    }

    #[test]
    fn transcodes_text_encodings() {
        let utf8 = "café".as_bytes();
        let win1252 = transcode_text_encoding(utf8, "utf-8", "windows-1252").unwrap();
        let back = transcode_text_encoding(&win1252, "windows-1252", "utf-8").unwrap();
        assert_eq!(back, utf8);
    }

    #[test]
    fn round_trips_msgpack_and_cbor_via_engine() {
        let dir = tempfile::tempdir().unwrap();
        let json_path = dir.path().join("data.json");
        let mp_path = dir.path().join("data.msgpack");
        let cbor_path = dir.path().join("data.cbor");
        let back_path = dir.path().join("back.json");
        fs::write(&json_path, r#"{"name":"AnyVert","phase":4}"#).unwrap();

        let eng = DataMarkupEngine::new();
        let mk = |src: &Path, sf: FileFormat, tf: FileFormat| anyvert_core::ConversionJob {
            file_id: 1,
            source_path: src.to_path_buf(),
            source_format: sf,
            target_format: tf,
            options: anyvert_core::ConversionOptions::default(),
            output_policy: anyvert_core::OutputPolicy::default(),
        };
        eng.execute_to_stage(
            &mk(&json_path, FileFormat::Json, FileFormat::MsgPack),
            &mp_path,
        )
        .unwrap();
        eng.execute_to_stage(
            &mk(&mp_path, FileFormat::MsgPack, FileFormat::Cbor),
            &cbor_path,
        )
        .unwrap();
        eng.execute_to_stage(
            &mk(&cbor_path, FileFormat::Cbor, FileFormat::Json),
            &back_path,
        )
        .unwrap();
        let v: Value = serde_json::from_str(&fs::read_to_string(&back_path).unwrap()).unwrap();
        assert_eq!(v["name"], "AnyVert");
        assert_eq!(v["phase"], 4);
    }

    #[test]
    fn streams_csv_tsv_and_jsonl_without_whole_file_load() {
        let dir = tempfile::tempdir().unwrap();
        let csv_path = dir.path().join("input.csv");
        let tsv_path = dir.path().join("out.tsv");
        let jsonl_path = dir.path().join("out.jsonl");
        let back_csv = dir.path().join("back.csv");
        fs::write(
            &csv_path,
            "\u{feff}id,note\n1,\"hello, world\"\n2,\"line1\nline2\"\n",
        )
        .unwrap();

        let eng = DataMarkupEngine::new();
        let mk = |src: &Path, sf: FileFormat, tf: FileFormat| anyvert_core::ConversionJob {
            file_id: 1,
            source_path: src.to_path_buf(),
            source_format: sf,
            target_format: tf,
            options: anyvert_core::ConversionOptions::default(),
            output_policy: anyvert_core::OutputPolicy::default(),
        };

        eng.execute_to_stage(&mk(&csv_path, FileFormat::Csv, FileFormat::Tsv), &tsv_path)
            .unwrap();
        eng.execute_to_stage(
            &mk(&tsv_path, FileFormat::Tsv, FileFormat::Jsonl),
            &jsonl_path,
        )
        .unwrap();
        eng.execute_to_stage(
            &mk(&jsonl_path, FileFormat::Jsonl, FileFormat::Csv),
            &back_csv,
        )
        .unwrap();

        let back = parse_csv_rfc4180(&fs::read_to_string(&back_csv).unwrap(), ',');
        assert_eq!(back.len(), 3);
        assert_eq!(back[1], vec!["1", "hello, world"]);
        assert_eq!(back[2], vec!["2", "line1\nline2"]);

        let canceled = AtomicBool::new(true);
        let err = eng
            .execute_to_stage_cancellable(
                &mk(&csv_path, FileFormat::Csv, FileFormat::Tsv),
                &dir.path().join("cancel.tsv"),
                &canceled,
            )
            .unwrap_err();
        assert!(matches!(err, AnyvertError::Cancelled));
    }
}
