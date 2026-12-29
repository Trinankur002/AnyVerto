use crate::{AnyvertError, CollisionPolicy, FileFormat, OutputPolicy, Result};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

pub const DEFAULT_MAX_MEMORY_FILE_BYTES: u64 = 512 * 1024 * 1024; // 512 MiB safety ceiling for DOM / in-memory parsers

const RESERVED_WINDOWS_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

#[derive(Debug, Clone)]
pub struct PlannedOutput {
    pub path: PathBuf,
    pub skipped_reason: Option<String>,
    pub renamed_from_collision: bool,
}

/// Returns `true` if the stem (ignoring extension) matches a reserved Windows DOS device name.
pub fn is_reserved_windows_name(name: &str) -> bool {
    let base = name.split('.').next().unwrap_or(name).trim_end();
    RESERVED_WINDOWS_NAMES
        .iter()
        .any(|reserved| base.eq_ignore_ascii_case(reserved))
}

/// Sanitizes a filename stem for safe creation on Windows NTFS while preserving Unicode characters.
pub fn sanitize_filename_stem(raw: &str) -> String {
    let mut cleaned: String = raw
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();

    // Windows strips trailing spaces and dots silently, which can cause surprising collisions.
    while cleaned.ends_with([' ', '.']) {
        cleaned.pop();
    }

    while cleaned.contains("..") {
        cleaned = cleaned.replace("..", "_");
    }

    if cleaned.is_empty() {
        cleaned = "output".to_string();
    }

    if is_reserved_windows_name(&cleaned) {
        cleaned.insert(0, '_');
    }

    cleaned
}

/// Applies the Windows extended-length path prefix (`\\?\`) when a path approaches or exceeds
/// `MAX_PATH` so filesystem APIs succeed cleanly.
pub fn to_extended_length_path(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        let raw = path.as_os_str().to_string_lossy();
        let normalized = raw.replace('/', "\\");
        if normalized.starts_with(r"\\?\") {
            return PathBuf::from(normalized);
        }
        if path.is_absolute() && normalized.len() >= 240 {
            if let Some(unc) = normalized.strip_prefix(r"\\") {
                return PathBuf::from(format!(r"\\?\UNC\{unc}"));
            }
            return PathBuf::from(format!(r"\\?\{normalized}"));
        }
    }
    path.to_path_buf()
}

pub fn ensure_safe_parent_dir(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        let ext_parent = to_extended_length_path(parent);
        fs::create_dir_all(&ext_parent).map_err(|e| AnyvertError::io(parent, e))?;
    }
    Ok(())
}

/// Normalizes a path into a canonical lookup key for `O(1)` batch collision checks.
pub fn normalize_path_key(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let trimmed = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    #[cfg(windows)]
    {
        trimmed.replace('/', "\\").to_ascii_lowercase()
    }
    #[cfg(not(windows))]
    {
        trimmed.to_string()
    }
}

/// Reads at most `max_bytes` from `path`, returning a clear error instead of risking OOM on huge files.
pub fn read_file_bounded(path: &Path, max_bytes: u64, context: &str) -> Result<Vec<u8>> {
    let ext = to_extended_length_path(path);
    let file = File::open(&ext).map_err(|e| AnyvertError::io(path, e))?;
    let meta = file.metadata().map_err(|e| AnyvertError::io(path, e))?;
    if meta.len() > max_bytes {
        return Err(AnyvertError::InvalidOption {
            name: "file_size".to_string(),
            reason: format!(
                "{context} exceeds the {} MiB in-memory processing limit (file is {} MiB)",
                max_bytes / (1024 * 1024),
                meta.len() / (1024 * 1024)
            ),
        });
    }
    let mut buf = Vec::with_capacity((meta.len() as usize).min(16 * 1024 * 1024));
    let mut limited = file.take(max_bytes + 1);
    limited
        .read_to_end(&mut buf)
        .map_err(|e| AnyvertError::io(path, e))?;
    if buf.len() as u64 > max_bytes {
        return Err(AnyvertError::InvalidOption {
            name: "file_size".to_string(),
            reason: format!(
                "{context} exceeds the {} MiB in-memory processing limit",
                max_bytes / (1024 * 1024)
            ),
        });
    }
    Ok(buf)
}

/// Reads a UTF-8 text file safely up to `max_bytes`, failing cleanly if oversized.
pub fn read_to_string_bounded(path: &Path, max_bytes: u64, context: &str) -> Result<String> {
    let bytes = read_file_bounded(path, max_bytes, context)?;
    String::from_utf8(bytes).map_err(|e| {
        AnyvertError::io(
            path,
            std::io::Error::new(std::io::ErrorKind::InvalidData, e.to_string()),
        )
    })
}

