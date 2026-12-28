use crate::{
    ConversionFidelity, ConversionOptions, ConversionWarning, FileFormat, Operation,
    OperationSemantic, OutputPolicy,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Ready,
    Queued,
    Running,
    Succeeded,
    Failed,
    Skipped,
    Cancelled,
}

impl JobStatus {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Ready => "Ready",
            Self::Queued => "Queued",
            Self::Running => "Running",
            Self::Succeeded => "Done",
            Self::Failed => "Failed",
            Self::Skipped => "Skipped",
            Self::Cancelled => "Cancelled",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub id: u64,
    pub path: PathBuf,
    pub filename: String,
    pub extension: String,
    pub size_bytes: u64,
    pub modified_unix_secs: Option<i64>,
    pub modified_display: String,
    pub detected_format: FileFormat,
    pub extension_format: FileFormat,
    pub mime_type: Option<String>,
    pub extension_matches: bool,
    pub selected: bool,
    pub target_format: Option<FileFormat>,
    pub status: JobStatus,
    pub warnings: Vec<ConversionWarning>,
    pub output_path: Option<PathBuf>,
    pub output_size_bytes: Option<u64>,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityArity {
    Single,
    Batch,
    MergeManyToOne,
    SplitOneToMany,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversionEdgeDescriptor {
    pub source: FileFormat,
    pub target: FileFormat,
    pub semantic: OperationSemantic,
    pub fidelity: ConversionFidelity,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineCapability {
    pub operation: Operation,
    pub input_formats: Vec<FileFormat>,
    pub output_formats: Vec<FileFormat>,
    /// Optional explicit directed edges. When non-empty, the registry uses these instead of
    /// assuming the full Cartesian product `input_formats × output_formats`.
    #[serde(default)]
    pub edges: Vec<ConversionEdgeDescriptor>,
    pub arity: CapabilityArity,
    pub supports_resize: bool,
    pub supports_quality: bool,
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineDescriptor {
    pub id: String,
    pub name: String,
    pub version: String,
    pub license: String,
    pub external_dependencies: Vec<String>,
    pub supports_batch: bool,
    pub supports_merge: bool,
    pub supports_split: bool,
    pub available: bool,
    pub capabilities: Vec<EngineCapability>,
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversionJob {
    pub file_id: u64,
    pub source_path: PathBuf,
    pub source_format: FileFormat,
    pub target_format: FileFormat,
    pub options: ConversionOptions,
    pub output_policy: OutputPolicy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversionResult {
    pub file_id: u64,
    pub source_path: PathBuf,
    pub output_path: Option<PathBuf>,
    pub status: JobStatus,
    pub output_size_bytes: Option<u64>,
    pub warnings: Vec<ConversionWarning>,
    pub error_message: Option<String>,
    pub renamed_from_collision: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProgressEvent {
    BatchStarted {
        total: usize,
    },
    JobStarted {
        file_id: u64,
        index: usize,
        total: usize,
        filename: String,
    },
    JobFinished {
        index: usize,
        total: usize,
        result: ConversionResult,
    },
    BatchFinished {
        succeeded: usize,
        failed: usize,
        skipped: usize,
        cancelled: usize,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub output_policy: OutputPolicy,
    pub default_options: ConversionOptions,
    pub log_level: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            output_policy: OutputPolicy::default(),
            default_options: ConversionOptions::default(),
            log_level: "info".to_string(),
        }
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    let b = bytes as f64;
    if b >= GIB {
        format!("{:.2} GB", b / GIB)
    } else if b >= MIB {
        format!("{:.2} MB", b / MIB)
    } else if b >= KIB {
        format!("{:.1} KB", b / KIB)
    } else {
        format!("{bytes} B")
    }
}
