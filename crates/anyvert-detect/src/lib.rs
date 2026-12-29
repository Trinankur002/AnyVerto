use anyvert_core::{
    AnyvertError, ConversionWarning, FileEntry, FileFormat, JobStatus, Result,
    to_extended_length_path,
};
use jiff::Timestamp;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::time::UNIX_EPOCH;

const SNIFF_BYTES: usize = 16384;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetectionReport {
    pub format: FileFormat,
    pub mime_type: Option<&'static str>,
    pub extension_format: FileFormat,
    pub extension_matches: bool,
}

/// Inspects a file on disk using magic-byte signatures rather than trusting its extension alone.
pub fn inspect_file(id: u64, path: &Path) -> Result<FileEntry> {
    let ext_path = to_extended_length_path(path);
    if !ext_path.exists() {
        return Err(AnyvertError::FileNotFound {
            path: path.to_path_buf(),
        });
    }

    let meta = fs::metadata(&ext_path).map_err(|e| AnyvertError::io(path, e))?;
    if !meta.is_file() {
        return Err(AnyvertError::NotAFile {
            path: path.to_path_buf(),
        });
    }

    let filename = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let lower_name = filename.to_ascii_lowercase();
    let extension = if lower_name.ends_with(".tar.gz") {
        "tar.gz".to_string()
    } else if lower_name.ends_with(".tar.xz") {
        "tar.xz".to_string()
    } else if lower_name.ends_with(".tar.bz2") {
        "tar.bz2".to_string()
    } else {
        path.extension()
            .map(|s| s.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default()
    };

    let mut header = vec![0u8; SNIFF_BYTES.min(meta.len() as usize)];
    if !header.is_empty() {
        let mut f = File::open(&ext_path).map_err(|e| AnyvertError::io(path, e))?;
        let n = f.read(&mut header).map_err(|e| AnyvertError::io(path, e))?;
        header.truncate(n);
    }

    let report = detect_bytes(&header, &extension);

    let (modified_unix_secs, modified_display) = match meta.modified() {
        Ok(st) => match st.duration_since(UNIX_EPOCH) {
            Ok(dur) => {
                let secs = dur.as_secs() as i64;
                let formatted = Timestamp::from_second(secs)
                    .map(|ts| {
                        ts.to_zoned(jiff::tz::TimeZone::system())
                            .strftime("%Y-%m-%d %H:%M")
                            .to_string()
                    })
                    .unwrap_or_else(|_| "Unknown".to_string());
                (Some(secs), formatted)
            }
            Err(_) => (None, "Unknown".to_string()),
        },
        Err(_) => (None, "Unknown".to_string()),
    };

    let mut warnings = Vec::new();
    if !report.extension_matches && report.format != FileFormat::Unknown {
        warnings.push(ConversionWarning::warning(
            "extension_mismatch",
            format!(
                "Extension '.{extension}' does not match detected content ({}).",
                report.format.display_name()
            ),
        ));
    }

    Ok(FileEntry {
        id,
        path: path.to_path_buf(),
        filename,
        extension,
        size_bytes: meta.len(),
        modified_unix_secs,
        modified_display,
        detected_format: report.format,
        extension_format: report.extension_format,
        mime_type: report.mime_type.map(str::to_string),
        extension_matches: report.extension_matches,
        selected: true,
        target_format: None,
        status: JobStatus::Ready,
        warnings,
        output_path: None,
        output_size_bytes: None,
        error_message: None,
    })
}

/// Detects format from leading file bytes, falling back to extension only for ambiguous/text formats.
pub fn detect_bytes(header: &[u8], extension: &str) -> DetectionReport {
    let extension_format = FileFormat::from_extension(extension);
    let magic_format = sniff_magic(header, extension_format);

    let detected = if magic_format != FileFormat::Unknown {
        magic_format
    } else if matches!(
        extension_format,
        FileFormat::Csv
            | FileFormat::Tsv
            | FileFormat::Json
            | FileFormat::Jsonl
            | FileFormat::Json5
            | FileFormat::Toml
            | FileFormat::Yaml
            | FileFormat::Xml
            | FileFormat::Ini
            | FileFormat::Text
            | FileFormat::Markdown
            | FileFormat::Html
            | FileFormat::Srt
            | FileFormat::Vtt
            | FileFormat::Sbv
            | FileFormat::Lrc
            | FileFormat::Ass
            | FileFormat::Ssa
            | FileFormat::Ttml
            | FileFormat::Sub
            | FileFormat::Base64
            | FileFormat::Svg
            | FileFormat::Dxf
            | FileFormat::Fb2
            | FileFormat::Rtf
            | FileFormat::Tar
            | FileFormat::Cbt
            | FileFormat::Tga
            | FileFormat::Stl
            | FileFormat::Obj
            | FileFormat::Off
            | FileFormat::Ply
            | FileFormat::Gltf
            | FileFormat::GeoJson
            | FileFormat::Gpx
            | FileFormat::Kml
            | FileFormat::Lzma
            | FileFormat::Brotli
            | FileFormat::MsgPack
            | FileFormat::Cbor
    ) && (matches!(
        extension_format,
        FileFormat::Tga
            | FileFormat::Stl
            | FileFormat::Ply
            | FileFormat::Lzma
            | FileFormat::Brotli
            | FileFormat::MsgPack
            | FileFormat::Cbor
    ) || is_likely_text(header))
    {
        extension_format
    } else {
        FileFormat::Unknown
    };

    let zip_family = matches!(
        extension_format,
        FileFormat::Docx
            | FileFormat::Pptx
            | FileFormat::Xlsx
            | FileFormat::Odt
            | FileFormat::Ods
            | FileFormat::Epub
            | FileFormat::Cbz
            | FileFormat::Kmz
            | FileFormat::ThreeMf
    );

    let extension_matches = match (extension_format, detected) {
        (FileFormat::Unknown, _) => extension.trim().is_empty(),
        (_, FileFormat::Unknown) => false,
        (_, FileFormat::Zip) if zip_family => true,
        (FileFormat::TarGz | FileFormat::Svgz, FileFormat::Gzip) => true,
        (FileFormat::TarXz, FileFormat::Xz) => true,
        (FileFormat::TarBz2, FileFormat::Bz2) => true,
        (FileFormat::Cbt, FileFormat::Tar) => true,
        (FileFormat::Cbr, FileFormat::Rar) => true,
        (FileFormat::GeoJson | FileFormat::Gltf, FileFormat::Json) => true,
        (FileFormat::M4a | FileFormat::M4v | FileFormat::Mov, FileFormat::Mp4) => true,
        (FileFormat::Mp4 | FileFormat::M4v | FileFormat::Mov, FileFormat::M4a) => true,
        (ext_fmt, det_fmt) => ext_fmt == det_fmt,
    };

    DetectionReport {
        format: detected,
        mime_type: detected.mime_type(),
        extension_format,
        extension_matches,
    }
}

fn sniff_magic(b: &[u8], ext_hint: FileFormat) -> FileFormat {
    // Raster images
    if b.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        return FileFormat::Png;
    }
    if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return FileFormat::Jpeg;
    }
    if b.len() >= 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        return FileFormat::WebP;
    }
    if b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a") {
        return FileFormat::Gif;
    }
    if b.starts_with(b"BM") && b.len() >= 14 {
        return FileFormat::Bmp;
    }
    if b.starts_with(&[b'I', b'I', 0x2A, 0x00]) || b.starts_with(&[b'M', b'M', 0x00, 0x2A]) {
        return FileFormat::Tiff;
    }
    if b.starts_with(&[0x00, 0x00, 0x01, 0x00]) {
        return FileFormat::Ico;
    }
    if b.starts_with(b"qoif") {
        return FileFormat::Qoi;
    }
    if b.starts_with(&[0x76, 0x2F, 0x31, 0x01]) {
        return FileFormat::Exr;
    }
    if b.starts_with(b"#?RADIANCE") || b.starts_with(b"#?RGBE") {
        return FileFormat::Hdr;
    }
    if b.starts_with(b"DDS ") {
        return FileFormat::Dds;
    }
    if b.starts_with(b"farbfeld") {
        return FileFormat::Farbfeld;
    }
    if b.starts_with(&[0xFF, 0x0A])
        || b.starts_with(&[
            0x00, 0x00, 0x00, 0x0C, b'J', b'X', b'L', b' ', 0x0D, 0x0A, 0x87, 0x0A,
        ])
    {
        return FileFormat::Jxl;
    }
    if b.len() >= 3 && b[0] == b'P' && matches!(b[1], b'1'..=b'7') && b[2].is_ascii_whitespace() {
        return FileFormat::Pnm;
    }

    // Documents & Office
    if b.starts_with(b"%PDF-") {
        return FileFormat::Pdf;
    }
    if b.starts_with(b"{\\rtf") {
        return FileFormat::Rtf;
    }
    // OLE2 Compound File Binary Format (legacy .xls / .doc / .ppt)
    if b.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
        return match ext_hint {
            FileFormat::Xls | FileFormat::Xlsx => FileFormat::Xls,
            _ => FileFormat::Unknown,
        };
    }

    // Archives & ZIP-based containers
    if b.starts_with(&[0x50, 0x4B, 0x03, 0x04])
        || b.starts_with(&[0x50, 0x4B, 0x05, 0x06])
        || b.starts_with(&[0x50, 0x4B, 0x07, 0x08])
    {
        return match ext_hint {
            FileFormat::Docx if b.windows(5).any(|w| w == b"word/") => FileFormat::Docx,
            FileFormat::Pptx if b.windows(4).any(|w| w == b"ppt/") => FileFormat::Pptx,
            FileFormat::Xlsx if b.windows(3).any(|w| w == b"xl/") => FileFormat::Xlsx,
            FileFormat::Odt
            | FileFormat::Ods
            | FileFormat::Epub
            | FileFormat::Cbz
            | FileFormat::Kmz
            | FileFormat::ThreeMf => ext_hint,
            _ => FileFormat::Zip,
        };
    }
    if b.starts_with(&[0x1F, 0x8B]) {
        return match ext_hint {
            FileFormat::TarGz => FileFormat::TarGz,
            FileFormat::Svgz => FileFormat::Svgz,
            _ => FileFormat::Gzip,
        };
    }
    if b.starts_with(&[0xFD, 0x37, 0x7A, 0x58, 0x5A, 0x00]) {
        return if ext_hint == FileFormat::TarXz {
            FileFormat::TarXz
        } else {
            FileFormat::Xz
        };
    }
    if b.starts_with(&[0x28, 0xB5, 0x2F, 0xFD]) {
        return FileFormat::Zstd;
    }
    if b.starts_with(&[0x04, 0x22, 0x4D, 0x18]) {
        return FileFormat::Lz4;
    }
    if b.len() >= 4 && b.starts_with(b"BZh") && matches!(b[3], b'1'..=b'9') {
        return if ext_hint == FileFormat::TarBz2 {
            FileFormat::TarBz2
        } else {
            FileFormat::Bz2
        };
    }
    if b.starts_with(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) {
        return FileFormat::SevenZip;
    }
    if b.starts_with(b"Rar!\x1A\x07\x00") || b.starts_with(b"Rar!\x1A\x07\x01\x00") {
        return if ext_hint == FileFormat::Cbr {
            FileFormat::Cbr
        } else {
            FileFormat::Rar
        };
    }
    if b.len() >= 262 && &b[257..262] == b"ustar" {
        return if ext_hint == FileFormat::Cbt {
            FileFormat::Cbt
        } else {
            FileFormat::Tar
        };
    }

    // Fonts (check before ambiguous binaries)
    if b.starts_with(b"OTTO") {
        return FileFormat::Otf;
    }
    if b.starts_with(b"ttcf") {
        return FileFormat::Ttc;
    }
    if b.starts_with(b"wOFF") {
        return FileFormat::Woff;
    }
    if b.starts_with(&[0x00, 0x01, 0x00, 0x00]) || b.starts_with(b"true") {
        return if matches!(ext_hint, FileFormat::Ttf | FileFormat::Otf) {
            ext_hint
        } else {
            FileFormat::Ttf
        };
    }

    // 3D GLB & ESRI Shapefile
    if b.starts_with(b"glTF") {
        return FileFormat::Glb;
    }
    if b.len() >= 32 && b[0..4] == [0x00, 0x00, 0x27, 0x0A] && ext_hint == FileFormat::Shp {
        return FileFormat::Shp;
    }

    // Audio / Video
    if b.len() >= 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WAVE" {
        return FileFormat::Wav;
    }
    if b.len() >= 12 && &b[0..4] == b"FORM" && (&b[8..12] == b"AIFF" || &b[8..12] == b"AIFC") {
        return FileFormat::Aiff;
    }
    if b.starts_with(b"caff") {
        return FileFormat::Caf;
    }
    if b.starts_with(b"fLaC") {
        return FileFormat::Flac;
    }
    if b.starts_with(b"OggS") {
        return FileFormat::Ogg;
    }
    if b.starts_with(b"ID3") || (b.len() >= 2 && b[0] == 0xFF && (b[1] & 0xE0) == 0xE0) {
        return FileFormat::Mp3;
    }
    if b.len() >= 12 && &b[4..8] == b"ftyp" {
        let brand = &b[8..12];
        if brand == b"M4A " || brand == b"M4B " || brand == b"m4a " || ext_hint == FileFormat::M4a {
            return FileFormat::M4a;
        }
        if brand == b"qt  " || ext_hint == FileFormat::Mov {
            return FileFormat::Mov;
        }
        if brand == b"M4V " || ext_hint == FileFormat::M4v {
            return FileFormat::M4v;
        }
        return FileFormat::Mp4;
    }
    if b.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        return if ext_hint == FileFormat::Webm {
            FileFormat::Webm
        } else {
            FileFormat::Mkv
        };
    }

    // 3D OFF & PLY signatures
    let trimmed = trim_leading_ascii_ws(b);
    if (trimmed.starts_with(b"OFF\n")
        || trimmed.starts_with(b"OFF\r\n")
        || trimmed.starts_with(b"COFF"))
        && ext_hint == FileFormat::Off
    {
        return FileFormat::Off;
    }
    if trimmed.starts_with(b"ply\n") || trimmed.starts_with(b"ply\r\n") {
        return FileFormat::Ply;
    }

    // Text-based structured signatures
    if starts_with_ignore_ascii_case(trimmed, b"WEBVTT") {
        return FileFormat::Vtt;
    }
    if starts_with_ignore_ascii_case(trimmed, b"[Script Info]") {
        return if ext_hint == FileFormat::Ssa {
            FileFormat::Ssa
        } else {
            FileFormat::Ass
        };
    }
    if starts_with_ignore_ascii_case(trimmed, b"<svg")
        || (starts_with_ignore_ascii_case(trimmed, b"<?xml")
            && trimmed.windows(4).any(|w| w.eq_ignore_ascii_case(b"<svg")))
    {
        return FileFormat::Svg;
    }
    if starts_with_ignore_ascii_case(trimmed, b"<?xml")
        || starts_with_ignore_ascii_case(trimmed, b"<")
    {
        if trimmed
            .windows(12)
            .any(|w| w.eq_ignore_ascii_case(b"<FictionBook"))
        {
            return FileFormat::Fb2;
        }
        if trimmed.windows(4).any(|w| w.eq_ignore_ascii_case(b"<gpx")) {
            return FileFormat::Gpx;
        }
        if trimmed.windows(4).any(|w| w.eq_ignore_ascii_case(b"<kml")) {
            return FileFormat::Kml;
        }
        if trimmed.windows(3).any(|w| w.eq_ignore_ascii_case(b"<tt")) {
            return FileFormat::Ttml;
        }
        if starts_with_ignore_ascii_case(trimmed, b"<!doctype html")
            || starts_with_ignore_ascii_case(trimmed, b"<html")
        {
            return FileFormat::Html;
        }
        if starts_with_ignore_ascii_case(trimmed, b"<?xml") {
            return match ext_hint {
                FileFormat::Html => FileFormat::Html,
                FileFormat::Fb2 => FileFormat::Fb2,
                FileFormat::Gpx => FileFormat::Gpx,
                FileFormat::Kml => FileFormat::Kml,
                FileFormat::Ttml => FileFormat::Ttml,
                FileFormat::Svg => FileFormat::Svg,
                _ => FileFormat::Xml,
            };
        }
    }

    FileFormat::Unknown
}

