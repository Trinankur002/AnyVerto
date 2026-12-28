use std::path::PathBuf;
use thiserror::Error;

pub type Result<T> = std::result::Result<T, AnyvertError>;

#[derive(Debug, Error)]
pub enum AnyvertError {
    #[error("file not found: {path}")]
    FileNotFound { path: PathBuf },

    #[error("path is not a regular file: {path}")]
    NotAFile { path: PathBuf },

    #[error("unsupported conversion: {from} -> {to} ({reason})")]
    UnsupportedConversion {
        from: String,
        to: String,
        reason: String,
    },

    #[error("no available engine supports operation '{operation}' for format '{format}'")]
    EngineNotFound { operation: String, format: String },

    #[error("refusing to overwrite existing file: {path}")]
    WouldOverwrite { path: PathBuf },

    #[error("refusing to overwrite source file: {path}")]
    WouldOverwriteSource { path: PathBuf },

    #[error("invalid output path '{path}': {reason}")]
    InvalidPath { path: PathBuf, reason: String },

    #[error("operation cancelled")]
    Cancelled,

    #[error("invalid option '{name}': {reason}")]
    InvalidOption { name: String, reason: String },

    #[error("empty output produced for '{path}'")]
    EmptyOutput { path: PathBuf },

    #[error("image processing failed for '{path}': {message}")]
    ImageError { path: PathBuf, message: String },

    #[error("I/O error on '{path}': {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

impl AnyvertError {
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }
}
