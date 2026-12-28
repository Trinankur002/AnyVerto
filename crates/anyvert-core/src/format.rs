use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FormatCategory {
    Image,
    Audio,
    Video,
    Document,
    Archive,
    Data,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileFormat {
    // Raster & vector images
    Png,
    Jpeg,
    WebP,
    Gif,
    Bmp,
    Tiff,
    Ico,
    Qoi,
    Tga,
    Pnm,
    Hdr,
    Exr,
    Svg,
    // Documents & Office
    Pdf,
    Docx,
    Pptx,
    Odt,
    Epub,
    Xlsx,
    Ods,
    // Archives
    Zip,
    Cbz,
    Tar,
    TarGz,
    Gzip,
    Zstd,
    SevenZip,
    Rar,
    // Audio / Video
    Mp3,
    Wav,
    Flac,
    Ogg,
    Mp4,
    Mkv,
    Webm,
    // Subtitles
    Srt,
    Vtt,
    // Text / structured data / encoding
    Csv,
    Tsv,
    Json,
    Jsonl,
    Toml,
    Text,
    Markdown,
    Html,
    Base64,
    Unknown,
}

impl FileFormat {
    pub const fn category(self) -> FormatCategory {
        match self {
            Self::Png
            | Self::Jpeg
            | Self::WebP
            | Self::Gif
            | Self::Bmp
            | Self::Tiff
            | Self::Ico
            | Self::Qoi
            | Self::Tga
            | Self::Pnm
            | Self::Hdr
            | Self::Exr
            | Self::Svg => FormatCategory::Image,
            Self::Pdf | Self::Docx | Self::Pptx | Self::Odt | Self::Epub => {
                FormatCategory::Document
            }
            Self::Zip
            | Self::Cbz
            | Self::Tar
            | Self::TarGz
            | Self::Gzip
            | Self::Zstd
            | Self::SevenZip
            | Self::Rar => FormatCategory::Archive,
            Self::Mp3 | Self::Wav | Self::Flac | Self::Ogg => FormatCategory::Audio,
            Self::Mp4 | Self::Mkv | Self::Webm => FormatCategory::Video,
            Self::Xlsx
            | Self::Ods
            | Self::Csv
            | Self::Tsv
            | Self::Json
            | Self::Jsonl
            | Self::Toml
            | Self::Text
            | Self::Markdown
            | Self::Html
            | Self::Srt
            | Self::Vtt
            | Self::Base64 => FormatCategory::Data,
            Self::Unknown => FormatCategory::Unknown,
        }
    }

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::WebP => "webp",
            Self::Gif => "gif",
            Self::Bmp => "bmp",
            Self::Tiff => "tiff",
            Self::Ico => "ico",
            Self::Qoi => "qoi",
            Self::Tga => "tga",
            Self::Pnm => "ppm",
            Self::Hdr => "hdr",
            Self::Exr => "exr",
            Self::Svg => "svg",
            Self::Pdf => "pdf",
            Self::Docx => "docx",
            Self::Pptx => "pptx",
            Self::Odt => "odt",
            Self::Epub => "epub",
            Self::Xlsx => "xlsx",
            Self::Ods => "ods",
            Self::Zip => "zip",
            Self::Cbz => "cbz",
            Self::Tar => "tar",
            Self::TarGz => "tar.gz",
            Self::Gzip => "gz",
            Self::Zstd => "zst",
            Self::SevenZip => "7z",
            Self::Rar => "rar",
            Self::Mp3 => "mp3",
            Self::Wav => "wav",
            Self::Flac => "flac",
            Self::Ogg => "ogg",
            Self::Mp4 => "mp4",
            Self::Mkv => "mkv",
            Self::Webm => "webm",
            Self::Srt => "srt",
            Self::Vtt => "vtt",
            Self::Csv => "csv",
            Self::Tsv => "tsv",
            Self::Json => "json",
            Self::Jsonl => "jsonl",
            Self::Toml => "toml",
            Self::Text => "txt",
            Self::Markdown => "md",
            Self::Html => "html",
            Self::Base64 => "b64",
            Self::Unknown => "",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpeg => "JPEG",
            Self::WebP => "WebP",
            Self::Gif => "GIF",
            Self::Bmp => "BMP",
            Self::Tiff => "TIFF",
            Self::Ico => "ICO",
            Self::Qoi => "QOI",
            Self::Tga => "TGA",
            Self::Pnm => "PNM",
            Self::Hdr => "HDR",
            Self::Exr => "EXR",
            Self::Svg => "SVG",
            Self::Pdf => "PDF",
            Self::Docx => "DOCX",
            Self::Pptx => "PPTX",
            Self::Odt => "ODT",
            Self::Epub => "EPUB",
            Self::Xlsx => "XLSX",
            Self::Ods => "ODS",
            Self::Zip => "ZIP",
            Self::Cbz => "CBZ",
            Self::Tar => "TAR",
            Self::TarGz => "TAR.GZ",
            Self::Gzip => "GZIP",
            Self::Zstd => "ZSTD",
            Self::SevenZip => "7Z",
            Self::Rar => "RAR",
            Self::Mp3 => "MP3",
            Self::Wav => "WAV",
            Self::Flac => "FLAC",
            Self::Ogg => "OGG",
            Self::Mp4 => "MP4",
            Self::Mkv => "MKV",
            Self::Webm => "WebM",
            Self::Srt => "SRT",
            Self::Vtt => "VTT",
            Self::Csv => "CSV",
            Self::Tsv => "TSV",
            Self::Json => "JSON",
            Self::Jsonl => "JSONL",
            Self::Toml => "TOML",
            Self::Text => "TXT",
            Self::Markdown => "Markdown",
            Self::Html => "HTML",
            Self::Base64 => "Base64",
            Self::Unknown => "Unknown",
        }
    }

    pub const fn mime_type(self) -> Option<&'static str> {
        match self {
            Self::Png => Some("image/png"),
            Self::Jpeg => Some("image/jpeg"),
            Self::WebP => Some("image/webp"),
            Self::Gif => Some("image/gif"),
            Self::Bmp => Some("image/bmp"),
            Self::Tiff => Some("image/tiff"),
            Self::Ico => Some("image/x-icon"),
            Self::Qoi => Some("image/qoi"),
            Self::Tga => Some("image/x-tga"),
            Self::Pnm => Some("image/x-portable-anymap"),
            Self::Hdr => Some("image/vnd.radiance"),
            Self::Exr => Some("image/aces"),
            Self::Svg => Some("image/svg+xml"),
            Self::Pdf => Some("application/pdf"),
            Self::Docx => {
                Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document")
            }
            Self::Pptx => {
                Some("application/vnd.openxmlformats-officedocument.presentationml.presentation")
            }
            Self::Odt => Some("application/vnd.oasis.opendocument.text"),
            Self::Epub => Some("application/epub+zip"),
            Self::Xlsx => Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
            Self::Ods => Some("application/vnd.oasis.opendocument.spreadsheet"),
            Self::Zip => Some("application/zip"),
            Self::Cbz => Some("application/vnd.comicbook+zip"),
            Self::Tar => Some("application/x-tar"),
            Self::TarGz | Self::Gzip => Some("application/gzip"),
            Self::Zstd => Some("application/zstd"),
            Self::SevenZip => Some("application/x-7z-compressed"),
            Self::Rar => Some("application/vnd.rar"),
            Self::Mp3 => Some("audio/mpeg"),
            Self::Wav => Some("audio/wav"),
            Self::Flac => Some("audio/flac"),
            Self::Ogg => Some("audio/ogg"),
            Self::Mp4 => Some("video/mp4"),
            Self::Mkv => Some("video/x-matroska"),
            Self::Webm => Some("video/webm"),
            Self::Srt => Some("application/x-subrip"),
            Self::Vtt => Some("text/vtt"),
            Self::Csv => Some("text/csv"),
            Self::Tsv => Some("text/tab-separated-values"),
            Self::Json => Some("application/json"),
            Self::Jsonl => Some("application/x-ndjson"),
            Self::Toml => Some("application/toml"),
            Self::Text => Some("text/plain"),
            Self::Markdown => Some("text/markdown"),
            Self::Html => Some("text/html"),
            Self::Base64 => Some("text/plain"),
            Self::Unknown => None,
        }
    }

    /// Returns whether this format natively preserves an alpha (transparency) channel.
    pub const fn supports_alpha(self) -> bool {
        matches!(
            self,
            Self::Png
                | Self::WebP
                | Self::Gif
                | Self::Tiff
                | Self::Ico
                | Self::Qoi
                | Self::Tga
                | Self::Exr
                | Self::Svg
        )
    }

    pub fn from_extension(ext: &str) -> Self {
        match ext
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase()
            .as_str()
        {
            "png" => Self::Png,
            "jpg" | "jpeg" | "jpe" | "jfif" => Self::Jpeg,
            "webp" => Self::WebP,
            "gif" => Self::Gif,
            "bmp" | "dib" => Self::Bmp,
            "tif" | "tiff" => Self::Tiff,
            "ico" => Self::Ico,
            "qoi" => Self::Qoi,
            "tga" => Self::Tga,
            "ppm" | "pgm" | "pbm" | "pnm" => Self::Pnm,
            "hdr" => Self::Hdr,
            "exr" => Self::Exr,
            "svg" => Self::Svg,
            "pdf" => Self::Pdf,
            "docx" => Self::Docx,
            "pptx" => Self::Pptx,
            "odt" => Self::Odt,
            "epub" => Self::Epub,
            "xlsx" | "xlsm" | "xlsb" | "xls" => Self::Xlsx,
            "ods" => Self::Ods,
            "zip" => Self::Zip,
            "cbz" => Self::Cbz,
            "tar" => Self::Tar,
            "tgz" | "tar.gz" => Self::TarGz,
            "gz" | "gzip" => Self::Gzip,
            "zst" | "zstd" => Self::Zstd,
            "7z" => Self::SevenZip,
            "rar" => Self::Rar,
            "mp3" => Self::Mp3,
            "wav" => Self::Wav,
            "flac" => Self::Flac,
            "ogg" | "oga" => Self::Ogg,
            "mp4" | "m4v" => Self::Mp4,
            "mkv" => Self::Mkv,
            "webm" => Self::Webm,
            "srt" => Self::Srt,
            "vtt" => Self::Vtt,
            "csv" => Self::Csv,
            "tsv" => Self::Tsv,
            "json" => Self::Json,
            "jsonl" | "ndjson" => Self::Jsonl,
            "toml" => Self::Toml,
            "txt" | "log" => Self::Text,
            "md" | "markdown" => Self::Markdown,
            "html" | "htm" => Self::Html,
            "b64" | "base64" => Self::Base64,
            _ => Self::Unknown,
        }
    }

    pub fn from_mime(mime: &str) -> Self {
        match mime.trim().to_ascii_lowercase().as_str() {
            "image/png" => Self::Png,
            "image/jpeg" => Self::Jpeg,
            "image/webp" => Self::WebP,
            "image/gif" => Self::Gif,
            "image/bmp" | "image/x-ms-bmp" => Self::Bmp,
            "image/tiff" => Self::Tiff,
            "image/x-icon" | "image/vnd.microsoft.icon" => Self::Ico,
            "image/qoi" => Self::Qoi,
            "image/x-tga" => Self::Tga,
            "image/x-portable-anymap" => Self::Pnm,
            "image/vnd.radiance" => Self::Hdr,
            "image/aces" => Self::Exr,
            "image/svg+xml" => Self::Svg,
            "application/pdf" => Self::Pdf,
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => Self::Docx,
            "application/vnd.openxmlformats-officedocument.presentationml.presentation" => {
                Self::Pptx
            }
            "application/vnd.oasis.opendocument.text" => Self::Odt,
            "application/epub+zip" => Self::Epub,
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => Self::Xlsx,
            "application/vnd.oasis.opendocument.spreadsheet" => Self::Ods,
            "application/zip" => Self::Zip,
            "application/vnd.comicbook+zip" => Self::Cbz,
            "application/x-tar" => Self::Tar,
            "application/gzip" => Self::Gzip,
            "application/zstd" => Self::Zstd,
            "application/x-7z-compressed" => Self::SevenZip,
            "application/vnd.rar" | "application/x-rar-compressed" => Self::Rar,
            "audio/mpeg" => Self::Mp3,
            "audio/wav" | "audio/x-wav" => Self::Wav,
            "audio/flac" => Self::Flac,
            "audio/ogg" => Self::Ogg,
            "video/mp4" => Self::Mp4,
            "video/x-matroska" => Self::Mkv,
            "video/webm" => Self::Webm,
            "application/x-subrip" => Self::Srt,
            "text/vtt" => Self::Vtt,
            "text/csv" => Self::Csv,
            "text/tab-separated-values" => Self::Tsv,
            "application/json" => Self::Json,
            "application/x-ndjson" => Self::Jsonl,
            "application/toml" => Self::Toml,
            "text/plain" => Self::Text,
            "text/markdown" => Self::Markdown,
            "text/html" => Self::Html,
            _ => Self::Unknown,
        }
    }
}

impl fmt::Display for FileFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.display_name())
    }
}
