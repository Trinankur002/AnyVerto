use anyvert_core::{AnyvertError, Result, to_extended_length_path};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// Container-level metadata for video files (`MP4`, `M4V`, `MOV`, `MKV`, `WebM`).
/// Pure Rust — zero FFmpeg/ffprobe required.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VideoContainerInfo {
    pub container: String,
    pub major_brand: Option<String>,
    pub file_size_bytes: u64,
    pub duration_secs: Option<f64>,
    pub top_level_boxes: Vec<String>,
    pub audio_codec: Option<String>,
    pub audio_sample_rate: Option<u32>,
    pub audio_channels: Option<usize>,
    pub notes: Vec<String>,
}

/// Inspects an ISO BMFF (`MP4`/`M4V`/`MOV`) or Matroska/EBML (`MKV`/`WebM`) container
/// without requiring external tools.
pub fn inspect_video_container(path: &Path) -> Result<VideoContainerInfo> {
    let ext = to_extended_length_path(path);
    let mut file = File::open(&ext).map_err(|e| AnyvertError::io(path, e))?;
    let file_size_bytes = file
        .metadata()
        .map_err(|e| AnyvertError::io(path, e))?
        .len();

    let mut head = [0u8; 16];
    let n = file
        .read(&mut head)
        .map_err(|e| AnyvertError::io(path, e))?;
    let head = &head[..n];

    let mut info = if head.len() >= 12 && &head[4..8] == b"ftyp" {
        inspect_isobmff(&mut file, file_size_bytes, path)
    } else if head.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        inspect_ebml(head, file_size_bytes, path)
    } else {
        return Err(AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "unrecognized video container header".to_string(),
        });
    };

    // Enrich with primary audio stream info via `symphonia` when present.
    if let Ok(audio) = crate::audio_engine::inspect_audio(path) {
        info.audio_codec = Some(audio.codec);
        info.audio_sample_rate = Some(audio.sample_rate);
        info.audio_channels = Some(audio.channels);
        if info.duration_secs.is_none() {
            info.duration_secs = audio.duration_secs;
        }
    }
    Ok(info)
}

fn inspect_isobmff(file: &mut File, file_size: u64, _path: &Path) -> VideoContainerInfo {
    let mut pos = 0u64;
    let mut boxes = Vec::new();
    let mut major_brand = None;
    let mut duration_secs = None;
    let mut header = [0u8; 16];

    while pos + 8 <= file_size && boxes.len() < 64 {
        if file.seek(SeekFrom::Start(pos)).is_err() {
            break;
        }
        if file.read_exact(&mut header[..8]).is_err() {
            break;
        }
        let size32 = u32::from_be_bytes([header[0], header[1], header[2], header[3]]) as u64;
        let box_type = String::from_utf8_lossy(&header[4..8]).into_owned();
        let (box_size, hdr_len) = if size32 == 1 {
            if file.read_exact(&mut header[8..16]).is_err() {
                break;
            }
            (
                u64::from_be_bytes([
                    header[8], header[9], header[10], header[11], header[12], header[13],
                    header[14], header[15],
                ]),
                16u64,
            )
        } else if size32 == 0 {
            (file_size - pos, 8u64)
        } else {
            (size32, 8u64)
        };
        if box_size < hdr_len {
            break;
        }

        if box_type == "ftyp" && box_size >= hdr_len + 4 {
            let mut brand = [0u8; 4];
            if file.read_exact(&mut brand).is_ok() {
                major_brand = Some(String::from_utf8_lossy(&brand).trim().to_string());
            }
        } else if box_type == "moov" && duration_secs.is_none() {
            duration_secs = scan_moov_mvhd_duration(file, pos + hdr_len, pos + box_size);
        }

        boxes.push(box_type);
        pos = pos.saturating_add(box_size);
    }

    let container = match major_brand.as_deref() {
        Some("qt") => "QuickTime MOV",
        Some("M4V") => "Apple M4V",
        Some("M4A") | Some("M4B") => "MP4 Audio (M4A)",
        _ => "ISO BMFF / MP4",
    }
    .to_string();

    VideoContainerInfo {
        container,
        major_brand,
        file_size_bytes: file_size,
        duration_secs,
        top_level_boxes: boxes,
        audio_codec: None,
        audio_sample_rate: None,
        audio_channels: None,
        notes: vec![
            "Pure-Rust ISO BMFF inspection; video transcoding is future R&D (zero FFmpeg)."
                .to_string(),
        ],
    }
}

