use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionEdgeDescriptor, ConversionFidelity, ConversionJob,
    ConversionWarning, EngineCapability, EngineDescriptor, FileFormat, Operation,
    OperationSemantic, Result, to_extended_length_path,
};
use anyvert_registry::ConversionEngine;
use pulldown_cmark::{Options as MdOptions, Parser, html};
use roxmltree::Document as XmlDoc;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpubInfo {
    pub title: Option<String>,
    pub creator: Option<String>,
    pub language: Option<String>,
    pub identifier: Option<String>,
    pub chapter_count: usize,
    pub has_drm: bool,
}

/// Pure-Rust e-book & legacy document engine:
/// - `FB2 -> TXT / HTML / Markdown / EPUB`
/// - `Markdown / TXT / HTML -> EPUB 3`
/// - `RTF -> TXT` (pure-Rust control-word decoder)
/// - `inspect_epub` (OPF metadata + spine + DRM detection; never bypasses DRM)
pub struct EbookDocumentEngine;

impl EbookDocumentEngine {
    pub const fn new() -> Self {
        Self
    }
}

impl Default for EbookDocumentEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ConversionEngine for EbookDocumentEngine {
    fn descriptor(&self) -> EngineDescriptor {
        let edges = vec![
            ConversionEdgeDescriptor {
                source: FileFormat::Fb2,
                target: FileFormat::Text,
                semantic: OperationSemantic::TextExtract,
                fidelity: ConversionFidelity::ExtractOnly,
                notes: Some("Extracts FictionBook paragraphs".to_string()),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Fb2,
                target: FileFormat::Markdown,
                semantic: OperationSemantic::StructuralConvert,
                fidelity: ConversionFidelity::Structural,
                notes: Some("Preserves title, sections, and paragraphs".to_string()),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Fb2,
                target: FileFormat::Html,
                semantic: OperationSemantic::StructuralConvert,
                fidelity: ConversionFidelity::Structural,
                notes: None,
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Fb2,
                target: FileFormat::Epub,
                semantic: OperationSemantic::StructuralConvert,
                fidelity: ConversionFidelity::Structural,
                notes: Some("Packages non-DRM FB2 content as EPUB 3".to_string()),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Markdown,
                target: FileFormat::Epub,
                semantic: OperationSemantic::StructuralConvert,
                fidelity: ConversionFidelity::Structural,
                notes: Some("Builds valid EPUB 3 container (nav + OPF + XHTML)".to_string()),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Text,
                target: FileFormat::Epub,
                semantic: OperationSemantic::StructuralConvert,
                fidelity: ConversionFidelity::Structural,
                notes: None,
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Html,
                target: FileFormat::Epub,
                semantic: OperationSemantic::StructuralConvert,
                fidelity: ConversionFidelity::Structural,
                notes: None,
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Rtf,
                target: FileFormat::Text,
                semantic: OperationSemantic::TextExtract,
                fidelity: ConversionFidelity::ExtractOnly,
                notes: Some("Best-effort RTF control-word/hex/Unicode text extraction".to_string()),
            },
        ];

        EngineDescriptor {
            id: "rust-ebook-doc".to_string(),
            name: "Pure-Rust E-book & RTF Engine (EPUB 3 + FB2 + RTF)".to_string(),
            version: "0.1.0".to_string(),
            license: "MIT OR Apache-2.0".to_string(),
            external_dependencies: Vec::new(),
            supports_batch: true,
            supports_merge: false,
            supports_split: false,
            available: true,
            capabilities: vec![EngineCapability {
                operation: Operation::Convert,
                input_formats: vec![
                    FileFormat::Fb2,
                    FileFormat::Markdown,
                    FileFormat::Text,
                    FileFormat::Html,
                    FileFormat::Rtf,
                ],
                output_formats: vec![
                    FileFormat::Epub,
                    FileFormat::Html,
                    FileFormat::Markdown,
                    FileFormat::Text,
                ],
                edges,
                arity: CapabilityArity::Batch,
                supports_resize: false,
                supports_quality: false,
                limitations: vec![
                    "Respects DRM — encrypted EPUBs are flagged and never bypassed.".to_string(),
                ],
            }],
            limitations: vec!["100% pure Rust — zero Calibre or Pandoc required.".to_string()],
        }
    }

