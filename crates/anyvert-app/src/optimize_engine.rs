use anyvert_core::{AnyvertError, AtomicStage, Result, to_extended_length_path};
use little_exif::filetype::FileExtension;
use little_exif::metadata::Metadata;
use std::fs;
use std::path::Path;

/// Losslessly optimizes a PNG file using pure-Rust `oxipng` (no quality loss).
/// Returns `(original_bytes, optimized_bytes)`.
pub fn optimize_png_lossless(
    source: &Path,
    destination: &Path,
    allow_overwrite: bool,
) -> Result<(u64, u64)> {
    let raw = fs::read(to_extended_length_path(source)).map_err(|e| AnyvertError::io(source, e))?;
    let orig_size = raw.len() as u64;

    let opts = oxipng::Options::from_preset(3);
    let optimized =
        oxipng::optimize_from_memory(&raw, &opts).map_err(|e| AnyvertError::ImageError {
            path: source.to_path_buf(),
            message: format!("oxipng failed: {e}"),
        })?;

    // Keep the smaller representation so optimization never bloats a PNG.
    let best = if optimized.len() < raw.len() {
        &optimized
    } else {
        &raw
    };

    let stage = AtomicStage::create(destination)?;
    fs::write(stage.temp_path(), best).map_err(|e| AnyvertError::io(destination, e))?;
    let out_size = stage.commit(allow_overwrite)?;
    Ok((orig_size, out_size))
}

/// Strips EXIF / XMP / TIFF metadata from JPEG, PNG, WebP, or TIFF without touching originals.
pub fn strip_image_metadata(
    source: &Path,
    destination: &Path,
    allow_overwrite: bool,
) -> Result<u64> {
    let raw = fs::read(to_extended_length_path(source)).map_err(|e| AnyvertError::io(source, e))?;
    let ext = source
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let file_ext = match ext.as_str() {
        "jpg" | "jpeg" => FileExtension::JPEG,
        "png" => FileExtension::PNG {
            as_zTXt_chunk: false,
        },
        "webp" => FileExtension::WEBP,
        "tif" | "tiff" => FileExtension::TIFF,
        other => {
            return Err(AnyvertError::UnsupportedConversion {
                from: other.to_string(),
                to: "stripped metadata".to_string(),
                reason: "metadata stripping supports JPEG, PNG, WebP, and TIFF".to_string(),
            });
        }
    };

    let mut buffer = raw;
    Metadata::clear_metadata(&mut buffer, file_ext).map_err(|e| AnyvertError::ImageError {
        path: source.to_path_buf(),
        message: format!("failed to clear metadata: {e}"),
    })?;

    let stage = AtomicStage::create(destination)?;
    fs::write(stage.temp_path(), &buffer).map_err(|e| AnyvertError::io(destination, e))?;
    stage.commit(allow_overwrite)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn optimizes_png_losslessly_and_strips_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("raw.png");
        let opt = dir.path().join("opt.png");
        let stripped = dir.path().join("clean.png");

        let img = RgbaImage::from_fn(64, 64, |x, y| Rgba([x as u8 * 3, y as u8 * 3, 120, 255]));
        img.save_with_format(&src, image::ImageFormat::Png).unwrap();

        let (orig_sz, opt_sz) = optimize_png_lossless(&src, &opt, false).unwrap();
        assert!(opt_sz <= orig_sz);
        assert!(opt.exists());

        let clean_sz = strip_image_metadata(&src, &stripped, false).unwrap();
        assert!(clean_sz > 0);
        assert!(stripped.exists());
    }
}
