use anyvert_core::{
    AnyvertError, AtomicStage, CapabilityArity, ConversionEdgeDescriptor, ConversionFidelity,
    ConversionJob, ConversionWarning, EngineCapability, EngineDescriptor, FileFormat, Operation,
    OperationSemantic, Result, to_extended_length_path,
};
use anyvert_registry::ConversionEngine;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use lzma_rust2::{LzmaReader, LzmaWriter, XzReader, XzWriter};
use quick_xml::Reader as XmlReader;
use quick_xml::events::Event as XmlEvent;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::combine_images_to_pdf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveEntryInfo {
    pub name: String,
    pub size_bytes: u64,
    pub compressed_bytes: Option<u64>,
    pub is_dir: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchiveIntegrityReport {
    pub format: String,
    pub entry_count: usize,
    pub total_uncompressed_bytes: u64,
    pub valid: bool,
    pub error: Option<String>,
}

/// Pure-Rust engine for ZIP, 7Z, TAR, TAR.GZ, TAR.XZ, single-stream GZIP/XZ/LZMA/Brotli,
/// CBZ/CBT -> PDF, and Office/EPUB text extraction. Zero external `7z.exe` or `pandoc.exe` required.
pub struct PureArchiveEngine;

impl PureArchiveEngine {
    pub const fn new() -> Self {
        Self
    }
}

impl Default for PureArchiveEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ConversionEngine for PureArchiveEngine {
    fn descriptor(&self) -> EngineDescriptor {
        let archive_inputs = [
            FileFormat::Zip,
            FileFormat::SevenZip,
            FileFormat::Tar,
            FileFormat::TarGz,
            FileFormat::TarXz,
            FileFormat::TarBz2,
            FileFormat::Rar,
        ];
        let archive_outputs = [
            FileFormat::Zip,
            FileFormat::SevenZip,
            FileFormat::Tar,
            FileFormat::TarGz,
            FileFormat::TarXz,
        ];
        let mut repack_edges = Vec::new();
        for &src in &archive_inputs {
            for &dst in &archive_outputs {
                repack_edges.push(ConversionEdgeDescriptor {
                    source: src,
                    target: dst,
                    semantic: OperationSemantic::ArchiveRepack,
                    fidelity: ConversionFidelity::WithLimitations,
                    notes: Some(if src == FileFormat::Rar {
                        "Read-only RAR4/RAR5 extract via UnRAR, repacked safely".to_string()
                    } else if src == FileFormat::TarBz2 {
                        "Read-only TAR.BZ2 extract via pure-Rust bzip2-rs, repacked safely"
                            .to_string()
                    } else if src == dst {
                        "Repacks archive safely".to_string()
                    } else {
                        "Extracts to temp staging and re-archives (Zip-Slip guarded)".to_string()
                    }),
                });
            }
        }

        let extract_inputs = vec![
            FileFormat::Docx,
            FileFormat::Pptx,
            FileFormat::Odt,
            FileFormat::Epub,
        ];
        let extract_edges = extract_inputs
            .iter()
            .map(|&src| ConversionEdgeDescriptor {
                source: src,
                target: FileFormat::Text,
                semantic: OperationSemantic::TextExtract,
                fidelity: ConversionFidelity::ExtractOnly,
                notes: Some("Extracts plain text from ZIP/XML container via quick-xml".to_string()),
            })
            .collect();

        let comic_inputs = vec![FileFormat::Cbz, FileFormat::Cbt, FileFormat::Cbr];
        let comic_edges = comic_inputs
            .iter()
            .map(|&src| ConversionEdgeDescriptor {
                source: src,
                target: FileFormat::Pdf,
                semantic: OperationSemantic::DocumentRender,
                fidelity: ConversionFidelity::WithLimitations,
                notes: Some("Assembles images sorted alphabetically into PDF 1.4".to_string()),
            })
            .collect();

        let stream_inputs = vec![
            FileFormat::Gzip,
            FileFormat::Xz,
            FileFormat::Lzma,
            FileFormat::Lz4,
            FileFormat::Brotli,
            FileFormat::Zstd,
            FileFormat::Bz2,
        ];
        let stream_outputs = vec![
            FileFormat::Gzip,
            FileFormat::Xz,
            FileFormat::Lzma,
            FileFormat::Lz4,
            FileFormat::Brotli,
        ];
        let mut stream_edges = Vec::new();
        for &src in &stream_inputs {
            for &dst in &stream_outputs {
                stream_edges.push(ConversionEdgeDescriptor {
                    source: src,
                    target: dst,
                    semantic: if src == dst {
                        OperationSemantic::Compress
                    } else {
                        OperationSemantic::ArchiveRepack
                    },
                    fidelity: ConversionFidelity::Lossless,
                    notes: Some(if matches!(src, FileFormat::Zstd | FileFormat::Bz2) {
                        "Pure-Rust decompress and recompress losslessly".to_string()
                    } else {
                        "Recompresses single-file stream losslessly".to_string()
                    }),
                });
            }
        }
        // Any plain file (e.g. Text/JSON/CSV/XML) can be compressed to GZIP/XZ/LZMA/Brotli
        for &src in &[
            FileFormat::Text,
            FileFormat::Json,
            FileFormat::Csv,
            FileFormat::Xml,
        ] {
            for &dst in &stream_outputs {
                stream_edges.push(ConversionEdgeDescriptor {
                    source: src,
                    target: dst,
                    semantic: OperationSemantic::Compress,
                    fidelity: ConversionFidelity::Lossless,
                    notes: Some("Single-stream lossless compression".to_string()),
                });
            }
        }

        EngineDescriptor {
            id: "rust-archive".to_string(),
            name: "Pure-Rust Archive, Compression & Container Engine".to_string(),
            version: "0.2.0".to_string(),
            license: "MIT / Apache-2.0".to_string(),
            external_dependencies: Vec::new(),
            supports_batch: true,
            supports_merge: true,
            supports_split: true,
            available: true,
            capabilities: vec![
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: archive_inputs.to_vec(),
                    output_formats: archive_outputs.to_vec(),
                    edges: repack_edges,
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Zip-Slip traversal paths are rejected automatically.".to_string(),
                        "7Z creation/extraction via sevenz-rust2; XZ/LZMA via lzma-rust2.".to_string(),
                        "RAR4/RAR5 is read/extract only via statically compiled UnRAR (creating RAR is proprietary).".to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: extract_inputs,
                    output_formats: vec![FileFormat::Text],
                    edges: extract_edges,
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Extracts readable text directly from ZIP/XML containers (pure Rust quick-xml)."
                            .to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: comic_inputs,
                    output_formats: vec![FileFormat::Pdf],
                    edges: comic_edges,
                    arity: CapabilityArity::Single,
                    supports_resize: false,
                    supports_quality: true,
                    limitations: vec![
                        "Assembles comic archive images sorted alphabetically into PDF."
                            .to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: vec![
                        FileFormat::Gzip,
                        FileFormat::Xz,
                        FileFormat::Lzma,
                        FileFormat::Lz4,
                        FileFormat::Brotli,
                        FileFormat::Zstd,
                        FileFormat::Bz2,
                        FileFormat::Text,
                        FileFormat::Json,
                        FileFormat::Csv,
                        FileFormat::Xml,
                    ],
                    output_formats: stream_outputs,
                    edges: stream_edges,
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Single-stream lossless compression/recompression.".to_string(),
                    ],
                },
            ],
            limitations: vec!["100% pure Rust — zero external applications required.".to_string()],
        }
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
        let is_archive_in = |f: FileFormat| {
            matches!(
                f,
                FileFormat::Zip
                    | FileFormat::SevenZip
                    | FileFormat::Tar
                    | FileFormat::TarGz
                    | FileFormat::TarXz
                    | FileFormat::TarBz2
                    | FileFormat::Rar
            )
        };
        let is_archive_out = |f: FileFormat| {
            matches!(
                f,
                FileFormat::Zip
                    | FileFormat::SevenZip
                    | FileFormat::Tar
                    | FileFormat::TarGz
                    | FileFormat::TarXz
            )
        };
        let is_stream_in = |f: FileFormat| {
            matches!(
                f,
                FileFormat::Gzip
                    | FileFormat::Xz
                    | FileFormat::Lzma
                    | FileFormat::Lz4
                    | FileFormat::Brotli
                    | FileFormat::Zstd
                    | FileFormat::Bz2
            )
        };
        let is_stream_out = |f: FileFormat| {
            matches!(
                f,
                FileFormat::Gzip
                    | FileFormat::Xz
                    | FileFormat::Lzma
                    | FileFormat::Lz4
                    | FileFormat::Brotli
            )
        };

        if is_archive_in(job.source_format) && is_archive_out(job.target_format) {
            let tmp = tempfile::tempdir().map_err(|e| AnyvertError::io(&job.source_path, e))?;
            match job.source_format {
                FileFormat::Zip => {
                    extract_zip_safe_cancellable(&job.source_path, tmp.path(), Some(cancel))?
                }
                FileFormat::SevenZip => {
                    extract_7z_safe_cancellable(&job.source_path, tmp.path(), Some(cancel))?
                }
                FileFormat::Rar => {
                    extract_rar_safe_cancellable(&job.source_path, tmp.path(), Some(cancel))?
                }
                FileFormat::Tar => extract_tar_safe_cancellable(
                    &job.source_path,
                    tmp.path(),
                    TarCompression::None,
                    Some(cancel),
                )?,
                FileFormat::TarGz => extract_tar_safe_cancellable(
                    &job.source_path,
                    tmp.path(),
                    TarCompression::Gzip,
                    Some(cancel),
                )?,
                FileFormat::TarXz => extract_tar_safe_cancellable(
                    &job.source_path,
                    tmp.path(),
                    TarCompression::Xz,
                    Some(cancel),
                )?,
                FileFormat::TarBz2 => extract_tar_safe_cancellable(
                    &job.source_path,
                    tmp.path(),
                    TarCompression::Bzip2,
                    Some(cancel),
                )?,
                _ => unreachable!(),
            }
            if cancel.load(Ordering::Relaxed) {
                return Err(AnyvertError::Cancelled);
            }
            let entries: Vec<PathBuf> = collect_top_entries(tmp.path())?;
            let level = job.options.compression_level.map(|l| l.min(9));
            match job.target_format {
                FileFormat::Zip => create_zip_with_level(&entries, staging_path, level)?,
                FileFormat::SevenZip => create_7z(&entries, staging_path)?,
                FileFormat::Tar => create_tar(&entries, staging_path, TarCompression::None)?,
                FileFormat::TarGz => {
                    create_tar_with_level(&entries, staging_path, TarCompression::Gzip, level)?
                }
                FileFormat::TarXz => create_tar(&entries, staging_path, TarCompression::Xz)?,
                _ => unreachable!(),
            }
            return Ok(Vec::new());
        }

        if is_stream_out(job.target_format) {
            let level = job.options.compression_level.map(|l| l.min(9));
            if is_stream_in(job.source_format) {
                let reader = open_stream_decoder(&job.source_path, job.source_format)?;
                let mut limited = reader.take(MAX_STREAM_DECOMPRESSED_BYTES + 1);
                let mut counting = LimitCheckReader {
                    inner: &mut limited,
                    read_bytes: 0,
                    max_bytes: MAX_STREAM_DECOMPRESSED_BYTES,
                    fmt: job.source_format,
                };
                compress_stream_reader_with_level(
                    &mut counting,
                    None,
                    staging_path,
                    job.target_format,
                    level,
                    Some(cancel),
                )?;
            } else {
                // Stream directly from disk in 64 KiB chunks (zero whole-file RAM allocation).
                let file = File::open(to_extended_length_path(&job.source_path))
                    .map_err(|e| AnyvertError::io(&job.source_path, e))?;
                let len = file.metadata().ok().map(|m| m.len());
                let mut reader = BufReader::new(file);
                compress_stream_reader_with_level(
                    &mut reader,
                    len,
                    staging_path,
                    job.target_format,
                    level,
                    Some(cancel),
                )?;
            }
            return Ok(Vec::new());
        }

        match (job.source_format, job.target_format) {
            (
                FileFormat::Docx | FileFormat::Pptx | FileFormat::Odt | FileFormat::Epub,
                FileFormat::Text,
            ) => {
                let text = extract_container_text(&job.source_path, job.source_format)?;
                fs::write(staging_path, text).map_err(|e| AnyvertError::io(staging_path, e))?;
                Ok(Vec::new())
            }
            (FileFormat::Cbz, FileFormat::Pdf) => {
                let tmp = tempfile::tempdir().map_err(|e| AnyvertError::io(&job.source_path, e))?;
                extract_zip_safe_cancellable(&job.source_path, tmp.path(), Some(cancel))?;
                if cancel.load(Ordering::Relaxed) {
                    return Err(AnyvertError::Cancelled);
                }
                let mut imgs = Vec::new();
                collect_images_sorted(tmp.path(), &mut imgs);
                imgs.sort();
                let staged_pdf = tmp.path().join("comic.pdf");
                let (_sz, warns) = combine_images_to_pdf(
                    &imgs,
                    &staged_pdf,
                    job.options.quality.unwrap_or(85),
                    job.options.width,
                    false,
                )?;
                fs::copy(&staged_pdf, staging_path)
                    .map_err(|e| AnyvertError::io(staging_path, e))?;
                Ok(warns)
            }
            (FileFormat::Cbt, FileFormat::Pdf) => {
                let tmp = tempfile::tempdir().map_err(|e| AnyvertError::io(&job.source_path, e))?;
                extract_tar_safe_cancellable(
                    &job.source_path,
                    tmp.path(),
                    TarCompression::None,
                    Some(cancel),
                )?;
                if cancel.load(Ordering::Relaxed) {
                    return Err(AnyvertError::Cancelled);
                }
                let mut imgs = Vec::new();
                collect_images_sorted(tmp.path(), &mut imgs);
                imgs.sort();
                let staged_pdf = tmp.path().join("comic.pdf");
                let (_sz, warns) = combine_images_to_pdf(
                    &imgs,
                    &staged_pdf,
                    job.options.quality.unwrap_or(85),
                    job.options.width,
                    false,
                )?;
                fs::copy(&staged_pdf, staging_path)
                    .map_err(|e| AnyvertError::io(staging_path, e))?;
                Ok(warns)
            }
            (FileFormat::Cbr, FileFormat::Pdf) => {
                let tmp = tempfile::tempdir().map_err(|e| AnyvertError::io(&job.source_path, e))?;
                extract_rar_safe_cancellable(&job.source_path, tmp.path(), Some(cancel))?;
                if cancel.load(Ordering::Relaxed) {
                    return Err(AnyvertError::Cancelled);
                }
                let mut imgs = Vec::new();
                collect_images_sorted(tmp.path(), &mut imgs);
                imgs.sort();
                let staged_pdf = tmp.path().join("comic.pdf");
                let (_sz, warns) = combine_images_to_pdf(
                    &imgs,
                    &staged_pdf,
                    job.options.quality.unwrap_or(85),
                    job.options.width,
                    false,
                )?;
                fs::copy(&staged_pdf, staging_path)
                    .map_err(|e| AnyvertError::io(staging_path, e))?;
                Ok(warns)
            }
            (from, to) => Err(AnyvertError::UnsupportedConversion {
                from: from.display_name().to_string(),
                to: to.display_name().to_string(),
                reason: "pair not supported by pure-Rust archive engine".to_string(),
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TarCompression {
    None,
    Gzip,
    Xz,
    Bzip2,
}

/// Validates an archive entry path against Zip-Slip directory traversal and NTFS ADS attacks.
fn safe_join_entry(dest_root: &Path, entry_name: &str) -> Result<PathBuf> {
    if entry_name.contains('\0') {
        return Err(AnyvertError::InvalidPath {
            path: PathBuf::from(entry_name),
            reason: "archive entry contains null byte".to_string(),
        });
    }
    let p = Path::new(entry_name);
    let mut out = dest_root.to_path_buf();
    for comp in p.components() {
        match comp {
            Component::Normal(part) => {
                let part_str = part.to_string_lossy();
                if part_str.contains(':') {
                    return Err(AnyvertError::InvalidPath {
                        path: PathBuf::from(entry_name),
                        reason: "archive entry contains colon (NTFS stream / drive prefix blocked)"
                            .to_string(),
                    });
                }
                out.push(part);
            }
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(AnyvertError::InvalidPath {
                    path: PathBuf::from(entry_name),
                    reason: "archive entry attempts path traversal (Zip-Slip blocked)".to_string(),
                });
            }
        }
    }
    Ok(out)
}

pub fn compress_stream_bytes(raw: &[u8], destination: &Path, fmt: FileFormat) -> Result<()> {
    compress_stream_bytes_with_level(raw, destination, fmt, None)
}

pub fn compress_stream_bytes_with_level(
    raw: &[u8],
    destination: &Path,
    fmt: FileFormat,
    level: Option<u8>,
) -> Result<()> {
    let mut cursor = io::Cursor::new(raw);
    compress_stream_reader_with_level(
        &mut cursor,
        Some(raw.len() as u64),
        destination,
        fmt,
        level,
        None,
    )
}

fn copy_stream_cancellable(
    reader: &mut dyn Read,
    writer: &mut dyn Write,
    destination: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<()> {
    let mut buf = [0u8; 64 * 1024];
    loop {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(AnyvertError::Cancelled);
        }
        let n = reader
            .read(&mut buf)
            .map_err(|e| AnyvertError::io(destination, e))?;
        if n == 0 {
            break;
        }
        writer
            .write_all(&buf[..n])
            .map_err(|e| AnyvertError::io(destination, e))?;
    }
    Ok(())
}

pub fn compress_stream_reader_with_level(
    reader: &mut dyn Read,
    known_len: Option<u64>,
    destination: &Path,
    fmt: FileFormat,
    level: Option<u8>,
    cancel: Option<&AtomicBool>,
) -> Result<()> {
    let file = File::create(destination).map_err(|e| AnyvertError::io(destination, e))?;
    let map_err = |e: io::Error| AnyvertError::io(destination, e);
    match fmt {
        FileFormat::Gzip => {
            let comp = level
                .map(|l| Compression::new(l.min(9) as u32))
                .unwrap_or_default();
            let mut enc = GzEncoder::new(file, comp);
            copy_stream_cancellable(reader, &mut enc, destination, cancel)?;
            enc.finish().map_err(map_err)?;
        }
        FileFormat::Xz => {
            let mut enc = XzWriter::new(file, lzma_rust2::XzOptions::default()).map_err(|e| {
                AnyvertError::ImageError {
                    path: destination.to_path_buf(),
                    message: format!("XZ init failed: {e}"),
                }
            })?;
            copy_stream_cancellable(reader, &mut enc, destination, cancel)?;
            enc.finish().map_err(map_err)?;
        }
        FileFormat::Lzma => {
            let mut enc =
                LzmaWriter::new_use_header(file, &lzma_rust2::LzmaOptions::default(), known_len)
                    .map_err(|e| AnyvertError::ImageError {
                        path: destination.to_path_buf(),
                        message: format!("LZMA init failed: {e}"),
                    })?;
            copy_stream_cancellable(reader, &mut enc, destination, cancel)?;
            enc.finish().map_err(map_err)?;
        }
        FileFormat::Lz4 => {
            let mut enc = lz4_flex::frame::FrameEncoder::new(file);
            copy_stream_cancellable(reader, &mut enc, destination, cancel)?;
            enc.finish().map_err(|e| AnyvertError::ImageError {
                path: destination.to_path_buf(),
                message: format!("LZ4 finish failed: {e}"),
            })?;
        }
        FileFormat::Brotli => {
            let mut enc = brotli::CompressorWriter::new(file, 4096, 5, 22);
            copy_stream_cancellable(reader, &mut enc, destination, cancel)?;
            enc.flush().map_err(map_err)?;
        }
        other => {
            return Err(AnyvertError::InvalidOption {
                name: "format".to_string(),
                reason: format!("not a single-stream compression format: {other}"),
            });
        }
    }
    Ok(())
}

const MAX_LZMA_MEM_LIMIT_BYTES: u32 = 256 * 1024 * 1024;
const MAX_STREAM_DECOMPRESSED_BYTES: u64 = 1024 * 1024 * 1024;
const MAX_ARCHIVE_ENTRIES: usize = 100_000;
const MAX_ARCHIVE_EXTRACTED_BYTES: u64 = 10 * 1024 * 1024 * 1024;
const MAX_ARCHIVE_COMPRESSION_RATIO: u64 = 200;
const RATIO_CHECK_MIN_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Debug, Default)]
struct ExtractionGuard {
    archive_size: u64,
    entries: usize,
    total_bytes: u64,
}

impl ExtractionGuard {
    fn new(archive_path: &Path) -> Self {
        let archive_size = fs::metadata(to_extended_length_path(archive_path))
            .map(|m| m.len())
            .unwrap_or(0);
        Self {
            archive_size,
            entries: 0,
            total_bytes: 0,
        }
    }

    fn check_entry(&mut self, archive_path: &Path) -> Result<()> {
        self.entries += 1;
        if self.entries > MAX_ARCHIVE_ENTRIES {
            return Err(AnyvertError::InvalidOption {
                name: "archive".to_string(),
                reason: format!(
                    "archive '{}' exceeds maximum entry limit ({MAX_ARCHIVE_ENTRIES})",
                    archive_path.display()
                ),
            });
        }
        Ok(())
    }

    fn record_bytes(&mut self, archive_path: &Path, added: u64) -> Result<()> {
        self.total_bytes = self.total_bytes.saturating_add(added);
        if self.total_bytes > MAX_ARCHIVE_EXTRACTED_BYTES {
            return Err(AnyvertError::InvalidOption {
                name: "archive".to_string(),
                reason: format!(
                    "archive '{}' exceeds maximum extracted size limit (10 GiB; possible zip bomb)",
                    archive_path.display()
                ),
            });
        }
        if self.archive_size > 0
            && self.total_bytes >= RATIO_CHECK_MIN_BYTES
            && self.total_bytes / self.archive_size.max(1) > MAX_ARCHIVE_COMPRESSION_RATIO
        {
            return Err(AnyvertError::InvalidOption {
                name: "archive".to_string(),
                reason: format!(
                    "archive '{}' exceeds maximum compression ratio ({MAX_ARCHIVE_COMPRESSION_RATIO}:1; possible zip bomb)",
                    archive_path.display()
                ),
            });
        }
        Ok(())
    }
}

fn copy_bounded_cancellable(
    reader: &mut dyn Read,
    writer: &mut dyn Write,
    archive_path: &Path,
    target: &Path,
    guard: &mut ExtractionGuard,
    cancel: Option<&AtomicBool>,
) -> Result<()> {
    let mut buf = [0u8; 64 * 1024];
    loop {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(AnyvertError::Cancelled);
        }
        let n = reader
            .read(&mut buf)
            .map_err(|e| AnyvertError::io(target, e))?;
        if n == 0 {
            break;
        }
        guard.record_bytes(archive_path, n as u64)?;
        writer
            .write_all(&buf[..n])
            .map_err(|e| AnyvertError::io(target, e))?;
    }
    Ok(())
}

struct LimitCheckReader<'a> {
    inner: &'a mut dyn Read,
    read_bytes: u64,
    max_bytes: u64,
    fmt: FileFormat,
}

