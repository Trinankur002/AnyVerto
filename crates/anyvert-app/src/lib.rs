pub mod archive_engine;
pub mod audio_engine;
pub mod data_markup_engine;
pub mod dedup;
pub mod ebook_engine;
pub mod history;
pub mod image_engine;
pub mod logging;
pub mod mesh_gis_font_engine;
pub mod office_writer;
pub mod optimize_engine;
pub mod pdf_engine;
pub mod pdf_merge;
pub mod rename;
pub mod service;
pub mod smart_actions;
pub mod text_engine;
pub mod vector_engine;
pub mod video_engine;

pub use archive_engine::{
    ArchiveEntryInfo, ArchiveIntegrityReport, PureArchiveEngine, TarCompression,
    compress_stream_bytes, create_7z, create_cbz, create_tar, create_zip, decompress_stream_bytes,
    decompress_stream_file, extract_7z_safe, extract_container_media, extract_container_text,
    extract_rar_safe, extract_tar_safe, extract_zip_safe, list_archive_entries, rejoin_file_chunks,
    split_file_chunks, verify_archive_integrity,
};
pub use audio_engine::{
    AudioInfo, NativeAudioEngine, decode_audio_to_i16, extract_audio_waveform, inspect_audio,
    mix_channels, resample_audio_linear,
};
pub use data_markup_engine::{
    DataMarkupEngine, list_spreadsheet_sheets, parse_csv_rfc4180, transcode_text_encoding,
};
pub use dedup::{DuplicateGroup, Sha256, find_duplicates, sha256_file};
pub use ebook_engine::{EbookDocumentEngine, EpubInfo, inspect_epub, rtf_to_text};
pub use history::{
    AppearanceMode, ConversionPreset, HistoryRecord, LocalStore, OutputMode, PersistedSettings,
    SessionQueueItem, ThemePreset, default_concurrency, now_timestamp_display,
};
pub use image_engine::{RasterImageEngine, create_contact_sheet, decode_jxl, split_tiff_pages};
pub use logging::{install_panic_hook, log_error, log_info, log_warn, logs_dir};
pub use mesh_gis_font_engine::{
    FontConvertEngine, FontInfo, GisInfo, GisVectorEngine, Mesh3dEngine, MeshInfo, inspect_font,
    inspect_gis, inspect_mesh, sfnt_to_woff, unpack_ttc_faces, woff_to_sfnt,
};
pub use office_writer::{NativeOfficeWriter, write_markdown_pdf, write_text_pdf};
pub use optimize_engine::{
    ImageMetadataInfo, inspect_image_metadata, optimize_png_lossless, strip_image_metadata,
};
pub use pdf_engine::{
    PdfInfo, extract_pdf_images, extract_pdf_text, inspect_pdf, merge_pdfs, rotate_pdf_pages,
    split_pdf_pages, strip_pdf_metadata,
};
pub use pdf_merge::combine_images_to_pdf;
pub use rename::{RenameItem, apply_rename_plan, plan_sequential_rename, undo_rename_plan};
pub use service::{AnyvertService, BatchSummary};
pub use smart_actions::{SmartAction, evaluate_smart_actions};
pub use text_engine::{merge_csv_files, merge_text_files};
pub use vector_engine::{VectorPdfEngine, convert_svg_bytes_to_pdf, dxf_to_svg};
pub use video_engine::{VideoContainerInfo, inspect_video_container};
