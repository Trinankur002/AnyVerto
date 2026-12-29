pub mod error;
pub mod format;
pub mod model;
pub mod operation;
pub mod safety;

pub use error::{AnyvertError, Result};
pub use format::{FileFormat, FormatCapabilities, FormatCategory};
pub use model::{
    AppConfig, CapabilityArity, ConversionEdgeDescriptor, ConversionJob, ConversionResult,
    EngineCapability, EngineDescriptor, FileEntry, JobStatus, ProgressEvent,
};
pub use operation::{
    BatchDefaults, CollisionPolicy, ConversionConfig, ConversionFidelity, ConversionOptions,
    ConversionWarning, Operation, OperationSemantic, OutputPolicy, WarningSeverity,
};
pub use safety::{
    AtomicStage, DEFAULT_MAX_MEMORY_FILE_BYTES, PlannedOutput, ensure_safe_parent_dir,
    is_reserved_windows_name, normalize_path_key, plan_output_path, plan_output_path_set,
    read_file_bounded, read_to_string_bounded, sanitize_filename_stem, to_extended_length_path,
};