impl Read for LimitCheckReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.read_bytes = self.read_bytes.saturating_add(n as u64);
        if self.read_bytes > self.max_bytes {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "decompressed {} stream exceeds {} MiB safety limit",
                    self.fmt.display_name(),
                    self.max_bytes / (1024 * 1024)
                ),
            ));
        }
        Ok(n)
    }
}

fn open_stream_decoder(source: &Path, fmt: FileFormat) -> Result<Box<dyn Read>> {
    let file =
        File::open(to_extended_length_path(source)).map_err(|e| AnyvertError::io(source, e))?;
    match fmt {
        FileFormat::Gzip => Ok(Box::new(GzDecoder::new(file))),
        FileFormat::Xz => Ok(Box::new(XzReader::new(file, false))),
        FileFormat::Lzma => {
            let dec =
                LzmaReader::new_mem_limit(file, MAX_LZMA_MEM_LIMIT_BYTES, None).map_err(|e| {
                    AnyvertError::ImageError {
                        path: source.to_path_buf(),
                        message: format!("invalid LZMA header: {e}"),
                    }
                })?;
            Ok(Box::new(dec))
        }
        FileFormat::Lz4 => Ok(Box::new(lz4_flex::frame::FrameDecoder::new(file))),
        FileFormat::Zstd => {
            let dec = ruzstd::decoding::StreamingDecoder::new(file).map_err(|e| {
                AnyvertError::ImageError {
                    path: source.to_path_buf(),
                    message: format!("invalid ZSTD frame: {e}"),
                }
            })?;
            Ok(Box::new(dec))
        }
        FileFormat::Bz2 => Ok(Box::new(bzip2_rs::DecoderReader::new(file))),
        FileFormat::Brotli => Ok(Box::new(brotli::Decompressor::new(file, 4096))),
        other => Err(AnyvertError::InvalidOption {
            name: "format".to_string(),
            reason: format!("not a single-stream compression format: {other}"),
        }),
    }
}