fn scan_moov_mvhd_duration(file: &mut File, start: u64, end: u64) -> Option<f64> {
    let mut pos = start;
    let mut hdr = [0u8; 8];
    let mut steps = 0;
    while pos + 8 <= end && steps < 64 {
        steps += 1;
        file.seek(SeekFrom::Start(pos)).ok()?;
        file.read_exact(&mut hdr).ok()?;
        let sz = u32::from_be_bytes([hdr[0], hdr[1], hdr[2], hdr[3]]) as u64;
        if sz < 8 {
            break;
        }
        if &hdr[4..8] == b"mvhd" {
            let mut mvhd = [0u8; 32];
            let take = ((sz - 8) as usize).min(mvhd.len());
            file.read_exact(&mut mvhd[..take]).ok()?;
            let version = mvhd[0];
            if version == 0 && take >= 20 {
                let timescale = u32::from_be_bytes(mvhd[12..16].try_into().ok()?) as f64;
                let duration = u32::from_be_bytes(mvhd[16..20].try_into().ok()?) as f64;
                if timescale > 0.0 {
                    return Some(duration / timescale);
                }
            } else if version == 1 && take >= 32 {
                let timescale = u32::from_be_bytes(mvhd[20..24].try_into().ok()?) as f64;
                let duration = u64::from_be_bytes(mvhd[24..32].try_into().ok()?) as f64;
                if timescale > 0.0 {
                    return Some(duration / timescale);
                }
            }
            return None;
        }
        pos = pos.saturating_add(sz);
    }
    None
}

fn inspect_ebml(head: &[u8], file_size: u64, path: &Path) -> VideoContainerInfo {
    let is_webm = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("webm"));
    let _ = head;
    VideoContainerInfo {
        container: if is_webm {
            "WebM (EBML)"
        } else {
            "Matroska MKV (EBML)"
        }
        .to_string(),
        major_brand: None,
        file_size_bytes: file_size,
        duration_secs: None,
        top_level_boxes: vec!["EBML".to_string()],
        audio_codec: None,
        audio_sample_rate: None,
        audio_channels: None,
        notes: vec![
            "Pure-Rust EBML header probe; primary audio stream extracted via symphonia."
                .to_string(),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspects_minimal_isobmff_mp4_mvhd_duration() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.mp4");
        let mut buf = Vec::new();
        // ftyp box (20 bytes)
        buf.extend_from_slice(&20u32.to_be_bytes());
        buf.extend_from_slice(b"ftypisom");
        buf.extend_from_slice(&0u32.to_be_bytes());
        buf.extend_from_slice(b"isom");
        // mvhd v0 payload (24 bytes) inside moov
        let mut mvhd = Vec::new();
        mvhd.extend_from_slice(&32u32.to_be_bytes());
        mvhd.extend_from_slice(b"mvhd");
        mvhd.extend_from_slice(&[0u8; 12]); // version/flags + creation/mod time
        mvhd.extend_from_slice(&1000u32.to_be_bytes()); // timescale = 1000
        mvhd.extend_from_slice(&5500u32.to_be_bytes()); // duration = 5.5s
        mvhd.extend_from_slice(&[0u8; 4]);
        buf.extend_from_slice(&((8 + mvhd.len()) as u32).to_be_bytes());
        buf.extend_from_slice(b"moov");
        buf.extend_from_slice(&mvhd);

        std::fs::write(&path, &buf).unwrap();
        let info = inspect_video_container(&path).unwrap();
        assert_eq!(info.major_brand.as_deref(), Some("isom"));
        assert!((info.duration_secs.unwrap() - 5.5).abs() < 1e-6);
        assert_eq!(info.top_level_boxes, vec!["ftyp", "moov"]);
    }
}
