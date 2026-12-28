use anyvert_core::{
    AnyvertError, CapabilityArity, ConversionJob, ConversionWarning, EngineCapability,
    EngineDescriptor, FileFormat, Operation, Result,
};
use anyvert_registry::ConversionEngine;
use std::env;
use std::fs;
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
        let local = PathBuf::from(local);
        extras.push(local.join(r"Microsoft\WinGet\Links\ffmpeg.exe"));
        // Also scan winget Gyan.FFmpeg package dir for freshly installed shells before PATH reload.
        let pkgs = local.join(r"Microsoft\WinGet\Packages");
        if let Ok(entries) = fs::read_dir(&pkgs) {
            for entry in entries.flatten() {
                if entry.file_name().to_string_lossy().contains("FFmpeg")
                    && let Some(found) = find_file_recursive(&entry.path(), "ffmpeg.exe", 4)
                {
                    extras.push(found);
                }
            }
        }
    }
    find_executable(&["ffmpeg.exe", "ffmpeg"], &extras)
}

pub fn discover_ffprobe() -> Option<PathBuf> {
    let mut extras = vec![
        PathBuf::from(r"C:\ffmpeg\bin\ffprobe.exe"),
        PathBuf::from(r"C:\Program Files\FFmpeg\bin\ffprobe.exe"),
    ];
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        let local = PathBuf::from(local);
        extras.push(local.join(r"Microsoft\WinGet\Links\ffprobe.exe"));
        if let Some(ffmpeg) = discover_ffmpeg()
            && let Some(dir) = ffmpeg.parent()
        {
            extras.push(dir.join("ffprobe.exe"));
        }
    }
    find_executable(&["ffprobe.exe", "ffprobe"], &extras)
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

fn find_file_recursive(dir: &Path, filename: &str, max_depth: usize) -> Option<PathBuf> {
    if max_depth == 0 {
        return None;
    }
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file()
            && path
                .file_name()
                .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(filename))
        {
            return Some(path);
        }
        if path.is_dir()
            && let Some(found) = find_file_recursive(&path, filename, max_depth - 1)
        {
            return Some(found);
        }
    }
    None
}