pub fn decompress_stream_bytes(source: &Path, fmt: FileFormat) -> Result<Vec<u8>> {
    let reader = open_stream_decoder(source, fmt)?;
    let mut out = Vec::new();
    let mut limited = reader.take(MAX_STREAM_DECOMPRESSED_BYTES + 1);
    limited
        .read_to_end(&mut out)
        .map_err(|e| AnyvertError::ImageError {
            path: source.to_path_buf(),
            message: format!("failed to decompress {}: {e}", fmt.display_name()),
        })?;
    if out.len() as u64 > MAX_STREAM_DECOMPRESSED_BYTES {
        return Err(AnyvertError::InvalidOption {
            name: "stream".to_string(),
            reason: format!(
                "decompressed {} stream exceeds 1 GiB safety limit",
                fmt.display_name()
            ),
        });
    }
    Ok(out)
}

/// Decompresses a single-stream file (`.gz`, `.xz`, `.lzma`, `.br`) atomically.
pub fn decompress_stream_file(source: &Path, destination: &Path, fmt: FileFormat) -> Result<u64> {
    let bytes = decompress_stream_bytes(source, fmt)?;
    let stage = AtomicStage::create(destination)?;
    fs::write(stage.temp_path(), &bytes).map_err(|e| AnyvertError::io(destination, e))?;
    stage.commit(false)
}

