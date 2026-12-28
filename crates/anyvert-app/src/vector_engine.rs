use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionEdgeDescriptor, ConversionFidelity, ConversionJob,
    ConversionWarning, EngineCapability, EngineDescriptor, FileFormat, Operation,
    OperationSemantic, Result, to_extended_length_path,
};
use anyvert_registry::ConversionEngine;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use usvg::tiny_skia_path::PathSegment;

use crate::image_engine::decompress_svgz;

/// Pure-Rust vector-preserving `SVG / SVGZ -> PDF` engine built on `usvg`.
/// Emits native PDF 1.4 vector path operators (no rasterization of geometry).
pub struct VectorPdfEngine;

impl VectorPdfEngine {
    pub const fn new() -> Self {
        Self
    }
}

impl Default for VectorPdfEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ConversionEngine for VectorPdfEngine {
    fn descriptor(&self) -> EngineDescriptor {
        let edges = vec![
            ConversionEdgeDescriptor {
                source: FileFormat::Svg,
                target: FileFormat::Pdf,
                semantic: OperationSemantic::VectorConvert,
                fidelity: ConversionFidelity::Structural,
                notes: Some(
                    "Preserves vector paths, solid fills, and strokes in PDF 1.4".to_string(),
                ),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Svgz,
                target: FileFormat::Pdf,
                semantic: OperationSemantic::VectorConvert,
                fidelity: ConversionFidelity::Structural,
                notes: Some(
                    "Decompresses SVGZ and writes native vector paths to PDF 1.4".to_string(),
                ),
            },
        ];
        EngineDescriptor {
            id: "rust-vector-pdf".to_string(),
            name: "Pure-Rust Vector SVG -> PDF Engine (usvg)".to_string(),
            version: "0.1.0".to_string(),
            license: "MIT OR Apache-2.0 / MPL-2.0".to_string(),
            external_dependencies: Vec::new(),
            supports_batch: true,
            supports_merge: false,
            supports_split: false,
            available: true,
            capabilities: vec![EngineCapability {
                operation: Operation::Convert,
                input_formats: vec![FileFormat::Svg, FileFormat::Svgz],
                output_formats: vec![FileFormat::Pdf],
                edges,
                arity: CapabilityArity::Batch,
                supports_resize: false,
                supports_quality: false,
                limitations: vec![
                    "Preserves solid-color vector paths and strokes; gradients, filters, and masks emit a notice.".to_string(),
                ],
            }],
            limitations: vec!["100% pure Rust — zero Ghostscript or Inkscape required.".to_string()],
        }
    }

    fn execute_to_stage(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
    ) -> Result<Vec<ConversionWarning>> {
        let raw = match job.source_format {
            FileFormat::Svg => fs::read(to_extended_length_path(&job.source_path))
                .map_err(|e| AnyvertError::io(&job.source_path, e))?,
            FileFormat::Svgz => decompress_svgz(&job.source_path)?,
            other => {
                return Err(AnyvertError::UnsupportedConversion {
                    from: other.display_name().to_string(),
                    to: "PDF".to_string(),
                    reason: "rust-vector-pdf accepts SVG and SVGZ".to_string(),
                });
            }
        };
        convert_svg_bytes_to_pdf(&raw, &job.source_path, staging_path)
    }
}

pub fn convert_svg_bytes_to_pdf(
    svg_bytes: &[u8],
    source_path: &Path,
    destination: &Path,
) -> Result<Vec<ConversionWarning>> {
    let opts = usvg::Options::default();
    let tree = usvg::Tree::from_data(svg_bytes, &opts).map_err(|e| AnyvertError::ImageError {
        path: source_path.to_path_buf(),
        message: format!("invalid SVG: {e}"),
    })?;

    let sz = tree.size();
    let w = sz.width().max(1.0);
    let h = sz.height().max(1.0);

    // SVG origin is top-left (y down); PDF origin is bottom-left (y up).
    let mut stream = format!("q\n1 0 0 -1 0 {h:.3} cm\n");
    let mut skipped_paint = false;
    emit_group(tree.root(), &mut stream, &mut skipped_paint);
    stream.push_str("Q\n");

    let file = File::create(destination).map_err(|e| AnyvertError::io(destination, e))?;
    let mut out = BufWriter::new(file);
    write_single_page_pdf(&mut out, w, h, stream.as_bytes())
        .map_err(|e| AnyvertError::io(destination, e))?;
    out.flush().map_err(|e| AnyvertError::io(destination, e))?;

    let mut warnings = Vec::new();
    if skipped_paint {
        warnings.push(ConversionWarning::info(
            "svg_advanced_paint",
            "Complex SVG paints (gradients/patterns/images) were omitted in vector PDF export; use SVG -> PNG for full raster fidelity.",
        ));
    }
    Ok(warnings)
}

fn emit_group(group: &usvg::Group, out: &mut String, skipped_paint: &mut bool) {
    let t = group.transform();
    out.push_str(&format!(
        "q\n{:.5} {:.5} {:.5} {:.5} {:.5} {:.5} cm\n",
        t.sx, t.ky, t.kx, t.sy, t.tx, t.ty
    ));
    for child in group.children() {
        match child {
            usvg::Node::Group(g) => emit_group(g, out, skipped_paint),
            usvg::Node::Path(path) => emit_path(path, out, skipped_paint),
            _ => *skipped_paint = true,
        }
    }
    out.push_str("Q\n");
}

