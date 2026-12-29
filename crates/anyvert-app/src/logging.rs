//! Local-only rotating diagnostic file logger and panic hook under `%LOCALAPPDATA%\Anyvert\logs\`.
//! Zero telemetry, zero network calls.

use crate::history::{data_dir, now_timestamp_display};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

const MAX_LOG_BYTES: u64 = 2 * 1024 * 1024; // 2 MiB per log file
const MAX_ROTATED_FILES: usize = 3;

static LOG_LOCK: Mutex<()> = Mutex::new(());
static PANIC_HOOK_INSTALLED: OnceLock<()> = OnceLock::new();

pub fn logs_dir() -> PathBuf {
    data_dir().join("logs")
}

pub fn log_file_path() -> PathBuf {
    logs_dir().join("anyvert.log")
}

pub fn log_info(component: &str, message: &str) {
    write_log_line(&logs_dir(), "INFO", component, message);
}

pub fn log_warn(component: &str, message: &str) {
    write_log_line(&logs_dir(), "WARN", component, message);
}

pub fn log_error(component: &str, message: &str) {
    write_log_line(&logs_dir(), "ERROR", component, message);
}

pub fn install_panic_hook(app_name: &'static str) {
    PANIC_HOOK_INSTALLED.get_or_init(|| {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let location = info
                .location()
                .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
                .unwrap_or_else(|| "unknown".to_string());
            let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
                (*s).to_string()
            } else if let Some(s) = info.payload().downcast_ref::<String>() {
                s.clone()
            } else {
                "non-string panic payload".to_string()
            };
            write_log_line(
                &logs_dir(),
                "PANIC",
                app_name,
                &format!("at {location}: {payload}"),
            );
            prev(info);
        }));
    });
}

pub fn write_log_line(dir: &Path, level: &str, component: &str, message: &str) {
    let _guard = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    if fs::create_dir_all(dir).is_err() {
        return;
    }
    let primary = dir.join("anyvert.log");
    rotate_if_needed(&primary, dir);
    let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&primary) else {
        return;
    };
    let clean_msg = message.replace(['\r', '\n'], " ");
    let _ = writeln!(
        file,
        "{} [{}] [{}] {}",
        now_timestamp_display(),
        level,
        component,
        clean_msg
    );
}

fn rotate_if_needed(primary: &Path, dir: &Path) {
    let Ok(meta) = fs::metadata(primary) else {
        return;
    };
    if meta.len() < MAX_LOG_BYTES {
        return;
    }
    let oldest = dir.join(format!("anyvert.log.{MAX_ROTATED_FILES}"));
    let _ = fs::remove_file(oldest);
    for idx in (1..MAX_ROTATED_FILES).rev() {
        let src = dir.join(format!("anyvert.log.{idx}"));
        let dst = dir.join(format!("anyvert.log.{}", idx + 1));
        if src.exists() {
            let _ = fs::rename(src, dst);
        }
    }
    let _ = fs::rename(primary, dir.join("anyvert.log.1"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_rotates_log_files_cleanly() {
        let dir = tempfile::tempdir().unwrap();
        write_log_line(dir.path(), "INFO", "test", "hello diagnostic log");
        let content = fs::read_to_string(dir.path().join("anyvert.log")).unwrap();
        assert!(content.contains("[INFO] [test] hello diagnostic log"));

        // Trigger rotation when primary exceeds MAX_LOG_BYTES
        fs::write(
            dir.path().join("anyvert.log"),
            vec![b'x'; (MAX_LOG_BYTES + 16) as usize],
        )
        .unwrap();
        write_log_line(dir.path(), "WARN", "test", "rotated entry");
        assert!(dir.path().join("anyvert.log.1").exists());
        let fresh = fs::read_to_string(dir.path().join("anyvert.log")).unwrap();
        assert!(fresh.contains("rotated entry"));
    }
}