fn is_likely_text(b: &[u8]) -> bool {
    if b.is_empty() {
        return true;
    }
    if b.contains(&0) {
        return false;
    }
    std::str::from_utf8(b).is_ok()
}

fn trim_leading_ascii_ws(mut b: &[u8]) -> &[u8] {
    while let Some((first, rest)) = b.split_first() {
        if first.is_ascii_whitespace() {
            b = rest;
        } else {
            break;
        }
    }
    b
}

fn starts_with_ignore_ascii_case(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.len() >= needle.len()
        && haystack[..needle.len()]
            .iter()
            .zip(needle)
            .all(|(a, b)| a.eq_ignore_ascii_case(b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn detects_magic_bytes_and_flags_extension_mismatch() {
        let png_sig = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
        let rep = detect_bytes(&png_sig, "jpg");
        assert_eq!(rep.format, FileFormat::Png);
        assert_eq!(rep.extension_format, FileFormat::Jpeg);
        assert!(!rep.extension_matches);
        assert_eq!(rep.mime_type, Some("image/png"));
    }

    #[test]
    fn detects_webp_vs_wav_riff_containers() {
        let webp = b"RIFF\x24\x00\x00\x00WEBPVP8 ";
        let wav = b"RIFF\x24\x00\x00\x00WAVEfmt ";
        assert_eq!(detect_bytes(webp, "webp").format, FileFormat::WebP);
        assert_eq!(detect_bytes(wav, "wav").format, FileFormat::Wav);
    }

    #[test]
    fn detects_svg_qoi_exr_and_vtt() {
        assert_eq!(
            detect_bytes(b"<svg xmlns='http://www.w3.org/2000/svg'></svg>", "svg").format,
            FileFormat::Svg
        );
        assert_eq!(
            detect_bytes(b"qoif\x00\x00\x00\x01", "qoi").format,
            FileFormat::Qoi
        );
        assert_eq!(
            detect_bytes(&[0x76, 0x2F, 0x31, 0x01], "exr").format,
            FileFormat::Exr
        );
        assert_eq!(detect_bytes(b"WEBVTT\n\n", "vtt").format, FileFormat::Vtt);
    }

    #[test]
    fn detects_new_formats_m4a_xls_xz_aiff_fonts_gis_and_ebooks() {
        // M4A
        let m4a = b"\x00\x00\x00\x1cftypM4A \x00\x00\x00\x00";
        let r = detect_bytes(m4a, "m4a");
        assert_eq!(r.format, FileFormat::M4a);
        assert!(r.extension_matches);

        // Legacy XLS (OLE2)
        let ole2 = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
        assert_eq!(detect_bytes(&ole2, "xls").format, FileFormat::Xls);

        // XZ and TAR.XZ
        let xz = [0xFD, 0x37, 0x7A, 0x58, 0x5A, 0x00];
        assert_eq!(detect_bytes(&xz, "xz").format, FileFormat::Xz);
        assert_eq!(detect_bytes(&xz, "tar.xz").format, FileFormat::TarXz);

        // AIFF
        let aiff = b"FORM\x00\x00\x01\x00AIFFCOMM";
        assert_eq!(detect_bytes(aiff, "aiff").format, FileFormat::Aiff);

        // Fonts
        assert_eq!(detect_bytes(b"OTTO\x00\x01", "otf").format, FileFormat::Otf);
        assert_eq!(detect_bytes(b"ttcf\x00\x01", "ttc").format, FileFormat::Ttc);

        // DDS & Farbfeld & SVGZ
        assert_eq!(
            detect_bytes(b"DDS \x7c\x00\x00\x00", "dds").format,
            FileFormat::Dds
        );
        assert_eq!(
            detect_bytes(b"farbfeld\x00\x00\x00\x01", "ff").format,
            FileFormat::Farbfeld
        );
        assert_eq!(
            detect_bytes(&[0x1F, 0x8B, 0x08, 0x00], "svgz").format,
            FileFormat::Svgz
        );

        // FB2, GPX, KML, ASS, RTF
        assert_eq!(
            detect_bytes(b"<?xml version='1.0'?><FictionBook>", "fb2").format,
            FileFormat::Fb2
        );
        assert_eq!(
            detect_bytes(b"<?xml version='1.0'?><gpx version='1.1'>", "gpx").format,
            FileFormat::Gpx
        );
        assert_eq!(
            detect_bytes(b"<?xml version='1.0'?><kml>", "kml").format,
            FileFormat::Kml
        );
        assert_eq!(
            detect_bytes(b"[Script Info]\nTitle: Test\n", "ass").format,
            FileFormat::Ass
        );
        assert_eq!(
            detect_bytes(b"{\\rtf1\\ansi", "rtf").format,
            FileFormat::Rtf
        );
    }

    #[test]
    fn inspects_unicode_filename_on_disk() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("日本語_photo.jpg");
        fs::write(&file, [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]).unwrap();

        let entry = inspect_file(7, &file).unwrap();
        assert_eq!(entry.id, 7);
        assert_eq!(entry.filename, "日本語_photo.jpg");
        assert_eq!(entry.detected_format, FileFormat::Png);
        assert!(!entry.extension_matches);
        assert_eq!(entry.warnings.len(), 1);
        assert_eq!(entry.warnings[0].code, "extension_mismatch");
    }
}
