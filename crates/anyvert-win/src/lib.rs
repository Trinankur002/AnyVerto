//! Windows desktop integration utilities for AnyVerto:
//! - Single-instance named-pipe IPC so multi-file Explorer launches coalesce into one window.
//! - Reveal-in-Explorer helper (`explorer.exe /select,<path>`).
//!
//! Shell extension registration is intentionally manual/opt-in via `scripts/install-context-menu.ps1`.

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

/// Distinguishes portable vs installed copies of AnyVerto so Settings shows accurate removal options.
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
        if lower.contains("\\program files\\anyverto")
            || lower.contains("\\program files (x86)\\anyverto")
            || lower.contains("\\programs\\anyverto")
            || lower.contains("\\program files\\anyvert")
            || lower.contains("\\program files (x86)\\anyvert")
            || lower.contains("\\programs\\anyvert")
        {
            return InstallKind::Installed;
        }
    }
    InstallKind::Portable
}

/// Escapes a string for safe embedding inside PowerShell single quotes (`'...'`).
pub fn ps_single_quote_escape(raw: &str) -> String {
    raw.replace('\'', "''")
}

/// Encodes a PowerShell script as UTF-16LE Base64 for `-EncodedCommand`, avoiding nested
/// quoting and shell metacharacter injection across process boundaries.
pub fn ps_encoded_command(script: &str) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bytes = Vec::with_capacity(script.len() * 2);
    for unit in script.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 0x3f) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 0x3f) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// Parses a `SHA256SUMS.txt` file and returns the expected lowercase 64-hex SHA-256 digest
/// for the first matching filename in `candidate_names`.
pub fn parse_sha256_sums(contents: &str, candidate_names: &[&str]) -> Option<String> {
    for line in contents.trim_start_matches('\u{feff}').lines() {
        let mut parts = line.split_whitespace();
        let Some(hash_raw) = parts.next() else {
            continue;
        };
        let Some(file_raw) = parts.next() else {
            continue;
        };
        let file_clean = file_raw.trim_start_matches('*');
        if hash_raw.len() == 64
            && hash_raw.bytes().all(|b| b.is_ascii_hexdigit())
            && candidate_names
                .iter()
                .any(|cand| file_clean.eq_ignore_ascii_case(cand))
        {
            return Some(hash_raw.to_ascii_lowercase());
        }
    }
    None
}

/// Verifies that `actual_hex` matches `expected_hex` (case-insensitive, 64 hex chars).
pub fn verify_sha256_match(expected_hex: &str, actual_hex: &str) -> std::io::Result<()> {
    let expected = expected_hex.trim().to_ascii_lowercase();
    let actual = actual_hex.trim().to_ascii_lowercase();
    if expected.len() != 64 || !expected.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Expected SHA-256 checksum is missing or malformed.",
        ));
    }
    if expected != actual {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("SHA-256 mismatch: expected {expected}, got {actual}."),
        ));
    }
    Ok(())
}

/// Checks whether a downloaded file looks like a Windows PE executable without loading
/// the entire binary into RAM.
pub fn validate_pe_header(path: &Path) -> std::io::Result<()> {
    use std::io::Read;
    let meta = std::fs::metadata(path)?;
    if meta.len() < 1024 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Downloaded file is unexpectedly small.",
        ));
    }
    let mut file = std::fs::File::open(path)?;
    let mut magic = [0u8; 2];
    file.read_exact(&mut magic)?;
    if &magic != b"MZ" {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "Downloaded file is not a valid Windows executable.",
        ));
    }
    Ok(())
}

