pub mod archive_engine;
pub mod audio_engine;
pub mod data_markup_engine;
pub mod dedup;
pub mod history;
pub mod image_engine;
pub mod office_writer;
pub mod optimize_engine;
pub mod pdf_engine;
pub mod pdf_merge;
pub mod rename;
pub mod service;
pub mod smart_actions;
pub mod text_engine;

pub use archive_engine::{
    PureArchiveEngine, create_7z, create_tar, create_zip, extract_7z_safe, extract_container_media,
    extract_container_text, extract_tar_safe, extract_zip_safe, rejoin_file_chunks,
    split_file_chunks,
};
pub use audio_engine::{NativeAudioEngine, decode_audio_to_i16};
pub use data_markup_engine::DataMarkupEngine;
pub use dedup::{DuplicateGroup, Sha256, find_duplicates, sha256_file};
pub use history::{
    HistoryRecord, LocalStore, PersistedSettings, default_concurrency, now_timestamp_display,
};
pub use image_engine::RasterImageEngine;
pub use office_writer::NativeOfficeWriter;
pub use optimize_engine::{optimize_png_lossless, strip_image_metadata};
pub use pdf_engine::{
    PdfInfo, extract_pdf_images, inspect_pdf, merge_pdfs, split_pdf_pages, strip_pdf_metadata,
};
pub use pdf_merge::combine_images_to_pdf;
pub use rename::{RenameItem, apply_rename_plan, plan_sequential_rename, undo_rename_plan};
pub use service::{AnyvertService, BatchSummary};
pub use smart_actions::{SmartAction, evaluate_smart_actions};
pub use text_engine::{merge_csv_files, merge_text_files};
