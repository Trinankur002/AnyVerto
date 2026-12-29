use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationSemantic {
    Convert,
    Remux,
    Transcode,
    Rasterize,
    VectorConvert,
    TextExtract,
    DocumentRender,
    Serialize,
    ArchiveRepack,
    Compress,
    Decompress,
    MetadataTransform,
    StructuralConvert,
    GeometryConvert,
    GeospatialConvert,
}

impl OperationSemantic {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Convert => "Format conversion",
            Self::Remux => "Container remux",
            Self::Transcode => "Codec transcode",
            Self::Rasterize => "Rasterization",
            Self::VectorConvert => "Vector conversion",
            Self::TextExtract => "Text extraction",
            Self::DocumentRender => "Document rendering",
            Self::Serialize => "Data serialization",
            Self::ArchiveRepack => "Archive repack",
            Self::Compress => "Compression",
            Self::Decompress => "Decompression",
            Self::MetadataTransform => "Metadata transform",
            Self::StructuralConvert => "Structural conversion",
            Self::GeometryConvert => "3D geometry conversion",
            Self::GeospatialConvert => "Geospatial conversion",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConversionFidelity {
    Lossless,
    Lossy,
    Structural,
    ExtractOnly,
    WithLimitations,
    Unsupported,
    NotMeaningful,
}

impl ConversionFidelity {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Lossless => "Lossless",
            Self::Lossy => "Lossy",
            Self::Structural => "Structural",
            Self::ExtractOnly => "Extract only",
            Self::WithLimitations => "With limitations",
            Self::Unsupported => "Unsupported",
            Self::NotMeaningful => "Not meaningful",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Operation {
    Convert,
    Compress,
    Resize,
    Merge,
    Split,
    Extract,
    Optimize,
    Inspect,
}

impl Operation {
    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Convert => "Convert",
            Self::Compress => "Compress",
            Self::Resize => "Resize",
            Self::Merge => "Merge",
            Self::Split => "Split",
            Self::Extract => "Extract",
            Self::Optimize => "Optimize",
            Self::Inspect => "Inspect",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollisionPolicy {
    /// Never overwrite: append ` (1)`, ` (2)`, etc. (Default)
    #[default]
    AutoRename,
    /// Leave the existing file untouched and mark job as skipped.
    Skip,
    /// Replace an existing output file (never the source file itself unless explicitly opted in).
    Overwrite,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputPolicy {
    /// Explicit destination directory. When `None`, uses each source file's parent directory.
    pub output_dir: Option<PathBuf>,
    pub collision: CollisionPolicy,
    /// Protects the original source path even if `collision` is `Overwrite`.
    pub protect_source: bool,
}

impl Default for OutputPolicy {
    fn default() -> Self {
        Self {
            output_dir: None,
            collision: CollisionPolicy::AutoRename,
            protect_source: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversionOptions {
    /// Quality setting (1..=100) for lossy encoders such as JPEG and WebP.
    pub quality: Option<u8>,
    /// Optional target width / max width in pixels.
    pub width: Option<u32>,
    /// Optional target height / max height in pixels.
    pub height: Option<u32>,
    /// Maintain aspect ratio when resizing.
    pub preserve_aspect: bool,
    /// Optional clockwise rotation in degrees (90, 180, 270) for raster images.
    #[serde(default)]
    pub rotate_deg: Option<u16>,
    /// Horizontal flip for raster images.
    #[serde(default)]
    pub flip_horizontal: bool,
    /// Vertical flip for raster images.
    #[serde(default)]
    pub flip_vertical: bool,
    /// Background RGB color used when flattening alpha onto non-alpha formats (default: white).
    #[serde(default)]
    pub background_rgb: Option<[u8; 3]>,
    /// Optional crop rectangle `[x, y, width, height]` in pixels for raster images.
    #[serde(default)]
    pub crop: Option<[u32; 4]>,
    /// Optional output bit depth for WAV audio (`16` or `24`).
    #[serde(default)]
    pub audio_bit_depth: Option<u16>,
    /// Optional target sample rate in Hz (e.g. `44100`, `48000`, `22050`) for audio export.
    #[serde(default)]
    pub audio_sample_rate: Option<u32>,
    /// Optional target channel count (`1` mono, `2` stereo) for audio export.
    #[serde(default)]
    pub audio_channels: Option<u16>,
    /// Optional zero-based worksheet index for multi-sheet spreadsheet export.
    #[serde(default)]
    pub sheet_index: Option<usize>,
    /// Optional subtitle timestamp shift in milliseconds.
    #[serde(default)]
    pub subtitle_shift_ms: Option<i64>,
    /// Optional subtitle frame-rate multiplier (e.g. `25.0 / 23.976`).
    #[serde(default)]
    pub subtitle_fps_scale: Option<f64>,
    /// Optional compression level (0..=9) for ZIP/GZIP/TAR.GZ archives.
    #[serde(default)]
    pub compression_level: Option<u8>,
    /// Optional landscape orientation for generated PDF documents.
    #[serde(default)]
    pub pdf_landscape: bool,
    /// Optional EXIF/XMP/TIFF metadata strip toggle for supported image targets.
    #[serde(default)]
    pub strip_metadata: bool,
    /// Optional per-file conflict policy override (`None` = inherit batch default).
    #[serde(default)]
    pub collision: Option<CollisionPolicy>,
}

impl Default for ConversionOptions {
    fn default() -> Self {
        Self {
            quality: Some(85),
            width: None,
            height: None,
            preserve_aspect: true,
            rotate_deg: None,
            flip_horizontal: false,
            flip_vertical: false,
            background_rgb: None,
            crop: None,
            audio_bit_depth: None,
            audio_sample_rate: None,
            audio_channels: None,
            sheet_index: None,
            subtitle_shift_ms: None,
            subtitle_fps_scale: None,
            compression_level: None,
            pdf_landscape: false,
            strip_metadata: false,
            collision: None,
        }
    }
}

impl ConversionOptions {
    /// Returns a compact human-readable summary of non-default options for queue/history display.
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if let Some(q) = self.quality {
            parts.push(format!("Q{q}%"));
        }
        if let Some(w) = self.width {
            parts.push(format!("{w}px"));
        }
        if let Some(deg) = self.rotate_deg.filter(|&d| d % 360 != 0) {
            parts.push(format!("{deg}°"));
        }
        if self.flip_horizontal {
            parts.push("FlipH".to_string());
        }
        if self.flip_vertical {
            parts.push("FlipV".to_string());
        }
        if let Some([x, y, w, h]) = self.crop {
            parts.push(format!("Crop {w}x{h}@{x},{y}"));
        }
        if let Some(bits) = self.audio_bit_depth {
            parts.push(format!("{bits}-bit"));
        }
        if let Some(sr) = self.audio_sample_rate {
            parts.push(format!("{sr}Hz"));
        }
        if let Some(ch) = self.audio_channels {
            parts.push(if ch == 1 {
                "Mono".to_string()
            } else {
                format!("{ch}ch")
            });
        }
        if let Some(idx) = self.sheet_index {
            parts.push(format!("Sheet {}", idx + 1));
        }
        if let Some(ms) = self.subtitle_shift_ms.filter(|&v| v != 0) {
            parts.push(format!("{ms:+}ms"));
        }
        if let Some(lvl) = self.compression_level {
            parts.push(format!("L{lvl}"));
        }
        if self.pdf_landscape {
            parts.push("Landscape".to_string());
        }
        if self.strip_metadata {
            parts.push("StripMeta".to_string());
        }
        if let Some(c) = self.collision {
            parts.push(format!("{c:?}"));
        }
        parts.join(" · ")
    }

    pub fn resolve_collision(&self, default: CollisionPolicy) -> CollisionPolicy {
        self.collision.unwrap_or(default)
    }
}

/// Shared batch-level defaults layered beneath each file's independent overrides.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchDefaults {
    pub quality: u8,
    pub max_width: Option<u32>,
    pub collision: CollisionPolicy,
    pub output_dir: Option<PathBuf>,
}

impl Default for BatchDefaults {
    fn default() -> Self {
        Self {
            quality: 85,
            max_width: None,
            collision: CollisionPolicy::AutoRename,
            output_dir: None,
        }
    }
}

/// Per-file configuration layered on top of [`BatchDefaults`].
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ConversionConfig {
    pub target_format: Option<crate::FileFormat>,
    pub overrides: Option<ConversionOptions>,
}

impl ConversionConfig {
    pub fn resolve_options(&self, defaults: &BatchDefaults) -> ConversionOptions {
        self.overrides.clone().unwrap_or_else(|| ConversionOptions {
            quality: Some(defaults.quality),
            width: defaults.max_width,
            ..Default::default()
        })
    }

    pub fn is_overridden(&self) -> bool {
        self.overrides.is_some()
    }

    pub fn reset_to_default(&mut self) {
        self.overrides = None;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WarningSeverity {
    Info,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConversionWarning {
    pub code: String,
    pub severity: WarningSeverity,
    pub message: String,
}

impl ConversionWarning {
    pub fn info(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            severity: WarningSeverity::Info,
            message: message.into(),
        }
    }

    pub fn warning(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            severity: WarningSeverity::Warning,
            message: message.into(),
        }
    }
}