    fn execute_to_stage(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
    ) -> Result<Vec<ConversionWarning>> {
        let src = &job.source_path;
        let title = src
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Document".to_string());

        match (job.source_format, job.target_format) {
            (FileFormat::Fb2, target) => {
                let xml = fs::read_to_string(to_extended_length_path(src))
                    .map_err(|e| AnyvertError::io(src, e))?;
                let (fb_title, fb_author, body_paras) = parse_fb2(src, &xml)?;
                let book_title = fb_title.unwrap_or(title);
                match target {
                    FileFormat::Text => {
                        fs::write(staging_path, body_paras.join("\n\n"))
                            .map_err(|e| AnyvertError::io(staging_path, e))?;
                    }
                    FileFormat::Markdown => {
                        let md = format!("# {book_title}\n\n{}", body_paras.join("\n\n"));
                        fs::write(staging_path, md)
                            .map_err(|e| AnyvertError::io(staging_path, e))?;
                    }
                    FileFormat::Html => {
                        let body_html = paras_to_html(&body_paras);
                        let doc = format!(
                            "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>{}</title></head><body><h1>{}</h1>{body_html}</body></html>",
                            escape_xml(&book_title),
                            escape_xml(&book_title)
                        );
                        fs::write(staging_path, doc)
                            .map_err(|e| AnyvertError::io(staging_path, e))?;
                    }
                    FileFormat::Epub => {
                        let body_html = format!(
                            "<h1>{}</h1>{}",
                            escape_xml(&book_title),
                            paras_to_html(&body_paras)
                        );
                        write_epub3(&book_title, fb_author.as_deref(), &body_html, staging_path)?;
                    }
                    other => {
                        return Err(AnyvertError::UnsupportedConversion {
                            from: "FB2".to_string(),
                            to: other.display_name().to_string(),
                            reason: "unsupported FB2 output format".to_string(),
                        });
                    }
                }
            }
            (FileFormat::Markdown, FileFormat::Epub) => {
                let md = fs::read_to_string(to_extended_length_path(src))
                    .map_err(|e| AnyvertError::io(src, e))?;
                let mut opts = MdOptions::empty();
                opts.insert(MdOptions::ENABLE_TABLES);
                opts.insert(MdOptions::ENABLE_STRIKETHROUGH);
                let mut body = String::new();
                html::push_html(&mut body, Parser::new_ext(&md, opts));
                write_epub3(&title, None, &body, staging_path)?;
            }
            (FileFormat::Text, FileFormat::Epub) => {
                let txt = fs::read_to_string(to_extended_length_path(src))
                    .map_err(|e| AnyvertError::io(src, e))?;
                let paras: Vec<String> = txt
                    .split("\n\n")
                    .map(|p| p.trim().to_string())
                    .filter(|p| !p.is_empty())
                    .collect();
                write_epub3(&title, None, &paras_to_html(&paras), staging_path)?;
            }
            (FileFormat::Html, FileFormat::Epub) => {
                let raw = fs::read_to_string(to_extended_length_path(src))
                    .map_err(|e| AnyvertError::io(src, e))?;
                let body = extract_html_body(&raw);
                write_epub3(&title, None, &body, staging_path)?;
            }
            (FileFormat::Rtf, FileFormat::Text) => {
                let raw =
                    fs::read(to_extended_length_path(src)).map_err(|e| AnyvertError::io(src, e))?;
                let text = rtf_to_text(&raw);
                fs::write(staging_path, text).map_err(|e| AnyvertError::io(staging_path, e))?;
            }
            (from, to) => {
                return Err(AnyvertError::UnsupportedConversion {
                    from: from.display_name().to_string(),
                    to: to.display_name().to_string(),
                    reason: "pair not supported by rust-ebook-doc".to_string(),
                });
            }
        }
        Ok(Vec::new())
    }
}

