use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionEdgeDescriptor, ConversionFidelity, ConversionJob,
    ConversionWarning, EngineCapability, EngineDescriptor, FileFormat, Operation,
    OperationSemantic, Result, to_extended_length_path,
};
use anyvert_registry::ConversionEngine;
use flacenc::bitsink::ByteSink;
use flacenc::component::BitRepr;
use flacenc::error::Verify;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use symphonia::core::audio::{Audio, GenericAudioBufferRef};
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::formats::probe::Hint;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioInfo {
    pub codec: String,
    pub sample_rate: u32,
    pub channels: usize,
    pub duration_secs: Option<f64>,
    pub tags: Vec<(String, String)>,
}

/// Pure-Rust native audio engine:
/// Decodes MP3, WAV, FLAC, OGG, M4A, AIFF, CAF (incl. ALAC), and MP4/M4V/MOV/MKV/WebM audio
/// tracks via `symphonia 0.6.1`, inspects tags via `lofty`, and encodes 16/24-bit WAV (`hound`)
/// or lossless FLAC (`flacenc`) with optional sample-rate conversion and channel mixdown.
pub struct NativeAudioEngine;

impl NativeAudioEngine {
    pub const fn new() -> Self {
        Self
    }
}

impl Default for NativeAudioEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl ConversionEngine for NativeAudioEngine {
    fn descriptor(&self) -> EngineDescriptor {
        let inputs = vec![
            FileFormat::Mp3,
            FileFormat::Wav,
            FileFormat::Flac,
            FileFormat::Ogg,
            FileFormat::M4a,
            FileFormat::Aiff,
            FileFormat::Caf,
            FileFormat::Mp4,
            FileFormat::M4v,
            FileFormat::Mov,
            FileFormat::Mkv,
            FileFormat::Webm,
        ];
        let outputs = vec![FileFormat::Wav, FileFormat::Flac];
        let mut edges = Vec::new();
        for &src in &inputs {
            let is_video = matches!(
                src,
                FileFormat::Mp4
                    | FileFormat::M4v
                    | FileFormat::Mov
                    | FileFormat::Mkv
                    | FileFormat::Webm
            );
            for &dst in &outputs {
                let lossless_in = matches!(
                    src,
                    FileFormat::Wav | FileFormat::Flac | FileFormat::Aiff | FileFormat::Caf
                );
                edges.push(ConversionEdgeDescriptor {
                    source: src,
                    target: dst,
                    semantic: OperationSemantic::Transcode,
                    fidelity: if lossless_in {
                        ConversionFidelity::Lossless
                    } else {
                        ConversionFidelity::WithLimitations
                    },
                    notes: Some(if is_video {
                        "Extracts and decodes primary audio stream".to_string()
                    } else if dst == FileFormat::Wav {
                        "Exports 16-bit or 24-bit PCM WAV".to_string()
                    } else {
                        "Exports lossless 16-bit FLAC".to_string()
                    }),
                });
            }
        }
        let extract_inputs = vec![
            FileFormat::Mp4,
            FileFormat::M4v,
            FileFormat::Mov,
            FileFormat::Mkv,
            FileFormat::Webm,
        ];
        let extract_edges = extract_inputs
            .iter()
            .flat_map(|&src| {
                outputs.iter().map(move |&dst| ConversionEdgeDescriptor {
                    source: src,
                    target: dst,
                    semantic: OperationSemantic::Transcode,
                    fidelity: ConversionFidelity::WithLimitations,
                    notes: Some("Extracts primary audio track".to_string()),
                })
            })
            .collect();

        EngineDescriptor {
            id: "rust-audio".to_string(),
            name: "Native Audio Engine (symphonia + hound + flacenc)".to_string(),
            version: "0.6.1".to_string(),
            license: "MPL-2.0 / Apache-2.0".to_string(),
            external_dependencies: Vec::new(),
            supports_batch: true,
            supports_merge: false,
            supports_split: false,
            available: true,
            capabilities: vec![
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: inputs,
                    output_formats: outputs.clone(),
                    edges,
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Exports uncompressed PCM WAV (16/24-bit) or lossless FLAC in pure Rust.".to_string(),
                        "MP4/MKV/WebM inputs extract and decode the default audio track.".to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Extract,
                    input_formats: extract_inputs,
                    output_formats: outputs,
                    edges: extract_edges,
                    arity: CapabilityArity::Single,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec!["Extracts primary audio stream from video containers.".to_string()],
                },
            ],
            limitations: vec![
                "100% pure Rust — zero external applications required. Lossy MP3/AAC/Opus encoding is planned."
                    .to_string(),
            ],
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
        let bit_depth = job.options.audio_bit_depth.unwrap_or(16);
        let (mut samples, mut channels, mut sample_rate) =
            decode_audio_to_i16_cancellable(&job.source_path, Some(cancel))?;
        if cancel.load(Ordering::Relaxed) {
            return Err(AnyvertError::Cancelled);
        }
        if samples.is_empty() || channels == 0 || sample_rate == 0 {
            return Err(AnyvertError::EmptyOutput {
                path: staging_path.to_path_buf(),
            });
        }

        let mut warnings = Vec::new();
        if let Some(target_ch) = job.options.audio_channels
            && matches!(target_ch, 1 | 2)
            && target_ch as usize != channels
        {
            samples = mix_channels(&samples, channels, target_ch as usize);
            channels = target_ch as usize;
            warnings.push(ConversionWarning::info(
                "audio_channels_changed",
                format!("Converted audio channels to {channels}ch."),
            ));
        }
        if let Some(target_sr) = job.options.audio_sample_rate
            && (8_000..=192_000).contains(&target_sr)
            && target_sr != sample_rate
        {
            samples = resample_audio_linear(&samples, channels, sample_rate, target_sr);
            sample_rate = target_sr;
            warnings.push(ConversionWarning::info(
                "audio_resampled",
                format!("Resampled audio to {sample_rate} Hz (linear interpolation)."),
            ));
        }
        match job.target_format {
            FileFormat::Wav => {
                if bit_depth == 24 {
                    write_wav_24(&samples, channels, sample_rate, staging_path)?;
                } else {
                    write_wav(&samples, channels, sample_rate, staging_path)?;
                }
            }
            FileFormat::Flac => {
                if bit_depth == 24 {
                    warnings.push(ConversionWarning::info(
                        "flac_16bit_only",
                        "Built-in FLAC writer exports 16-bit samples.",
                    ));
                }
                write_flac(&samples, channels, sample_rate, staging_path)?;
            }
            other => {
                return Err(AnyvertError::UnsupportedConversion {
                    from: job.source_format.display_name().to_string(),
                    to: other.display_name().to_string(),
                    reason: "native audio engine exports WAV and FLAC".to_string(),
                });
            }
        }
        Ok(warnings)
    }
}

