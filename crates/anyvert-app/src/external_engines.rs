use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionJob, ConversionWarning, EngineCapability,
    EngineDescriptor, FileFormat, Operation, Result,
};
use anyvert_registry::ConversionEngine;
use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Metadata about an optional external CLI engine discovered lazily on the user's machine.
#[derive(Debug, Clone)]
pub struct ExternalToolStatus {
    pub id: &'static str,
    pub name: &'static str,
    pub executable: Option<PathBuf>,
    pub license: &'static str,
    pub install_hint: &'static str,
    pub notes: &'static str,
}

fn find_executable(names: &[&str], common_paths: &[PathBuf]) -> Option<PathBuf> {
    if let Some(path_var) = env::var_os("PATH") {
        for dir in env::split_paths(&path_var) {
            for name in names {
                let candidate = dir.join(name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    common_paths.iter().find(|p| p.is_file()).cloned()
}

pub fn discover_ffmpeg() -> Option<PathBuf> {
    let mut extras = vec![
        PathBuf::from(r"C:\ffmpeg\bin\ffmpeg.exe"),
        PathBuf::from(r"C:\Program Files\FFmpeg\bin\ffmpeg.exe"),
    ];
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        extras.push(PathBuf::from(local).join(r"Microsoft\WinGet\Links\ffmpeg.exe"));
    }
    find_executable(&["ffmpeg.exe", "ffmpeg"], &extras)
}

pub fn discover_7zip() -> Option<PathBuf> {
    let extras = vec![
        PathBuf::from(r"C:\Program Files\7-Zip\7z.exe"),
        PathBuf::from(r"C:\Program Files (x86)\7-Zip\7z.exe"),
    ];
    find_executable(&["7z.exe", "7z"], &extras)
}

pub fn discover_pandoc() -> Option<PathBuf> {
    let mut extras = vec![PathBuf::from(r"C:\Program Files\Pandoc\pandoc.exe")];
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        extras.push(PathBuf::from(local).join(r"Pandoc\pandoc.exe"));
    }
    find_executable(&["pandoc.exe", "pandoc"], &extras)
}

pub fn discover_libreoffice() -> Option<PathBuf> {
    let extras = vec![
        PathBuf::from(r"C:\Program Files\LibreOffice\program\soffice.exe"),
        PathBuf::from(r"C:\Program Files (x86)\LibreOffice\program\soffice.exe"),
    ];
    find_executable(&["soffice.exe", "libreoffice"], &extras)
}

pub fn discover_all_external_tools() -> Vec<ExternalToolStatus> {
    vec![
        ExternalToolStatus {
            id: "cli-ffmpeg",
            name: "FFmpeg (Audio / Video)",
            executable: discover_ffmpeg(),
            license: "LGPL-2.1+ or GPL-2.0+ (build-dependent)",
            install_hint: "winget install Gyan.FFmpeg",
            notes: "Unbundled external CLI. Handles audio/video conversion and audio extraction.",
        },
        ExternalToolStatus {
            id: "cli-7zip",
            name: "7-Zip (Archives)",
            executable: discover_7zip(),
            license: "LGPL-2.1+ / BSD + unRAR restriction",
            install_hint: "winget install 7zip.7zip",
            notes: "Unbundled external CLI. RAR support is extract-only under the unRAR license.",
        },
        ExternalToolStatus {
            id: "cli-pandoc",
            name: "Pandoc (Markup / Docs)",
            executable: discover_pandoc(),
            license: "GPL-2.0+",
            install_hint: "winget install JohnMacFarlane.Pandoc",
            notes: "Unbundled external CLI for Markdown, HTML, TXT, and structural DOCX conversions.",
        },
        ExternalToolStatus {
            id: "cli-libreoffice",
            name: "LibreOffice (Office -> PDF)",
            executable: discover_libreoffice(),
            license: "MPL-2.0",
            install_hint: "winget install TheDocumentFoundation.LibreOffice",
            notes: "Unbundled external CLI. Best for DOCX -> PDF; not recommended for PDF -> DOCX.",
        },
    ]
}

fn run_external_cli(exe: &Path, args: &[String], src: &Path) -> Result<()> {
    let mut cmd = Command::new(exe);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let output = cmd.output().map_err(|e| AnyvertError::io(exe, e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let trimmed: String = stderr.trim().chars().take(400).collect();
        return Err(AnyvertError::ImageError {
            path: src.to_path_buf(),
            message: format!(
                "external tool '{}' exited with {}: {trimmed}",
                exe.display(),
                output.status
            ),
        });
    }
    Ok(())
}

/// Process-isolated FFmpeg adapter (lazy: only runs when invoked and FFmpeg is installed).
pub struct FfmpegEngine {
    executable: Option<PathBuf>,
}

impl FfmpegEngine {
    pub fn discover() -> Self {
        Self {
            executable: discover_ffmpeg(),
        }
    }
}

impl ConversionEngine for FfmpegEngine {
    fn descriptor(&self) -> EngineDescriptor {
        let audio = vec![
            FileFormat::Mp3,
            FileFormat::Wav,
            FileFormat::Flac,
            FileFormat::Ogg,
        ];
        let video = vec![FileFormat::Mp4, FileFormat::Mkv, FileFormat::Webm];
        let mut inputs = audio.clone();
        inputs.extend(video.clone());
        let mut outputs = audio.clone();
        outputs.extend(video.clone());

        EngineDescriptor {
            id: "cli-ffmpeg".to_string(),
            name: "FFmpeg (External CLI)".to_string(),
            version: if self.executable.is_some() {
                "detected".to_string()
            } else {
                "not installed".to_string()
            },
            license: "LGPL-2.1+ or GPL-2.0+ (unbundled)".to_string(),
            external_dependencies: vec!["ffmpeg".to_string()],
            supports_batch: true,
            supports_merge: false,
            supports_split: false,
            available: self.executable.is_some(),
            capabilities: vec![
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: inputs,
                    output_formats: outputs,
                    arity: CapabilityArity::Batch,
                    supports_resize: false,
                    supports_quality: true,
                    limitations: vec![
                        "Requires user-installed FFmpeg on PATH (winget install Gyan.FFmpeg)."
                            .to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Extract,
                    input_formats: video,
                    output_formats: audio,
                    arity: CapabilityArity::Single,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec!["Extracts primary audio stream.".to_string()],
                },
            ],
            limitations: vec![
                "Invoked as an isolated external process; never bundled or statically linked."
                    .to_string(),
            ],
        }
    }

    fn execute_to_stage(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
    ) -> Result<Vec<ConversionWarning>> {
        let Some(exe) = &self.executable else {
            return Err(AnyvertError::EngineNotFound {
                operation: "convert".to_string(),
                format: job.source_format.display_name().to_string(),
            });
        };

        let ext = job.target_format.extension();
        let format_flag = match job.target_format {
            FileFormat::Mkv => "matroska",
            FileFormat::Mp3 => "mp3",
            FileFormat::Wav => "wav",
            FileFormat::Flac => "flac",
            FileFormat::Ogg => "ogg",
            FileFormat::Mp4 => "mp4",
            FileFormat::Webm => "webm",
            _ => ext,
        };

        let args = vec![
            "-y".to_string(),
            "-i".to_string(),
            job.source_path.display().to_string(),
            "-f".to_string(),
            format_flag.to_string(),
            staging_path.display().to_string(),
        ];
        run_external_cli(exe, &args, &job.source_path)?;
        Ok(Vec::new())
    }
}

/// Process-isolated Pandoc adapter for markup and structural document conversion.
pub struct PandocEngine {
    executable: Option<PathBuf>,
}

impl PandocEngine {
    pub fn discover() -> Self {
        Self {
            executable: discover_pandoc(),
        }
    }
}

impl ConversionEngine for PandocEngine {
    fn descriptor(&self) -> EngineDescriptor {
        let supported = vec![
            FileFormat::Markdown,
            FileFormat::Html,
            FileFormat::Text,
            FileFormat::Docx,
        ];
        EngineDescriptor {
            id: "cli-pandoc".to_string(),
            name: "Pandoc (External CLI)".to_string(),
            version: if self.executable.is_some() {
                "detected".to_string()
            } else {
                "not installed".to_string()
            },
            license: "GPL-2.0+ (unbundled)".to_string(),
            external_dependencies: vec!["pandoc".to_string()],
            supports_batch: true,
            supports_merge: false,
            supports_split: false,
            available: self.executable.is_some(),
            capabilities: vec![EngineCapability {
                operation: Operation::Convert,
                input_formats: supported.clone(),
                output_formats: supported,
                arity: CapabilityArity::Batch,
                supports_resize: false,
                supports_quality: false,
                limitations: vec![
                    "Complex DOCX floating layouts/shapes may be simplified during AST conversion."
                        .to_string(),
                    "Requires user-installed Pandoc (winget install JohnMacFarlane.Pandoc)."
                        .to_string(),
                ],
            }],
            limitations: vec![
                "Invoked as an isolated external process; never linked into Anyvert.".to_string(),
            ],
        }
    }

    fn execute_to_stage(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
    ) -> Result<Vec<ConversionWarning>> {
        let Some(exe) = &self.executable else {
            return Err(AnyvertError::EngineNotFound {
                operation: "convert".to_string(),
                format: job.source_format.display_name().to_string(),
            });
        };

        let to_fmt = match job.target_format {
            FileFormat::Markdown => "markdown",
            FileFormat::Html => "html",
            FileFormat::Text => "plain",
            FileFormat::Docx => "docx",
            other => {
                return Err(AnyvertError::UnsupportedConversion {
                    from: job.source_format.display_name().to_string(),
                    to: other.display_name().to_string(),
                    reason: "unsupported by pandoc adapter".to_string(),
                });
            }
        };

        let args = vec![
            job.source_path.display().to_string(),
            "-t".to_string(),
            to_fmt.to_string(),
            "-o".to_string(),
            staging_path.display().to_string(),
        ];
        run_external_cli(exe, &args, &job.source_path)?;
        Ok(vec![ConversionWarning::info(
            "pandoc_ast_conversion",
            "Converted structurally via Pandoc; verify complex layouts.",
        )])
    }
}
