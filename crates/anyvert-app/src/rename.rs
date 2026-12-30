use anyvert_core::{
    AnyvertError, Result, normalize_path_key, sanitize_filename_stem, to_extended_length_path,
};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static RENAME_SEQ: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameItem {
    pub original: PathBuf,
    pub target: PathBuf,
}

/// Generates a collision-free sequential rename plan preserving each file's extension.
pub fn plan_sequential_rename(
    paths: &[PathBuf],
    prefix: &str,
    start_index: usize,
    pad_width: usize,
) -> Vec<RenameItem> {
    let safe_prefix = sanitize_filename_stem(prefix);
    let source_keys: HashSet<String> = paths.iter().map(|p| normalize_path_key(p)).collect();
    let mut reserved: HashSet<String> = HashSet::new();
    let mut plan = Vec::with_capacity(paths.len());

    for (offset, orig) in paths.iter().enumerate() {
        let parent = orig
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let ext = orig
            .extension()
            .map(|e| e.to_string_lossy().into_owned())
            .unwrap_or_default();

        let num = start_index + offset;
        let base_name = format!("{safe_prefix}_{num:0pad_width$}");
        let make_name = |stem: &str| {
            if ext.is_empty() {
                stem.to_string()
            } else {
                format!("{stem}.{ext}")
            }
        };

        let mut candidate = parent.join(make_name(&base_name));
        let mut suffix = 1u32;
        while {
            let key = normalize_path_key(&candidate);
            let on_disk =
                to_extended_length_path(&candidate).exists() && !source_keys.contains(&key);
            reserved.contains(&key) || on_disk
        } {
            candidate = parent.join(make_name(&format!("{base_name} ({suffix})")));
            suffix += 1;
        }
        reserved.insert(normalize_path_key(&candidate));
        plan.push(RenameItem {
            original: orig.clone(),
            target: candidate,
        });
    }

    plan
}

/// Executes a rename plan safely in two phases via unique temporary names to avoid swaps or
/// case-only collisions on Windows. Rolls back both phases on failure so no `.tmp` orphans
/// or half-renamed directories are left behind. Returns the executed undo pairs on success.
pub fn apply_rename_plan(plan: &[RenameItem]) -> Result<Vec<RenameItem>> {
    let mut staged: Vec<(PathBuf, PathBuf, PathBuf)> = Vec::with_capacity(plan.len());
    let batch_seq = RENAME_SEQ.fetch_add(1, Ordering::Relaxed);

    for (i, item) in plan.iter().enumerate() {
        if item.original == item.target {
            continue;
        }
        let parent = item
            .original
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let tmp = parent.join(format!(
            ".anyvert-ren-{}-{batch_seq}-{i}.tmp",
            std::process::id()
        ));
        if let Err(err) = fs::rename(
            to_extended_length_path(&item.original),
            to_extended_length_path(&tmp),
        ) {
            // Roll back any already-staged items back to their original paths.
            for (prev_orig, prev_tmp, _) in staged.into_iter().rev() {
                let _ = fs::rename(
                    to_extended_length_path(&prev_tmp),
                    to_extended_length_path(&prev_orig),
                );
            }
            return Err(AnyvertError::io(&item.original, err));
        }
        staged.push((item.original.clone(), tmp, item.target.clone()));
    }

    let mut applied: Vec<RenameItem> = Vec::with_capacity(staged.len());
    let mut iter = staged.into_iter();
    while let Some((orig, tmp, target)) = iter.next() {
        if let Err(err) = fs::rename(
            to_extended_length_path(&tmp),
            to_extended_length_path(&target),
        ) {
            // Roll back current item, all remaining staged .tmp items, AND already-applied items.
            let _ = fs::rename(
                to_extended_length_path(&tmp),
                to_extended_length_path(&orig),
            );
            for (rem_orig, rem_tmp, _) in iter.rev() {
                let _ = fs::rename(
                    to_extended_length_path(&rem_tmp),
                    to_extended_length_path(&rem_orig),
                );
            }
            for prev in applied.into_iter().rev() {
                let _ = fs::rename(
                    to_extended_length_path(&prev.target),
                    to_extended_length_path(&prev.original),
                );
            }
            return Err(AnyvertError::io(&target, err));
        }
        applied.push(RenameItem {
            original: orig,
            target,
        });
    }

    Ok(applied)
}

/// Reverses a previously applied rename plan.
pub fn undo_rename_plan(applied: &[RenameItem]) -> Result<()> {
    let reversed: Vec<RenameItem> = applied
        .iter()
        .map(|item| RenameItem {
            original: item.target.clone(),
            target: item.original.clone(),
        })
        .collect();
    let _ = apply_rename_plan(&reversed)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequential_rename_and_undo_restore_original_names() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("first.txt");
        let b = dir.path().join("second.txt");
        fs::write(&a, b"alpha").unwrap();
        fs::write(&b, b"beta").unwrap();

        let plan = plan_sequential_rename(&[a.clone(), b.clone()], "item", 1, 3);
        assert_eq!(plan[0].target, dir.path().join("item_001.txt"));
        assert_eq!(plan[1].target, dir.path().join("item_002.txt"));

        let applied = apply_rename_plan(&plan).unwrap();
        assert!(plan[0].target.exists());
        assert!(plan[1].target.exists());
        assert!(!a.exists());

        undo_rename_plan(&applied).unwrap();
        assert_eq!(fs::read(&a).unwrap(), b"alpha");
        assert_eq!(fs::read(&b).unwrap(), b"beta");
    }
}