/// Inspects container/codec parameters and metadata tags without decoding the entire stream.
pub fn inspect_audio(path: &Path) -> Result<AudioInfo> {
    let ext_path = to_extended_length_path(path);
    let file = File::open(&ext_path).map_err(|e| AnyvertError::io(path, e))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|e| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: format!("failed to probe audio container: {e}"),
        })?;

    let mut tags = Vec::new();
    if let Some(meta) = format.metadata().current() {
        for tag in &meta.media.tags {
            tags.push((tag.raw.key.clone(), format!("{}", tag.raw.value)));
        }
    }
    // Enrich with `lofty` (ID3v1/v2, Vorbis comments, MP4 atoms, RIFF INFO, AIFF).
    if tags.is_empty()
        && let Ok(tagged) = lofty::read_from_path(&ext_path)
        && let Some(primary) = lofty::file::TaggedFileExt::primary_tag(&tagged)
    {
        for item in primary.items() {
            if let Some(val) = item.value().text() {
                tags.push((format!("{:?}", item.key()), val.to_string()));
            }
        }
    }

    let track = format
        .default_track(symphonia::core::formats::TrackType::Audio)
        .ok_or_else(|| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "no audio track found in file".to_string(),
        })?;

    let audio_params = track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        .ok_or_else(|| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "track has no audio codec parameters".to_string(),
        })?;

    let sample_rate = audio_params.sample_rate.unwrap_or(0);
    let channels = audio_params
        .channels
        .as_ref()
        .map(|c| c.count())
        .unwrap_or(1);
    let duration_secs = match (track.num_frames, sample_rate) {
        (Some(frames), sr) if sr > 0 => Some(frames as f64 / sr as f64),
        _ => None,
    };

    Ok(AudioInfo {
        codec: format!("{:?}", audio_params.codec),
        sample_rate,
        channels,
        duration_secs,
        tags,
    })
}

