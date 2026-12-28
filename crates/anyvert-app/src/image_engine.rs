use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionJob, ConversionWarning, EngineCapability,
    EngineDescriptor, FileFormat, Operation, Result, to_extended_length_path,
};
use anyvert_registry::ConversionEngine;
use image::codecs::bmp::BmpEncoder;
use image::codecs::gif::GifEncoder;
use image::codecs::hdr::HdrEncoder;
use image::codecs::ico::IcoEncoder;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::openexr::OpenExrEncoder;
use image::codecs::png::PngEncoder;
use image::codecs::pnm::{PnmEncoder, PnmSubtype};
use image::codecs::qoi::QoiEncoder;
use image::codecs::tga::TgaEncoder;
use image::codecs::tiff::TiffEncoder;
use image::codecs::webp::WebPEncoder;
use image::imageops::FilterType;
use image::{ColorType, DynamicImage, Frame, ImageEncoder, RgbaImage};
use std::fs::{self, File};
use std::io::BufWriter;
use std::path::Path;

pub struct RasterImageEngine;

impl RasterImageEngine {
    pub const fn new() -> Self {
        Self
    }
}

impl Default for RasterImageEngine {
    fn default() -> Self {
        Self::new()
    }
}

fn input_formats() -> Vec<FileFormat> {
    vec![
        FileFormat::Png,
        FileFormat::Jpeg,
        FileFormat::WebP,
        FileFormat::Gif,
        FileFormat::Bmp,
        FileFormat::Tiff,
        FileFormat::Ico,
        FileFormat::Qoi,
        FileFormat::Tga,
        FileFormat::Pnm,
        FileFormat::Hdr,
        FileFormat::Exr,
        FileFormat::Svg,
    ]
}

fn output_formats() -> Vec<FileFormat> {
    vec![
        FileFormat::Png,
        FileFormat::Jpeg,
        FileFormat::WebP,
        FileFormat::Gif,
        FileFormat::Bmp,
        FileFormat::Tiff,
        FileFormat::Ico,
        FileFormat::Qoi,
        FileFormat::Tga,
        FileFormat::Pnm,
        FileFormat::Hdr,
        FileFormat::Exr,
    ]
}

impl ConversionEngine for RasterImageEngine {
    fn descriptor(&self) -> EngineDescriptor {
        let inputs = input_formats();
        let outputs = output_formats();
        EngineDescriptor {
            id: "rust-image".to_string(),
            name: "Pure-Rust Image & SVG Engine (image-rs + resvg)".to_string(),
            version: "0.25.10".to_string(),
            license: "MIT OR Apache-2.0 / MPL-2.0".to_string(),
            external_dependencies: Vec::new(),
            supports_batch: true,
            supports_merge: false,
            supports_split: false,
            available: true,
            capabilities: vec![
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: inputs.clone(),
                    output_formats: outputs.clone(),
                    arity: CapabilityArity::Batch,
                    supports_resize: true,
                    supports_quality: true,
                    limitations: vec![
                        "JPEG/BMP/PNM/HDR do not preserve transparency; alpha is flattened onto white with a warning.".to_string(),
                        "Pure-Rust WebP encoder writes lossless WebP (quality slider applies to JPEG).".to_string(),
                        "ICO output is automatically capped at 256x256 px with a notice.".to_string(),
                        "SVG inputs are rasterized crisply via pure-Rust resvg.".to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Resize,
                    input_formats: inputs,
                    output_formats: outputs,
                    arity: CapabilityArity::Batch,
                    supports_resize: true,
                    supports_quality: true,
                    limitations: vec![
                        "Preserves aspect ratio when preserve_aspect is enabled.".to_string(),
                    ],
                },
            ],
            limitations: vec![
                "Multi-frame animated GIF/WebP export writes the primary frame in this version."
                    .to_string(),
                "EXIF metadata is not preserved across re-encoding.".to_string(),
            ],
        }
    }

