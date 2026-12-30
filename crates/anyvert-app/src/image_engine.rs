use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionEdgeDescriptor, ConversionFidelity, ConversionJob,
    ConversionWarning, DEFAULT_MAX_MEMORY_FILE_BYTES, EngineCapability, EngineDescriptor,
    FileFormat, Operation, OperationSemantic, Result, read_file_bounded, to_extended_length_path,
};
use anyvert_registry::ConversionEngine;
use flate2::read::GzDecoder;
use image::codecs::bmp::BmpEncoder;
use image::codecs::farbfeld::FarbfeldEncoder;
use image::codecs::gif::{GifDecoder, GifEncoder, Repeat};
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
use image::{AnimationDecoder, ColorType, DynamicImage, Frame, ImageEncoder, RgbaImage};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Read};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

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
        FileFormat::Dds,
        FileFormat::Farbfeld,
        FileFormat::Jxl,
        FileFormat::Svg,
        FileFormat::Svgz,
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
        FileFormat::Farbfeld,
    ]
}

fn build_edges(inputs: &[FileFormat], outputs: &[FileFormat]) -> Vec<ConversionEdgeDescriptor> {
    let mut edges = Vec::with_capacity(inputs.len() * outputs.len());
    for &src in inputs {
        let is_vec = matches!(src, FileFormat::Svg | FileFormat::Svgz);
        for &dst in outputs {
            let semantic = if is_vec {
                OperationSemantic::Rasterize
            } else {
                OperationSemantic::Convert
            };
            let fidelity = if is_vec || matches!(dst, FileFormat::Jpeg | FileFormat::Gif) {
                ConversionFidelity::Lossy
            } else if (src.supports_alpha() && !dst.supports_alpha()) || dst == FileFormat::Ico {
                ConversionFidelity::WithLimitations
            } else {
                ConversionFidelity::Lossless
            };
            let notes = if is_vec {
                Some("Rasterized via pure-Rust resvg".to_string())
            } else if dst == FileFormat::WebP {
                Some("Lossless WebP output".to_string())
            } else if dst == FileFormat::Ico {
                Some("Capped at 256x256 px".to_string())
            } else if src == FileFormat::Gif && dst == FileFormat::Gif {
                Some("Preserves animation frames when untransformed".to_string())
            } else if src.supports_alpha() && !dst.supports_alpha() {
                Some("Alpha flattened onto background color".to_string())
            } else {
                None
            };
            edges.push(ConversionEdgeDescriptor {
                source: src,
                target: dst,
                semantic,
                fidelity,
                notes,
            });
        }
    }
    edges
}