/// Lists entries inside a ZIP/CBZ, 7Z, TAR, TAR.GZ, TAR.XZ, or CBT archive without extracting.
pub fn list_archive_entries(archive_path: &Path, fmt: FileFormat) -> Result<Vec<ArchiveEntryInfo>> {
    let ext_path = to_extended_length_path(archive_path);
    match fmt {
        FileFormat::Zip | FileFormat::Cbz | FileFormat::Kmz => {
            let file = File::open(&ext_path).map_err(|e| AnyvertError::io(archive_path, e))?;
            let mut archive = ZipArchive::new(file).map_err(|e| AnyvertError::ImageError {
                path: archive_path.to_path_buf(),
                message: format!("invalid ZIP archive: {e}"),
            })?;
            let mut list = Vec::with_capacity(archive.len());
            for i in 0..archive.len() {
                let entry = archive.by_index(i).map_err(|e| AnyvertError::ImageError {
                    path: archive_path.to_path_buf(),
                    message: e.to_string(),
                })?;
                let name = entry
                    .name()
                    .map(|s| s.into_owned())
                    .unwrap_or_else(|_| "<invalid utf-8>".to_string());
                list.push(ArchiveEntryInfo {
                    name,
                    size_bytes: entry.size(),
                    compressed_bytes: Some(entry.compressed_size()),
                    is_dir: entry.is_dir(),
                });
            }
            Ok(list)
        }
        FileFormat::SevenZip => {
            let mut list = Vec::new();
            sevenz_rust2::decompress_file_with_extract_fn(
                &ext_path,
                Path::new("."),
                |entry, _, _| {
                    list.push(ArchiveEntryInfo {
                        name: entry.name().to_string(),
                        size_bytes: entry.size(),
                        compressed_bytes: None,
                        is_dir: entry.is_directory(),
                    });
                    Ok(true)
                },
            )
            .map_err(|e| AnyvertError::ImageError {
                path: archive_path.to_path_buf(),
                message: format!("invalid 7z archive: {e}"),
            })?;
            Ok(list)
        }
        FileFormat::Tar
        | FileFormat::Cbt
        | FileFormat::TarGz
        | FileFormat::TarXz
        | FileFormat::TarBz2 => {
            let file = File::open(&ext_path).map_err(|e| AnyvertError::io(archive_path, e))?;
            let reader: Box<dyn Read> = match fmt {
                FileFormat::TarGz => Box::new(GzDecoder::new(file)),
                FileFormat::TarXz => Box::new(XzReader::new(file, false)),
                FileFormat::TarBz2 => Box::new(bzip2_rs::DecoderReader::new(file)),
                _ => Box::new(file),
            };
            let mut archive = tar::Archive::new(reader);
            let mut list = Vec::new();
            for entry_res in archive
                .entries()
                .map_err(|e| AnyvertError::io(archive_path, e))?
            {
                let entry = entry_res.map_err(|e| AnyvertError::io(archive_path, e))?;
                let name = entry
                    .path()
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default();
                list.push(ArchiveEntryInfo {
                    name,
                    size_bytes: entry.size(),
                    compressed_bytes: None,
                    is_dir: entry.header().entry_type().is_dir(),
                });
            }
            Ok(list)
        }
        FileFormat::Rar | FileFormat::Cbr => {
            let mut archive = unrar::Archive::new(archive_path)
                .open_for_listing()
                .map_err(|e| AnyvertError::ImageError {
                    path: archive_path.to_path_buf(),
                    message: format!("invalid RAR archive: {e}"),
                })?;
            let mut list = Vec::new();
            while let Some(header) =
                archive
                    .read_header()
                    .map_err(|e| AnyvertError::ImageError {
                        path: archive_path.to_path_buf(),
                        message: format!("failed to read RAR header: {e}"),
                    })?
            {
                let e = header.entry();
                list.push(ArchiveEntryInfo {
                    name: e.filename.to_string_lossy().into_owned(),
                    size_bytes: e.unpacked_size,
                    compressed_bytes: None,
                    is_dir: e.is_directory(),
                });
                archive = header.skip().map_err(|e| AnyvertError::ImageError {
                    path: archive_path.to_path_buf(),
                    message: format!("failed to advance RAR archive: {e}"),
                })?;
            }
            Ok(list)
        }
        other => Err(AnyvertError::InvalidOption {
            name: "format".to_string(),
            reason: format!("archive listing not supported for {}", other.display_name()),
        }),
    }
}

/// Verifies archive integrity by streaming every entry through its decompressor to `io::sink()`
/// with `ExtractionGuard` zip-bomb limits enabled.
pub fn verify_archive_integrity(
    archive_path: &Path,
    fmt: FileFormat,
) -> Result<ArchiveIntegrityReport> {
    let ext_path = to_extended_length_path(archive_path);
    let mut entry_count = 0usize;
    let mut total_bytes = 0u64;
    let mut guard = ExtractionGuard::new(archive_path);

    let check: Result<()> = (|| match fmt {
        FileFormat::Zip | FileFormat::Cbz | FileFormat::Kmz => {
            let file = File::open(&ext_path).map_err(|e| AnyvertError::io(archive_path, e))?;
            let mut archive = ZipArchive::new(file).map_err(|e| AnyvertError::ImageError {
                path: archive_path.to_path_buf(),
                message: e.to_string(),
            })?;
            for i in 0..archive.len() {
                guard.check_entry(archive_path)?;
                let mut entry = archive.by_index(i).map_err(|e| AnyvertError::ImageError {
                    path: archive_path.to_path_buf(),
                    message: e.to_string(),
                })?;
                if !entry.is_dir() {
                    let prev = guard.total_bytes;
                    copy_bounded_cancellable(
                        &mut entry,
                        &mut io::sink(),
                        archive_path,
                        archive_path,
                        &mut guard,
                        None,
                    )?;
                    total_bytes += guard.total_bytes - prev;
                }
                entry_count += 1;
            }
            Ok(())
        }
        FileFormat::SevenZip => {
            let mut guard_err: Option<AnyvertError> = None;
            let res = sevenz_rust2::decompress_file_with_extract_fn(
                &ext_path,
                Path::new("."),
                |entry, reader, _| {
                    if let Err(err) = guard.check_entry(archive_path) {
                        guard_err = Some(err);
                        return Err(sevenz_rust2::Error::Other(
                            "archive exceeds safety entry limit".into(),
                        ));
                    }
                    if !entry.is_directory() {
                        let prev = guard.total_bytes;
                        if let Err(err) = copy_bounded_cancellable(
                            reader,
                            &mut io::sink(),
                            archive_path,
                            archive_path,
                            &mut guard,
                            None,
                        ) {
                            guard_err = Some(err);
                            return Err(sevenz_rust2::Error::Other(
                                "archive exceeds safety limits".into(),
                            ));
                        }
                        total_bytes += guard.total_bytes - prev;
                    }
                    entry_count += 1;
                    Ok(true)
                },
            );
            if let Some(err) = guard_err {
                return Err(err);
            }
            res.map_err(|e| AnyvertError::ImageError {
                path: archive_path.to_path_buf(),
                message: e.to_string(),
            })?;
            Ok(())
        }
        FileFormat::Tar
        | FileFormat::Cbt
        | FileFormat::TarGz
        | FileFormat::TarXz
        | FileFormat::TarBz2 => {
            let file = File::open(&ext_path).map_err(|e| AnyvertError::io(archive_path, e))?;
            let reader: Box<dyn Read> = match fmt {
                FileFormat::TarGz => Box::new(GzDecoder::new(file)),
                FileFormat::TarXz => Box::new(XzReader::new(file, false)),
                FileFormat::TarBz2 => Box::new(bzip2_rs::DecoderReader::new(file)),
                _ => Box::new(file),
            };
            let mut archive = tar::Archive::new(reader);
            for entry_res in archive
                .entries()
                .map_err(|e| AnyvertError::io(archive_path, e))?
            {
                guard.check_entry(archive_path)?;
                let mut entry = entry_res.map_err(|e| AnyvertError::io(archive_path, e))?;
                if !entry.header().entry_type().is_dir() {
                    let prev = guard.total_bytes;
                    copy_bounded_cancellable(
                        &mut entry,
                        &mut io::sink(),
                        archive_path,
                        archive_path,
                        &mut guard,
                        None,
                    )?;
                    total_bytes += guard.total_bytes - prev;
                }
                entry_count += 1;
            }
            Ok(())
        }
        FileFormat::Rar | FileFormat::Cbr => {
            let mut archive = unrar::Archive::new(archive_path)
                .open_for_processing()
                .map_err(|e| AnyvertError::ImageError {
                    path: archive_path.to_path_buf(),
                    message: format!("invalid RAR archive: {e}"),
                })?;
            while let Some(header) =
                archive
                    .read_header()
                    .map_err(|e| AnyvertError::ImageError {
                        path: archive_path.to_path_buf(),
                        message: format!("failed to read RAR header: {e}"),
                    })?
            {
                let e = header.entry();
                if !e.is_directory() {
                    total_bytes += e.unpacked_size;
                }
                entry_count += 1;
                archive = header.test().map_err(|e| AnyvertError::ImageError {
                    path: archive_path.to_path_buf(),
                    message: format!("RAR integrity check failed: {e}"),
                })?;
            }
            Ok(())
        }
        other => Err(AnyvertError::InvalidOption {
            name: "format".to_string(),
            reason: format!(
                "integrity verification not supported for {}",
                other.display_name()
            ),
        }),
    })();

    Ok(match check {
        Ok(()) => ArchiveIntegrityReport {
            format: fmt.display_name().to_string(),
            entry_count,
            total_uncompressed_bytes: total_bytes,
            valid: true,
            error: None,
        },
        Err(err) => ArchiveIntegrityReport {
            format: fmt.display_name().to_string(),
            entry_count,
            total_uncompressed_bytes: total_bytes,
            valid: false,
            error: Some(err.to_string()),
        },
    })
}

