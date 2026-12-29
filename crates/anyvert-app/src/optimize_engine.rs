use anyvert_core::{
    AnyvertError, AtomicStage, DEFAULT_MAX_MEMORY_FILE_BYTES, FileFormat, Result,
    read_file_bounded, to_extended_length_path,
};
use anyvert_detect::inspect_file;
use little_exif::filetype::FileExtension;
use little_exif::metadata::Metadata;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageMetadataInfo {
    pub format: String,
    pub width: u32,
    pub height: u32,
    pub file_size_bytes: u64,
    pub has_exif: bool,
    pub exif_tag_count: usize,
    pub tags: Vec<(String, String)>,
}

/// Losslessly optimizes a PNG file using pure-Rust `oxipng` (no quality loss).
/// Returns `(original_bytes, optimized_bytes)`.
pub fn optimize_png_lossless(
    source: &Path,
    destination: &Path,
    allow_overwrite: bool,
) -> Result<(u64, u64)> {
    let raw = read_file_bounded(source, DEFAULT_MAX_MEMORY_FILE_BYTES, "PNG optimization")?;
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

fn little_exif_ext(format: FileFormat) -> Option<FileExtension> {
    match format {
        FileFormat::Jpeg => Some(FileExtension::JPEG),
        FileFormat::Png => Some(FileExtension::PNG {
            as_zTXt_chunk: false,
        }),
        FileFormat::WebP => Some(FileExtension::WEBP),
        FileFormat::Tiff => Some(FileExtension::TIFF),
        _ => None,
    }
}

/// Strips EXIF / XMP / TIFF metadata from JPEG, PNG, WebP, or TIFF without touching originals.
/// Uses magic-byte detection instead of trusting the filename extension.
pub fn strip_image_metadata(
    source: &Path,
    destination: &Path,
    allow_overwrite: bool,
) -> Result<u64> {
    let entry = inspect_file(0, source)?;
    let fmt = if entry.detected_format != FileFormat::Unknown {
        entry.detected_format
    } else {
        entry.extension_format
    };
    let file_ext = little_exif_ext(fmt).ok_or_else(|| AnyvertError::UnsupportedConversion {
        from: fmt.display_name().to_string(),
        to: "stripped metadata".to_string(),
        reason: "metadata stripping supports JPEG, PNG, WebP, and TIFF".to_string(),
    })?;

    let mut buffer = read_file_bounded(
        source,
        DEFAULT_MAX_MEMORY_FILE_BYTES,
        "image metadata strip",
    )?;
    Metadata::clear_metadata(&mut buffer, file_ext).map_err(|e| AnyvertError::ImageError {
        path: source.to_path_buf(),
        message: format!("failed to clear metadata: {e}"),
    })?;

    let stage = AtomicStage::create(destination)?;
    fs::write(stage.temp_path(), &buffer).map_err(|e| AnyvertError::io(destination, e))?;
    stage.commit(allow_overwrite)
}

/// Inspects image dimensions and EXIF tags without modifying the source file.
pub fn inspect_image_metadata(source: &Path) -> Result<ImageMetadataInfo> {
    let entry = inspect_file(0, source)?;
    let ext_path = to_extended_length_path(source);
    let (width, height) = image::image_dimensions(&ext_path).unwrap_or((0, 0));

    let mut tags = Vec::new();
    let mut has_exif = false;
    if little_exif_ext(entry.detected_format).is_some()
        && let Ok(meta) = Metadata::new_from_path(&ext_path)
    {
        for tag in &meta {
            has_exif = true;
            let name = format!("{tag:?}");
            let short = name.split('(').next().unwrap_or(&name).trim().to_string();
            tags.push((
                short,
                tag.value_as_u8_vec(&meta.get_endian()).len().to_string() + " bytes",
            ));
        }
    }

    Ok(ImageMetadataInfo {
        format: entry.detected_format.display_name().to_string(),
        width,
        height,
        file_size_bytes: entry.size_bytes,
        has_exif,
        exif_tag_count: tags.len(),
        tags,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn optimizes_png_losslessly_and_strips_metadata_via_magic_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("raw.png");
        let disguised = dir.path().join("actually_png.dat");
        let opt = dir.path().join("opt.png");
        let stripped = dir.path().join("clean.png");

        let img = RgbaImage::from_fn(64, 64, |x, y| Rgba([x as u8 * 3, y as u8 * 3, 120, 255]));
        img.save_with_format(&src, image::ImageFormat::Png).unwrap();
        fs::copy(&src, &disguised).unwrap();

        let (orig_sz, opt_sz) = optimize_png_lossless(&src, &opt, false).unwrap();
        assert!(opt_sz <= orig_sz);
        assert!(opt.exists());

        // Magic-byte stripping succeeds even with misleading `.dat` extension.
        let clean_sz = strip_image_metadata(&disguised, &stripped, false).unwrap();
        assert!(clean_sz > 0);
        assert!(stripped.exists());

        let info = inspect_image_metadata(&src).unwrap();
        assert_eq!(info.width, 64);
        assert_eq!(info.height, 64);
    }
}