/// Decodes the first audio track of `path` into interleaved `i16` PCM samples.
pub fn decode_audio_to_i16(path: &Path) -> Result<(Vec<i16>, usize, u32)> {
    decode_audio_to_i16_cancellable(path, None)
}

/// Cooperative-cancellation-aware audio decode loop.
pub fn decode_audio_to_i16_cancellable(
    path: &Path,
    cancel: Option<&AtomicBool>,
) -> Result<(Vec<i16>, usize, u32)> {
    let ext_path = to_extended_length_path(path);
    let file = File::open(&ext_path).map_err(|e| AnyvertError::io(path, e))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .map_err(|e| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: format!("failed to probe audio container: {e}"),
        })?;

    let track = format
        .default_track(symphonia::core::formats::TrackType::Audio)
        .ok_or_else(|| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "no audio track found in file".to_string(),
        })?;
    let track_id = track.id;
    let audio_params = track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        .ok_or_else(|| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: "track has no audio codec parameters".to_string(),
        })?
        .clone();

    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(&audio_params, &AudioDecoderOptions::default())
        .map_err(|e| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: format!("unsupported audio codec: {e}"),
        })?;

    let mut samples: Vec<i16> = Vec::new();
    let mut channels = audio_params
        .channels
        .as_ref()
        .map(|c| c.count())
        .unwrap_or(1)
        .max(1);
    let mut sample_rate = audio_params.sample_rate.unwrap_or(44_100);

    loop {
        if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
            return Err(AnyvertError::Cancelled);
        }
        let packet = match format.next_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) => break,
            Err(SymphoniaError::ResetRequired) => break,
            Err(SymphoniaError::IoError(err))
                if err.kind() == std::io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            Err(err) => {
                return Err(AnyvertError::ImageError {
                    path: path.to_path_buf(),
                    message: format!("audio read error: {err}"),
                });
            }
        };

        if packet.track_id != track_id {
            continue;
        }

        match decoder.decode(&packet) {
            Ok(buf) => {
                let spec = buf.spec();
                channels = spec.channels().count().max(1);
                sample_rate = spec.rate();
                append_generic_as_i16(buf, &mut samples);
                if (samples.len() as u64).saturating_mul(2)
                    > anyvert_core::DEFAULT_MAX_MEMORY_FILE_BYTES
                {
                    return Err(AnyvertError::InvalidOption {
                        name: "audio_size".to_string(),
                        reason: "decoded PCM audio exceeds the 512 MiB in-memory processing limit"
                            .to_string(),
                    });
                }
            }
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(SymphoniaError::IoError(_)) => break,
            Err(err) => {
                return Err(AnyvertError::ImageError {
                    path: path.to_path_buf(),
                    message: format!("audio decode error: {err}"),
                });
            }
        }
    }

    Ok((samples, channels, sample_rate))
}