pub fn discover_all_external_tools() -> Vec<ExternalToolStatus> {
    vec![
        ExternalToolStatus {
            id: "cli-ffmpeg",
            name: "FFmpeg (Audio / Video)",
            executable: discover_ffmpeg(),
            license: "LGPL-2.1+ or GPL-2.0+ (build-dependent)",
            install_hint: "winget install --id Gyan.FFmpeg -e",
            notes: "Unbundled external CLI. Handles audio/video conversion and audio extraction.",
        },
        ExternalToolStatus {
            id: "cli-7zip",
            name: "7-Zip (Archives)",
            executable: discover_7zip(),
            license: "LGPL-2.1+ / BSD + unRAR restriction",
            install_hint: "winget install --id 7zip.7zip -e",
            notes: "Unbundled external CLI. RAR support is extract-only under the unRAR license.",
        },
        ExternalToolStatus {
            id: "cli-pandoc",
            name: "Pandoc (Markup / Docs)",
            executable: discover_pandoc(),
            license: "GPL-2.0+",
            install_hint: "winget install --id JohnMacFarlane.Pandoc -e",
            notes: "Unbundled external CLI for Markdown, HTML, TXT, and structural DOCX conversions.",
        },
        ExternalToolStatus {
            id: "cli-libreoffice",
            name: "LibreOffice (Office -> PDF)",
            executable: discover_libreoffice(),
            license: "MPL-2.0",
            install_hint: "winget install --id TheDocumentFoundation.LibreOffice -e",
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
                        "Requires user-installed FFmpeg (winget install --id Gyan.FFmpeg -e)."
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
                    "Requires user-installed Pandoc (winget install --id JohnMacFarlane.Pandoc -e)."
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

/// Process-isolated 7-Zip adapter for archive creation/repacking & extraction.
/// RAR creation is intentionally never offered (unRAR license restriction).
pub struct SevenZipEngine {
    executable: Option<PathBuf>,
}

impl SevenZipEngine {
    pub fn discover() -> Self {
        Self {
            executable: discover_7zip(),
        }
    }

    /// Creates a ZIP/7Z archive from one or more input paths using `7z.exe`.
    pub fn create_archive(
        &self,
        sources: &[PathBuf],
        destination: &Path,
        target_format: FileFormat,
    ) -> Result<()> {
        let Some(exe) = &self.executable else {
            return Err(AnyvertError::EngineNotFound {
                operation: "archive".to_string(),
                format: target_format.display_name().to_string(),
            });
        };
        let t_flag = match target_format {
            FileFormat::Zip => "-tzip",
            FileFormat::SevenZip => "-t7z",
            FileFormat::Tar => "-ttar",
            FileFormat::Gzip => "-tgzip",
            other => {
                return Err(AnyvertError::UnsupportedConversion {
                    from: "files".to_string(),
                    to: other.display_name().to_string(),
                    reason: "7-Zip adapter supports creating ZIP, 7Z, TAR, and GZIP only (no RAR)"
                        .to_string(),
                });
            }
        };

        let mut args = vec![
            "a".to_string(),
            "-y".to_string(),
            t_flag.to_string(),
            destination.display().to_string(),
        ];
        for src in sources {
            args.push(src.display().to_string());
        }
        let seed = sources
            .first()
            .cloned()
            .unwrap_or_else(|| destination.to_path_buf());
        run_external_cli(exe, &args, &seed)
    }

    /// Extracts an archive safely into `out_dir` using `7z.exe`.
    pub fn extract_archive(&self, archive: &Path, out_dir: &Path) -> Result<()> {
        let Some(exe) = &self.executable else {
            return Err(AnyvertError::EngineNotFound {
                operation: "extract".to_string(),
                format: archive.display().to_string(),
            });
        };
        fs::create_dir_all(out_dir).map_err(|e| AnyvertError::io(out_dir, e))?;
        let args = vec![
            "x".to_string(),
            "-y".to_string(),
            format!("-o{}", out_dir.display()),
            archive.display().to_string(),
        ];
        run_external_cli(exe, &args, archive)
    }
}

impl ConversionEngine for SevenZipEngine {
    fn descriptor(&self) -> EngineDescriptor {
        let read_fmts = vec![
            FileFormat::Zip,
            FileFormat::SevenZip,
            FileFormat::Tar,
            FileFormat::Gzip,
            FileFormat::Rar,
        ];
        let write_fmts = vec![FileFormat::Zip, FileFormat::SevenZip, FileFormat::Tar];

        EngineDescriptor {
            id: "cli-7zip".to_string(),
            name: "7-Zip (External CLI)".to_string(),
            version: if self.executable.is_some() {
                "detected".to_string()
            } else {
                "not installed".to_string()
            },
            license: "LGPL-2.1+ / BSD + unRAR restriction (unbundled)".to_string(),
            external_dependencies: vec!["7z".to_string()],
            supports_batch: true,
            supports_merge: true,
            supports_split: false,
            available: self.executable.is_some(),
            capabilities: vec![
                EngineCapability {
                    operation: Operation::Convert,
                    input_formats: read_fmts.clone(),
                    output_formats: write_fmts,
                    arity: CapabilityArity::Single,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec![
                        "RAR creation is forbidden by the unRAR license (extract-only)."
                            .to_string(),
                    ],
                },
                EngineCapability {
                    operation: Operation::Extract,
                    input_formats: read_fmts,
                    output_formats: Vec::new(),
                    arity: CapabilityArity::SplitOneToMany,
                    supports_resize: false,
                    supports_quality: false,
                    limitations: vec!["Extracts archive entries to target folder.".to_string()],
                },
            ],
            limitations: vec![
                "Invoked as an isolated external process; never bundled or linked.".to_string(),
            ],
        }
    }

    fn execute_to_stage(
        &self,
        job: &ConversionJob,
        staging_path: &Path,
    ) -> Result<Vec<ConversionWarning>> {
        if self.executable.is_none() {
            return Err(AnyvertError::EngineNotFound {
                operation: "convert".to_string(),
                format: job.source_format.display_name().to_string(),
            });
        }
        // Extract into an isolated temp directory, then repack into the requested target archive.
        let temp_dir = tempfile::tempdir().map_err(|e| AnyvertError::io(&job.source_path, e))?;
        self.extract_archive(&job.source_path, temp_dir.path())?;
        let entries: Vec<PathBuf> = fs::read_dir(temp_dir.path())
            .map_err(|e| AnyvertError::io(temp_dir.path(), e))?
            .flatten()
            .map(|e| e.path())
            .collect();
        if entries.is_empty() {
            return Err(AnyvertError::EmptyOutput {
                path: staging_path.to_path_buf(),
            });
        }
        // Remove empty staging placeholder so 7z writes a clean archive at staging_path.
        let _ = fs::remove_file(staging_path);
        self.create_archive(&entries, staging_path, job.target_format)?;
        Ok(Vec::new())
    }
}

/// Process-isolated LibreOffice headless adapter (DOCX/HTML/TXT -> PDF).
/// Explicitly omits PDF -> DOCX because LibreOffice opens PDFs in Draw with poor layout fidelity.
pub struct LibreOfficeEngine {
    executable: Option<PathBuf>,
}

impl LibreOfficeEngine {
    pub fn discover() -> Self {
        Self {
            executable: discover_libreoffice(),
        }
    }
}

impl ConversionEngine for LibreOfficeEngine {
    fn descriptor(&self) -> EngineDescriptor {
        EngineDescriptor {
            id: "cli-libreoffice".to_string(),
            name: "LibreOffice (External CLI)".to_string(),
            version: if self.executable.is_some() {
                "detected".to_string()
            } else {
                "not installed".to_string()
            },
            license: "MPL-2.0 (unbundled)".to_string(),
            external_dependencies: vec!["soffice".to_string()],
            supports_batch: true,
            supports_merge: false,
            supports_split: false,
            available: self.executable.is_some(),
            capabilities: vec![EngineCapability {
                operation: Operation::Convert,
                input_formats: vec![FileFormat::Docx, FileFormat::Html, FileFormat::Text],
                output_formats: vec![FileFormat::Pdf],
                arity: CapabilityArity::Single,
                supports_resize: false,
                supports_quality: false,
                limitations: vec![
                    "High fidelity for Office -> PDF. PDF -> DOCX is intentionally unsupported here (LibreOffice imports PDF into Draw, not Writer).".to_string(),
                    "Uses isolated temporary UserInstallation profiles to avoid lock conflicts.".to_string(),
                ],
            }],
            limitations: vec![
                "Invoked as an isolated external process; never bundled or linked.".to_string(),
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
        if job.target_format != FileFormat::Pdf {
            return Err(AnyvertError::UnsupportedConversion {
                from: job.source_format.display_name().to_string(),
                to: job.target_format.display_name().to_string(),
                reason: "LibreOffice adapter currently targets PDF output only".to_string(),
            });
        }

        let work_dir = tempfile::tempdir().map_err(|e| AnyvertError::io(&job.source_path, e))?;
        let profile_dir = work_dir.path().join("profile");
        let out_dir = work_dir.path().join("out");
        fs::create_dir_all(&profile_dir).map_err(|e| AnyvertError::io(&profile_dir, e))?;
        fs::create_dir_all(&out_dir).map_err(|e| AnyvertError::io(&out_dir, e))?;

        let profile_url = format!(
            "file:///{}",
            profile_dir.to_string_lossy().replace('\\', "/")
        );
        let args = vec![
            "--headless".to_string(),
            format!("-env:UserInstallation={profile_url}"),
            "--convert-to".to_string(),
            "pdf".to_string(),
            "--outdir".to_string(),
            out_dir.display().to_string(),
            job.source_path.display().to_string(),
        ];
        run_external_cli(exe, &args, &job.source_path)?;

        let stem = job
            .source_path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let produced = out_dir.join(format!("{stem}.pdf"));
        if !produced.is_file() {
            return Err(AnyvertError::EmptyOutput {
                path: staging_path.to_path_buf(),
            });
        }
        fs::copy(&produced, staging_path).map_err(|e| AnyvertError::io(staging_path, e))?;
        Ok(Vec::new())
    }
}