pub fn create_zip(sources: &[PathBuf], destination: &Path) -> Result<()> {
    create_zip_with_level(sources, destination, None)
}

pub fn create_zip_with_level(
    sources: &[PathBuf],
    destination: &Path,
    level: Option<u8>,
) -> Result<()> {
    let file = File::create(destination).map_err(|e| AnyvertError::io(destination, e))?;
    let mut zip = ZipWriter::new(file);
    let mut opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    if let Some(lvl) = level {
        opts = opts.compression_level(Some(lvl.min(9) as i64));
    }

    for src in sources {
        let base_name = src
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if src.is_file() {
            zip.start_file(&base_name, opts)
                .map_err(|e| AnyvertError::ImageError {
                    path: src.clone(),
                    message: e.to_string(),
                })?;
            let mut f =
                File::open(to_extended_length_path(src)).map_err(|e| AnyvertError::io(src, e))?;
            io::copy(&mut f, &mut zip).map_err(|e| AnyvertError::io(destination, e))?;
        } else if src.is_dir() {
            add_dir_to_zip(&mut zip, src, &base_name, opts)?;
        }
    }
    zip.finish().map_err(|e| AnyvertError::ImageError {
        path: destination.to_path_buf(),
        message: e.to_string(),
    })?;
    Ok(())
}

/// Bundles image files into a CBZ comic book archive (sorted by filename).
pub fn create_cbz(images: &[PathBuf], destination: &Path) -> Result<u64> {
    if images.is_empty() {
        return Err(AnyvertError::InvalidOption {
            name: "images".to_string(),
            reason: "at least one image is required to build a CBZ".to_string(),
        });
    }
    let mut sorted = images.to_vec();
    sorted.sort();
    let stage = AtomicStage::create(destination)?;
    create_zip(&sorted, stage.temp_path())?;
    stage.commit(false)
}

fn add_dir_to_zip<W: Write + io::Seek>(
    zip: &mut ZipWriter<W>,
    dir: &Path,
    prefix: &str,
    opts: SimpleFileOptions,
) -> Result<()> {
    for entry in fs::read_dir(dir)
        .map_err(|e| AnyvertError::io(dir, e))?
        .flatten()
    {
        let path = entry.path();
        let name = format!("{}/{}", prefix, entry.file_name().to_string_lossy());
        if path.is_file() {
            zip.start_file(&name, opts)
                .map_err(|e| AnyvertError::ImageError {
                    path: path.clone(),
                    message: e.to_string(),
                })?;
            let mut f = File::open(&path).map_err(|e| AnyvertError::io(&path, e))?;
            io::copy(&mut f, zip).map_err(|e| AnyvertError::io(&path, e))?;
        } else if path.is_dir() {
            add_dir_to_zip(zip, &path, &name, opts)?;
        }
    }
    Ok(())
}

pub fn extract_zip_safe(archive_path: &Path, out_dir: &Path) -> Result<()> {
    extract_zip_safe_cancellable(archive_path, out_dir, None)
}

pub fn extract_zip_safe_cancellable(
    archive_path: &Path,
    out_dir: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<()> {
    fs::create_dir_all(to_extended_length_path(out_dir))
        .map_err(|e| AnyvertError::io(out_dir, e))?;
    let file = File::open(to_extended_length_path(archive_path))
        .map_err(|e| AnyvertError::io(archive_path, e))?;
    let mut archive = ZipArchive::new(file).map_err(|e| AnyvertError::ImageError {
        path: archive_path.to_path_buf(),
        message: format!("invalid ZIP archive: {e}"),
    })?;

    let mut guard = ExtractionGuard::new(archive_path);
    for i in 0..archive.len() {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(AnyvertError::Cancelled);
        }
        guard.check_entry(archive_path)?;
        let mut entry = archive.by_index(i).map_err(|e| AnyvertError::ImageError {
            path: archive_path.to_path_buf(),
            message: e.to_string(),
        })?;
        let entry_name = entry
            .name()
            .map_err(|e| AnyvertError::ImageError {
                path: archive_path.to_path_buf(),
                message: format!("invalid entry name: {e}"),
            })?
            .into_owned();
        let target = safe_join_entry(out_dir, &entry_name)?;
        if entry.is_dir() {
            fs::create_dir_all(to_extended_length_path(&target))
                .map_err(|e| AnyvertError::io(&target, e))?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(to_extended_length_path(parent))
                    .map_err(|e| AnyvertError::io(parent, e))?;
            }
            let mut out = File::create(to_extended_length_path(&target))
                .map_err(|e| AnyvertError::io(&target, e))?;
            copy_bounded_cancellable(
                &mut entry,
                &mut out,
                archive_path,
                &target,
                &mut guard,
                cancel,
            )?;
        }
    }
    Ok(())
}

pub fn create_tar(
    sources: &[PathBuf],
    destination: &Path,
    compression: TarCompression,
) -> Result<()> {
    create_tar_with_level(sources, destination, compression, None)
}

pub fn create_tar_with_level(
    sources: &[PathBuf],
    destination: &Path,
    compression: TarCompression,
    level: Option<u8>,
) -> Result<()> {
    fn append_all<W: Write>(builder: &mut tar::Builder<W>, sources: &[PathBuf]) -> Result<()> {
        for src in sources {
            let name = src
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            if src.is_file() {
                builder
                    .append_path_with_name(src, &name)
                    .map_err(|e| AnyvertError::io(src, e))?;
            } else if src.is_dir() {
                builder
                    .append_dir_all(&name, src)
                    .map_err(|e| AnyvertError::io(src, e))?;
            }
        }
        Ok(())
    }

    let file = File::create(destination).map_err(|e| AnyvertError::io(destination, e))?;
    match compression {
        TarCompression::None => {
            let mut builder = tar::Builder::new(file);
            append_all(&mut builder, sources)?;
            builder
                .finish()
                .map_err(|e| AnyvertError::io(destination, e))?;
        }
        TarCompression::Gzip => {
            let comp = level
                .map(|l| Compression::new(l.min(9) as u32))
                .unwrap_or_default();
            let enc = GzEncoder::new(file, comp);
            let mut builder = tar::Builder::new(enc);
            append_all(&mut builder, sources)?;
            let enc = builder
                .into_inner()
                .map_err(|e| AnyvertError::io(destination, e))?;
            enc.finish().map_err(|e| AnyvertError::io(destination, e))?;
        }
        TarCompression::Xz => {
            let enc = XzWriter::new(file, lzma_rust2::XzOptions::default()).map_err(|e| {
                AnyvertError::ImageError {
                    path: destination.to_path_buf(),
                    message: format!("XZ init failed: {e}"),
                }
            })?;
            let mut builder = tar::Builder::new(enc);
            append_all(&mut builder, sources)?;
            let enc = builder
                .into_inner()
                .map_err(|e| AnyvertError::io(destination, e))?;
            enc.finish().map_err(|e| AnyvertError::io(destination, e))?;
        }
        TarCompression::Bzip2 => {
            return Err(AnyvertError::InvalidOption {
                name: "compression".to_string(),
                reason: "TAR.BZ2 is read-only in pure-Rust bzip2-rs; write ZIP, 7Z, TAR.GZ, or TAR.XZ instead.".to_string(),
            });
        }
    }
    Ok(())
}

