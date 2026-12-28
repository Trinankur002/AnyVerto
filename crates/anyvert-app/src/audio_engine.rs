use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionJob, ConversionWarning, EngineCapability,
    EngineDescriptor, FileFormat, Operation, Result, to_extended_length_path,
};
use anyvert_registry::ConversionEngine;
use flacenc::bitsink::ByteSink;
use flacenc::component::BitRepr;
use flacenc::error::Verify;
use std::fs::File;
use std::path::Path;
use symphonia::core::audio::{Audio, GenericAudioBufferRef};
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::formats::probe::Hint;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::TimeBase;

/// Pure-Rust native audio engine:
/// Decodes MP3, WAV, FLAC, OGG, and MP4/M4A audio via `symphonia 0.6.1`,
/// encodes WAV via `hound` and lossless FLAC via `flacenc`.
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
            FileFormat::Mp4,
        ];
        let outputs = vec![FileFormat::Wav, FileFormat::Flac];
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
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "Exports uncompressed PCM WAV or lossless FLAC in pure Rust.".to_string(),
                        "MP4 inputs extract and decode the default audio track.".to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Extract,
                    input_formats: vec![FileFormat::Mp4],
                    output_formats: outputs,
                    arity: CapabilityArity::Single,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec!["Extracts primary audio stream from MP4 container.".to_string()],
                },
            ],
            limitations: vec![
                "100% pure Rust — zero external applications required. Lossy MP3/AAC encoding is not yet included."
                    .to_string(),
            ],
        }
    }

    fn execute_to_stage(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
    ) -> Result<Vec<ConversionWarning>> {
        let (samples, channels, sample_rate) = decode_audio_to_i16(&job.source_path)?;
        if samples.is_empty() {
            return Err(AnyvertError::EmptyOutput {
                path: staging_path.to_path_buf(),
            });
        }

        match job.target_format {
            FileFormat::Wav => write_wav(&samples, channels, sample_rate, staging_path)?,
            FileFormat::Flac => write_flac(&samples, channels, sample_rate, staging_path)?,
            other => {
                return Err(AnyvertError::UnsupportedConversion {
                    from: job.source_format.display_name().to_string(),
                    to: other.display_name().to_string(),
                    reason: "native audio engine exports WAV and FLAC".to_string(),
                });
            }
        }
        Ok(Vec::new())
    }
}

/// Decodes the first audio track of `path` into interleaved `i16` PCM samples.
pub fn decode_audio_to_i16(path: &Path) -> Result<(Vec<i16>, usize, u32)> {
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
    let _tb: Option<TimeBase> = track.time_base;

    loop {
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

fn write_wav(samples: &[i16], channels: usize, sample_rate: u32, path: &Path) -> Result<()> {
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
    // Match reference libflac behavior: fixed-blocksize streams declare equal
    // min/max block sizes in STREAMINFO (the trailing frame is allowed to be shorter).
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_wav_and_encodes_lossless_flac_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let wav = dir.path().join("tone.wav");
        let flac = dir.path().join("tone.flac");

        let samples: Vec<i16> = (0..4410)
            .map(|i| ((i as f32 * 0.06).sin() * 12000.0) as i16)
            .collect();
        write_wav(&samples, 1, 44_100, &wav).unwrap();

        let (dec, ch, rate) = decode_audio_to_i16(&wav).unwrap();
        assert_eq!(ch, 1);
        assert_eq!(rate, 44_100);
        assert_eq!(dec.len(), samples.len());

        write_flac(&dec, ch, rate, &flac).unwrap();
        let raw = std::fs::read(&flac).unwrap();
        assert!(raw.starts_with(b"fLaC"));

        let (dec2, ch2, rate2) = decode_audio_to_i16(&flac).unwrap();
        assert_eq!(ch2, 1);
        assert_eq!(rate2, 44_100);
        assert_eq!(dec2, samples);
    }
}
