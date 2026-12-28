pub mod dedup;
pub mod external_engines;
pub mod history;
pub mod image_engine;
pub mod pdf_merge;
pub mod rename;
pub mod service;
pub mod smart_actions;
pub mod text_engine;

pub use dedup::{DuplicateGroup, Sha256, find_duplicates, sha256_file};
pub use external_engines::{
    ExternalToolStatus, FfmpegEngine, LibreOfficeEngine, PandocEngine, SevenZipEngine,
    discover_7zip, discover_all_external_tools, discover_ffmpeg, discover_ffprobe,
    discover_libreoffice, discover_pandoc,
};
pub use history::{
    HistoryRecord, LocalStore, PersistedSettings, default_concurrency, now_timestamp_display,
};
pub use image_engine::RasterImageEngine;
pub use pdf_merge::combine_images_to_pdf;
pub use rename::{RenameItem, apply_rename_plan, plan_sequential_rename, undo_rename_plan};
pub use service::{AnyvertService, BatchSummary};
pub use smart_actions::{SmartAction, evaluate_smart_actions};
pub use text_engine::{merge_csv_files, merge_text_files};
