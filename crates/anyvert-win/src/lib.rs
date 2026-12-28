//! Windows desktop integration utilities for Anyvert:
//! - Single-instance named-pipe IPC so multi-file Explorer launches coalesce into one window.
//! - Reveal-in-Explorer helper (`explorer.exe /select,<path>`).
//!
//! Shell extension registration is intentionally manual/opt-in via `scripts/install-context-menu.ps1`.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

/// Opens Windows File Explorer highlighting the given file.
pub fn reveal_in_explorer(path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let mut cmd = std::process::Command::new("explorer.exe");
        cmd.arg(format!("/select,{}", path.display()));
        cmd.spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Ok(())
    }
}

#[cfg(windows)]
mod ipc {
    use super::*;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;
    use windows_sys::Win32::Foundation::{CloseHandle, GENERIC_WRITE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_NORMAL, OPEN_EXISTING, PIPE_ACCESS_INBOUND, ReadFile, WriteFile,
    };
    use windows_sys::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE,
        PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
    };

    const ERROR_PIPE_CONNECTED: u32 = 535;
    const MAX_PAYLOAD_BYTES: usize = 256 * 1024;

    fn pipe_name_wide() -> Vec<u16> {
        let user = std::env::var("USERNAME").unwrap_or_else(|_| "default".to_string());
        let safe_user: String = user
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        let name = format!(r"\\.\pipe\Anyvert.SingleInstance.{safe_user}");
        OsStr::new(&name)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    /// Attempts to forward newline-delimited file paths to an already-running Anyvert instance.
    /// Returns `true` if successfully handed off.
    pub fn try_forward_to_running_instance(paths: &[PathBuf]) -> bool {
        if paths.is_empty() {
            return false;
        }
        let pipe = pipe_name_wide();
        // SAFETY: `pipe` is null-terminated UTF-16 and lives for the duration of the call.
        let handle = unsafe {
            CreateFileW(
                pipe.as_ptr(),
                GENERIC_WRITE,
                0,
                ptr::null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return false;
        }

        let payload = paths
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\n");
        let bytes = payload.as_bytes();
        let mut written: u32 = 0;

        // SAFETY: `handle` is valid and `bytes` is readable for `bytes.len()`.
        let ok = unsafe {
            WriteFile(
                handle,
                bytes.as_ptr(),
                bytes.len().min(u32::MAX as usize) as u32,
                &mut written,
                ptr::null_mut(),
            )
        };
        // SAFETY: close the valid handle we opened.
        unsafe { CloseHandle(handle) };
        ok != 0 && written as usize == bytes.len()
    }

    /// Starts a background listener accepting forwarded file lists from secondary launches.
    pub fn start_ipc_server(tx: Sender<Vec<PathBuf>>) {
        std::thread::Builder::new()
            .name("anyvert-ipc".to_string())
            .spawn(move || {
                let pipe = pipe_name_wide();
                loop {
                    // SAFETY: creates a per-user inbound byte-mode named pipe.
                    let handle = unsafe {
                        CreateNamedPipeW(
                            pipe.as_ptr(),
                            PIPE_ACCESS_INBOUND,
                            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT,
                            PIPE_UNLIMITED_INSTANCES,
                            0,
                            64 * 1024,
                            0,
                            ptr::null(),
                        )
                    };
                    if handle == INVALID_HANDLE_VALUE {
                        break;
                    }

                    // SAFETY: waits for a client connection on our valid handle.
                    let connected = unsafe { ConnectNamedPipe(handle, ptr::null_mut()) };
                    let last_err =
                        std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as u32;
                    if connected != 0 || last_err == ERROR_PIPE_CONNECTED {
                        let mut data = Vec::new();
                        let mut buf = [0u8; 4096];
                        while data.len() < MAX_PAYLOAD_BYTES {
                            let mut read: u32 = 0;
                            // SAFETY: reads into stack buffer `buf`.
                            let ok = unsafe {
                                ReadFile(
                                    handle,
                                    buf.as_mut_ptr(),
                                    buf.len() as u32,
                                    &mut read,
                                    ptr::null_mut(),
                                )
                            };
                            if ok == 0 || read == 0 {
                                break;
                            }
                            data.extend_from_slice(&buf[..read as usize]);
                        }
                        if let Ok(text) = String::from_utf8(data) {
                            let paths: Vec<PathBuf> = text
                                .lines()
                                .map(str::trim)
                                .filter(|s| !s.is_empty())
                                .map(PathBuf::from)
                                .collect();
                            if !paths.is_empty() && tx.send(paths).is_err() {
                                unsafe {
                                    DisconnectNamedPipe(handle);
                                    CloseHandle(handle);
                                }
                                break;
                            }
                        }
                    }

                    // SAFETY: clean up pipe instance handle.
                    unsafe {
                        DisconnectNamedPipe(handle);
                        CloseHandle(handle);
                    }
                }
            })
            .ok();
    }
}

#[cfg(windows)]
pub use ipc::{start_ipc_server, try_forward_to_running_instance};

#[cfg(not(windows))]
pub fn try_forward_to_running_instance(_paths: &[PathBuf]) -> bool {
    false
}

#[cfg(not(windows))]
pub fn start_ipc_server(_tx: Sender<Vec<PathBuf>>) {}