fn append_generic_as_i16(buf: GenericAudioBufferRef<'_>, out: &mut Vec<i16>) {
    let frames = buf.frames();
    let chs = buf.spec().channels().count();
    out.reserve(frames * chs);

    macro_rules! push_interleaved {
        ($b:expr, $conv:expr) => {{
            for f in 0..$b.frames() {
                for ch in 0..chs {
                    if let Some(plane) = $b.plane(ch) {
                        out.push($conv(plane[f]));
                    }
                }
            }
        }};
    }

    match buf {
        GenericAudioBufferRef::U8(b) => push_interleaved!(b, |s: u8| (s as i16 - 128) << 8),
        GenericAudioBufferRef::U16(b) => push_interleaved!(b, |s: u16| (s as i32 - 32768) as i16),
        GenericAudioBufferRef::U24(b) => {
            push_interleaved!(b, |s: symphonia::core::audio::sample::u24| {
                ((s.inner() as i32 - 8_388_608) >> 8) as i16
            })
        }
        GenericAudioBufferRef::U32(b) => {
            push_interleaved!(b, |s: u32| ((s as i64 - 2_147_483_648) >> 16) as i16)
        }
        GenericAudioBufferRef::S8(b) => push_interleaved!(b, |s: i8| (s as i16) << 8),
        GenericAudioBufferRef::S16(b) => push_interleaved!(b, |s: i16| s),
        GenericAudioBufferRef::S24(b) => {
            push_interleaved!(b, |s: symphonia::core::audio::sample::i24| (s.inner() >> 8)
                as i16)
        }
        GenericAudioBufferRef::S32(b) => push_interleaved!(b, |s: i32| (s >> 16) as i16),
        GenericAudioBufferRef::F32(b) => {
            push_interleaved!(b, |s: f32| (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16)
        }
        GenericAudioBufferRef::F64(b) => {
            push_interleaved!(b, |s: f64| (s.clamp(-1.0, 1.0) * i16::MAX as f64) as i16)
        }
    }
}

pub(crate) fn write_wav(
    samples: &[i16],
    channels: usize,
    sample_rate: u32,
    path: &Path,
) -> Result<()> {
    let spec = hound::WavSpec {
        channels: channels as u16,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer =
        hound::WavWriter::create(path, spec).map_err(|e| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: format!("failed to create WAV: {e}"),
        })?;
    for &s in samples {
        writer
            .write_sample(s)
            .map_err(|e| AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: e.to_string(),
            })?;
    }
    writer.finalize().map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    Ok(())
}

fn write_wav_24(samples: &[i16], channels: usize, sample_rate: u32, path: &Path) -> Result<()> {
    let spec = hound::WavSpec {
        channels: channels as u16,
        sample_rate,
        bits_per_sample: 24,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer =
        hound::WavWriter::create(path, spec).map_err(|e| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: format!("failed to create 24-bit WAV: {e}"),
        })?;
    for &s in samples {
        writer
            .write_sample((s as i32) << 8)
            .map_err(|e| AnyvertError::ImageError {
                path: path.to_path_buf(),
                message: e.to_string(),
            })?;
    }
    writer.finalize().map_err(|e| AnyvertError::ImageError {
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    Ok(())
}

fn write_flac(samples: &[i16], channels: usize, sample_rate: u32, path: &Path) -> Result<()> {
    let signal: Vec<i32> = samples.iter().map(|&s| s as i32).collect();
    let config = flacenc::config::Encoder::default()
        .into_verified()
        .map_err(|(_, e)| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: format!("invalid FLAC config: {e:?}"),
        })?;
    let source =
        flacenc::source::MemSource::from_samples(&signal, channels, 16, sample_rate as usize);
    let mut flac_stream = flacenc::encode_with_fixed_block_size(&config, source, config.block_size)
        .map_err(|e| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: format!("FLAC encode failed: {e:?}"),
        })?;
    flac_stream
        .stream_info_mut()
        .set_block_sizes(config.block_size, config.block_size)
        .map_err(|e| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: format!("FLAC header update failed: {e:?}"),
        })?;
    let mut sink = ByteSink::new();
    flac_stream
        .write(&mut sink)
        .map_err(|e| AnyvertError::ImageError {
            path: path.to_path_buf(),
            message: format!("FLAC write failed: {e:?}"),
        })?;
    std::fs::write(path, sink.as_slice()).map_err(|e| AnyvertError::io(path, e))?;
    Ok(())
}

/// Converts interleaved `i16` PCM between mono and stereo.
pub fn mix_channels(samples: &[i16], src_ch: usize, dst_ch: usize) -> Vec<i16> {
    if src_ch == 0 || src_ch == dst_ch {
        return samples.to_vec();
    }
    let frames = samples.len() / src_ch;
    let mut out = Vec::with_capacity(frames * dst_ch);
    for f in 0..frames {
        let base = f * src_ch;
        if dst_ch == 1 {
            let sum: i32 = (0..src_ch).map(|c| samples[base + c] as i32).sum();
            out.push((sum / src_ch as i32).clamp(i16::MIN as i32, i16::MAX as i32) as i16);
        } else {
            let l = samples[base];
            let r = if src_ch >= 2 { samples[base + 1] } else { l };
            out.push(l);
            out.push(r);
        }
    }
    out
}

