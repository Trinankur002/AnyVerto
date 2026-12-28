use anyvert_core::{
    AnyvertError, AtomicStage, CapabilityArity, ConversionJob, ConversionWarning, EngineCapability,
    EngineDescriptor, FileFormat, Operation, Result, to_extended_length_path,
};
use anyvert_registry::ConversionEngine;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::combine_images_to_pdf;

/// Pure-Rust engine for ZIP, 7Z, TAR, TAR.GZ, CBZ -> PDF, and Office/EPUB text extraction.
/// Zero external `7z.exe` or `pandoc.exe` required.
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
        EngineDescriptor {
            id: "rust-archive".to_string(),
            name: "Pure-Rust Archive & Container Engine".to_string(),
            version: "0.1.0".to_string(),
            license: "MIT OR Apache-2.0".to_string(),
            external_dependencies: Vec::new(),
            supports_batch: true,
            supports_merge: true,
            supports_split: true,
            available: true,
            capabilities: vec![
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: vec![
                        FileFormat::Zip,
                        FileFormat::SevenZip,
                        FileFormat::Tar,
                        FileFormat::TarGz,
                    ],
                    output_formats: vec![
                        FileFormat::Zip,
                        FileFormat::SevenZip,
                        FileFormat::Tar,
                        FileFormat::TarGz,
                    ],
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Zip-Slip traversal paths are rejected automatically.".to_string(),
                        "7Z creation and extraction run natively via sevenz-rust2 (LZMA2)."
                            .to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: vec![
                        FileFormat::Docx,
                        FileFormat::Pptx,
                        FileFormat::Odt,
                        FileFormat::Epub,
                    ],
                    output_formats: vec![FileFormat::Text],
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Extracts readable text directly from ZIP/XML containers (pure Rust)."
                            .to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: vec![FileFormat::Cbz],
                    output_formats: vec![FileFormat::Pdf],
                    arity: CapabilityArity::Single,
                    supports_resize: false,
                    supports_quality: true,
                    limitations: vec![
                        "Assembles comic archive images sorted alphabetically into PDF."
                            .to_string(),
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
        match (job.source_format, job.target_format) {
            // Repack archive formats
            (FileFormat::Zip, FileFormat::Tar)
            | (FileFormat::Zip, FileFormat::TarGz)
            | (FileFormat::Zip, FileFormat::SevenZip)
            | (FileFormat::SevenZip, FileFormat::Zip)
            | (FileFormat::SevenZip, FileFormat::Tar)
            | (FileFormat::SevenZip, FileFormat::TarGz)
            | (FileFormat::Tar, FileFormat::Zip)
            | (FileFormat::Tar, FileFormat::TarGz)
            | (FileFormat::Tar, FileFormat::SevenZip)
            | (FileFormat::TarGz, FileFormat::Zip)
            | (FileFormat::TarGz, FileFormat::Tar)
            | (FileFormat::TarGz, FileFormat::SevenZip) => {
                let tmp = tempfile::tempdir().map_err(|e| AnyvertError::io(&job.source_path, e))?;
                match job.source_format {
                    FileFormat::Zip => extract_zip_safe(&job.source_path, tmp.path())?,
                    FileFormat::SevenZip => extract_7z_safe(&job.source_path, tmp.path())?,
                    FileFormat::Tar => extract_tar_safe(&job.source_path, tmp.path(), false)?,
                    FileFormat::TarGz => extract_tar_safe(&job.source_path, tmp.path(), true)?,
                    _ => unreachable!(),
                }
                let entries: Vec<PathBuf> = collect_top_entries(tmp.path())?;
                match job.target_format {
                    FileFormat::Zip => create_zip(&entries, staging_path)?,
                    FileFormat::SevenZip => create_7z(&entries, staging_path)?,
                    FileFormat::Tar => create_tar(&entries, staging_path, false)?,
                    FileFormat::TarGz => create_tar(&entries, staging_path, true)?,
                    _ => unreachable!(),
                }
                Ok(Vec::new())
            }
            // Office / EPUB ZIP+XML -> Plain TXT
            (
                FileFormat::Docx | FileFormat::Pptx | FileFormat::Odt | FileFormat::Epub,
                FileFormat::Text,
            ) => {
                let text = extract_container_text(&job.source_path, job.source_format)?;
                fs::write(staging_path, text).map_err(|e| AnyvertError::io(staging_path, e))?;
                Ok(Vec::new())
            }
            // CBZ -> PDF
            (FileFormat::Cbz, FileFormat::Pdf) => {
                let tmp = tempfile::tempdir().map_err(|e| AnyvertError::io(&job.source_path, e))?;
                extract_zip_safe(&job.source_path, tmp.path())?;
                let mut imgs = Vec::new();
                collect_images_sorted(tmp.path(), &mut imgs);
                imgs.sort();
                let (_sz, warns) = combine_images_to_pdf(
                    &imgs,
                    staging_path,
                    job.options.quality.unwrap_or(85),
                    job.options.width,
                    true,
                )?;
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

/// Validates an archive entry path against Zip-Slip directory traversal attacks.
fn safe_join_entry(dest_root: &Path, entry_name: &str) -> Result<PathBuf> {
    let p = Path::new(entry_name);
    let mut out = dest_root.to_path_buf();
    for comp in p.components() {
        match comp {
            Component::Normal(part) => out.push(part),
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

pub fn create_zip(sources: &[PathBuf], destination: &Path) -> Result<()> {
    let file = File::create(destination).map_err(|e| AnyvertError::io(destination, e))?;
    let mut zip = ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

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
    fs::create_dir_all(out_dir).map_err(|e| AnyvertError::io(out_dir, e))?;
    let file = File::open(to_extended_length_path(archive_path))
        .map_err(|e| AnyvertError::io(archive_path, e))?;
    let mut archive = ZipArchive::new(file).map_err(|e| AnyvertError::ImageError {
        path: archive_path.to_path_buf(),
        message: format!("invalid ZIP archive: {e}"),
    })?;

    for i in 0..archive.len() {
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
            fs::create_dir_all(&target).map_err(|e| AnyvertError::io(&target, e))?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|e| AnyvertError::io(parent, e))?;
            }
            let mut out = File::create(&target).map_err(|e| AnyvertError::io(&target, e))?;
            io::copy(&mut entry, &mut out).map_err(|e| AnyvertError::io(&target, e))?;
        }
    }
    Ok(())
}

pub fn create_tar(sources: &[PathBuf], destination: &Path, gzip: bool) -> Result<()> {
    let file = File::create(destination).map_err(|e| AnyvertError::io(destination, e))?;
    let writer: Box<dyn Write> = if gzip {
        Box::new(GzEncoder::new(file, Compression::default()))
    } else {
        Box::new(file)
    };
    let mut builder = tar::Builder::new(writer);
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
    builder
        .finish()
        .map_err(|e| AnyvertError::io(destination, e))?;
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

pub fn extract_7z_safe(archive_path: &Path, out_dir: &Path) -> Result<()> {
    fs::create_dir_all(out_dir).map_err(|e| AnyvertError::io(out_dir, e))?;
    let mut traversal_err: Option<AnyvertError> = None;
    let res = sevenz_rust2::decompress_file_with_extract_fn(
        to_extended_length_path(archive_path),
        out_dir,
        |entry, reader, _dest_path| {
            let name = entry.name();
            let target = match safe_join_entry(out_dir, name) {
                Ok(p) => p,
                Err(err) => {
                    traversal_err = Some(err);
                    return Err(sevenz_rust2::Error::Other(
                        "archive entry attempts path traversal (Zip-Slip blocked)".into(),
                    ));
                }
            };
            if entry.is_directory() {
                fs::create_dir_all(&target)?;
            } else {
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                let mut out = File::create(&target)?;
                io::copy(reader, &mut out)?;
            }
            Ok(true)
        },
    );
    if let Some(err) = traversal_err {
        return Err(err);
    }
    res.map_err(|e| AnyvertError::ImageError {
        path: archive_path.to_path_buf(),
        message: format!("invalid 7z archive: {e}"),
    })
}

pub fn extract_tar_safe(archive_path: &Path, out_dir: &Path, gzip: bool) -> Result<()> {
    fs::create_dir_all(out_dir).map_err(|e| AnyvertError::io(out_dir, e))?;
    let file = File::open(to_extended_length_path(archive_path))
        .map_err(|e| AnyvertError::io(archive_path, e))?;
    let reader: Box<dyn Read> = if gzip {
        Box::new(GzDecoder::new(file))
    } else {
        Box::new(file)
    };
    let mut archive = tar::Archive::new(reader);
    for entry_res in archive
        .entries()
        .map_err(|e| AnyvertError::io(archive_path, e))?
    {
        let mut entry = entry_res.map_err(|e| AnyvertError::io(archive_path, e))?;
        let rel = entry
            .path()
            .map_err(|e| AnyvertError::io(archive_path, e))?
            .to_string_lossy()
            .into_owned();
        let target = safe_join_entry(out_dir, &rel)?;
        if entry.header().entry_type().is_dir() {
            fs::create_dir_all(&target).map_err(|e| AnyvertError::io(&target, e))?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|e| AnyvertError::io(parent, e))?;
            }
            entry
                .unpack(&target)
                .map_err(|e| AnyvertError::io(&target, e))?;
        }
    }
    Ok(())
}

/// Extracts readable plain text from ZIP+XML containers (`DOCX`, `PPTX`, `ODT`, `EPUB`).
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
                sections.push(strip_xml_tags(&xml));
            }
        }
    }
    Ok(sections.join("\n\n"))
}