/// Registers the right-click `"Convert to..."` context menu entry in Windows Explorer
/// by launching PowerShell with Administrator elevation (UAC prompt).
pub fn install_context_menu_elevated(exe_path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let exe_escaped = ps_single_quote_escape(&exe_path.to_string_lossy());
        let inner = format!(
            "New-Item -Path 'HKLM:\\Software\\Classes\\*\\shell\\AnyvertConvert\\command' -Force | Out-Null; \
             Set-ItemProperty -Path 'HKLM:\\Software\\Classes\\*\\shell\\AnyvertConvert' -Name '(default)' -Value 'Convert to...'; \
             Set-ItemProperty -Path 'HKLM:\\Software\\Classes\\*\\shell\\AnyvertConvert' -Name 'Icon' -Value '{exe_escaped}'; \
             Set-ItemProperty -Path 'HKLM:\\Software\\Classes\\*\\shell\\AnyvertConvert' -Name 'MultiSelectModel' -Value 'Player'; \
             Set-ItemProperty -Path 'HKLM:\\Software\\Classes\\*\\shell\\AnyvertConvert\\command' -Name '(default)' -Value '\"{exe_escaped}\" \"%1\"'"
        );
        let inner_b64 = ps_encoded_command(&inner);
        let launcher = format!(
            "Start-Process -FilePath 'powershell.exe' -Verb RunAs -ArgumentList @('-NoProfile','-WindowStyle','Hidden','-EncodedCommand','{inner_b64}')"
        );
        let launcher_b64 = ps_encoded_command(&launcher);
        std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-EncodedCommand",
                &launcher_b64,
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
        let inner_b64 = ps_encoded_command(
            "Remove-Item -Recurse -Force 'HKLM:\\Software\\Classes\\*\\shell\\AnyvertConvert' -ErrorAction SilentlyContinue",
        );
        let script = format!(
            "$lnk = Join-Path $env:APPDATA 'Microsoft\\Windows\\SendTo\\AnyVerto.lnk'; \
             if (Test-Path -LiteralPath $lnk) {{ Remove-Item -LiteralPath $lnk -Force -ErrorAction SilentlyContinue }}; \
             $legacyLnk = Join-Path $env:APPDATA 'Microsoft\\Windows\\SendTo\\Anyvert.lnk'; \
             if (Test-Path -LiteralPath $legacyLnk) {{ Remove-Item -LiteralPath $legacyLnk -Force -ErrorAction SilentlyContinue }}; \
             if (Test-Path 'HKCU:\\Software\\Classes\\*\\shell\\AnyvertConvert') {{ Remove-Item -Recurse -Force 'HKCU:\\Software\\Classes\\*\\shell\\AnyvertConvert' -ErrorAction SilentlyContinue }}; \
             if (Test-Path 'HKLM:\\Software\\Classes\\*\\shell\\AnyvertConvert') {{ Start-Process -FilePath 'powershell.exe' -Verb RunAs -ArgumentList @('-NoProfile','-WindowStyle','Hidden','-EncodedCommand','{inner_b64}') }}"
        );
        let encoded = ps_encoded_command(&script);
        std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-EncodedCommand",
                &encoded,
            ])
            .spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}

/// Triggers version-aware removal/uninstallation of AnyVerto after the app exits.
pub fn launch_uninstall(
    kind: InstallKind,
    exe_path: &Path,
    data_dir: &Path,
) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let _ = remove_context_menu_entries();
        let _ = set_dir_in_user_path(&managed_cli_dir(), false);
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
        // Portable cleanup (or fallback): remove local app data & schedule exe deletion on exit
        // via EncodedCommand PowerShell script with literal paths (no shell metacharacter injection).
        let data_esc = ps_single_quote_escape(&data_dir.to_string_lossy());
        let exe_esc = ps_single_quote_escape(&exe_path.to_string_lossy());
        let script = format!(
            "Start-Sleep -Seconds 2; \
             if (Test-Path -LiteralPath '{data_esc}') {{ Remove-Item -LiteralPath '{data_esc}' -Recurse -Force -ErrorAction SilentlyContinue }}; \
             if (Test-Path -LiteralPath '{exe_esc}') {{ Remove-Item -LiteralPath '{exe_esc}' -Force -ErrorAction SilentlyContinue }}"
        );
        let encoded = ps_encoded_command(&script);
        std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-EncodedCommand",
                &encoded,
            ])
            .spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (kind, exe_path, data_dir);
        Ok(())
    }
}

/// Default per-user directory where the optional `anyverto-cli.exe` is installed
/// (shared cleanly across both Portable and Installed GUI builds — no Admin required).
pub fn managed_cli_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Anyvert")
        .join("bin")
}