impl ConversionEngine for RasterImageEngine {
    fn descriptor(&self) -> EngineDescriptor {
        let inputs = input_formats();
        let outputs = output_formats();
        let edges = build_edges(&inputs, &outputs);
        EngineDescriptor {
            id: "rust-image".to_string(),
            name: "Pure-Rust Image & Vector Rasterizer (image-rs + resvg)".to_string(),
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
                    edges: edges.clone(),
                    arity: CapabilityArity::Batch,
                    supports_resize: true,
                    supports_quality: true,
                    limitations: vec![
                        "JPEG/BMP/PNM/HDR do not preserve transparency; alpha is flattened onto background color (default white) with a warning.".to_string(),
                        "Pure-Rust WebP encoder writes lossless WebP (quality slider applies to JPEG).".to_string(),
                        "ICO output is automatically capped at 256x256 px with a notice.".to_string(),
                        "DDS and JPEG XL (JXL) are read-only; Farbfeld supports full read/write.".to_string(),
                        "SVG/SVGZ inputs are rasterized crisply via pure-Rust resvg.".to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Resize,
                    input_formats: inputs,
                    output_formats: outputs,
                    edges,
                    arity: CapabilityArity::Batch,
                    supports_resize: true,
                    supports_quality: true,
                    limitations: vec![
                        "Preserves aspect ratio when preserve_aspect is enabled.".to_string(),
                    ],
                },
            ],
            limitations: vec![
                "GIF -> GIF preserves animation frames when untransformed; other animated exports write frame 1."
                    .to_string(),
                "EXIF/ICC metadata is not preserved across re-encoding.".to_string(),
            ],
        }
    }

    fn preflight_warnings(&self, job: &ConversionJob) -> Vec<ConversionWarning> {
        let mut warnings = Vec::new();
        if job.source_format.supports_alpha() && !job.target_format.supports_alpha() {
            warnings.push(ConversionWarning::info(
                "possible_alpha_loss",
                format!(
                    "{} can contain transparency, which {} does not support. Transparent pixels will be flattened onto the background color if present.",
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
        let never = AtomicBool::new(false);
        self.execute_to_stage_cancellable(job, staging_path, &never)
    }

    fn execute_to_stage_cancellable(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
        cancel: &AtomicBool,
    ) -> Result<Vec<ConversionWarning>> {
        if cancel.load(Ordering::Relaxed) {
            return Err(AnyvertError::Cancelled);
        }
        let mut warnings = Vec::new();

        if let Some(q) = job.options.quality
            && !(1..=100).contains(&q)
        {
            return Err(AnyvertError::InvalidOption {
                name: "quality".to_string(),
                reason: format!("expected value in 1..=100, got {q}"),
            });
        }

        let has_transform = job.options.width.is_some()
            || job.options.height.is_some()
            || job.options.crop.is_some()
            || job.options.rotate_deg.is_some()
            || job.options.flip_horizontal
            || job.options.flip_vertical;

        // Preserve animation frames for GIF -> GIF when no pixel transform is requested.
        if job.source_format == FileFormat::Gif
            && job.target_format == FileFormat::Gif
            && !has_transform
        {
            let frames = transcode_gif_animated(&job.source_path, staging_path, Some(cancel))?;
            if frames > 1 {
                warnings.push(ConversionWarning::info(
                    "gif_animation_preserved",
                    format!("Preserved {frames} animation frames in GIF output."),
                ));
            }
            return Ok(warnings);
        }

        let mut img = match job.source_format {
            FileFormat::Svg => {
                let raw = read_file_bounded(
                    &job.source_path,
                    DEFAULT_MAX_MEMORY_FILE_BYTES,
                    "SVG image",
                )?;
                let has_crop = job.options.crop.is_some();
                if has_crop {
                    rasterize_svg_bytes(&raw, &job.source_path, None, None)?
                } else {
                    rasterize_svg_bytes(
                        &raw,
                        &job.source_path,
                        job.options.width,
                        job.options.height,
                    )?
                }
            }
            FileFormat::Svgz => {
                let raw = decompress_svgz(&job.source_path)?;
                let has_crop = job.options.crop.is_some();
                if has_crop {
                    rasterize_svg_bytes(&raw, &job.source_path, None, None)?
                } else {
                    rasterize_svg_bytes(
                        &raw,
                        &job.source_path,
                        job.options.width,
                        job.options.height,
                    )?
                }
            }
            FileFormat::Jxl => decode_jxl(&job.source_path)?,
            _ => {
                let src_path = to_extended_length_path(&job.source_path);
                image::open(&src_path).map_err(|e| AnyvertError::ImageError {
                    path: job.source_path.clone(),
                    message: e.to_string(),
                })?
            }
        };

        // Order: crop (in original source coordinates) -> resize -> rotate/flip.
        if cancel.load(Ordering::Relaxed) {
            return Err(AnyvertError::Cancelled);
        }
        img = apply_crop(img, &job.options)?;
        if cancel.load(Ordering::Relaxed) {
            return Err(AnyvertError::Cancelled);
        }
        let needs_resize = (!matches!(job.source_format, FileFormat::Svg | FileFormat::Svgz)
            || job.options.crop.is_some())
            && (job.options.width.is_some() || job.options.height.is_some());
        if needs_resize {
            img = resize_image(
                img,
                job.options.width,
                job.options.height,
                job.options.preserve_aspect,
            )?;
        }
        if cancel.load(Ordering::Relaxed) {
            return Err(AnyvertError::Cancelled);
        }
        img = apply_orientations(img, &job.options)?;
        if cancel.load(Ordering::Relaxed) {
            return Err(AnyvertError::Cancelled);
        }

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

        let bg = job.options.background_rgb.unwrap_or([255, 255, 255]);
        let has_transparent = has_non_opaque_alpha(&img);
        if has_transparent && !job.target_format.supports_alpha() {
            warnings.push(ConversionWarning::warning(
                "alpha_flattened",
                format!(
                    "Image contains transparent pixels, which {} does not support. Transparency was flattened onto RGB({}, {}, {}).",
                    job.target_format.display_name(),
                    bg[0],
                    bg[1],
                    bg[2]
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
                    flatten_alpha_to_rgb(&img.to_rgba8(), bg)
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
                        "Transformed GIF export writes a single static frame.",
                    ));
                }
            }
            FileFormat::Bmp => {
                let rgb = if has_transparent {
                    flatten_alpha_to_rgb(&img.to_rgba8(), bg)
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
                    flatten_alpha_to_rgb(&img.to_rgba8(), bg)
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
            FileFormat::Farbfeld => {
                let rgba16 = img.to_rgba16();
                let (w, h) = rgba16.dimensions();
                let mut be_bytes = Vec::with_capacity(rgba16.as_raw().len() * 2);
                for &sample in rgba16.as_raw() {
                    be_bytes.extend_from_slice(&sample.to_be_bytes());
                }
                FarbfeldEncoder::new(writer)
                    .write_image(&be_bytes, w, h, ColorType::Rgba16.into())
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

pub(crate) fn decompress_svgz(path: &Path) -> Result<Vec<u8>> {
    let f = File::open(to_extended_length_path(path)).map_err(|e| AnyvertError::io(path, e))?;
    let mut decoder = GzDecoder::new(f).take(DEFAULT_MAX_MEMORY_FILE_BYTES + 1);
    let mut buf = Vec::new();
    decoder
        .read_to_end(&mut buf)
        .map_err(|e| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: format!("invalid SVGZ gzip stream: {e}"),
        })?;
    if buf.len() as u64 > DEFAULT_MAX_MEMORY_FILE_BYTES {
        return Err(AnyvertError::InvalidOption {
            name: "file_size".to_string(),
            reason: "decompressed SVGZ exceeds 512 MiB limit".to_string(),
        });
    }
    Ok(buf)
}

fn transcode_gif_animated(src: &Path, dst: &Path, cancel: Option<&AtomicBool>) -> Result<usize> {
    let file = File::open(to_extended_length_path(src)).map_err(|e| AnyvertError::io(src, e))?;
    let decoder = GifDecoder::new(BufReader::new(file)).map_err(|e| AnyvertError::ImageError {
        path: src.to_path_buf(),
        message: format!("failed to decode GIF: {e}"),
    })?;
    let mut frames = Vec::new();
    for frame_res in decoder.into_frames() {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(AnyvertError::Cancelled);
        }
        let frame = frame_res.map_err(|e| AnyvertError::ImageError {
            path: src.to_path_buf(),
            message: format!("failed to decode GIF frames: {e}"),
        })?;
        frames.push(frame);
    }
    if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
        return Err(AnyvertError::Cancelled);
    }
    let count = frames.len();
    let out = File::create(dst).map_err(|e| AnyvertError::io(dst, e))?;
    let mut encoder = GifEncoder::new(BufWriter::new(out));
    encoder
        .set_repeat(Repeat::Infinite)
        .map_err(|e| AnyvertError::ImageError {
            path: dst.to_path_buf(),
            message: e.to_string(),
        })?;
    encoder
        .encode_frames(frames)
        .map_err(|e| AnyvertError::ImageError {
            path: dst.to_path_buf(),
            message: format!("failed to encode animated GIF: {e}"),
        })?;
    Ok(count)
}

fn apply_crop(
    mut img: DynamicImage,
    options: &anyvert_core::ConversionOptions,
) -> Result<DynamicImage> {
    if let Some([x, y, w, h]) = options.crop {
        if w == 0 || h == 0 || x >= img.width() || y >= img.height() {
            return Err(AnyvertError::InvalidOption {
                name: "crop".to_string(),
                reason: format!(
                    "crop rectangle ({x},{y},{w},{h}) is out of bounds for {}x{} image",
                    img.width(),
                    img.height()
                ),
            });
        }
        let cw = w.min(img.width() - x);
        let ch = h.min(img.height() - y);
        img = img.crop_imm(x, y, cw, ch);
    }
    Ok(img)
}

fn apply_orientations(
    mut img: DynamicImage,
    options: &anyvert_core::ConversionOptions,
) -> Result<DynamicImage> {
    if let Some(deg) = options.rotate_deg {
        img = match deg % 360 {
            0 => img,
            90 => img.rotate90(),
            180 => img.rotate180(),
            270 => img.rotate270(),
            other => {
                return Err(AnyvertError::InvalidOption {
                    name: "rotate_deg".to_string(),
                    reason: format!("supported rotations are 0, 90, 180, 270 (got {other})"),
                });
            }
        };
    }
    if options.flip_horizontal {
        img = img.fliph();
    }
    if options.flip_vertical {
        img = img.flipv();
    }
    Ok(img)
}

fn rasterize_svg_bytes(
    data: &[u8],
    path: &Path,
    target_w: Option<u32>,
    target_h: Option<u32>,
) -> Result<DynamicImage> {
    let opts = usvg::Options::default();
    let tree = usvg::Tree::from_data(data, &opts).map_err(|e| AnyvertError::ImageError {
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
    flatten_alpha_to_rgb(rgba, [255, 255, 255])
}

pub(crate) fn flatten_alpha_to_rgb(rgba: &RgbaImage, bg: [u8; 3]) -> image::RgbImage {
    image::RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let [r, g, b, a] = rgba.get_pixel(x, y).0;
        let alpha = a as f32 / 255.0;
        let inv = 1.0 - alpha;
        image::Rgb([
            (r as f32 * alpha + bg[0] as f32 * inv).round() as u8,
            (g as f32 * alpha + bg[1] as f32 * inv).round() as u8,
            (b as f32 * alpha + bg[2] as f32 * inv).round() as u8,
        ])
    })
}

/// Decodes a JPEG XL (`.jxl`) still image via pure-Rust `jxl-oxide`.
pub fn decode_jxl(path: &Path) -> Result<DynamicImage> {
    let ext = to_extended_length_path(path);
    let image =
        jxl_oxide::JxlImage::open_with_defaults(&ext).map_err(|e| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: format!("failed to decode JXL: {e}"),
        })?;
    let render = image
        .render_frame(0)
        .map_err(|e| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: format!("failed to render JXL frame 0: {e}"),
        })?;
    let fb = render.image_all_channels();
    let w = fb.width() as u32;
    let h = fb.height() as u32;
    let ch = fb.channels();
    let samples = fb.buf();
    let to_u8 = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;

    let mut rgba = Vec::with_capacity((w as usize) * (h as usize) * 4);
    for y in 0..h as usize {
        for x in 0..w as usize {
            let idx = (y * w as usize + x) * ch;
            match ch {
                1 => {
                    let g = to_u8(samples[idx]);
                    rgba.extend_from_slice(&[g, g, g, 255]);
                }
                2 => {
                    let g = to_u8(samples[idx]);
                    let a = to_u8(samples[idx + 1]);
                    rgba.extend_from_slice(&[g, g, g, a]);
                }
                3 => {
                    rgba.extend_from_slice(&[
                        to_u8(samples[idx]),
                        to_u8(samples[idx + 1]),
                        to_u8(samples[idx + 2]),
                        255,
                    ]);
                }
                _ => {
                    rgba.extend_from_slice(&[
                        to_u8(samples[idx]),
                        to_u8(samples[idx + 1]),
                        to_u8(samples[idx + 2]),
                        to_u8(samples[idx + 3]),
                    ]);
                }
            }
        }
    }
    let buf = RgbaImage::from_raw(w, h, rgba).ok_or_else(|| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: "failed to construct RGBA image from JXL buffer".to_string(),
    })?;
    Ok(DynamicImage::ImageRgba8(buf))
}

/// Splits a multi-page TIFF file into individual PNG page files inside `output_dir`.
/// Iterates every IFD/page in the container via `tiff::decoder::Decoder`.
pub fn split_tiff_pages(tiff_path: &Path, output_dir: &Path) -> Result<Vec<std::path::PathBuf>> {
    use tiff::ColorType as TiffColor;
    use tiff::decoder::{Decoder, DecodingResult};

    let ext = to_extended_length_path(tiff_path);
    let file = File::open(&ext).map_err(|e| AnyvertError::io(tiff_path, e))?;
    let mut decoder = Decoder::new(BufReader::new(file)).map_err(|e| AnyvertError::ImageError {
        path: tiff_path.to_path_buf(),
        message: format!("failed to open TIFF: {e}"),
    })?;
    fs::create_dir_all(to_extended_length_path(output_dir))
        .map_err(|e| AnyvertError::io(output_dir, e))?;
    let stem = anyvert_core::sanitize_filename_stem(
        &tiff_path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "page".to_string()),
    );

    let mut outputs = Vec::new();
    let mut page_idx = 1usize;
    loop {
        let (w, h) = decoder.dimensions().map_err(|e| AnyvertError::ImageError {
            path: tiff_path.to_path_buf(),
            message: format!("failed to read TIFF page {page_idx} dimensions: {e}"),
        })?;
        let color = decoder.colortype().map_err(|e| AnyvertError::ImageError {
            path: tiff_path.to_path_buf(),
            message: format!("failed to read TIFF page {page_idx} color type: {e}"),
        })?;
        let decoded_res = decoder.read_image().map_err(|e| AnyvertError::ImageError {
            path: tiff_path.to_path_buf(),
            message: format!("failed to decode TIFF page {page_idx}: {e}"),
        })?;
        let raw_u8: Vec<u8> = match decoded_res {
            DecodingResult::U8(v) => v,
            DecodingResult::U16(v) => v.into_iter().map(|s| (s >> 8) as u8).collect(),
            DecodingResult::F32(v) => v
                .into_iter()
                .map(|s| (s.clamp(0.0, 1.0) * 255.0).round() as u8)
                .collect(),
            DecodingResult::F64(v) => v
                .into_iter()
                .map(|s| (s.clamp(0.0, 1.0) * 255.0).round() as u8)
                .collect(),
            other => {
                return Err(AnyvertError::ImageError {
                    path: tiff_path.to_path_buf(),
                    message: format!("unsupported TIFF page {page_idx} sample format: {other:?}"),
                });
            }
        };

        let img = match color {
            TiffColor::RGB(_) => {
                image::RgbImage::from_raw(w, h, raw_u8).map(DynamicImage::ImageRgb8)
            }
            TiffColor::RGBA(_) => RgbaImage::from_raw(w, h, raw_u8).map(DynamicImage::ImageRgba8),
            TiffColor::Gray(_) => {
                image::GrayImage::from_raw(w, h, raw_u8).map(DynamicImage::ImageLuma8)
            }
            TiffColor::GrayA(_) => {
                image::GrayAlphaImage::from_raw(w, h, raw_u8).map(DynamicImage::ImageLumaA8)
            }
            other => {
                return Err(AnyvertError::ImageError {
                    path: tiff_path.to_path_buf(),
                    message: format!("unsupported TIFF page {page_idx} color type: {other:?}"),
                });
            }
        };
        let Some(page_img) = img else {
            return Err(AnyvertError::ImageError {
                path: tiff_path.to_path_buf(),
                message: format!("TIFF page {page_idx} buffer size mismatch ({w}x{h})"),
            });
        };

        let mut out_path = output_dir.join(format!("{stem}_page_{page_idx:03}.png"));
        let mut suffix = 1u32;
        while to_extended_length_path(&out_path).exists() && suffix <= 10_000 {
            out_path = output_dir.join(format!("{stem}_page_{page_idx:03} ({suffix}).png"));
            suffix += 1;
        }
        let stage = anyvert_core::AtomicStage::create(&out_path)?;
        page_img
            .save_with_format(stage.temp_path(), image::ImageFormat::Png)
            .map_err(|e| AnyvertError::ImageError {
                path: out_path.clone(),
                message: format!("failed to write TIFF page PNG: {e}"),
            })?;
        stage.commit(false)?;
        outputs.push(out_path);

        if !decoder.more_images() {
            break;
        }
        if decoder.next_image().is_err() {
            break;
        }
        page_idx += 1;
    }
    Ok(outputs)
}

/// Generates a grid contact sheet PNG from multiple image files.
pub fn create_contact_sheet(
    inputs: &[std::path::PathBuf],
    output_path: &Path,
    columns: u32,
    cell_size: u32,
) -> Result<(u32, u32)> {
    if inputs.is_empty() {
        return Err(AnyvertError::InvalidOption {
            name: "inputs".to_string(),
            reason: "at least one image is required for a contact sheet".to_string(),
        });
    }
    let cols = columns.max(1).min(inputs.len() as u32);
    let rows = (inputs.len() as u32).div_ceil(cols);
    let cell = cell_size.max(32);
    let pad = 8u32;
    let sheet_w = cols * cell + (cols + 1) * pad;
    let sheet_h = rows * cell + (rows + 1) * pad;
    let mut canvas = RgbaImage::from_pixel(sheet_w, sheet_h, image::Rgba([24, 24, 28, 255]));

    for (i, p) in inputs.iter().enumerate() {
        let img =
            image::open(to_extended_length_path(p)).map_err(|e| AnyvertError::ImageError {
                path: p.clone(),
                message: format!("failed to load image for contact sheet: {e}"),
            })?;
        let thumb = resize_image(img, Some(cell), Some(cell), true)?.to_rgba8();
        let col = (i as u32) % cols;
        let row = (i as u32) / cols;
        let ox = pad + col * (cell + pad) + (cell - thumb.width()) / 2;
        let oy = pad + row * (cell + pad) + (cell - thumb.height()) / 2;
        image::imageops::overlay(&mut canvas, &thumb, ox as i64, oy as i64);
    }

    canvas
        .save(output_path)
        .map_err(|e| AnyvertError::ImageError {
            path: output_path.to_path_buf(),
            message: format!("failed to save contact sheet: {e}"),
        })?;
    Ok((sheet_w, sheet_h))
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyvert_core::{ConversionOptions, OutputPolicy};

    #[test]
    fn crop_applies_before_resize_using_source_coordinates() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("src.png");
        let dst = dir.path().join("dst.png");
        let img = RgbaImage::from_pixel(100, 100, image::Rgba([40, 120, 220, 255]));
        img.save_with_format(&src, image::ImageFormat::Png).unwrap();

        let job = ConversionJob {
            file_id: 1,
            source_path: src,
            source_format: FileFormat::Png,
            target_format: FileFormat::Png,
            options: ConversionOptions {
                // Valid in 100x100 source, would be OUT OF BOUNDS if resized to 20px width first!
                crop: Some([40, 40, 40, 40]),
                width: Some(20),
                ..Default::default()
            },
            output_policy: OutputPolicy::default(),
        };
        RasterImageEngine::new()
            .execute_to_stage(&job, &dst)
            .unwrap();
        let out = image::open(&dst).unwrap();
        assert_eq!(out.width(), 20);
        assert_eq!(out.height(), 20);
    }

    #[test]
    fn splits_all_pages_from_multipage_tiff() {
        let dir = tempfile::tempdir().unwrap();
        let tiff_path = dir.path().join("multi.tiff");
        let out_dir = dir.path().join("pages");
        {
            let file = File::create(&tiff_path).unwrap();
            let mut enc = tiff::encoder::TiffEncoder::new(file).unwrap();
            for c in [0u8, 120u8, 240u8] {
                let pixels = vec![c; 4 * 4 * 3];
                enc.write_image::<tiff::encoder::colortype::RGB8>(4, 4, &pixels)
                    .unwrap();
            }
        }
        let pages = split_tiff_pages(&tiff_path, &out_dir).unwrap();
        assert_eq!(pages.len(), 3);
        for p in &pages {
            assert!(p.exists());
            let decoded = image::open(p).unwrap();
            assert_eq!(decoded.width(), 4);
            assert_eq!(decoded.height(), 4);
        }
    }
}