/// Extracts embedded media files (e.g., `word/media/*`, `ppt/media/*`, `Pictures/*`) from Office/EPUB.
pub fn extract_container_media(path: &Path, out_dir: &Path) -> Result<usize> {
    fs::create_dir_all(out_dir).map_err(|e| AnyvertError::io(out_dir, e))?;
    let file = File::open(to_extended_length_path(path)).map_err(|e| AnyvertError::io(path, e))?;
    let mut archive = ZipArchive::new(file).map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;

    let mut count = 0usize;
    for i in 0..archive.len() {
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
            let target = out_dir.join(fname);
            let mut out = File::create(&target).map_err(|e| AnyvertError::io(&target, e))?;
            io::copy(&mut entry, &mut out).map_err(|e| AnyvertError::io(&target, e))?;
            count += 1;
        }
    }
    Ok(count)
}

/// Splits any file into numbered binary parts (`<name>.part001`, ...).
pub fn split_file_chunks(
    source: &Path,
    out_dir: &Path,
    chunk_bytes: usize,
) -> Result<Vec<PathBuf>> {
    let chunk_bytes = chunk_bytes.max(1024);
    fs::create_dir_all(out_dir).map_err(|e| AnyvertError::io(out_dir, e))?;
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
            let f = part_file.get_or_insert_with(|| {
                File::create(&part_path).expect("validated output directory")
            });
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

fn strip_xml_tags(xml: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    let mut tag_buf = String::new();
    for c in xml.chars() {
        match c {
            '<' => {
                in_tag = true;
                tag_buf.clear();
            }
            '>' => {
                in_tag = false;
                let t = tag_buf.trim();
                if t.starts_with("/w:p")
                    || t.starts_with("/text:p")
                    || t.starts_with("/p")
                    || t.starts_with("/a:p")
                    || t.starts_with("w:br")
                    || t.starts_with("br")
                {
                    out.push('\n');
                }
            }
            ch if in_tag => tag_buf.push(ch),
            ch => out.push(ch),
        }
    }
    out.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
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
    fn creates_and_extracts_zip_and_blocks_zip_slip() {
        let dir = tempfile::tempdir().unwrap();
        let f1 = dir.path().join("hello.txt");
        fs::write(&f1, b"pure rust zip!").unwrap();
        let zip_path = dir.path().join("test.zip");
        create_zip(&[f1], &zip_path).unwrap();

        let out = dir.path().join("out");
        extract_zip_safe(&zip_path, &out).unwrap();
        assert_eq!(fs::read(out.join("hello.txt")).unwrap(), b"pure rust zip!");

        // Zip-Slip guard
        assert!(safe_join_entry(&out, "../evil.txt").is_err());
        assert!(safe_join_entry(&out, "/abs/evil.txt").is_err());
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
}