/// Finds an installed `anyverto-cli.exe` (or legacy `anyvert-cli.exe`) either in
/// `%LOCALAPPDATA%\Anyvert\bin` or alongside the running GUI executable.
pub fn find_installed_cli(gui_exe_path: Option<&Path>) -> Option<PathBuf> {
    let managed_dir = managed_cli_dir();
    for name in ["anyverto-cli.exe", "anyvert-cli.exe"] {
        let managed = managed_dir.join(name);
        if managed.exists() {
            return Some(managed);
        }
    }
    if let Some(dir) = gui_exe_path.and_then(|p| p.parent()) {
        for name in ["anyverto-cli.exe", "anyvert-cli.exe"] {
            let sibling = dir.join(name);
            if sibling.exists() {
                return Some(sibling);
            }
        }
    }
    None
}

/// Downloads the optional `AnyVerto-CLI-v{version}-win64.exe` from GitHub Releases into
/// `%LOCALAPPDATA%\Anyvert\bin\anyverto-cli.exe` (no Admin required), verifies both its
/// SHA-256 digest against `SHA256SUMS.txt` and its PE header, and optionally adds its
/// folder to the user's `PATH`.
pub fn download_cli_from_github(version: &str, add_to_path: bool) -> std::io::Result<PathBuf> {
    #[cfg(windows)]
    {
        let bin_dir = managed_cli_dir();
        std::fs::create_dir_all(&bin_dir)?;
        let final_path = bin_dir.join("anyverto-cli.exe");
        let part_path = bin_dir.join("anyverto-cli.exe.part");
        let sums_path = bin_dir.join("SHA256SUMS.txt.part");
        let asset_name = format!("AnyVerto-CLI-v{version}-win64.exe");
        let url_exact = ps_single_quote_escape(&format!(
            "https://github.com/Trinankur002/AnyVerto/releases/download/v{version}/{asset_name}"
        ));
        let url_sums = ps_single_quote_escape(&format!(
            "https://github.com/Trinankur002/AnyVerto/releases/download/v{version}/SHA256SUMS.txt"
        ));
        let part_esc = ps_single_quote_escape(&part_path.to_string_lossy());
        let sums_esc = ps_single_quote_escape(&sums_path.to_string_lossy());
        let script = format!(
            "$ErrorActionPreference = 'Stop'; \
             [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             Invoke-WebRequest -UseBasicParsing -Uri '{url_sums}' -OutFile '{sums_esc}'; \
             Invoke-WebRequest -UseBasicParsing -Uri '{url_exact}' -OutFile '{part_esc}'"
        );
        let encoded = ps_encoded_command(&script);
        let status = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-EncodedCommand",
                &encoded,
            ])
            .status()?;
        if !status.success() {
            let _ = std::fs::remove_file(&part_path);
            let _ = std::fs::remove_file(&sums_path);
            return Err(std::io::Error::other(format!(
                "Download failed (exit code {:?}). Check your internet connection or release v{version}.",
                status.code()
            )));
        }

        let sums_text = std::fs::read_to_string(&sums_path).unwrap_or_default();
        let _ = std::fs::remove_file(&sums_path);
        let Some(expected_hash) = parse_sha256_sums(
            &sums_text,
            &[&asset_name, "anyverto-cli.exe", "anyvert-cli.exe"],
        ) else {
            let _ = std::fs::remove_file(&part_path);
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("SHA256SUMS.txt did not contain a valid checksum for {asset_name}."),
            ));
        };

        // Bounded PE header check (never loads the entire binary into RAM).
        if let Err(err) = validate_pe_header(&part_path) {
            let _ = std::fs::remove_file(&part_path);
            return Err(err);
        }

        // Compute SHA-256 of the downloaded .part file via Get-FileHash and verify.
        let hash_encoded = ps_encoded_command(&format!(
            "(Get-FileHash -LiteralPath '{part_esc}' -Algorithm SHA256).Hash"
        ));
        let hash_out = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-EncodedCommand",
                &hash_encoded,
            ])
            .output()?;
        if !hash_out.status.success() {
            let _ = std::fs::remove_file(&part_path);
            return Err(std::io::Error::other(
                "Failed to compute SHA-256 checksum of downloaded CLI binary.",
            ));
        }
        let actual_hash = String::from_utf8_lossy(&hash_out.stdout);
        if let Err(err) = verify_sha256_match(&expected_hash, &actual_hash) {
            let _ = std::fs::remove_file(&part_path);
            return Err(err);
        }

        if final_path.exists() {
            let _ = std::fs::remove_file(&final_path);
        }
        std::fs::rename(&part_path, &final_path)?;

        if add_to_path {
            let _ = set_dir_in_user_path(&bin_dir, true);
        }
        Ok(final_path)
    }
    #[cfg(not(windows))]
    {
        let _ = (version, add_to_path);
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "CLI download is only implemented on Windows.",
        ))
    }
}

