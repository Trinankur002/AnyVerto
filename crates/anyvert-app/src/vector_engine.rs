use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionEdgeDescriptor, ConversionFidelity, ConversionJob,
    ConversionWarning, DEFAULT_MAX_MEMORY_FILE_BYTES, EngineCapability, EngineDescriptor,
    FileFormat, Operation, OperationSemantic, Result, read_file_bounded, read_to_string_bounded,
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
            ConversionEdgeDescriptor {
                source: FileFormat::Dxf,
                target: FileFormat::Svg,
                semantic: OperationSemantic::VectorConvert,
                fidelity: ConversionFidelity::WithLimitations,
                notes: Some(
                    "Converts 2D DXF subset (LINE/LWPOLYLINE/CIRCLE/ARC) to SVG".to_string(),
                ),
            },
            ConversionEdgeDescriptor {
                source: FileFormat::Dxf,
                target: FileFormat::Pdf,
                semantic: OperationSemantic::VectorConvert,
                fidelity: ConversionFidelity::WithLimitations,
                notes: Some(
                    "Converts 2D DXF subset to SVG then native PDF 1.4 vector paths".to_string(),
                ),
            },
        ];
        EngineDescriptor {
            id: "rust-vector-pdf".to_string(),
            name: "Pure-Rust Vector SVG / DXF -> PDF Engine (usvg)".to_string(),
            version: "0.2.0".to_string(),
            license: "MIT OR Apache-2.0 / MPL-2.0".to_string(),
            external_dependencies: Vec::new(),
            supports_batch: true,
            supports_merge: false,
            supports_split: false,
            available: true,
            capabilities: vec![EngineCapability {
                operation: Operation::Convert,
                input_formats: vec![FileFormat::Svg, FileFormat::Svgz, FileFormat::Dxf],
                output_formats: vec![FileFormat::Pdf, FileFormat::Svg],
                edges,
                arity: CapabilityArity::Batch,
                supports_resize: false,
                supports_quality: false,
                limitations: vec![
                    "Preserves solid-color vector paths and strokes; gradients, filters, and masks emit a notice.".to_string(),
                    "DXF reader supports ASCII 2D LINE, LWPOLYLINE, CIRCLE, and ARC entities only.".to_string(),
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
        match (job.source_format, job.target_format) {
            (FileFormat::Dxf, FileFormat::Svg) => {
                let text = read_to_string_bounded(
                    &job.source_path,
                    DEFAULT_MAX_MEMORY_FILE_BYTES,
                    "DXF drawing",
                )?;
                let (svg, warns) = dxf_to_svg(&text, &job.source_path)?;
                fs::write(staging_path, svg).map_err(|e| AnyvertError::io(staging_path, e))?;
                Ok(warns)
            }
            (FileFormat::Dxf, FileFormat::Pdf) => {
                let text = read_to_string_bounded(
                    &job.source_path,
                    DEFAULT_MAX_MEMORY_FILE_BYTES,
                    "DXF drawing",
                )?;
                let (svg, mut warns) = dxf_to_svg(&text, &job.source_path)?;
                let pdf_warns =
                    convert_svg_bytes_to_pdf(svg.as_bytes(), &job.source_path, staging_path)?;
                warns.extend(pdf_warns);
                Ok(warns)
            }
            (FileFormat::Svg, FileFormat::Pdf) => {
                let raw = read_file_bounded(
                    &job.source_path,
                    DEFAULT_MAX_MEMORY_FILE_BYTES,
                    "SVG vector",
                )?;
                convert_svg_bytes_to_pdf(&raw, &job.source_path, staging_path)
            }
            (FileFormat::Svgz, FileFormat::Pdf) => {
                let raw = decompress_svgz(&job.source_path)?;
                convert_svg_bytes_to_pdf(&raw, &job.source_path, staging_path)
            }
            (from, to) => Err(AnyvertError::UnsupportedConversion {
                from: from.display_name().to_string(),
                to: to.display_name().to_string(),
                reason: "pair not supported by rust-vector-pdf".to_string(),
            }),
        }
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

/// Converts a 2D ASCII DXF subset (`LINE`, `LWPOLYLINE`, `CIRCLE`, `ARC`) into SVG markup.
pub fn dxf_to_svg(dxf: &str, path: &Path) -> Result<(String, Vec<ConversionWarning>)> {
    let text = dxf.strip_prefix('\u{feff}').unwrap_or(dxf);
    let mut lines = text.lines();
    let mut pairs: Vec<(i32, String)> = Vec::new();
    while let (Some(code_s), Some(val_s)) = (lines.next(), lines.next()) {
        if let Ok(code) = code_s.trim().parse::<i32>() {
            pairs.push((code, val_s.trim().to_string()));
        }
    }

    let mut elements = Vec::new();
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut track_pt = |x: f64, y: f64| {
        if x.is_finite() && y.is_finite() {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    };

    let mut i = 0usize;
    let mut in_entities = false;
    while i < pairs.len() {
        let (code, ref val) = pairs[i];
        if code == 2 && val == "ENTITIES" {
            in_entities = true;
            i += 1;
            continue;
        }
        if code == 0 && val == "ENDSEC" && in_entities {
            break;
        }
        if !in_entities || code != 0 {
            i += 1;
            continue;
        }
        let kind = val.as_str();
        i += 1;
        let start = i;
        while i < pairs.len() && pairs[i].0 != 0 {
            i += 1;
        }
        let slice = &pairs[start..i];
        let get_f = |c: i32| -> Option<f64> {
            slice
                .iter()
                .find(|(k, _)| *k == c)
                .and_then(|(_, v)| v.parse::<f64>().ok())
        };

        match kind {
            "LINE" => {
                if let (Some(x1), Some(y1), Some(x2), Some(y2)) =
                    (get_f(10), get_f(20), get_f(11), get_f(21))
                {
                    track_pt(x1, y1);
                    track_pt(x2, y2);
                    elements.push(format!(
                        "  <line x1=\"{x1:.4}\" y1=\"{y1:.4}\" x2=\"{x2:.4}\" y2=\"{y2:.4}\" stroke=\"#111827\" stroke-width=\"1\" fill=\"none\"/>"
                    ));
                }
            }
            "LWPOLYLINE" => {
                let mut pts: Vec<(f64, f64)> = Vec::new();
                let mut cur_x: Option<f64> = None;
                let mut closed = false;
                for (k, v) in slice {
                    match *k {
                        10 => cur_x = v.parse().ok(),
                        20 => {
                            if let (Some(x), Ok(y)) = (cur_x.take(), v.parse::<f64>()) {
                                track_pt(x, y);
                                pts.push((x, y));
                            }
                        }
                        70 => {
                            if let Ok(flags) = v.parse::<u32>() {
                                closed = (flags & 1) != 0;
                            }
                        }
                        _ => {}
                    }
                }
                if pts.len() >= 2 {
                    let pt_str = pts
                        .iter()
                        .map(|(x, y)| format!("{x:.4},{y:.4}"))
                        .collect::<Vec<_>>()
                        .join(" ");
                    let tag = if closed { "polygon" } else { "polyline" };
                    elements.push(format!(
                        "  <{tag} points=\"{pt_str}\" stroke=\"#111827\" stroke-width=\"1\" fill=\"none\"/>"
                    ));
                }
            }
            "CIRCLE" => {
                if let (Some(cx), Some(cy), Some(r)) = (get_f(10), get_f(20), get_f(40)) {
                    track_pt(cx - r, cy - r);
                    track_pt(cx + r, cy + r);
                    elements.push(format!(
                        "  <circle cx=\"{cx:.4}\" cy=\"{cy:.4}\" r=\"{r:.4}\" stroke=\"#111827\" stroke-width=\"1\" fill=\"none\"/>"
                    ));
                }
            }
            "ARC" => {
                if let (Some(cx), Some(cy), Some(r), Some(a0), Some(a1)) =
                    (get_f(10), get_f(20), get_f(40), get_f(50), get_f(51))
                {
                    let r0 = a0.to_radians();
                    let r1 = a1.to_radians();
                    let x1 = cx + r * r0.cos();
                    let y1 = cy + r * r0.sin();
                    let x2 = cx + r * r1.cos();
                    let y2 = cy + r * r1.sin();
                    let sweep = ((a1 - a0).rem_euclid(360.0) > 180.0) as u8;
                    track_pt(cx - r, cy - r);
                    track_pt(cx + r, cy + r);
                    elements.push(format!(
                        "  <path d=\"M {x1:.4} {y1:.4} A {r:.4} {r:.4} 0 {sweep} 1 {x2:.4} {y2:.4}\" stroke=\"#111827\" stroke-width=\"1\" fill=\"none\"/>"
                    ));
                }
            }
            _ => {}
        }
    }

    if elements.is_empty() {
        return Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "no supported 2D DXF entities (LINE/LWPOLYLINE/CIRCLE/ARC) found".to_string(),
        });
    }

    let pad = ((max_x - min_x).max(max_y - min_y) * 0.05).max(1.0);
    let vx = min_x - pad;
    let vy = min_y - pad;
    let vw = (max_x - min_x + 2.0 * pad).max(10.0);
    let vh = (max_y - min_y + 2.0 * pad).max(10.0);

    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{vx:.4} {vy:.4} {vw:.4} {vh:.4}\" width=\"{vw:.0}\" height=\"{vh:.0}\">\n{}\n</svg>\n",
        elements.join("\n")
    );
    let warns = vec![ConversionWarning::info(
        "dxf_2d_subset",
        "Converted 2D DXF entities (LINE/LWPOLYLINE/CIRCLE/ARC); text, hatches, blocks, and 3D entities are omitted.",
    )];
    Ok((svg, warns))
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

    #[test]
    fn converts_2d_dxf_entities_to_svg() {
        let dxf = "0\nSECTION\n2\nENTITIES\n0\nLINE\n10\n0\n20\n0\n11\n100\n21\n50\n0\nCIRCLE\n10\n50\n20\n25\n40\n10\n0\nENDSEC\n0\nEOF\n";
        let (svg, warns) = dxf_to_svg(dxf, Path::new("plan.dxf")).unwrap();
        assert!(svg.contains("<line ") && svg.contains("<circle "));
        assert!(!warns.is_empty());
    }
}