pub fn create_7z(sources: &[PathBuf], destination: &Path) -> Result<()> {
    let file = File::create(destination).map_err(|e| AnyvertError::io(destination, e))?;
    let mut writer =
        sevenz_rust2::ArchiveWriter::new(file).map_err(|e| AnyvertError::ImageError {
            path: destination.to_path_buf(),
            message: format!("failed to initialize 7z archive: {e}"),
        })?;

    for src in sources {
        let base_name = src
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if src.is_file() {
            let entry = sevenz_rust2::ArchiveEntry::from_path(src, base_name);
            let f =
                File::open(to_extended_length_path(src)).map_err(|e| AnyvertError::io(src, e))?;
            writer
                .push_archive_entry(entry, Some(f))
                .map_err(|e| AnyvertError::ImageError {
                    path: src.clone(),
                    message: format!("failed to add file to 7z: {e}"),
                })?;
        } else if src.is_dir() {
            add_dir_to_7z(&mut writer, src, &base_name)?;
        }
    }

    writer.finish().map_err(|e| AnyvertError::ImageError {
        path: destination.to_path_buf(),
        message: format!("failed to finalize 7z archive: {e}"),
    })?;
    Ok(())
}

fn add_dir_to_7z<W: Write + io::Seek>(
    writer: &mut sevenz_rust2::ArchiveWriter<W>,
    dir: &Path,
    prefix: &str,
) -> Result<()> {
    let dir_entry = sevenz_rust2::ArchiveEntry::from_path(dir, prefix.to_string());
    writer
        .push_archive_entry::<&[u8]>(dir_entry, None)
        .map_err(|e| AnyvertError::ImageError {
            path: dir.to_path_buf(),
            message: format!("failed to add directory to 7z: {e}"),
        })?;

    for entry in fs::read_dir(dir)
        .map_err(|e| AnyvertError::io(dir, e))?
        .flatten()
    {
        let path = entry.path();
        let name = format!("{}/{}", prefix, entry.file_name().to_string_lossy());
        if path.is_file() {
            let arch_entry = sevenz_rust2::ArchiveEntry::from_path(&path, name);
            let f = File::open(to_extended_length_path(&path))
                .map_err(|e| AnyvertError::io(&path, e))?;
            writer
                .push_archive_entry(arch_entry, Some(f))
                .map_err(|e| AnyvertError::ImageError {
                    path: path.clone(),
                    message: format!("failed to add file to 7z: {e}"),
                })?;
        } else if path.is_dir() {
            add_dir_to_7z(writer, &path, &name)?;
        }
    }
    Ok(())
}

/// Extracts a RAR4/RAR5 archive safely (Zip-Slip guarded) via statically compiled UnRAR.
/// Note: RAR creation is proprietary and intentionally unsupported.
pub fn extract_rar_safe(archive_path: &Path, out_dir: &Path) -> Result<()> {
    extract_rar_safe_cancellable(archive_path, out_dir, None)
}

pub fn extract_rar_safe_cancellable(
    archive_path: &Path,
    out_dir: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<()> {
    fs::create_dir_all(to_extended_length_path(out_dir))
        .map_err(|e| AnyvertError::io(out_dir, e))?;
    let mut guard = ExtractionGuard::new(archive_path);
    let mut archive = unrar::Archive::new(archive_path)
        .open_for_processing()
        .map_err(|e| AnyvertError::ImageError {
            path: archive_path.to_path_buf(),
            message: format!("failed to open RAR archive: {e}"),
        })?;
    while let Some(header) = archive
        .read_header()
        .map_err(|e| AnyvertError::ImageError {
            path: archive_path.to_path_buf(),
            message: format!("failed to read RAR header: {e}"),
        })?
    {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(AnyvertError::Cancelled);
        }
        guard.check_entry(archive_path)?;
        let entry_name = header.entry().filename.to_string_lossy().into_owned();
        let target = safe_join_entry(out_dir, &entry_name)?;
        if header.entry().is_directory() {
            fs::create_dir_all(to_extended_length_path(&target))
                .map_err(|e| AnyvertError::io(&target, e))?;
            archive = header.skip().map_err(|e| AnyvertError::ImageError {
                path: archive_path.to_path_buf(),
                message: format!("failed to skip RAR directory entry: {e}"),
            })?;
        } else {
            guard.record_bytes(archive_path, header.entry().unpacked_size)?;
            if let Some(parent) = target.parent() {
                fs::create_dir_all(to_extended_length_path(parent))
                    .map_err(|e| AnyvertError::io(parent, e))?;
            }
            archive = header
                .extract_to(to_extended_length_path(&target))
                .map_err(|e| AnyvertError::ImageError {
                    path: archive_path.to_path_buf(),
                    message: format!("failed to extract RAR entry '{entry_name}': {e}"),
                })?;
        }
    }
    Ok(())
}

pub fn extract_7z_safe(archive_path: &Path, out_dir: &Path) -> Result<()> {
    extract_7z_safe_cancellable(archive_path, out_dir, None)
}

pub fn extract_7z_safe_cancellable(
    archive_path: &Path,
    out_dir: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<()> {
    fs::create_dir_all(to_extended_length_path(out_dir))
        .map_err(|e| AnyvertError::io(out_dir, e))?;
    let mut guard = ExtractionGuard::new(archive_path);
    let mut guard_err: Option<AnyvertError> = None;
    let res = sevenz_rust2::decompress_file_with_extract_fn(
        to_extended_length_path(archive_path),
        out_dir,
        |entry, reader, _dest_path| {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                guard_err = Some(AnyvertError::Cancelled);
                return Err(sevenz_rust2::Error::Other("cancelled".into()));
            }
            if let Err(err) = guard.check_entry(archive_path) {
                guard_err = Some(err);
                return Err(sevenz_rust2::Error::Other(
                    "archive exceeds safety entry limit".into(),
                ));
            }
            let name = entry.name();
            let target = match safe_join_entry(out_dir, name) {
                Ok(p) => p,
                Err(err) => {
                    guard_err = Some(err);
                    return Err(sevenz_rust2::Error::Other(
                        "archive entry attempts path traversal (Zip-Slip blocked)".into(),
                    ));
                }
            };
            if entry.is_directory() {
                fs::create_dir_all(to_extended_length_path(&target))?;
            } else {
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(to_extended_length_path(parent))?;
                }
                let mut out = File::create(to_extended_length_path(&target))?;
                if let Err(err) = copy_bounded_cancellable(
                    reader,
                    &mut out,
                    archive_path,
                    &target,
                    &mut guard,
                    cancel,
                ) {
                    guard_err = Some(err);
                    return Err(sevenz_rust2::Error::Other(
                        "archive extraction aborted".into(),
                    ));
                }
            }
            Ok(true)
        },
    );
    if let Some(err) = guard_err {
        return Err(err);
    }
    res.map_err(|e| AnyvertError::ImageError {
        path: archive_path.to_path_buf(),
        message: format!("invalid 7z archive: {e}"),
    })
}

pub fn extract_tar_safe(
    archive_path: &Path,
    out_dir: &Path,
    compression: TarCompression,
) -> Result<()> {
    extract_tar_safe_cancellable(archive_path, out_dir, compression, None)
}

pub fn extract_tar_safe_cancellable(
    archive_path: &Path,
    out_dir: &Path,
    compression: TarCompression,
    cancel: Option<&AtomicBool>,
) -> Result<()> {
    fs::create_dir_all(to_extended_length_path(out_dir))
        .map_err(|e| AnyvertError::io(out_dir, e))?;
    let mut guard = ExtractionGuard::new(archive_path);
    let file = File::open(to_extended_length_path(archive_path))
        .map_err(|e| AnyvertError::io(archive_path, e))?;
    let reader: Box<dyn Read> = match compression {
        TarCompression::None => Box::new(file),
        TarCompression::Gzip => Box::new(GzDecoder::new(file)),
        TarCompression::Xz => Box::new(XzReader::new(file, false)),
        TarCompression::Bzip2 => Box::new(bzip2_rs::DecoderReader::new(file)),
    };
    let mut archive = tar::Archive::new(reader);
    for entry_res in archive
        .entries()
        .map_err(|e| AnyvertError::io(archive_path, e))?
    {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(AnyvertError::Cancelled);
        }
        guard.check_entry(archive_path)?;
        let mut entry = entry_res.map_err(|e| AnyvertError::io(archive_path, e))?;
        let rel = entry
            .path()
            .map_err(|e| AnyvertError::io(archive_path, e))?
            .to_string_lossy()
            .into_owned();
        let target = safe_join_entry(out_dir, &rel)?;
        if entry.header().entry_type().is_dir() {
            fs::create_dir_all(to_extended_length_path(&target))
                .map_err(|e| AnyvertError::io(&target, e))?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(to_extended_length_path(parent))
                    .map_err(|e| AnyvertError::io(parent, e))?;
            }
            let mut out = File::create(to_extended_length_path(&target))
                .map_err(|e| AnyvertError::io(&target, e))?;
            copy_bounded_cancellable(
                &mut entry,
                &mut out,
                archive_path,
                &target,
                &mut guard,
                cancel,
            )?;
        }
    }
    Ok(())
}