    fn preflight_warnings(&self, job: &ConversionJob) -> Vec<ConversionWarning> {
        let mut warnings = Vec::new();
        if job.source_format.supports_alpha() && !job.target_format.supports_alpha() {
            warnings.push(ConversionWarning::info(
                "possible_alpha_loss",
                format!(
                    "{} can contain transparency, which {} does not support. Transparent pixels will be flattened onto white if present.",
                    job.source_format.display_name(),
                    job.target_format.display_name()
                ),
            ));
        }
        if job.target_format == FileFormat::WebP && job.options.quality.is_some() {
            warnings.push(ConversionWarning::info(
                "webp_lossless_only",
                "Built-in WebP encoder writes lossless WebP; JPEG quality setting does not apply.",
            ));
        }
        if job.target_format == FileFormat::Ico {
            warnings.push(ConversionWarning::info(
                "ico_size_cap",
                "ICO images are capped at 256x256 px.",
            ));
        }
        warnings
    }

    fn execute_to_stage(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
    ) -> Result<Vec<ConversionWarning>> {
        let mut warnings = Vec::new();

        if let Some(q) = job.options.quality
            && !(1..=100).contains(&q)
        {
            return Err(AnyvertError::InvalidOption {
                name: "quality".to_string(),
                reason: format!("expected value in 1..=100, got {q}"),
            });
        }

        let mut img = if job.source_format == FileFormat::Svg {
            rasterize_svg(&job.source_path, job.options.width, job.options.height)?
        } else {
            let src_path = to_extended_length_path(&job.source_path);
            let loaded = image::open(&src_path).map_err(|e| AnyvertError::ImageError {
                path: job.source_path.clone(),
                message: e.to_string(),
            })?;
            if job.options.width.is_some() || job.options.height.is_some() {
                resize_image(
                    loaded,
                    job.options.width,
                    job.options.height,
                    job.options.preserve_aspect,
                )?
            } else {
                loaded
            }
        };

        if job.target_format == FileFormat::Ico && (img.width() > 256 || img.height() > 256) {
            img = resize_image(img, Some(256), Some(256), true)?;
            warnings.push(ConversionWarning::info(
                "ico_resized",
                format!(
                    "Image resized to {}x{} to satisfy ICO 256x256 limit.",
                    img.width(),
                    img.height()
                ),
            ));
        }

        let has_transparent = has_non_opaque_alpha(&img);
        if has_transparent && !job.target_format.supports_alpha() {
            warnings.push(ConversionWarning::warning(
                "alpha_flattened",
                format!(
                    "Image contains transparent pixels, which {} does not support. Transparency was flattened onto a white background.",
                    job.target_format.display_name()
                ),
            ));
        }

        let out_file = File::create(staging_path).map_err(|e| AnyvertError::io(staging_path, e))?;
        let mut writer = BufWriter::new(out_file);

        let map_err = |e: image::ImageError| AnyvertError::ImageError {
            path: job.source_path.clone(),
            message: e.to_string(),
        };

        match job.target_format {
            FileFormat::Png => {
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                PngEncoder::new(writer)
                    .write_image(&rgba, w, h, ColorType::Rgba8.into())
                    .map_err(map_err)?;
            }
            FileFormat::Jpeg => {
                let rgb = if has_transparent {
                    flatten_alpha_to_white(&img.to_rgba8())
                } else {
                    img.to_rgb8()
                };
                let (w, h) = rgb.dimensions();
                let quality = job.options.quality.unwrap_or(85);
                JpegEncoder::new_with_quality(writer, quality)
                    .encode(&rgb, w, h, ColorType::Rgb8.into())
                    .map_err(map_err)?;
            }
            FileFormat::WebP => {
                let encoder = WebPEncoder::new_lossless(writer);
                if has_transparent {
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    encoder
                        .encode(&rgba, w, h, ColorType::Rgba8.into())
                        .map_err(map_err)?;
                } else {
                    let rgb = img.to_rgb8();
                    let (w, h) = rgb.dimensions();
                    encoder
                        .encode(&rgb, w, h, ColorType::Rgb8.into())
                        .map_err(map_err)?;
                }
                if job.options.quality.is_some() {
                    warnings.push(ConversionWarning::info(
                        "webp_lossless_only",
                        "WebP output encoded losslessly by the built-in image-rs engine.",
                    ));
                }
            }
            FileFormat::Gif => {
                let mut encoder = GifEncoder::new(writer);
                encoder
                    .encode_frame(Frame::new(img.to_rgba8()))
                    .map_err(map_err)?;
                if job.source_format == FileFormat::Gif {
                    warnings.push(ConversionWarning::info(
                        "single_frame_gif",
                        "GIF export writes a single static frame in this version.",
                    ));
                }
            }
            FileFormat::Bmp => {
                let rgb = if has_transparent {
                    flatten_alpha_to_white(&img.to_rgba8())
                } else {
                    img.to_rgb8()
                };
                let (w, h) = rgb.dimensions();
                BmpEncoder::new(&mut writer)
                    .write_image(&rgb, w, h, ColorType::Rgb8.into())
                    .map_err(map_err)?;
            }
            FileFormat::Tiff => {
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                TiffEncoder::new(writer)
                    .write_image(&rgba, w, h, ColorType::Rgba8.into())
                    .map_err(map_err)?;
            }
            FileFormat::Ico => {
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                IcoEncoder::new(writer)
                    .write_image(&rgba, w, h, ColorType::Rgba8.into())
                    .map_err(map_err)?;
            }
            FileFormat::Qoi => {
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                QoiEncoder::new(writer)
                    .write_image(&rgba, w, h, ColorType::Rgba8.into())
                    .map_err(map_err)?;
            }
            FileFormat::Tga => {
                let rgba = img.to_rgba8();
                let (w, h) = rgba.dimensions();
                TgaEncoder::new(writer)
                    .write_image(&rgba, w, h, ColorType::Rgba8.into())
                    .map_err(map_err)?;
            }
            FileFormat::Pnm => {
                let rgb = if has_transparent {
                    flatten_alpha_to_white(&img.to_rgba8())
                } else {
                    img.to_rgb8()
                };
                let (w, h) = rgb.dimensions();
                PnmEncoder::new(writer)
                    .with_subtype(PnmSubtype::Pixmap(
                        image::codecs::pnm::SampleEncoding::Binary,
                    ))
                    .write_image(&rgb, w, h, ColorType::Rgb8.into())
                    .map_err(map_err)?;
            }
            FileFormat::Hdr => {
                let rgb32 = img.to_rgb32f();
                let (w, h) = rgb32.dimensions();
                let raw_bytes: Vec<u8> = rgb32
                    .as_raw()
                    .iter()
                    .flat_map(|v| v.to_ne_bytes())
                    .collect();
                HdrEncoder::new(writer)
                    .write_image(&raw_bytes, w, h, ColorType::Rgb32F.into())
                    .map_err(map_err)?;
            }
            FileFormat::Exr => {
                let rgba32 = img.to_rgba32f();
                let (w, h) = rgba32.dimensions();
                let raw_bytes: Vec<u8> = rgba32
                    .as_raw()
                    .iter()
                    .flat_map(|v| v.to_ne_bytes())
                    .collect();
                OpenExrEncoder::new(writer)
                    .write_image(&raw_bytes, w, h, ColorType::Rgba32F.into())
                    .map_err(map_err)?;
            }
            other => {
                return Err(AnyvertError::UnsupportedConversion {
                    from: job.source_format.display_name().to_string(),
                    to: other.display_name().to_string(),
                    reason: "target format is not supported by rust-image".to_string(),
                });
            }
        }

        Ok(warnings)
    }
}