/// Inspects EPUB container metadata, chapter count, and DRM presence.
pub fn inspect_epub(path: &Path) -> Result<EpubInfo> {
    let file = File::open(to_extended_length_path(path)).map_err(|e| AnyvertError::io(path, e))?;
    let mut zip = ZipArchive::new(file).map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: format!("invalid EPUB archive: {e}"),
    })?;

    let has_drm = zip.by_name("META-INF/encryption.xml").is_ok();
    let mut opf_path: Option<String> = None;
    if let Ok(mut entry) = zip.by_name("META-INF/container.xml") {
        let mut xml = String::new();
        if entry.read_to_string(&mut xml).is_ok()
            && let Ok(doc) = XmlDoc::parse(&xml)
        {
            opf_path = doc
                .descendants()
                .find(|n| n.has_tag_name("rootfile"))
                .and_then(|n| n.attribute("full-path"))
                .map(str::to_string);
        }
    }

    let mut title = None;
    let mut creator = None;
    let mut language = None;
    let mut identifier = None;
    let mut chapter_count = 0usize;

    if let Some(opf) = opf_path
        && let Ok(mut entry) = zip.by_name(&opf)
    {
        let mut xml = String::new();
        if entry.read_to_string(&mut xml).is_ok()
            && let Ok(doc) = XmlDoc::parse(&xml)
        {
            for node in doc.descendants() {
                match node.tag_name().name() {
                    "title" if title.is_none() => title = node.text().map(|s| s.trim().to_string()),
                    "creator" if creator.is_none() => {
                        creator = node.text().map(|s| s.trim().to_string())
                    }
                    "language" if language.is_none() => {
                        language = node.text().map(|s| s.trim().to_string())
                    }
                    "identifier" if identifier.is_none() => {
                        identifier = node.text().map(|s| s.trim().to_string())
                    }
                    "itemref" => chapter_count += 1,
                    _ => {}
                }
            }
        }
    }

    Ok(EpubInfo {
        title,
        creator,
        language,
        identifier,
        chapter_count,
        has_drm,
    })
}

fn parse_fb2(src: &Path, xml: &str) -> Result<(Option<String>, Option<String>, Vec<String>)> {
    let xml = xml.strip_prefix('\u{feff}').unwrap_or(xml);
    let doc = XmlDoc::parse(xml).map_err(|e| AnyvertError::ImageError {
        path: src.to_path_buf(),
        message: format!("invalid FB2 XML: {e}"),
    })?;
    let title = doc
        .descendants()
        .find(|n| n.has_tag_name("book-title"))
        .and_then(|n| n.text())
        .map(|s| s.trim().to_string());
    let author = doc
        .descendants()
        .find(|n| n.has_tag_name("author"))
        .map(|a| {
            let first = a
                .descendants()
                .find(|n| n.has_tag_name("first-name"))
                .and_then(|n| n.text())
                .unwrap_or("");
            let last = a
                .descendants()
                .find(|n| n.has_tag_name("last-name"))
                .and_then(|n| n.text())
                .unwrap_or("");
            format!("{first} {last}").trim().to_string()
        });
    let mut paras = Vec::new();
    for body in doc.descendants().filter(|n| n.has_tag_name("body")) {
        for p in body.descendants().filter(|n| n.has_tag_name("p")) {
            let text: String = p
                .descendants()
                .filter(|d| d.is_text())
                .filter_map(|d| d.text())
                .collect();
            let trimmed = text.trim();
            if !trimmed.is_empty() {
                paras.push(trimmed.to_string());
            }
        }
    }
    Ok((title, author.filter(|s| !s.is_empty()), paras))
}