/// Resamples interleaved `i16` PCM audio using linear interpolation.
pub fn resample_audio_linear(
    samples: &[i16],
    channels: usize,
    src_sr: u32,
    dst_sr: u32,
) -> Vec<i16> {
    if channels == 0 || src_sr == 0 || dst_sr == 0 || src_sr == dst_sr {
        return samples.to_vec();
    }
    let src_frames = samples.len() / channels;
    if src_frames < 2 {
        return samples.to_vec();
    }
    let ratio = src_sr as f64 / dst_sr as f64;
    let dst_frames = ((src_frames as f64) / ratio).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(dst_frames * channels);
    for i in 0..dst_frames {
        let pos = (i as f64 * ratio).min((src_frames - 1) as f64);
        let idx0 = pos.floor() as usize;
        let idx1 = (idx0 + 1).min(src_frames - 1);
        let frac = pos - idx0 as f64;
        for ch in 0..channels {
            let s0 = samples[idx0 * channels + ch] as f64;
            let s1 = samples[idx1 * channels + ch] as f64;
            let v = s0 + (s1 - s0) * frac;
            out.push(v.round().clamp(i16::MIN as f64, i16::MAX as f64) as i16);
        }
    }
    out
}

/// Extracts normalized peak amplitude buckets (`0.0..=1.0`) suitable for UI waveform rendering.
pub fn extract_audio_waveform(path: &Path, buckets: usize) -> Result<Vec<f32>> {
    let (samples, channels, _) = decode_audio_to_i16(path)?;
    if samples.is_empty() || buckets == 0 {
        return Ok(Vec::new());
    }
    let frames = samples.len() / channels.max(1);
    let step = (frames as f64 / buckets as f64).max(1.0);
    let mut peaks = Vec::with_capacity(buckets);
    for b in 0..buckets {
        let start = (b as f64 * step).floor() as usize;
        let end = (((b + 1) as f64 * step).ceil() as usize).min(frames);
        let mut max_abs: i32 = 0;
        for f in start..end {
            for ch in 0..channels.max(1) {
                if let Some(&s) = samples.get(f * channels.max(1) + ch) {
                    max_abs = max_abs.max((s as i32).abs());
                }
            }
        }
        peaks.push((max_abs as f32 / i16::MAX as f32).clamp(0.0, 1.0));
    }
    Ok(peaks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_wav_inspects_and_encodes_lossless_flac_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let wav = dir.path().join("tone.wav");
        let wav24 = dir.path().join("tone24.wav");
        let flac = dir.path().join("tone.flac");

        let samples: Vec<i16> = (0..4410)
            .map(|i| ((i as f32 * 0.06).sin() * 12000.0) as i16)
            .collect();
        write_wav(&samples, 1, 44_100, &wav).unwrap();

        let info = inspect_audio(&wav).unwrap();
        assert_eq!(info.sample_rate, 44_100);
        assert_eq!(info.channels, 1);

        let (dec, ch, rate) = decode_audio_to_i16(&wav).unwrap();
        assert_eq!(ch, 1);
        assert_eq!(rate, 44_100);
        assert_eq!(dec.len(), samples.len());

        write_wav_24(&dec, ch, rate, &wav24).unwrap();
        assert!(wav24.exists());

        write_flac(&dec, ch, rate, &flac).unwrap();
        let raw = std::fs::read(&flac).unwrap();
        assert!(raw.starts_with(b"fLaC"));

        let (dec2, ch2, rate2) = decode_audio_to_i16(&flac).unwrap();
        assert_eq!(ch2, 1);
        assert_eq!(rate2, 44_100);
        assert_eq!(dec2, samples);

        // Verify channel mixdown + linear resampling + waveform peak buckets.
        let stereo = mix_channels(&samples, 1, 2);
        assert_eq!(stereo.len(), samples.len() * 2);
        let mono = mix_channels(&stereo, 2, 1);
        assert_eq!(mono, samples);
        let half = resample_audio_linear(&samples, 1, 44_100, 22_050);
        assert!((half.len() as isize - (samples.len() / 2) as isize).abs() <= 1);
        let peaks = extract_audio_waveform(&wav, 16).unwrap();
        assert_eq!(peaks.len(), 16);
        assert!(peaks.iter().all(|&p| (0.0..=1.0).contains(&p)));
    }
}
