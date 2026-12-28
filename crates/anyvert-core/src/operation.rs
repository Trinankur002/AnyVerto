use serde::{Deserialize, Serialize};
use std::path::PathBuf;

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
}

impl Default for ConversionOptions {
    fn default() -> Self {
        Self {
            quality: Some(85),
            width: None,
            height: None,
            preserve_aspect: true,
        }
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
