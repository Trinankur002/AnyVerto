//! Windows desktop integration utilities for Anyvert:
//! - Single-instance named-pipe IPC so multi-file Explorer launches coalesce into one window.
//! - Reveal-in-Explorer helper (`explorer.exe /select,<path>`).
//!
//! Shell extension registration is intentionally manual/opt-in via `scripts/install-context-menu.ps1`.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

/// Distinguishes portable vs installed copies of AnyVert so Settings shows accurate removal options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKind {
    Portable,
    Installed,
}

impl InstallKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Portable => "Portable",
            Self::Installed => "Installed",
        }
    }
}

/// Detects whether the current executable is running as an installed build or portable copy.
pub fn detect_install_kind(exe_path: &Path) -> InstallKind {
    if let Some(dir) = exe_path.parent() {
        if dir.join("portable.flag").exists() {
            return InstallKind::Portable;
        }
        if dir.join("uninstall.ps1").exists() || dir.join("unins000.exe").exists() {
            return InstallKind::Installed;
        }
        let lower = dir.to_string_lossy().to_ascii_lowercase();
        if lower.contains("\\program files\\anyvert")
            || lower.contains("\\program files (x86)\\anyvert")
            || lower.contains("\\programs\\anyvert")
        {
            return InstallKind::Installed;
        }
    }
    InstallKind::Portable
}

/// Registers the right-click `"Convert to..."` context menu entry in Windows Explorer
/// by launching PowerShell with Administrator elevation (UAC prompt).
pub fn install_context_menu_elevated(exe_path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let exe_escaped = exe_path.to_string_lossy().replace('\'', "''");
        let cmd = format!(
            "New-Item -Path 'HKLM:\\Software\\Classes\\*\\shell\\AnyvertConvert\\command' -Force | Out-Null; \
             Set-ItemProperty -Path 'HKLM:\\Software\\Classes\\*\\shell\\AnyvertConvert' -Name '(default)' -Value 'Convert to...'; \
             Set-ItemProperty -Path 'HKLM:\\Software\\Classes\\*\\shell\\AnyvertConvert' -Name 'Icon' -Value '{exe_escaped}'; \
             Set-ItemProperty -Path 'HKLM:\\Software\\Classes\\*\\shell\\AnyvertConvert' -Name 'MultiSelectModel' -Value 'Player'; \
             Set-ItemProperty -Path 'HKLM:\\Software\\Classes\\*\\shell\\AnyvertConvert\\command' -Name '(default)' -Value '\"{exe_escaped}\" \"%1\"'"
        );
        std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &format!(
                    "Start-Process powershell.exe -Verb RunAs -ArgumentList '-NoProfile','-WindowStyle','Hidden','-Command',\"{}\"",
                    cmd.replace('"', "\\\"")
                ),
            ])
            .spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = exe_path;
        Ok(())
    }
}

/// Removes Explorer context menu entries (elevated when removing HKLM entries).
pub fn remove_context_menu_entries() -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let script = r#"
$lnk = Join-Path $env:APPDATA 'Microsoft\Windows\SendTo\Anyvert.lnk'
if (Test-Path $lnk) { Remove-Item -Force $lnk -ErrorAction SilentlyContinue }
if (Test-Path 'HKCU:\Software\Classes\*\shell\AnyvertConvert') { Remove-Item -Recurse -Force 'HKCU:\Software\Classes\*\shell\AnyvertConvert' -ErrorAction SilentlyContinue }
if (Test-Path 'HKLM:\Software\Classes\*\shell\AnyvertConvert') {
  Start-Process powershell.exe -Verb RunAs -ArgumentList '-NoProfile','-WindowStyle','Hidden','-Command',"Remove-Item -Recurse -Force 'HKLM:\Software\Classes\*\shell\AnyvertConvert' -ErrorAction SilentlyContinue"
}
"#;
        std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", script])
            .spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}

/// Triggers version-aware removal/uninstallation of AnyVert after the app exits.
pub fn launch_uninstall(
    kind: InstallKind,
    exe_path: &Path,
    data_dir: &Path,
) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let _ = remove_context_menu_entries();
        match kind {
            InstallKind::Installed => {
                if let Some(dir) = exe_path.parent() {
                    let inno = dir.join("unins000.exe");
                    if inno.exists() {
                        std::process::Command::new(inno).spawn()?;
                        return Ok(());
                    }
                    let ps_uninst = dir.join("uninstall.ps1");
                    if ps_uninst.exists() {
                        std::process::Command::new("powershell.exe")
                            .args([
                                "-NoProfile",
                                "-ExecutionPolicy",
                                "Bypass",
                                "-File",
                                &ps_uninst.to_string_lossy(),
                            ])
                            .spawn()?;
                        return Ok(());
                    }
                }
            }
            InstallKind::Portable => {}
        }
        // Portable cleanup (or fallback): remove local app data & schedule exe deletion on exit.
        let data_esc = data_dir.to_string_lossy().replace('"', "");
        let exe_esc = exe_path.to_string_lossy().replace('"', "");
        let cmd = format!(
            "timeout /t 2 /nobreak >nul & rmdir /s /q \"{data_esc}\" 2>nul & del /f /q \"{exe_esc}\" 2>nul"
        );
        std::process::Command::new("cmd.exe")
            .args(["/C", &cmd])
            .spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (kind, exe_path, data_dir);
        Ok(())
    }
}

/// Checks whether `dir` is currently present in the user's persistent `PATH` environment variable.
pub fn is_dir_in_user_path(dir: &Path) -> bool {
    #[cfg(windows)]
    {
        let dir_norm = dir
            .to_string_lossy()
            .trim_end_matches('\\')
            .to_ascii_lowercase();
        let out = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-Command",
                "[Environment]::GetEnvironmentVariable('Path','User')",
            ])
            .output();
        if let Ok(output) = out {
            let current = String::from_utf8_lossy(&output.stdout);
            return current
                .split(';')
                .any(|entry| entry.trim().trim_end_matches('\\').to_ascii_lowercase() == dir_norm);
        }
        false
    }
    #[cfg(not(windows))]
    {
        let _ = dir;
        false
    }
}

/// Adds or removes `dir` from the current user's persistent `PATH` (no Admin required).
pub fn set_dir_in_user_path(dir: &Path, add: bool) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let dir_esc = dir
            .to_string_lossy()
            .trim_end_matches('\\')
            .replace('\'', "''");
        let script = if add {
            format!(
                "$p = [Environment]::GetEnvironmentVariable('Path','User'); \
                 $parts = @(); if ($p) {{ $parts = $p -split ';' | Where-Object {{ $_ -ne '' }} }}; \
                 if (-not ($parts | Where-Object {{ $_.TrimEnd('\\') -ieq '{dir_esc}' }})) {{ \
                     $parts += '{dir_esc}'; \
                     [Environment]::SetEnvironmentVariable('Path', ($parts -join ';'), 'User') \
                 }}"
            )
        } else {
            format!(
                "$p = [Environment]::GetEnvironmentVariable('Path','User'); \
                 if ($p) {{ \
                     $parts = $p -split ';' | Where-Object {{ $_ -ne '' -and $_.TrimEnd('\\') -ine '{dir_esc}' }}; \
                     [Environment]::SetEnvironmentVariable('Path', ($parts -join ';'), 'User') \
                 }}"
            )
        };
        std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
            .status()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (dir, add);
        Ok(())
    }
}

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