/// Removes an installed `anyverto-cli.exe` (or legacy `anyvert-cli.exe`) and cleans its directory out of user `PATH`.
pub fn remove_installed_cli(cli_path: &Path) -> std::io::Result<()> {
    if let Some(dir) = cli_path.parent() {
        let managed = managed_cli_dir();
        if dir == managed
            || dir.join("anyverto-cli.exe").exists()
            || dir.join("anyvert-cli.exe").exists()
        {
            let _ = set_dir_in_user_path(dir, false);
        }
    }
    if cli_path.exists() {
        std::fs::remove_file(cli_path)?;
    }
    Ok(())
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
        let dir_esc = ps_single_quote_escape(dir.to_string_lossy().trim_end_matches('\\'));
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
        let encoded = ps_encoded_command(&script);
        std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-EncodedCommand",
                &encoded,
            ])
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

/// Opens a folder directly in Windows File Explorer.
pub fn open_folder_in_explorer(dir: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        std::fs::create_dir_all(dir)?;
        std::process::Command::new("explorer.exe")
            .arg(dir)
            .spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = dir;
        Ok(())
    }
}

#[cfg(windows)]
mod ipc {
    use super::*;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;
    use windows_sys::Win32::Foundation::{
        CloseHandle, ERROR_ALREADY_EXISTS, GENERIC_WRITE, GetLastError, INVALID_HANDLE_VALUE,
        LocalFree,
    };
    use windows_sys::Win32::Security::Authorization::{
        ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
    };
    use windows_sys::Win32::Security::{
        GetTokenInformation, PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER,
        TokenUser,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_NORMAL, OPEN_EXISTING, PIPE_ACCESS_INBOUND, ReadFile, WriteFile,
    };
    use windows_sys::Win32::System::Pipes::{
        ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PIPE_READMODE_BYTE,
        PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT,
    };
    use windows_sys::Win32::System::Threading::{
        CreateMutexW, GetCurrentProcess, OpenProcessToken,
    };

    const ERROR_PIPE_CONNECTED: u32 = 535;
    const PIPE_REJECT_REMOTE_CLIENTS: u32 = 0x0000_0008;
    const SDDL_REVISION_1: u32 = 1;
    const MAX_PAYLOAD_BYTES: usize = 256 * 1024;

    pub(super) struct OwnedSecurityDescriptor(pub(super) PSECURITY_DESCRIPTOR);