fn write_epub3(title: &str, author: Option<&str>, body_xhtml: &str, dest: &Path) -> Result<()> {
    let file = File::create(dest).map_err(|e| AnyvertError::io(dest, e))?;
    let mut zip = ZipWriter::new(file);
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let map_err = |e: zip::result::ZipError| AnyvertError::ImageError {
        path: dest.to_path_buf(),
        message: format!("EPUB write error: {e}"),
    };
    let io_err = |e: std::io::Error| AnyvertError::io(dest, e);

    // EPUB spec requires `mimetype` first and uncompressed.
    zip.start_file("mimetype", stored).map_err(map_err)?;
    zip.write_all(b"application/epub+zip").map_err(io_err)?;

    zip.start_file("META-INF/container.xml", deflated)
        .map_err(map_err)?;
    zip.write_all(
        br#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
    )
    .map_err(io_err)?;

    let safe_title = escape_xml(title);
    let creator_tag = author
        .map(|a| format!("\n    <dc:creator>{}</dc:creator>", escape_xml(a)))
        .unwrap_or_default();
    let opf = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="uid">urn:uuid:anyvert-epub-export</dc:identifier>
    <dc:title>{safe_title}</dc:title>{creator_tag}
    <dc:language>en</dc:language>
    <meta property="dcterms:modified">2026-01-01T00:00:00Z</meta>
  </metadata>
  <manifest>
    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
    <item id="ch1" href="chapter1.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine>
    <itemref idref="ch1"/>
  </spine>
</package>"#
    );
    zip.start_file("OEBPS/content.opf", deflated)
        .map_err(map_err)?;
    zip.write_all(opf.as_bytes()).map_err(io_err)?;

    let nav = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<head><meta charset="utf-8"/><title>{safe_title}</title></head>
<body><nav epub:type="toc"><ol><li><a href="chapter1.xhtml">{safe_title}</a></li></ol></nav></body>
</html>"#
    );
    zip.start_file("OEBPS/nav.xhtml", deflated)
        .map_err(map_err)?;
    zip.write_all(nav.as_bytes()).map_err(io_err)?;

    let chapter = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml">
<head><meta charset="utf-8"/><title>{safe_title}</title></head>
<body>
{body_xhtml}
</body>
</html>"#
    );
    zip.start_file("OEBPS/chapter1.xhtml", deflated)
        .map_err(map_err)?;
    zip.write_all(chapter.as_bytes()).map_err(io_err)?;

    zip.finish().map_err(map_err)?;
    Ok(())
}