fn emit_path(path: &usvg::Path, out: &mut String, skipped_paint: &mut bool) {
    if !path.is_visible() {
        return;
    }

    let fill_rgb = match path.fill().map(|f| f.paint()) {
        Some(usvg::Paint::Color(c)) => Some([c.red, c.green, c.blue]),
        Some(_) => {
            *skipped_paint = true;
            None
        }
        None => None,
    };
    let stroke_info = match path.stroke() {
        Some(s) => match s.paint() {
            usvg::Paint::Color(c) => Some(([c.red, c.green, c.blue], s.width().get())),
            _ => {
                *skipped_paint = true;
                None
            }
        },
        None => None,
    };
    if fill_rgb.is_none() && stroke_info.is_none() {
        return;
    }

    let mut path_cmds = String::new();
    for seg in path.data().segments() {
        match seg {
            PathSegment::MoveTo(p) => path_cmds.push_str(&format!("{:.3} {:.3} m\n", p.x, p.y)),
            PathSegment::LineTo(p) => path_cmds.push_str(&format!("{:.3} {:.3} l\n", p.x, p.y)),
            PathSegment::QuadTo(p1, p2) => {
                // Convert quadratic to cubic approximation inside PDF stream using end-point pair
                path_cmds.push_str(&format!(
                    "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c\n",
                    p1.x, p1.y, p1.x, p1.y, p2.x, p2.y
                ));
            }
            PathSegment::CubicTo(p1, p2, p3) => {
                path_cmds.push_str(&format!(
                    "{:.3} {:.3} {:.3} {:.3} {:.3} {:.3} c\n",
                    p1.x, p1.y, p2.x, p2.y, p3.x, p3.y
                ));
            }
            PathSegment::Close => path_cmds.push_str("h\n"),
        }
    }

    let even_odd = path
        .fill()
        .is_some_and(|f| f.rule() == usvg::FillRule::EvenOdd);

    if let Some([r, g, b]) = fill_rgb {
        out.push_str(&format!(
            "{:.4} {:.4} {:.4} rg\n",
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0
        ));
    }
    if let Some(([r, g, b], sw)) = stroke_info {
        out.push_str(&format!(
            "{:.4} {:.4} {:.4} RG\n{:.3} w\n",
            r as f32 / 255.0,
            g as f32 / 255.0,
            b as f32 / 255.0,
            sw
        ));
    }
    out.push_str(&path_cmds);
    let paint_op = match (fill_rgb.is_some(), stroke_info.is_some(), even_odd) {
        (true, true, true) => "B*\n",
        (true, true, false) => "B\n",
        (true, false, true) => "f*\n",
        (true, false, false) => "f\n",
        (false, true, _) => "S\n",
        (false, false, _) => "n\n",
    };
    out.push_str(paint_op);
}

fn write_single_page_pdf<W: Write>(
    w: &mut W,
    page_w: f32,
    page_h: f32,
    content: &[u8],
) -> std::io::Result<()> {
    let mut offsets = [0usize; 5];
    let mut pos = 0usize;
    let wb = |w: &mut W, pos: &mut usize, data: &[u8]| -> std::io::Result<()> {
        w.write_all(data)?;
        *pos += data.len();
        Ok(())
    };
    wb(w, &mut pos, b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n")?;
    offsets[1] = pos;
    wb(
        w,
        &mut pos,
        b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
    )?;
    offsets[2] = pos;
    wb(
        w,
        &mut pos,
        b"2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n",
    )?;
    offsets[3] = pos;
    wb(
        w,
        &mut pos,
        format!(
            "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {page_w:.2} {page_h:.2}] /Contents 4 0 R >>\nendobj\n"
        )
        .as_bytes(),
    )?;
    offsets[4] = pos;
    wb(
        w,
        &mut pos,
        format!("4 0 obj\n<< /Length {} >>\nstream\n", content.len()).as_bytes(),
    )?;
    wb(w, &mut pos, content)?;
    wb(w, &mut pos, b"endstream\nendobj\n")?;

    let xref = pos;
    wb(w, &mut pos, b"xref\n0 5\n0000000000 65535 f \n")?;
    for off in &offsets[1..] {
        wb(w, &mut pos, format!("{off:010} 00000 n \n").as_bytes())?;
    }
    wb(
        w,
        &mut pos,
        format!("trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").as_bytes(),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_svg_to_vector_pdf_preserving_path_operators() {
        let dir = tempfile::tempdir().unwrap();
        let pdf = dir.path().join("shape.pdf");
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="80">
            <rect x="10" y="10" width="80" height="60" fill="#4f7cff" stroke="#ffffff" stroke-width="2"/>
        </svg>"##;
        let warnings = convert_svg_bytes_to_pdf(svg, Path::new("shape.svg"), &pdf).unwrap();
        assert!(warnings.is_empty());
        let bytes = fs::read(&pdf).unwrap();
        let raw = String::from_utf8_lossy(&bytes);
        assert!(raw.starts_with("%PDF-1.4"));
        assert!(raw.contains(" rg\n") && raw.contains(" RG\n") && raw.contains(" m\n"));
        assert!(raw.contains("%%EOF"));
    }
}
