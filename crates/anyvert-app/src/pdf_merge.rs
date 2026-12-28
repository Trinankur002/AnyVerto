use anyvert_core::{AnyvertError, AtomicStage, ConversionWarning, Result, to_extended_length_path};
use image::ColorType;
use image::codecs::jpeg::JpegEncoder;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use crate::image_engine::{flatten_alpha_to_white, has_non_opaque_alpha, resize_image};

/// Assembles one or more raster images into a single spec-compliant PDF 1.4 document
/// using embedded DCTDecode (JPEG) image streams. Zero external dependencies.
pub fn combine_images_to_pdf(
    sources: &[PathBuf],
    destination: &Path,
    quality: u8,
    max_dimension: Option<u32>,
    allow_overwrite: bool,
) -> Result<(u64, Vec<ConversionWarning>)> {
    if sources.is_empty() {
        return Err(AnyvertError::InvalidOption {
            name: "sources".to_string(),
            reason: "at least one image is required to build a PDF".to_string(),
        });
    }
    let quality = quality.clamp(1, 100);

    let mut warnings = Vec::new();
    let mut pages: Vec<(u32, u32, Vec<u8>)> = Vec::with_capacity(sources.len());

    for src in sources {
        let ext = to_extended_length_path(src);
        let mut img = image::open(&ext).map_err(|e| AnyvertError::ImageError {
            path: src.clone(),
            message: e.to_string(),
        })?;
        if let Some(max_dim) = max_dimension
            && (img.width() > max_dim || img.height() > max_dim)
        {
            img = resize_image(img, Some(max_dim), Some(max_dim), true)?;
        }

        let has_alpha = has_non_opaque_alpha(&img);
        if has_alpha {
            warnings.push(ConversionWarning::warning(
                "pdf_alpha_flattened",
                format!(
                    "Transparency in '{}' was flattened onto white for PDF embedding.",
                    src.file_name()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default()
                ),
            ));
        }

        let rgb = if has_alpha {
            flatten_alpha_to_white(&img.to_rgba8())
        } else {
            img.to_rgb8()
        };
        let (w, h) = rgb.dimensions();

        let mut jpeg_bytes = Vec::new();
        JpegEncoder::new_with_quality(&mut jpeg_bytes, quality)
            .encode(&rgb, w, h, ColorType::Rgb8.into())
            .map_err(|e| AnyvertError::ImageError {
                path: src.clone(),
                message: e.to_string(),
            })?;
        pages.push((w, h, jpeg_bytes));
    }

    let stage = AtomicStage::create(destination)?;
    {
        let file = File::create(stage.temp_path()).map_err(|e| AnyvertError::io(destination, e))?;
        let mut w = BufWriter::new(file);
        write_pdf_document(&mut w, &pages).map_err(|e| AnyvertError::io(destination, e))?;
        w.flush().map_err(|e| AnyvertError::io(destination, e))?;
    }
    let size = stage.commit(allow_overwrite)?;
    Ok((size, warnings))
}

fn write_pdf_document<W: Write>(w: &mut W, pages: &[(u32, u32, Vec<u8>)]) -> std::io::Result<()> {
    // Object numbering:
    //   1 = Catalog
    //   2 = Pages
    //   For each page i (0..n):
    //     page_obj    = 3 + i * 3
    //     content_obj = 4 + i * 3
    //     image_obj   = 5 + i * 3
    let total_objs = 2 + pages.len() * 3;
    let mut offsets: Vec<usize> = vec![0; total_objs + 1];
    let mut pos: usize = 0;

    let write_bytes = |w: &mut W, pos: &mut usize, data: &[u8]| -> std::io::Result<()> {
        w.write_all(data)?;
        *pos += data.len();
        Ok(())
    };

    write_bytes(w, &mut pos, b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n")?;

    // 1: Catalog
    offsets[1] = pos;
    write_bytes(
        w,
        &mut pos,
        b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
    )?;

    // 2: Pages
    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", 3 + i * 3))
        .collect();
    offsets[2] = pos;
    let pages_dict = format!(
        "2 0 obj\n<< /Type /Pages /Kids [{}] /Count {} >>\nendobj\n",
        kids.join(" "),
        pages.len()
    );
    write_bytes(w, &mut pos, pages_dict.as_bytes())?;

    for (i, (img_w, img_h, jpeg)) in pages.iter().enumerate() {
        let page_id = 3 + i * 3;
        let content_id = 4 + i * 3;
        let img_id = 5 + i * 3;

        // 1px = 0.75pt (96 DPI logical sizing) so pages open at natural proportions.
        let pt_w = (*img_w as f64 * 0.75).max(1.0);
        let pt_h = (*img_h as f64 * 0.75).max(1.0);

        let content_stream = format!("q\n{pt_w:.2} 0 0 {pt_h:.2} 0 0 cm\n/Im0 Do\nQ\n");

        offsets[page_id] = pos;
        let page_obj = format!(
            "{page_id} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {pt_w:.2} {pt_h:.2}] /Resources << /XObject << /Im0 {img_id} 0 R >> >> /Contents {content_id} 0 R >>\nendobj\n"
        );
        write_bytes(w, &mut pos, page_obj.as_bytes())?;

        offsets[content_id] = pos;
        let content_header = format!(
            "{content_id} 0 obj\n<< /Length {} >>\nstream\n",
            content_stream.len()
        );
        write_bytes(w, &mut pos, content_header.as_bytes())?;
        write_bytes(w, &mut pos, content_stream.as_bytes())?;
        write_bytes(w, &mut pos, b"endstream\nendobj\n")?;

        offsets[img_id] = pos;
        let img_header = format!(
            "{img_id} 0 obj\n<< /Type /XObject /Subtype /Image /Width {img_w} /Height {img_h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>\nstream\n",
            jpeg.len()
        );
        write_bytes(w, &mut pos, img_header.as_bytes())?;
        write_bytes(w, &mut pos, jpeg)?;
        write_bytes(w, &mut pos, b"\nendstream\nendobj\n")?;
    }

    let xref_offset = pos;
    let xref_hdr = format!("xref\n0 {}\n0000000000 65535 f \n", total_objs + 1);
    write_bytes(w, &mut pos, xref_hdr.as_bytes())?;
    for offset in offsets.iter().skip(1) {
        let entry = format!("{offset:010} 00000 n \n");
        write_bytes(w, &mut pos, entry.as_bytes())?;
    }
    let trailer = format!(
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
        total_objs + 1
    );
    write_bytes(w, &mut pos, trailer.as_bytes())?;
    Ok(())
}