    impl Drop for OwnedSecurityDescriptor {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: allocated by `ConvertStringSecurityDescriptorToSecurityDescriptorW`.
                unsafe { LocalFree(self.0) };
            }
        }
    }

    fn current_user_sid_string() -> Option<String> {
        let mut token = ptr::null_mut();
        // SAFETY: opens the current process token with query access.
        let ok = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) };
        if ok == 0 || token.is_null() {
            return None;
        }
        let mut needed: u32 = 0;
        unsafe {
            GetTokenInformation(token, TokenUser, ptr::null_mut(), 0, &mut needed);
        }
        if needed == 0 {
            unsafe { CloseHandle(token) };
            return None;
        }
        let mut buf = vec![0u8; needed as usize];
        // SAFETY: `buf` holds at least `needed` bytes for `TOKEN_USER`.
        let ok = unsafe {
            GetTokenInformation(
                token,
                TokenUser,
                buf.as_mut_ptr().cast(),
                needed,
                &mut needed,
            )
        };
        unsafe { CloseHandle(token) };
        if ok == 0 {
            return None;
        }
        let token_user = unsafe { &*(buf.as_ptr() as *const TOKEN_USER) };
        let mut sid_wstr: *mut u16 = ptr::null_mut();
        // SAFETY: converts valid token user SID into a LocalAlloc UTF-16 string.
        let ok = unsafe { ConvertSidToStringSidW(token_user.User.Sid, &mut sid_wstr) };
        if ok == 0 || sid_wstr.is_null() {
            return None;
        }
        let mut len = 0usize;
        unsafe {
            while *sid_wstr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(sid_wstr, len);
            let out = String::from_utf16_lossy(slice);
            LocalFree(sid_wstr.cast());
            Some(out)
        }
    }

    /// Builds a protected DACL granting full access only to the current user, SYSTEM, and Administrators.
    pub(super) fn build_current_user_sd() -> Option<OwnedSecurityDescriptor> {
        let sid = current_user_sid_string()?;
        // NOTE: On Windows named pipes, `D:P(A;;GA;;;<USER_SID>)(A;;GA;;;SY)(A;;GA;;;BA)` grants
        // full access to the current user, SYSTEM, and Administrators while blocking other users.
        // We check the exact right `FILE_GENERIC_WRITE` in `CreateFileW`.
        let sddl = format!("D:P(A;;GA;;;{sid})(A;;GA;;;SY)(A;;GA;;;BA)");
        let sddl_wide: Vec<u16> = OsStr::new(&sddl)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let mut sd: PSECURITY_DESCRIPTOR = ptr::null_mut();
        // SAFETY: `sddl_wide` is valid null-terminated UTF-16 SDDL.
        let ok = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl_wide.as_ptr(),
                SDDL_REVISION_1,
                &mut sd,
                ptr::null_mut(),
            )
        };
        if ok == 0 || sd.is_null() {
            return None;
        }
        Some(OwnedSecurityDescriptor(sd))
    }

    /// Holds the per-user single-instance Windows mutex for the lifetime of the process.
    pub struct SingleInstanceGuard(windows_sys::Win32::Foundation::HANDLE);

    impl Drop for SingleInstanceGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: `self.0` is a valid mutex handle owned by this guard.
                unsafe { CloseHandle(self.0) };
            }
        }
    }

    /// Acquires a per-user named mutex. Returns `Some(guard)` if this is the primary instance,
    /// or `None` if another AnyVerto instance is already running for this user.
    pub fn try_acquire_single_instance() -> Option<SingleInstanceGuard> {
        let user = std::env::var("USERNAME").unwrap_or_else(|_| "default".to_string());
        let safe_user: String = user
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        let name = format!(r"Local\Anyvert.SingleInstanceMutex.{safe_user}");
        let wide: Vec<u16> = OsStr::new(&name)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        // SAFETY: `wide` is null-terminated UTF-16 and lives for the call.
        let handle = unsafe { CreateMutexW(ptr::null(), 0, wide.as_ptr()) };
        if handle.is_null() {
            return Some(SingleInstanceGuard(ptr::null_mut()));
        }
        // SAFETY: checks Win32 last error set by `CreateMutexW`.
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe { CloseHandle(handle) };
            return None;
        }
        Some(SingleInstanceGuard(handle))
    }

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

    /// Attempts to forward newline-delimited file paths to an already-running AnyVerto instance.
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
                let sd = build_current_user_sd();
                let sa = sd.as_ref().map(|owned| SECURITY_ATTRIBUTES {
                    nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                    lpSecurityDescriptor: owned.0,
                    bInheritHandle: 0,
                });
                let sa_ptr = sa.as_ref().map_or(ptr::null(), |s| s as *const _);
                loop {
                    // SAFETY: creates a per-user inbound byte-mode named pipe with a
                    // current-user-only protected DACL rejecting remote clients.
                    let handle = unsafe {
                        CreateNamedPipeW(
                            pipe.as_ptr(),
                            PIPE_ACCESS_INBOUND,
                            PIPE_TYPE_BYTE
                                | PIPE_READMODE_BYTE
                                | PIPE_WAIT
                                | PIPE_REJECT_REMOTE_CLIENTS,
                            PIPE_UNLIMITED_INSTANCES,
                            0,
                            64 * 1024,
                            0,
                            sa_ptr,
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
pub use ipc::{
    SingleInstanceGuard, start_ipc_server, try_acquire_single_instance,
    try_forward_to_running_instance,
};

#[cfg(not(windows))]
pub struct SingleInstanceGuard;

#[cfg(not(windows))]
pub fn try_acquire_single_instance() -> Option<SingleInstanceGuard> {
    Some(SingleInstanceGuard)
}

#[cfg(not(windows))]
pub fn try_forward_to_running_instance(_paths: &[PathBuf]) -> bool {
    false
}

#[cfg(not(windows))]
pub fn start_ipc_server(_tx: Sender<Vec<PathBuf>>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sha256_sums_and_rejects_mismatches() {
        let valid_hash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let sums = format!(
            "\u{feff}{valid_hash}  AnyVert-CLI-v0.6.2-win64.exe\n\
             deadbeef  other.zip\n"
        );
        let parsed =
            parse_sha256_sums(&sums, &["AnyVert-CLI-v0.6.2-win64.exe", "anyvert-cli.exe"]).unwrap();
        assert_eq!(parsed, valid_hash);
        assert!(verify_sha256_match(&parsed, &valid_hash.to_ascii_uppercase()).is_ok());
        assert!(
            verify_sha256_match(
                &parsed,
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"
            )
            .is_err()
        );
        assert!(parse_sha256_sums(&sums, &["missing.exe"]).is_none());
    }

    #[test]
    fn escapes_powershell_single_quotes() {
        assert_eq!(ps_single_quote_escape("C:\\User's Dir"), "C:\\User''s Dir");
        let encoded = ps_encoded_command("Write-Output 'ok'");
        assert!(!encoded.is_empty());
        assert!(
            encoded
                .bytes()
                .all(|b| { b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=' })
        );
    }

    #[test]
    fn rejects_invalid_or_tiny_pe_headers() {
        let tmp = std::env::temp_dir().join("anyvert-pe-test.bin");
        let _ = std::fs::write(&tmp, b"not an exe");
        assert!(validate_pe_header(&tmp).is_err());
        let mut fake = vec![0u8; 2048];
        fake[0] = b'X';
        fake[1] = b'Y';
        let _ = std::fs::write(&tmp, &fake);
        assert!(validate_pe_header(&tmp).is_err());
        fake[0] = b'M';
        fake[1] = b'Z';
        let _ = std::fs::write(&tmp, &fake);
        assert!(validate_pe_header(&tmp).is_ok());
        let _ = std::fs::remove_file(&tmp);
    }

    #[cfg(windows)]
    #[test]
    fn enforces_single_instance_mutex_and_hardened_ipc_round_trip() {
        // DACL must build cleanly for the current user token.
        assert!(ipc::build_current_user_sd().is_some());

        // Single-instance mutex rejects duplicate acquisition until dropped.
        let first = try_acquire_single_instance();
        assert!(first.is_some());
        assert!(try_acquire_single_instance().is_none());
        drop(first);
        let reacquired = try_acquire_single_instance();
        assert!(reacquired.is_some());

        // Named-pipe round-trip delivers forwarded paths cleanly.
        let (tx, rx) = std::sync::mpsc::channel();
        start_ipc_server(tx);
        let sample = vec![
            PathBuf::from(r"C:\Temp\alpha.png"),
            PathBuf::from(r"C:\Temp\beta.wav"),
        ];
        let mut sent = false;
        let mut last_err = 0i32;
        for _ in 0..20 {
            if try_forward_to_running_instance(&sample) {
                sent = true;
                break;
            }
            last_err = std::io::Error::last_os_error().raw_os_error().unwrap_or(0);
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert!(
            sent,
            "failed to forward paths to IPC server (last Win32 error: {last_err})"
        );
        let received = rx
            .recv_timeout(std::time::Duration::from_secs(2))
            .expect("IPC server did not deliver paths");
        assert_eq!(received, sample);
    }

    #[test]
    fn detects_install_kind_from_marker_files() {
        assert_eq!(
            detect_install_kind(Path::new(r"C:\Program Files\AnyVert\anyvert-ui.exe")),
            InstallKind::Installed
        );
        assert_eq!(
            detect_install_kind(Path::new(r"D:\Tools\AnyVert\anyvert-ui.exe")),
            InstallKind::Portable
        );
    }
}
