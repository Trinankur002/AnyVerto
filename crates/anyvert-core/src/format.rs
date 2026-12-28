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
    // Raster images
    Png,
    Jpeg,
    WebP,
    Gif,
    Bmp,
    Tiff,
    Ico,
    // Documents
    Pdf,
    Docx,
    // Archives
    Zip,
    Tar,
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
    // Text / structured data
    Csv,
    Json,
    Text,
    Markdown,
    Html,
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
            | Self::Ico => FormatCategory::Image,
            Self::Pdf | Self::Docx => FormatCategory::Document,
            Self::Zip | Self::Tar | Self::Gzip | Self::Zstd | Self::SevenZip | Self::Rar => {
                FormatCategory::Archive
            }
            Self::Mp3 | Self::Wav | Self::Flac | Self::Ogg => FormatCategory::Audio,
            Self::Mp4 | Self::Mkv | Self::Webm => FormatCategory::Video,
            Self::Csv | Self::Json | Self::Text | Self::Markdown | Self::Html => {
                FormatCategory::Data
            }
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
            Self::Pdf => "pdf",
            Self::Docx => "docx",
            Self::Zip => "zip",
            Self::Tar => "tar",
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
            Self::Csv => "csv",
            Self::Json => "json",
            Self::Text => "txt",
            Self::Markdown => "md",
            Self::Html => "html",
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
            Self::Pdf => "PDF",
            Self::Docx => "DOCX",
            Self::Zip => "ZIP",
            Self::Tar => "TAR",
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
            Self::Csv => "CSV",
            Self::Json => "JSON",
            Self::Text => "TXT",
            Self::Markdown => "Markdown",
            Self::Html => "HTML",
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
            Self::Pdf => Some("application/pdf"),
            Self::Docx => {
                Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document")
            }
            Self::Zip => Some("application/zip"),
            Self::Tar => Some("application/x-tar"),
            Self::Gzip => Some("application/gzip"),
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
            Self::Csv => Some("text/csv"),
            Self::Json => Some("application/json"),
            Self::Text => Some("text/plain"),
            Self::Markdown => Some("text/markdown"),
            Self::Html => Some("text/html"),
            Self::Unknown => None,
        }
    }

    /// Returns whether this format natively preserves an alpha (transparency) channel.
    pub const fn supports_alpha(self) -> bool {
        matches!(
            self,
            Self::Png | Self::WebP | Self::Gif | Self::Tiff | Self::Ico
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
            "pdf" => Self::Pdf,
            "docx" => Self::Docx,
            "zip" => Self::Zip,
            "tar" => Self::Tar,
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
            "csv" => Self::Csv,
            "json" => Self::Json,
            "txt" | "log" => Self::Text,
            "md" | "markdown" => Self::Markdown,
            "html" | "htm" => Self::Html,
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
            "application/pdf" => Self::Pdf,
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => Self::Docx,
            "application/zip" => Self::Zip,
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
            "text/csv" => Self::Csv,
            "application/json" => Self::Json,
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