/// Extracts readable plain text from ZIP+XML containers (`DOCX`, `PPTX`, `ODT`, `EPUB`)
/// using `quick-xml` so numeric entities and attribute quotes are handled accurately.
pub fn extract_container_text(path: &Path, fmt: FileFormat) -> Result<String> {
    let file = File::open(to_extended_length_path(path)).map_err(|e| AnyvertError::io(path, e))?;
    let mut archive = ZipArchive::new(file).map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: format!("invalid container ZIP: {e}"),
    })?;

    let mut targets: Vec<String> = Vec::new();
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i)
            && let Ok(raw_name) = entry.name()
        {
            let name = raw_name.to_string();
            let take = match fmt {
                FileFormat::Docx => name == "word/document.xml",
                FileFormat::Pptx => name.starts_with("ppt/slides/slide") && name.ends_with(".xml"),
                FileFormat::Odt => name == "content.xml",
                FileFormat::Epub => name.ends_with(".xhtml") || name.ends_with(".html"),
                _ => false,
            };
            if take {
                targets.push(name);
            }
        }
    }
    targets.sort();

    let mut sections = Vec::new();
    for name in targets {
        if let Ok(mut entry) = archive.by_name(&name) {
            let mut xml = String::new();
            if entry.read_to_string(&mut xml).is_ok() {
                sections.push(extract_xml_text(&xml));
            }
        }
    }
    Ok(sections.join("\n\n"))
}

fn extract_xml_text(xml: &str) -> String {
    let mut reader = XmlReader::from_str(xml);
    let mut out = String::new();
    loop {
        match reader.read_event() {
            Ok(XmlEvent::Text(e)) => {
                let decoded = e.xml_content(quick_xml::XmlVersion::Implicit1_0);
                out.push_str(&decoded);
            }
            Ok(XmlEvent::GeneralRef(e)) => {
                let raw = e.as_ref();
                let ch = match raw {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    s if s.starts_with("#x") || s.starts_with("#X") => {
                        u32::from_str_radix(&s[2..], 16)
                            .ok()
                            .and_then(char::from_u32)
                    }
                    s if s.starts_with('#') => s[1..].parse::<u32>().ok().and_then(char::from_u32),
                    _ => None,
                };
                if let Some(c) = ch {
                    out.push(c);
                }
            }
            Ok(XmlEvent::Empty(ref e)) => {
                let name = e.name();
                if matches!(name.as_ref(), "w:br" | "br" | "text:line-break") {
                    out.push('\n');
                }
            }
            Ok(XmlEvent::End(ref e)) => {
                let name = e.name();
                if matches!(
                    name.as_ref(),
                    "w:p" | "text:p" | "p" | "a:p" | "h1" | "h2" | "h3" | "li" | "div"
                ) {
                    out.push('\n');
                }
            }
            Ok(XmlEvent::Eof) | Err(_) => break,
            _ => {}
        }
    }
    out.trim_end().to_string()
}

/// Extracts embedded media files (e.g., `word/media/*`, `ppt/media/*`, `Pictures/*`) from Office/EPUB,
/// safely resolving duplicate filenames instead of overwriting.
pub fn extract_container_media(path: &Path, out_dir: &Path) -> Result<usize> {
    fs::create_dir_all(to_extended_length_path(out_dir))
        .map_err(|e| AnyvertError::io(out_dir, e))?;
    let file = File::open(to_extended_length_path(path)).map_err(|e| AnyvertError::io(path, e))?;
    let mut archive = ZipArchive::new(file).map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;

    let mut guard = ExtractionGuard::new(path);
    let mut used: HashSet<String> = HashSet::new();
    let mut count = 0usize;
    for i in 0..archive.len() {
        guard.check_entry(path)?;
        let mut entry = archive.by_index(i).map_err(|e| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: e.to_string(),
        })?;
        let name = entry
            .name()
            .map_err(|e| AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: format!("invalid entry name: {e}"),
            })?
            .to_string();
        if !entry.is_dir()
            && (name.starts_with("word/media/")
                || name.starts_with("ppt/media/")
                || name.starts_with("xl/media/")
                || name.starts_with("Pictures/"))
            && let Some(fname) = Path::new(&name).file_name()
        {
            let target = unique_media_target(out_dir, &fname.to_string_lossy(), &mut used);
            let mut out = File::create(to_extended_length_path(&target))
                .map_err(|e| AnyvertError::io(&target, e))?;
            copy_bounded_cancellable(&mut entry, &mut out, path, &target, &mut guard, None)?;
            count += 1;
        }
    }
    Ok(count)
}

fn unique_media_target(out_dir: &Path, raw_name: &str, used: &mut HashSet<String>) -> PathBuf {
    let p = Path::new(raw_name);
    let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or("media");
    let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("");
    let mut candidate = out_dir.join(raw_name);
    let mut key = raw_name.to_ascii_lowercase();
    let mut idx = 1u32;
    while used.contains(&key) || candidate.exists() {
        let next = if ext.is_empty() {
            format!("{stem} ({idx})")
        } else {
            format!("{stem} ({idx}).{ext}")
        };
        key = next.to_ascii_lowercase();
        candidate = out_dir.join(&next);
        idx += 1;
    }
    used.insert(key);
    candidate
}

/// Splits any file into numbered binary parts (`<name>.part001`, ...).
pub fn split_file_chunks(
    source: &Path,
    out_dir: &Path,
    chunk_bytes: usize,
) -> Result<Vec<PathBuf>> {
    let chunk_bytes = chunk_bytes.max(1024);
    fs::create_dir_all(to_extended_length_path(out_dir))
        .map_err(|e| AnyvertError::io(out_dir, e))?;
    let mut reader =
        File::open(to_extended_length_path(source)).map_err(|e| AnyvertError::io(source, e))?;
    let base = source
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());

    let mut parts = Vec::new();
    let mut buf = vec![0u8; chunk_bytes.min(1024 * 1024)];
    let mut part_idx = 1usize;
    loop {
        let mut written = 0usize;
        let part_path = out_dir.join(format!("{base}.part{part_idx:03}"));
        let mut part_file: Option<File> = None;

        while written < chunk_bytes {
            let want = (chunk_bytes - written).min(buf.len());
            let n = reader
                .read(&mut buf[..want])
                .map_err(|e| AnyvertError::io(source, e))?;
            if n == 0 {
                break;
            }
            let f = match part_file {
                Some(ref mut existing) => existing,
                None => {
                    let created = File::create(to_extended_length_path(&part_path))
                        .map_err(|e| AnyvertError::io(&part_path, e))?;
                    part_file.insert(created)
                }
            };
            f.write_all(&buf[..n])
                .map_err(|e| AnyvertError::io(&part_path, e))?;
            written += n;
        }
        if written == 0 {
            break;
        }
        parts.push(part_path);
        part_idx += 1;
    }
    Ok(parts)
}

/// Rejoins split binary parts atomically into `destination`.
pub fn rejoin_file_chunks(parts: &[PathBuf], destination: &Path) -> Result<u64> {
    let stage = AtomicStage::create(destination)?;
    {
        let mut out =
            File::create(stage.temp_path()).map_err(|e| AnyvertError::io(destination, e))?;
        for part in parts {
            let mut f =
                File::open(to_extended_length_path(part)).map_err(|e| AnyvertError::io(part, e))?;
            io::copy(&mut f, &mut out).map_err(|e| AnyvertError::io(destination, e))?;
        }
        out.flush().map_err(|e| AnyvertError::io(destination, e))?;
    }
    stage.commit(false)
}

fn collect_top_entries(dir: &Path) -> Result<Vec<PathBuf>> {
    Ok(fs::read_dir(dir)
        .map_err(|e| AnyvertError::io(dir, e))?
        .flatten()
        .map(|e| e.path())
        .collect())
}