fn rasterize_svg(
    path: &Path,
    target_w: Option<u32>,
    target_h: Option<u32>,
) -> Result<DynamicImage> {
    let data = fs::read(to_extended_length_path(path)).map_err(|e| AnyvertError::io(path, e))?;
    let opts = usvg::Options::default();
    let tree = usvg::Tree::from_data(&data, &opts).map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: format!("invalid SVG: {e}"),
    })?;
    let orig = tree.size();
    let orig_w = orig.width().max(1.0);
    let orig_h = orig.height().max(1.0);

    let (w, h) = match (target_w, target_h) {
        (Some(tw), Some(th)) => (tw.max(1), th.max(1)),
        (Some(tw), None) => {
            let scale = tw as f32 / orig_w;
            (tw.max(1), (orig_h * scale).round().max(1.0) as u32)
        }
        (None, Some(th)) => {
            let scale = th as f32 / orig_h;
            ((orig_w * scale).round().max(1.0) as u32, th.max(1))
        }
        (None, None) => (orig_w.ceil() as u32, orig_h.ceil() as u32),
    };

    let mut pixmap = tiny_skia::Pixmap::new(w, h).ok_or_else(|| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: format!("unable to allocate SVG raster buffer {w}x{h}"),
    })?;
    let transform = tiny_skia::Transform::from_scale(w as f32 / orig_w, h as f32 / orig_h);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    // Convert premultiplied RGBA from tiny-skia to straight RGBA for `image`.
    let mut straight = pixmap.take();
    for px in straight.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a > 0 && a < 255 {
            let scale = 255.0 / a as f32;
            px[0] = (px[0] as f32 * scale).round().min(255.0) as u8;
            px[1] = (px[1] as f32 * scale).round().min(255.0) as u8;
            px[2] = (px[2] as f32 * scale).round().min(255.0) as u8;
        }
    }

    let rgba = RgbaImage::from_raw(w, h, straight).ok_or_else(|| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: "failed to construct RGBA buffer from SVG".to_string(),
    })?;
    Ok(DynamicImage::ImageRgba8(rgba))
}