/// Normalizes paths for reliable same-file comparison on Windows (case-insensitive when UTF-8).
fn paths_refer_to_same_target(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    let ca = fs::canonicalize(to_extended_length_path(a)).ok();
    let cb = fs::canonicalize(to_extended_length_path(b)).ok();
    if let (Some(ca), Some(cb)) = (ca, cb) {
        return ca == cb;
    }
    #[cfg(windows)]
    {
        let sa = a.to_string_lossy().replace('/', "\\").to_ascii_lowercase();
        let sb = b.to_string_lossy().replace('/', "\\").to_ascii_lowercase();
        let sa = sa.strip_prefix(r"\\?\").unwrap_or(&sa);
        let sb = sb.strip_prefix(r"\\?\").unwrap_or(&sb);
        sa == sb
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Resolves a safe, collision-handled output path using `O(1)` normalized `HashSet` lookups
/// for large batch scaling.
pub fn plan_output_path_set(
    source: &Path,
    target_format: FileFormat,
    policy: &OutputPolicy,
    reserved_keys: &HashSet<String>,
) -> Result<PlannedOutput> {
    plan_output_path_impl(source, target_format, policy, |p| {
        reserved_keys.contains(&normalize_path_key(p))
    })
}

/// Resolves a safe, collision-handled output path without overwriting the original by default.
pub fn plan_output_path(
    source: &Path,
    target_format: FileFormat,
    policy: &OutputPolicy,
    reserved_in_batch: &[PathBuf],
) -> Result<PlannedOutput> {
    plan_output_path_impl(source, target_format, policy, |p| {
        reserved_in_batch
            .iter()
            .any(|r| paths_refer_to_same_target(r, p))
    })
}

fn plan_output_path_impl(
    source: &Path,
    target_format: FileFormat,
    policy: &OutputPolicy,
    is_reserved: impl Fn(&Path) -> bool,
) -> Result<PlannedOutput> {
    let ext = target_format.extension();
    if ext.is_empty() {
        return Err(AnyvertError::InvalidOption {
            name: "target_format".to_string(),
            reason: format!("format '{target_format}' has no valid file extension"),
        });
    }

    let raw_stem = source
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .ok_or_else(|| AnyvertError::InvalidPath {
            path: source.to_path_buf(),
            reason: "source path has no filename".to_string(),
        })?;
    let stem = sanitize_filename_stem(&raw_stem);

    let out_dir = match &policy.output_dir {
        Some(dir) => dir.clone(),
        None => source
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from(".")),
    };

    let candidate = out_dir.join(format!("{stem}.{ext}"));
    let is_same_as_source = paths_refer_to_same_target(source, &candidate);
    let exists_on_disk = to_extended_length_path(&candidate).exists();
    let clashes_in_batch = is_reserved(&candidate);

    let conflict =
        exists_on_disk || clashes_in_batch || (policy.protect_source && is_same_as_source);

    if !conflict {
        return Ok(PlannedOutput {
            path: candidate,
            skipped_reason: None,
            renamed_from_collision: false,
        });
    }

    match policy.collision {
        CollisionPolicy::Skip => Ok(PlannedOutput {
            path: candidate,
            skipped_reason: Some("output file already exists (collision policy: skip)".to_string()),
            renamed_from_collision: false,
        }),
        CollisionPolicy::Overwrite => {
            if policy.protect_source && is_same_as_source {
                return Err(AnyvertError::WouldOverwriteSource {
                    path: source.to_path_buf(),
                });
            }
            if clashes_in_batch {
                return Ok(PlannedOutput {
                    path: find_non_colliding_path(&out_dir, &stem, ext, &is_reserved)?,
                    skipped_reason: None,
                    renamed_from_collision: true,
                });
            }
            Ok(PlannedOutput {
                path: candidate,
                skipped_reason: None,
                renamed_from_collision: false,
            })
        }
        CollisionPolicy::AutoRename => {
            let unique = find_non_colliding_path(&out_dir, &stem, ext, &is_reserved)?;
            Ok(PlannedOutput {
                path: unique,
                skipped_reason: None,
                renamed_from_collision: true,
            })
        }
    }
}

fn find_non_colliding_path(
    out_dir: &Path,
    stem: &str,
    ext: &str,
    is_reserved: &impl Fn(&Path) -> bool,
) -> Result<PathBuf> {
    for n in 1..=10_000u32 {
        let candidate = out_dir.join(format!("{stem} ({n}).{ext}"));
        let exists = to_extended_length_path(&candidate).exists();
        if !exists && !is_reserved(&candidate) {
            return Ok(candidate);
        }
    }
    Err(AnyvertError::InvalidPath {
        path: out_dir.join(format!("{stem}.{ext}")),
        reason: "unable to find a unique non-colliding filename after 10,000 attempts".to_string(),
    })
}

/// Manages a unique temporary output file in the destination directory.
/// If dropped without calling [`AtomicStage::commit`], the temp file is deleted automatically.
pub struct AtomicStage {
    temp: NamedTempFile,
    destination: PathBuf,
}

impl AtomicStage {
    pub fn create(destination: &Path) -> Result<Self> {
        ensure_safe_parent_dir(destination)?;
        let parent = destination
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let ext_parent = to_extended_length_path(parent);

        let temp = tempfile::Builder::new()
            .prefix(".anyvert-")
            .suffix(".tmp")
            .tempfile_in(&ext_parent)
            .map_err(|e| AnyvertError::io(destination, e))?;

        Ok(Self {
            temp,
            destination: destination.to_path_buf(),
        })
    }

    pub fn temp_path(&self) -> &Path {
        self.temp.path()
    }

    pub fn destination(&self) -> &Path {
        &self.destination
    }

    /// Validates non-empty output and atomically commits the staged temp file to `destination`.
    pub fn commit(self, allow_overwrite: bool) -> Result<u64> {
        let meta =
            fs::metadata(self.temp.path()).map_err(|e| AnyvertError::io(self.temp.path(), e))?;
        let size = meta.len();
        if size == 0 {
            return Err(AnyvertError::EmptyOutput {
                path: self.destination,
            });
        }

        let dest = to_extended_length_path(&self.destination);
        if allow_overwrite {
            self.temp
                .persist(&dest)
                .map_err(|e| AnyvertError::io(&self.destination, e.error))?;
        } else {
            self.temp.persist_noclobber(&dest).map_err(|e| {
                if e.error.kind() == std::io::ErrorKind::AlreadyExists {
                    AnyvertError::WouldOverwrite {
                        path: self.destination.clone(),
                    }
                } else {
                    AnyvertError::io(&self.destination, e.error)
                }
            })?;
        }

        Ok(size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_reserved_and_invalid_windows_names() {
        assert_eq!(sanitize_filename_stem("CON"), "_CON");
        assert_eq!(sanitize_filename_stem("nul.backup"), "_nul.backup");
        assert_eq!(sanitize_filename_stem("a<b>c:d?e*"), "a_b_c_d_e_");
        assert_eq!(sanitize_filename_stem("trailing...   "), "trailing");
        assert_eq!(sanitize_filename_stem("日本語_фото"), "日本語_фото");
        assert_eq!(sanitize_filename_stem("   "), "output");
    }

    #[test]
    fn auto_renames_on_collision_and_source_protection() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("photo.png");
        fs::write(&src, b"data").unwrap();

        let policy = OutputPolicy::default();
        let planned = plan_output_path(&src, FileFormat::Png, &policy, &[]).unwrap();
        assert!(planned.renamed_from_collision);
        assert_eq!(planned.path, dir.path().join("photo (1).png"));
        assert!(planned.skipped_reason.is_none());
    }

    #[test]
    fn overwrite_refuses_to_clobber_source_when_protected() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("photo.png");
        fs::write(&src, b"data").unwrap();

        let policy = OutputPolicy {
            output_dir: None,
            collision: CollisionPolicy::Overwrite,
            protect_source: true,
        };
        let err = plan_output_path(&src, FileFormat::Png, &policy, &[]).unwrap_err();
        assert!(matches!(err, AnyvertError::WouldOverwriteSource { .. }));
    }

    #[test]
    fn skip_policy_marks_existing_output_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let src = dir.path().join("photo.png");
        let existing = dir.path().join("photo.jpg");
        fs::write(&src, b"src").unwrap();
        fs::write(&existing, b"existing").unwrap();

        let policy = OutputPolicy {
            output_dir: None,
            collision: CollisionPolicy::Skip,
            protect_source: true,
        };
        let planned = plan_output_path(&src, FileFormat::Jpeg, &policy, &[]).unwrap();
        assert!(planned.skipped_reason.is_some());
    }

    #[test]
    fn atomic_stage_cleans_up_on_drop_and_commits_when_non_empty() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("result.txt");

        let tmp_path;
        {
            let stage = AtomicStage::create(&dest).unwrap();
            tmp_path = stage.temp_path().to_path_buf();
            fs::write(&tmp_path, b"partial").unwrap();
            assert!(tmp_path.exists());
            // Dropped without commit
        }
        assert!(!tmp_path.exists());
        assert!(!dest.exists());

        let stage = AtomicStage::create(&dest).unwrap();
        fs::write(stage.temp_path(), b"complete").unwrap();
        let size = stage.commit(false).unwrap();
        assert_eq!(size, 8);
        assert_eq!(fs::read(&dest).unwrap(), b"complete");
    }

    #[test]
    fn atomic_stage_rejects_empty_output() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("empty.bin");
        let stage = AtomicStage::create(&dest).unwrap();
        let tmp_path = stage.temp_path().to_path_buf();
        let err = stage.commit(false).unwrap_err();
        assert!(matches!(err, AnyvertError::EmptyOutput { .. }));
        assert!(!tmp_path.exists());
        assert!(!dest.exists());
    }

    #[test]
    fn bounded_read_rejects_oversized_files_cleanly() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("big.bin");
        fs::write(&p, vec![1u8; 4096]).unwrap();
        assert!(read_file_bounded(&p, 2048, "test payload").is_err());
        assert_eq!(
            read_file_bounded(&p, 4096, "test payload").unwrap().len(),
            4096
        );
    }
}
