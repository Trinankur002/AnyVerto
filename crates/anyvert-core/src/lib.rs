pub mod error;
pub mod format;
pub mod model;
pub mod operation;
pub mod safety;

pub use error::{AnyvertError, Result};
pub use format::{FileFormat, FormatCategory};
pub use model::{
    AppConfig, CapabilityArity, ConversionJob, ConversionResult, EngineCapability,
    EngineDescriptor, FileEntry, JobStatus, ProgressEvent,
};
pub use operation::{
    CollisionPolicy, ConversionOptions, ConversionWarning, Operation, OutputPolicy, WarningSeverity,
};
pub use safety::{
    AtomicStage, PlannedOutput, ensure_safe_parent_dir, is_reserved_windows_name, plan_output_path,
    sanitize_filename_stem, to_extended_length_path,
};