pub(crate) fn resize_image(
    img: DynamicImage,
    target_w: Option<u32>,
    target_h: Option<u32>,
    preserve_aspect: bool,
) -> Result<DynamicImage> {
    let (orig_w, orig_h) = (img.width(), img.height());
    if let Some(0) = target_w {
        return Err(AnyvertError::InvalidOption {
            name: "width".to_string(),
            reason: "width must be greater than 0".to_string(),
        });
    }
    if let Some(0) = target_h {
        return Err(AnyvertError::InvalidOption {
            name: "height".to_string(),
            reason: "height must be greater than 0".to_string(),
        });
    }

    let (new_w, new_h) = match (target_w, target_h, preserve_aspect) {
        (Some(w), Some(h), true) => {
            let scale = (w as f64 / orig_w as f64).min(h as f64 / orig_h as f64);
            (
                ((orig_w as f64 * scale).round() as u32).max(1),
                ((orig_h as f64 * scale).round() as u32).max(1),
            )
        }
        (Some(w), Some(h), false) => (w, h),
        (Some(w), None, _) => {
            let scale = w as f64 / orig_w as f64;
            (w, ((orig_h as f64 * scale).round() as u32).max(1))
        }
        (None, Some(h), _) => {
            let scale = h as f64 / orig_h as f64;
            (((orig_w as f64 * scale).round() as u32).max(1), h)
        }
        (None, None, _) => (orig_w, orig_h),
    };

    if new_w == orig_w && new_h == orig_h {
        return Ok(img);
    }

    Ok(img.resize_exact(new_w, new_h, FilterType::Lanczos3))
}

pub(crate) fn has_non_opaque_alpha(img: &DynamicImage) -> bool {
    if !img.color().has_alpha() {
        return false;
    }
    img.to_rgba8().pixels().any(|p| p.0[3] < 255)
}

pub(crate) fn flatten_alpha_to_white(rgba: &RgbaImage) -> image::RgbImage {
    image::RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let [r, g, b, a] = rgba.get_pixel(x, y).0;
        let alpha = a as f32 / 255.0;
        let inv = 1.0 - alpha;
        image::Rgb([
            (r as f32 * alpha + 255.0 * inv).round() as u8,
            (g as f32 * alpha + 255.0 * inv).round() as u8,
            (b as f32 * alpha + 255.0 * inv).round() as u8,
        ])
    })
}