/// Pure-Rust RTF -> plain text extractor handling control words, hex escapes (`\'xx`),
/// Unicode escapes (`\uN`), and skipping metadata/font/color groups.
pub fn rtf_to_text(raw: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0usize;
    let mut depth = 0usize;
    let mut skip_depth: Option<usize> = None;

    while i < raw.len() {
        let b = raw[i];
        match b {
            b'{' => {
                depth += 1;
                i += 1;
            }
            b'}' => {
                if skip_depth == Some(depth) {
                    skip_depth = None;
                }
                depth = depth.saturating_sub(1);
                i += 1;
            }
            b'\\' => {
                i += 1;
                if i >= raw.len() {
                    break;
                }
                let next = raw[i];
                match next {
                    b'\\' | b'{' | b'}' => {
                        if skip_depth.is_none() {
                            out.push(next as char);
                        }
                        i += 1;
                    }
                    b'\'' if i + 2 < raw.len() => {
                        if skip_depth.is_none()
                            && let Ok(hex) = std::str::from_utf8(&raw[i + 1..i + 3])
                            && let Ok(byte) = u8::from_str_radix(hex, 16)
                        {
                            let buf = [byte];
                            let (cow, _, _) = encoding_rs::WINDOWS_1252.decode(&buf);
                            out.push_str(&cow);
                        }
                        i += 3;
                    }
                    b'*' => {
                        if skip_depth.is_none() {
                            skip_depth = Some(depth);
                        }
                        i += 1;
                    }
                    b'\r' | b'\n' => {
                        if skip_depth.is_none() {
                            out.push('\n');
                        }
                        i += 1;
                    }
                    c if c.is_ascii_alphabetic() => {
                        let start = i;
                        while i < raw.len() && raw[i].is_ascii_alphabetic() {
                            i += 1;
                        }
                        let word = std::str::from_utf8(&raw[start..i]).unwrap_or("");
                        let num_start = i;
                        if i < raw.len() && raw[i] == b'-' {
                            i += 1;
                        }
                        while i < raw.len() && raw[i].is_ascii_digit() {
                            i += 1;
                        }
                        let num_str = std::str::from_utf8(&raw[num_start..i]).unwrap_or("");
                        if i < raw.len() && raw[i] == b' ' {
                            i += 1;
                        }
                        match word {
                            "fonttbl" | "colortbl" | "stylesheet" | "info" | "pict" | "header"
                            | "footer" => {
                                if skip_depth.is_none() {
                                    skip_depth = Some(depth);
                                }
                            }
                            "par" | "line" if skip_depth.is_none() => out.push('\n'),
                            "tab" if skip_depth.is_none() => out.push('\t'),
                            "u" if skip_depth.is_none() => {
                                if let Ok(code) = num_str.parse::<i32>() {
                                    let u = if code < 0 { code + 65536 } else { code } as u32;
                                    if let Some(ch) = char::from_u32(u) {
                                        out.push(ch);
                                    }
                                    // Skip ANSI fallback char after \uN (usually '?')
                                    if i < raw.len() && !matches!(raw[i], b'\\' | b'{' | b'}') {
                                        i += 1;
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => i += 1,
                }
            }
            b'\r' | b'\n' => i += 1,
            ch => {
                if skip_depth.is_none() {
                    out.push(ch as char);
                }
                i += 1;
            }
        }
    }
    out.trim().to_string()
}

fn paras_to_html(paras: &[String]) -> String {
    paras
        .iter()
        .map(|p| format!("<p>{}</p>\n", escape_xml(p)))
        .collect()
}

fn extract_html_body(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    if let Some(start) = lower.find("<body")
        && let Some(gt) = lower[start..].find('>')
    {
        let content_start = start + gt + 1;
        if let Some(end) = lower[content_start..].find("</body>") {
            return html[content_start..content_start + end].to_string();
        }
        return html[content_start..].to_string();
    }
    html.to_string()
}

fn escape_xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_inspects_epub3_from_fb2_and_extracts_rtf() {
        let dir = tempfile::tempdir().unwrap();
        let epub = dir.path().join("book.epub");
        write_epub3("AnyVert Guide", Some("Ada"), "<p>Chapter one.</p>", &epub).unwrap();
        let info = inspect_epub(&epub).unwrap();
        assert_eq!(info.title.as_deref(), Some("AnyVert Guide"));
        assert_eq!(info.creator.as_deref(), Some("Ada"));
        assert_eq!(info.chapter_count, 1);
        assert!(!info.has_drm);

        let fb2 = r#"<?xml version="1.0"?><FictionBook><description><title-info><book-title>Demo</book-title><author><first-name>Alan</first-name><last-name>Turing</last-name></author></title-info></description><body><section><p>Hello FB2.</p></section></body></FictionBook>"#;
        let (t, a, ps) = parse_fb2(Path::new("d.fb2"), fb2).unwrap();
        assert_eq!(t.as_deref(), Some("Demo"));
        assert_eq!(a.as_deref(), Some("Alan Turing"));
        assert_eq!(ps, vec!["Hello FB2."]);

        let rtf = br"{\rtf1\ansi{\fonttbl{\f0 Arial;}}Hello \u8212? World!\par Line two.}";
        assert_eq!(rtf_to_text(rtf), "Hello — World!\nLine two.");
    }
}