fn collect_images_sorted(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_images_sorted(&p, out);
        } else if let Some(ext) = p.extension() {
            let fmt = FileFormat::from_extension(&ext.to_string_lossy());
            if matches!(
                fmt,
                FileFormat::Png
                    | FileFormat::Jpeg
                    | FileFormat::WebP
                    | FileFormat::Bmp
                    | FileFormat::Gif
            ) {
                out.push(p);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_lists_verifies_and_extracts_zip_and_blocks_zip_slip() {
        let dir = tempfile::tempdir().unwrap();
        let f1 = dir.path().join("hello.txt");
        fs::write(&f1, b"pure rust zip!").unwrap();
        let zip_path = dir.path().join("test.zip");
        create_zip(&[f1], &zip_path).unwrap();

        let listed = list_archive_entries(&zip_path, FileFormat::Zip).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].name, "hello.txt");

        let report = verify_archive_integrity(&zip_path, FileFormat::Zip).unwrap();
        assert!(report.valid);
        assert_eq!(report.entry_count, 1);

        let out = dir.path().join("out");
        extract_zip_safe(&zip_path, &out).unwrap();
        assert_eq!(fs::read(out.join("hello.txt")).unwrap(), b"pure rust zip!");

        // Zip-Slip & NTFS ADS guards
        assert!(safe_join_entry(&out, "../evil.txt").is_err());
        assert!(safe_join_entry(&out, "/abs/evil.txt").is_err());
        assert!(safe_join_entry(&out, "innocent.txt:hidden_stream").is_err());
        assert!(safe_join_entry(&out, "bad\0name.txt").is_err());

        // Zip-bomb guard (ratio & entry cap)
        let mut guard = ExtractionGuard {
            archive_size: 100,
            entries: 0,
            total_bytes: 0,
        };
        assert!(guard.record_bytes(&zip_path, 25 * 1024 * 1024).is_err());
        guard.entries = MAX_ARCHIVE_ENTRIES;
        assert!(guard.check_entry(&zip_path).is_err());

        // Real ZIP-bomb integration check (12 MiB of zeros compresses well above 200:1 ratio)
        let bomb_zip = dir.path().join("bomb.zip");
        {
            let file = File::create(&bomb_zip).unwrap();
            let mut zw = zip::ZipWriter::new(file);
            let opts = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            zw.start_file("zeros.bin", opts).unwrap();
            let chunk = vec![0u8; 1024 * 1024];
            for _ in 0..12 {
                zw.write_all(&chunk).unwrap();
            }
            zw.finish().unwrap();
        }
        let bomb_out = dir.path().join("bomb_out");
        let bomb_err = extract_zip_safe(&bomb_zip, &bomb_out).unwrap_err();
        assert!(
            bomb_err.to_string().contains("ratio") || bomb_err.to_string().contains("zip bomb"),
            "unexpected error for zip bomb: {bomb_err}"
        );

        let bomb_verify = verify_archive_integrity(&bomb_zip, FileFormat::Zip).unwrap();
        assert!(!bomb_verify.valid);
        assert!(bomb_verify.error.unwrap_or_default().contains("zip bomb"));

        // Oversized LZMA dictionary header (> 256 MiB cap) must be rejected cleanly
        let huge_lzma = dir.path().join("huge.lzma");
        let mut hdr = [0u8; 13];
        hdr[0] = 0x5d; // standard lc=3, lp=0, pb=2
        hdr[1..5].copy_from_slice(&u32::MAX.to_le_bytes()); // 4 GiB dictionary
        hdr[5..13].copy_from_slice(&16u64.to_le_bytes());
        fs::write(&huge_lzma, hdr).unwrap();
        assert!(decompress_stream_bytes(&huge_lzma, FileFormat::Lzma).is_err());
    }

    #[test]
    fn round_trips_tar_xz_and_stream_codecs() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("payload.txt");
        fs::write(&src, b"Hello AnyVert XZ/LZMA/Brotli/Gzip!").unwrap();

        let txz = dir.path().join("pack.tar.xz");
        create_tar(std::slice::from_ref(&src), &txz, TarCompression::Xz).unwrap();
        let out_dir = dir.path().join("txz_out");
        extract_tar_safe(&txz, &out_dir, TarCompression::Xz).unwrap();
        assert_eq!(
            fs::read(out_dir.join("payload.txt")).unwrap(),
            b"Hello AnyVert XZ/LZMA/Brotli/Gzip!"
        );

        let raw = fs::read(&src).unwrap();
        for fmt in [
            FileFormat::Gzip,
            FileFormat::Xz,
            FileFormat::Lzma,
            FileFormat::Lz4,
            FileFormat::Brotli,
        ] {
            let compressed = dir.path().join(format!("p.{}", fmt.extension()));
            compress_stream_bytes(&raw, &compressed, fmt).unwrap();
            let back = decompress_stream_bytes(&compressed, fmt).unwrap();
            assert_eq!(back, raw, "round-trip failed for {fmt}");
        }
    }

    #[test]
    fn decodes_xml_entities_cleanly() {
        let xml = r#"<w:p><w:r><w:t>Rock &amp; Roll &#x2014; It&#39;s &quot;great&quot;</w:t></w:r></w:p>"#;
        assert_eq!(extract_xml_text(xml), "Rock & Roll — It's \"great\"");
    }

    #[test]
    fn splits_and_rejoins_binary_file_losslessly() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("data.bin");
        let payload: Vec<u8> = (0..5000u32).map(|i| (i % 251) as u8).collect();
        fs::write(&src, &payload).unwrap();

        let parts_dir = dir.path().join("parts");
        let parts = split_file_chunks(&src, &parts_dir, 2048).unwrap();
        assert_eq!(parts.len(), 3);

        let rejoined = dir.path().join("rejoined.bin");
        rejoin_file_chunks(&parts, &rejoined).unwrap();
        assert_eq!(fs::read(&rejoined).unwrap(), payload);
    }

    #[test]
    fn creates_and_extracts_7z_natively() {
        let dir = tempfile::tempdir().unwrap();
        let f1 = dir.path().join("note.txt");
        let sub = dir.path().join("nested");
        fs::create_dir_all(&sub).unwrap();
        let f2 = sub.join("data.txt");
        fs::write(&f1, b"pure rust 7z!").unwrap();
        fs::write(&f2, b"nested payload").unwrap();

        let archive = dir.path().join("bundle.7z");
        create_7z(&[f1, sub], &archive).unwrap();
        assert!(archive.exists());

        let out = dir.path().join("out_7z");
        extract_7z_safe(&archive, &out).unwrap();
        assert_eq!(fs::read(out.join("note.txt")).unwrap(), b"pure rust 7z!");
        assert_eq!(
            fs::read(out.join("nested").join("data.txt")).unwrap(),
            b"nested payload"
        );
    }

    #[test]
    fn cooperative_cancellation_aborts_archive_extraction_and_streams() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("sample.txt");
        fs::write(&src, vec![b'A'; 4096]).unwrap();

        let zip_path = dir.path().join("pack.zip");
        create_zip(std::slice::from_ref(&src), &zip_path).unwrap();

        let canceled = AtomicBool::new(true);
        let zip_out = dir.path().join("zip_cancel");
        let err = extract_zip_safe_cancellable(&zip_path, &zip_out, Some(&canceled)).unwrap_err();
        assert!(matches!(err, AnyvertError::Cancelled));

        let txz_path = dir.path().join("pack.tar.xz");
        create_tar(std::slice::from_ref(&src), &txz_path, TarCompression::Xz).unwrap();
        let tar_out = dir.path().join("tar_cancel");
        let err =
            extract_tar_safe_cancellable(&txz_path, &tar_out, TarCompression::Xz, Some(&canceled))
                .unwrap_err();
        assert!(matches!(err, AnyvertError::Cancelled));

        let sz_path = dir.path().join("pack.7z");
        create_7z(std::slice::from_ref(&src), &sz_path).unwrap();
        let sz_out = dir.path().join("sz_cancel");
        let err = extract_7z_safe_cancellable(&sz_path, &sz_out, Some(&canceled)).unwrap_err();
        assert!(matches!(err, AnyvertError::Cancelled));

        let gz_stage = dir.path().join("out.gz");
        let job = ConversionJob {
            file_id: 1,
            source_path: src,
            source_format: FileFormat::Text,
            target_format: FileFormat::Gzip,
            options: anyvert_core::ConversionOptions::default(),
            output_policy: anyvert_core::OutputPolicy::default(),
        };
        let eng = PureArchiveEngine::new();
        let err = eng
            .execute_to_stage_cancellable(&job, &gz_stage, &canceled)
            .unwrap_err();
        assert!(matches!(err, AnyvertError::Cancelled));
    }
}
