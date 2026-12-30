//! Windows desktop integration utilities for AnyVerto:
//! - Centralized hidden subprocess launcher (`CREATE_NO_WINDOW`) so GUI operations never flash consoles.
//! - Native Win32 Registry APIs for user `PATH` (`WM_SETTINGCHANGE`) and per-user Explorer verbs (no Admin, no PowerShell).
//! - Native Win32 `BCrypt` streaming SHA-256 verification for optional CLI downloads.
//! - Self-elevating `ShellExecuteW("runas", ..., SW_HIDE)` for optional system-wide HKLM verbs (zero PowerShell window).
//! - Hardened per-executable single-instance named-pipe IPC so multi-file Explorer launches coalesce reliably
//!   while Portable and Installed editions coexist side-by-side.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::Sender;
use std::time::Duration;

/// Win32 process creation flag preventing conhost/console window allocation for child processes.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Canonical per-user/system-wide Explorer verb registry path owned by AnyVerto.
pub const CONTEXT_MENU_VERB_KEY: &str = r"Software\Classes\*\shell\AnyVertoConvert";

/// Legacy Explorer verb registry path from earlier AnyVert releases (cleaned up on upgrade/removal).
pub const LEGACY_CONTEXT_MENU_VERB_KEY: &str = r"Software\Classes\*\shell\AnyvertConvert";

/// Canonical Inno Setup uninstall registry key created by `packaging/inno/AnyVerto.iss`.
pub const INNO_UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{6D2F3B91-8A47-4E2D-9C64-1F3B8A0E5D72}_is1";

/// Installer metadata registry key created by `packaging/inno/AnyVerto.iss`.
pub const INNO_META_KEY: &str = r"Software\AnyVerto\Installer";

/// Legacy PowerShell installer uninstall registry key from earlier AnyVert releases.
pub const LEGACY_UNINSTALL_KEY: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Uninstall\AnyVert";

/// Distinguishes how the currently running copy of AnyVerto was deployed so Settings shows
/// accurate edition status and only appropriate actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKind {
    /// Installed via the official Inno Setup installer (or legacy PowerShell installer)
    /// with verifiable uninstaller binary or install record.
    Installed,
    /// Portable edition marked by `portable.flag` beside the executable.
    Portable,
    /// Running from a Cargo/Rust build directory (`\target\debug\`, `\target\release\`).
    Development,
    /// Running from a custom/unknown directory with no `portable.flag` or installer record.
    Custom,
}

impl InstallKind {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Installed => "Installed",
            Self::Portable => "Portable",
            Self::Development => "Development",
            Self::Custom => "Custom",
        }
    }
}

/// Runtime-detected installation metadata for the running executable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallInfo {
    pub kind: InstallKind,
    pub exe_path: PathBuf,
    pub install_dir: PathBuf,
    /// Verified path to `unins000.exe` or legacy `uninstall.ps1` when it actually exists on disk.
    pub uninstaller_path: Option<PathBuf>,
    /// True when Windows Add/Remove Programs holds an active record matching `install_dir`.
    pub has_uninstall_record: bool,
    /// Version recorded by the installer, if available.
    pub recorded_version: Option<String>,
    /// True when a separate legacy `AnyVert` installation record exists.
    pub legacy_install_detected: bool,
    /// True when this copy upgraded over / matches a legacy `AnyVert` record or directory.
    pub legacy_install_dir: Option<PathBuf>,
}

/// Registry scope of a Windows Explorer shell verb registration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextMenuScope {
    PerUser,
    SystemWide,
}

/// Actual registry record observed for an Explorer `"Convert to..."` verb.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplorerVerbRecord {
    pub scope: ContextMenuScope,
    pub key_path: String,
    pub is_legacy_key: bool,
    pub target_exe: Option<PathBuf>,
    pub target_exists: bool,
    pub matches_current_exe: bool,
}

/// Dynamic Windows Explorer `"Convert to..."` classic context-menu integration state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExplorerIntegrationState {
    NotRegistered,
    EnabledPerUser {
        target: PathBuf,
        has_legacy_duplicate: bool,
    },
    EnabledSystemWide {
        target: PathBuf,
        has_legacy_duplicate: bool,
    },
    Broken {
        record: ExplorerVerbRecord,
    },
    ConflictOtherInstall {
        record: ExplorerVerbRecord,
    },
}

/// Full runtime snapshot of Explorer integration (HKCU, HKLM, legacy keys, SendTo).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplorerStatusSnapshot {
    pub state: ExplorerIntegrationState,
    pub per_user_record: Option<ExplorerVerbRecord>,
    pub system_wide_record: Option<ExplorerVerbRecord>,
    pub legacy_record: Option<ExplorerVerbRecord>,
    pub sendto_shortcut_path: Option<PathBuf>,
    pub sendto_target_exe: Option<PathBuf>,
    pub sendto_target_exists: bool,
    pub can_register_system_wide: bool,
}

/// Dynamic optional CLI state detected from filesystem, user `PATH`, PE check, and `--version`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliState {
    NotInstalled,
    InstalledInPath {
        path: PathBuf,
        version: String,
    },
    InstalledNotInPath {
        path: PathBuf,
        version: String,
    },
    Outdated {
        path: PathBuf,
        installed_version: String,
        expected_version: String,
        in_path: bool,
    },
    Corrupted {
        path: PathBuf,
        reason: String,
        in_path: bool,
    },
    ExternalLocation {
        path: PathBuf,
        version: Option<String>,
        in_path: bool,
        version_matches: bool,
    },
}

/// Full runtime snapshot of the optional standalone CLI (`anyverto-cli.exe`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliStatusSnapshot {
    pub state: CliState,
    pub path: Option<PathBuf>,
    pub version: Option<String>,
    pub in_path: bool,
    pub is_managed_location: bool,
    pub managed_dir: PathBuf,
    pub found_on_path: Option<PathBuf>,
}

/// Runtime snapshot of the local diagnostic logs directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogsStatusSnapshot {
    pub dir: PathBuf,
    pub exists: bool,
    pub file_count: usize,
    pub total_bytes: u64,
}

/// Sparse package identity name used for native Windows 11 primary context-menu integration.
pub const SPARSE_PACKAGE_NAME: &str = "AnyVerto.Desktop";

/// Filename of the native `IExplorerCommand` COM shell extension DLL beside `anyverto-ui.exe`.
pub const SHELL_EXT_DLL_NAME: &str = "anyverto_shell_ext.dll";

/// Runtime state of the Windows 11 **modern primary context menu** (Sparse Package + `IExplorerCommand`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModernMenuState {
    UnsupportedOs {
        build: u32,
    },
    NotRegistered {
        developer_mode: bool,
        has_manifest: bool,
        has_dll: bool,
        has_msix: bool,
    },
    RequiresSigningOrDevMode {
        has_manifest: bool,
        has_dll: bool,
    },
    Enabled {
        install_location: PathBuf,
        package_full_name: String,
        version: String,
    },
    ConflictOtherInstall {
        install_location: PathBuf,
        package_full_name: String,
    },
    Broken {
        reason: String,
        package_full_name: Option<String>,
        install_location: Option<PathBuf>,
    },
}

/// Complete runtime snapshot for Windows 11 modern primary context-menu integration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModernMenuSnapshot {
    pub state: ModernMenuState,
    pub os_build: u32,
    pub developer_mode: bool,
    pub has_manifest: bool,
    pub has_dll: bool,
    pub has_msix: bool,
    pub package_full_name: Option<String>,
    pub registered_location: Option<PathBuf>,
}

/// Complete runtime environment state surfaced dynamically in Settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemEnvironmentState {
    pub install: InstallInfo,
    pub modern_menu: ModernMenuSnapshot,
    pub explorer: ExplorerStatusSnapshot,
    pub cli: CliStatusSnapshot,
    pub logs: LogsStatusSnapshot,
}

/// Legacy context menu status kept for simple callers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContextMenuStatus {
    NotRegistered,
    RegisteredPerUser { matches_exe: bool, target: PathBuf },
    RegisteredSystemWide { matches_exe: bool, target: PathBuf },
}

/// Version comparison result between an installed CLI executable and the running GUI version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliVersionStatus {
    Matches(String),
    Mismatch { installed: String, expected: String },
    Unknown,
}

/// Returns true when `dir` looks like a Cargo build output directory (`target\debug`, `target\release`).
fn is_cargo_target_dir(dir: &Path) -> bool {
    let lower = dir
        .to_string_lossy()
        .replace('/', "\\")
        .to_ascii_lowercase();
    lower.contains(r"\target\debug")
        || lower.contains(r"\target\release")
        || lower.ends_with(r"\target\debug")
        || lower.ends_with(r"\target\release")
}

/// Pure classifier for `InstallInfo` (unit-testable across every scenario without touching registry).
pub fn classify_install_info(
    exe_path: &Path,
    installer_record_dir: Option<&Path>,
    installer_record_ver: Option<String>,
    legacy_record_dir: Option<&Path>,
    legacy_record_ver: Option<String>,
) -> InstallInfo {
    let install_dir = exe_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));

    let inno_uninst = install_dir.join("unins000.exe");
    let legacy_uninst = install_dir.join("uninstall.ps1");
    let uninstaller_path = if inno_uninst.exists() {
        Some(inno_uninst)
    } else if legacy_uninst.exists() {
        Some(legacy_uninst)
    } else {
        None
    };

    let matches_inno_record =
        installer_record_dir.is_some_and(|d| paths_match_windows(d, &install_dir));
    let matches_legacy_record =
        legacy_record_dir.is_some_and(|d| paths_match_windows(d, &install_dir));
    let has_uninstall_record = matches_inno_record || matches_legacy_record;
    let recorded_version = if matches_inno_record {
        installer_record_ver
    } else if matches_legacy_record {
        legacy_record_ver
    } else {
        None
    };
    let legacy_install_detected =
        legacy_record_dir.is_some_and(|d| !paths_match_windows(d, &install_dir));

    let kind = if install_dir.join("portable.flag").exists() {
        InstallKind::Portable
    } else if uninstaller_path.is_some() || has_uninstall_record {
        InstallKind::Installed
    } else if is_cargo_target_dir(&install_dir) {
        InstallKind::Development
    } else {
        InstallKind::Custom
    };

    InstallInfo {
        kind,
        exe_path: exe_path.to_path_buf(),
        install_dir,
        uninstaller_path,
        has_uninstall_record,
        recorded_version,
        legacy_install_detected,
        legacy_install_dir: legacy_record_dir.map(Path::to_path_buf),
    }
}

/// Dynamically detects the running build's installation type, verified uninstaller path, and records.
/// Never classifies an executable as `Installed` purely from its directory name.
pub fn detect_install_info(exe_path: &Path) -> InstallInfo {
    #[cfg(windows)]
    {
        let (inno_dir, inno_ver) = reg::read_installer_record();
        let (legacy_dir, legacy_ver) = reg::read_legacy_installer_record();
        classify_install_info(
            exe_path,
            inno_dir.as_deref(),
            inno_ver,
            legacy_dir.as_deref(),
            legacy_ver,
        )
    }
    #[cfg(not(windows))]
    {
        classify_install_info(exe_path, None, None, None, None)
    }
}

/// Detects whether the current executable is running as Installed, Portable, Development, or Custom.
pub fn detect_install_kind(exe_path: &Path) -> InstallKind {
    detect_install_info(exe_path).kind
}

/// Pure classifier for `ExplorerStatusSnapshot` (unit-testable across all registration states).
#[allow(clippy::too_many_arguments)]
pub fn classify_explorer_status(
    per_user_canonical: Option<ExplorerVerbRecord>,
    per_user_legacy: Option<ExplorerVerbRecord>,
    system_canonical: Option<ExplorerVerbRecord>,
    system_legacy: Option<ExplorerVerbRecord>,
    sendto_shortcut_path: Option<PathBuf>,
    sendto_target_exe: Option<PathBuf>,
    sendto_target_exists: bool,
    can_register_system_wide: bool,
) -> ExplorerStatusSnapshot {
    let has_legacy_hkcu = per_user_legacy.is_some();
    let has_legacy_hklm = system_legacy.is_some();
    let per_user_record = per_user_canonical
        .clone()
        .or_else(|| per_user_legacy.clone());
    let system_wide_record = system_canonical.clone().or_else(|| system_legacy.clone());
    let legacy_record = per_user_legacy.clone().or_else(|| system_legacy.clone());

    let classify_record = |rec: &ExplorerVerbRecord, has_dup_legacy: bool| {
        if !rec.target_exists || rec.target_exe.is_none() {
            return ExplorerIntegrationState::Broken {
                record: rec.clone(),
            };
        }
        if !rec.matches_current_exe {
            return ExplorerIntegrationState::ConflictOtherInstall {
                record: rec.clone(),
            };
        }
        let target = rec.target_exe.clone().unwrap_or_default();
        match rec.scope {
            ContextMenuScope::PerUser => ExplorerIntegrationState::EnabledPerUser {
                target,
                has_legacy_duplicate: has_dup_legacy && !rec.is_legacy_key,
            },
            ContextMenuScope::SystemWide => ExplorerIntegrationState::EnabledSystemWide {
                target,
                has_legacy_duplicate: has_dup_legacy && !rec.is_legacy_key,
            },
        }
    };

    // Windows resolves HKCU over HKLM when both exist for the same user.
    let state = if let Some(rec) = &per_user_canonical {
        classify_record(rec, has_legacy_hkcu)
    } else if let Some(rec) = &per_user_legacy {
        classify_record(rec, false)
    } else if let Some(rec) = &system_canonical {
        classify_record(rec, has_legacy_hklm)
    } else if let Some(rec) = &system_legacy {
        classify_record(rec, false)
    } else {
        ExplorerIntegrationState::NotRegistered
    };

    ExplorerStatusSnapshot {
        state,
        per_user_record,
        system_wide_record,
        legacy_record,
        sendto_shortcut_path,
        sendto_target_exe,
        sendto_target_exists,
        can_register_system_wide,
    }
}

/// Inspects a candidate CLI binary (PE header + `--version` output) cleanly without console flash.
pub fn probe_cli_binary(path: &Path) -> Result<String, String> {
    if let Err(err) = validate_pe_header(path) {
        return Err(err.to_string());
    }
    let out = hidden_command(path)
        .arg("--version")
        .output()
        .map_err(|e| format!("Failed to execute CLI binary: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "CLI exited with code {:?} on --version (may be outdated or corrupted).",
            out.status.code()
        ));
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout.lines().next().unwrap_or("").trim();
    let ver = line
        .strip_prefix("anyverto-cli ")
        .or_else(|| line.strip_prefix("anyvert-cli "))
        .unwrap_or(line)
        .trim_start_matches('v')
        .trim();
    if ver.is_empty() {
        return Err("CLI returned empty version output.".to_string());
    }
    Ok(ver.to_string())
}

/// Pure classifier for `CliStatusSnapshot` (unit-testable across all CLI scenarios).
pub fn classify_cli_status(
    managed_dir: PathBuf,
    managed_candidate: Option<PathBuf>,
    external_candidate: Option<PathBuf>,
    found_on_path: Option<PathBuf>,
    in_path_check: impl Fn(&Path) -> bool,
    expected_version: &str,
    probe: impl Fn(&Path) -> Result<String, String>,
) -> CliStatusSnapshot {
    let expected = expected_version.trim().trim_start_matches('v');
    let chosen = managed_candidate
        .clone()
        .map(|p| (p, true))
        .or_else(|| external_candidate.map(|p| (p, false)));

    let Some((path, is_managed)) = chosen else {
        return CliStatusSnapshot {
            state: CliState::NotInstalled,
            path: None,
            version: None,
            in_path: false,
            is_managed_location: false,
            managed_dir,
            found_on_path,
        };
    };

    let in_path = path.parent().is_some_and(&in_path_check)
        || found_on_path
            .as_deref()
            .is_some_and(|p| paths_match_windows(p, &path));

    match probe(&path) {
        Err(reason) => CliStatusSnapshot {
            state: CliState::Corrupted {
                path: path.clone(),
                reason,
                in_path,
            },
            path: Some(path),
            version: None,
            in_path,
            is_managed_location: is_managed,
            managed_dir,
            found_on_path,
        },
        Ok(ver) => {
            let version_matches = ver == expected;
            let state = if !is_managed {
                CliState::ExternalLocation {
                    path: path.clone(),
                    version: Some(ver.clone()),
                    in_path,
                    version_matches,
                }
            } else if !version_matches {
                CliState::Outdated {
                    path: path.clone(),
                    installed_version: ver.clone(),
                    expected_version: expected.to_string(),
                    in_path,
                }
            } else if in_path {
                CliState::InstalledInPath {
                    path: path.clone(),
                    version: ver.clone(),
                }
            } else {
                CliState::InstalledNotInPath {
                    path: path.clone(),
                    version: ver.clone(),
                }
            };
            CliStatusSnapshot {
                state,
                path: Some(path),
                version: Some(ver),
                in_path,
                is_managed_location: is_managed,
                managed_dir,
                found_on_path,
            }
        }
    }
}

/// Scans `dir` for diagnostic log metadata without creating the directory.
pub fn detect_logs_status(logs_dir: &Path) -> LogsStatusSnapshot {
    if !logs_dir.exists() {
        return LogsStatusSnapshot {
            dir: logs_dir.to_path_buf(),
            exists: false,
            file_count: 0,
            total_bytes: 0,
        };
    }
    let mut file_count = 0usize;
    let mut total_bytes = 0u64;
    if let Ok(entries) = std::fs::read_dir(logs_dir) {
        for entry in entries.flatten() {
            if let Ok(meta) = entry.metadata()
                && meta.is_file()
            {
                file_count += 1;
                total_bytes += meta.len();
            }
        }
    }
    LogsStatusSnapshot {
        dir: logs_dir.to_path_buf(),
        exists: true,
        file_count,
        total_bytes,
    }
}

/// Finds `anyverto-cli.exe` (or legacy `anyvert-cli.exe`) in any directory listed on user `PATH`.
fn find_cli_on_user_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        let (raw_path, _) = reg::read_user_path()?;
        for entry in raw_path.split(';') {
            let trimmed = entry.trim().trim_matches('"');
            if trimmed.is_empty() {
                continue;
            }
            let dir = Path::new(trimmed);
            for name in ["anyverto-cli.exe", "anyvert-cli.exe"] {
                let candidate = dir.join(name);
                if candidate.exists() {
                    return Some(candidate);
                }
            }
        }
        None
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Dynamically detects the optional CLI installation across managed dir, app dir, and user `PATH`.
pub fn detect_cli_status(gui_exe_path: Option<&Path>, expected_version: &str) -> CliStatusSnapshot {
    let managed_dir = managed_cli_dir();
    let managed_candidate = ["anyverto-cli.exe", "anyvert-cli.exe"]
        .into_iter()
        .map(|n| managed_dir.join(n))
        .find(|p| p.exists());
    let found_on_path = find_cli_on_user_path();
    let sibling_candidate = gui_exe_path.and_then(|p| p.parent()).and_then(|dir| {
        ["anyverto-cli.exe", "anyvert-cli.exe"]
            .into_iter()
            .map(|n| dir.join(n))
            .find(|p| p.exists())
    });
    let external_candidate = sibling_candidate.or_else(|| {
        found_on_path.as_ref().and_then(|p| {
            let is_same_as_managed = p
                .parent()
                .is_some_and(|d| paths_match_windows(d, &managed_dir));
            (!is_same_as_managed).then(|| p.clone())
        })
    });
    classify_cli_status(
        managed_dir,
        managed_candidate,
        external_candidate,
        found_on_path,
        is_dir_in_user_path,
        expected_version,
        probe_cli_binary,
    )
}

/// Dynamically inspects HKCU, HKLM, legacy keys, and SendTo shortcuts for Explorer integration.
pub fn detect_explorer_status(exe_path: &Path) -> ExplorerStatusSnapshot {
    #[cfg(windows)]
    {
        let per_user_canonical = reg::read_verb_record(
            windows_sys::Win32::System::Registry::HKEY_CURRENT_USER,
            CONTEXT_MENU_VERB_KEY,
            ContextMenuScope::PerUser,
            false,
            exe_path,
        );
        let per_user_legacy = reg::read_verb_record(
            windows_sys::Win32::System::Registry::HKEY_CURRENT_USER,
            LEGACY_CONTEXT_MENU_VERB_KEY,
            ContextMenuScope::PerUser,
            true,
            exe_path,
        );
        let system_canonical = reg::read_verb_record(
            windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE,
            CONTEXT_MENU_VERB_KEY,
            ContextMenuScope::SystemWide,
            false,
            exe_path,
        );
        let system_legacy = reg::read_verb_record(
            windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE,
            LEGACY_CONTEXT_MENU_VERB_KEY,
            ContextMenuScope::SystemWide,
            true,
            exe_path,
        );

        let (sendto_shortcut_path, sendto_target_exe, sendto_target_exists) =
            detect_sendto_shortcut();
        let can_register_system_wide = cfg!(windows) && std::env::current_exe().is_ok();

        classify_explorer_status(
            per_user_canonical,
            per_user_legacy,
            system_canonical,
            system_legacy,
            sendto_shortcut_path,
            sendto_target_exe,
            sendto_target_exists,
            can_register_system_wide,
        )
    }
    #[cfg(not(windows))]
    {
        let _ = exe_path;
        classify_explorer_status(None, None, None, None, None, None, false, false)
    }
}

/// Resolves an existing AnyVerto `SendTo` shortcut if present on disk (zero subprocesses when absent).
fn detect_sendto_shortcut() -> (Option<PathBuf>, Option<PathBuf>, bool) {
    let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) else {
        return (None, None, false);
    };
    let sendto_dir = appdata.join("Microsoft").join("Windows").join("SendTo");
    for name in ["AnyVerto.lnk", "Anyvert.lnk"] {
        let lnk = sendto_dir.join(name);
        if !lnk.exists() {
            continue;
        }
        #[cfg(windows)]
        {
            let lnk_esc = ps_single_quote_escape(&lnk.to_string_lossy());
            let script = format!(
                "(New-Object -ComObject WScript.Shell).CreateShortcut('{lnk_esc}').TargetPath"
            );
            if let Ok(out) = run_hidden_powershell(&script)
                && out.status.success()
            {
                let resolved = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !resolved.is_empty() {
                    let target = PathBuf::from(&resolved);
                    let exists = target.exists();
                    return (Some(lnk), Some(target), exists);
                }
            }
        }
        return (Some(lnk), None, false);
    }
    (None, None, false)
}

/// Returns the real Windows build number via `RtlGetVersion` (unaffected by compatibility shims).
#[cfg(windows)]
pub fn windows_build_number() -> u32 {
    #[repr(C)]
    struct OsVersionInfoW {
        dw_os_version_info_size: u32,
        dw_major_version: u32,
        dw_minor_version: u32,
        dw_build_number: u32,
        dw_platform_id: u32,
        sz_csd_version: [u16; 128],
    }
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlGetVersion(lp_version_information: *mut OsVersionInfoW) -> i32;
    }
    let mut info = OsVersionInfoW {
        dw_os_version_info_size: std::mem::size_of::<OsVersionInfoW>() as u32,
        dw_major_version: 0,
        dw_minor_version: 0,
        dw_build_number: 0,
        dw_platform_id: 0,
        sz_csd_version: [0u16; 128],
    };
    let status = unsafe { RtlGetVersion(&mut info) };
    if status == 0 { info.dw_build_number } else { 0 }
}

#[cfg(not(windows))]
pub fn windows_build_number() -> u32 {
    0
}

/// Returns true when Windows Developer Mode (`AllowDevelopmentWithoutDevLicense = 1`) is enabled.
pub fn is_developer_mode_enabled() -> bool {
    #[cfg(windows)]
    {
        reg::read_dword(
            windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\AppModelUnlock",
            "AllowDevelopmentWithoutDevLicense",
        ) == Some(1)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Pure classifier for `ModernMenuSnapshot` (unit-testable across OS/DevMode/package states).
#[allow(clippy::too_many_arguments)]
pub fn classify_modern_menu_status(
    exe_path: &Path,
    os_build: u32,
    developer_mode: bool,
    has_manifest: bool,
    has_dll: bool,
    has_msix: bool,
    registered_pkg: Option<(String, String, PathBuf)>, // (PackageFullName, Version, InstallLocation)
) -> ModernMenuSnapshot {
    let app_dir = exe_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));

    let (pkg_name, reg_loc) = registered_pkg
        .as_ref()
        .map(|(n, _, l)| (Some(n.clone()), Some(l.clone())))
        .unwrap_or((None, None));

    let state = if os_build > 0 && os_build < 22_000 {
        ModernMenuState::UnsupportedOs { build: os_build }
    } else if let Some((full_name, version, install_loc)) = registered_pkg {
        let same_dir = paths_match_windows(&install_loc, &app_dir);
        let dll_at_reg = install_loc.join(SHELL_EXT_DLL_NAME).exists();
        let exe_at_reg = install_loc.join("anyverto-ui.exe").exists();
        if !same_dir {
            if !dll_at_reg || !exe_at_reg {
                ModernMenuState::Broken {
                    reason: format!(
                        "Registered package points to missing files at {}.",
                        install_loc.display()
                    ),
                    package_full_name: Some(full_name),
                    install_location: Some(install_loc),
                }
            } else {
                ModernMenuState::ConflictOtherInstall {
                    install_location: install_loc,
                    package_full_name: full_name,
                }
            }
        } else if !dll_at_reg || !exe_at_reg {
            ModernMenuState::Broken {
                reason: format!(
                    "Missing {} or anyverto-ui.exe in {}.",
                    SHELL_EXT_DLL_NAME,
                    install_loc.display()
                ),
                package_full_name: Some(full_name),
                install_location: Some(install_loc),
            }
        } else {
            ModernMenuState::Enabled {
                install_location: install_loc,
                package_full_name: full_name,
                version,
            }
        }
    } else if !developer_mode && !has_msix {
        ModernMenuState::RequiresSigningOrDevMode {
            has_manifest,
            has_dll,
        }
    } else {
        ModernMenuState::NotRegistered {
            developer_mode,
            has_manifest,
            has_dll,
            has_msix,
        }
    };

    ModernMenuSnapshot {
        state,
        os_build,
        developer_mode,
        has_manifest,
        has_dll,
        has_msix,
        package_full_name: pkg_name,
        registered_location: reg_loc,
    }
}

/// Queries the currently registered `AnyVerto.Desktop` sparse package via hidden PowerShell.
#[cfg(windows)]
fn query_registered_sparse_package() -> Option<(String, String, PathBuf)> {
    let script = format!(
        "$p = Get-AppxPackage -Name '{SPARSE_PACKAGE_NAME}' -ErrorAction SilentlyContinue | Select-Object -First 1; \
         if ($p) {{ \
             $loc = $p.InstallLocation; \
             if ($p.EffectiveLocation) {{ $loc = $p.EffectiveLocation }}; \
             Write-Output ($p.PackageFullName + '|' + $p.Version.ToString() + '|' + $loc) \
         }}"
    );
    let out = run_hidden_powershell(&script).ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().map(str::trim).find(|l| !l.is_empty())?;
    let mut parts = line.splitn(3, '|');
    let full_name = parts.next()?.trim().to_string();
    let version = parts.next()?.trim().to_string();
    let loc = parts.next()?.trim().to_string();
    if full_name.is_empty() || loc.is_empty() {
        return None;
    }
    Some((full_name, version, PathBuf::from(loc)))
}

/// Checks the exact runtime state of the Windows 11 modern primary context menu integration.
pub fn detect_modern_menu_status(exe_path: &Path) -> ModernMenuSnapshot {
    let app_dir = exe_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let has_manifest = app_dir.join("AppxManifest.xml").exists()
        || app_dir
            .join("packaging")
            .join("sparse")
            .join("AppxManifest.xml")
            .exists();
    let has_dll = app_dir.join(SHELL_EXT_DLL_NAME).exists();
    let has_msix = app_dir.join("AnyVerto.msix").exists();
    let os_build = windows_build_number();
    let dev_mode = is_developer_mode_enabled();
    #[cfg(windows)]
    let pkg = query_registered_sparse_package();
    #[cfg(not(windows))]
    let pkg = None;

    classify_modern_menu_status(
        exe_path,
        os_build,
        dev_mode,
        has_manifest,
        has_dll,
        has_msix,
        pkg,
    )
}

/// Registers AnyVerto's Windows 11 **modern primary context menu** Sparse Package (`IExplorerCommand`).
/// Uses zero Admin/UAC when Developer Mode is enabled (or when a trusted signed `AnyVerto.msix` exists)
/// and runs completely hidden (`CREATE_NO_WINDOW`).
pub fn install_modern_context_menu(exe_path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let app_dir = exe_path.parent().ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidInput, "Missing app directory.")
        })?;
        let dll_path = app_dir.join(SHELL_EXT_DLL_NAME);
        if !dll_path.exists() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Missing {SHELL_EXT_DLL_NAME} beside {}", exe_path.display()),
            ));
        }
        let manifest_path = app_dir.join("AppxManifest.xml");
        let msix_path = app_dir.join("AnyVerto.msix");
        let dev_mode = is_developer_mode_enabled();

        let dir_esc = ps_single_quote_escape(&app_dir.to_string_lossy());
        let install_cmd = if msix_path.exists() {
            let msix_esc = ps_single_quote_escape(&msix_path.to_string_lossy());
            format!(
                "Add-AppxPackage -Path '{msix_esc}' -ExternalLocation '{dir_esc}' -ForceApplicationShutdown"
            )
        } else if manifest_path.exists() {
            if !dev_mode {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::PermissionDenied,
                    "Windows 11 requires either a trusted code-signed AnyVerto.msix or Developer Mode enabled to register the modern primary context menu.",
                ));
            }
            let man_esc = ps_single_quote_escape(&manifest_path.to_string_lossy());
            format!(
                "Add-AppxPackage -Register '{man_esc}' -ExternalLocation '{dir_esc}' -ForceApplicationShutdown"
            )
        } else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Missing AppxManifest.xml beside {}", exe_path.display()),
            ));
        };

        // Remove any prior AnyVerto.Desktop sparse registration first so migration/repair never leaves stale identity.
        let script = format!(
            "$ErrorActionPreference = 'Stop'; \
             Get-AppxPackage -Name '{SPARSE_PACKAGE_NAME}' -ErrorAction SilentlyContinue | Remove-AppxPackage -ErrorAction SilentlyContinue; \
             {install_cmd}"
        );
        let out = run_hidden_powershell(&script)?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let detail = stderr
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with("#<"))
                .take(3)
                .collect::<Vec<_>>()
                .join(" ");
            return Err(std::io::Error::other(if detail.is_empty() {
                format!(
                    "Modern context menu registration failed (exit {:?}).",
                    out.status.code()
                )
            } else {
                detail
            }));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = exe_path;
        Ok(())
    }
}

/// Removes AnyVerto's Windows 11 modern context menu sparse package cleanly (zero console window).
pub fn remove_modern_context_menu() -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let script = format!(
            "$ErrorActionPreference = 'Stop'; \
             Get-AppxPackage -Name '{SPARSE_PACKAGE_NAME}' -ErrorAction SilentlyContinue | Remove-AppxPackage"
        );
        let out = run_hidden_powershell(&script)?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let detail = stderr
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with("#<"))
                .take(2)
                .collect::<Vec<_>>()
                .join(" ");
            return Err(std::io::Error::other(if detail.is_empty() {
                "Failed to remove modern context menu package.".to_string()
            } else {
                detail
            }));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}

/// Centralized runtime probe of installation metadata, Modern & Legacy Explorer integration, CLI, and logs.
pub fn probe_system_environment(
    exe_path: &Path,
    expected_version: &str,
    logs_dir: &Path,
) -> SystemEnvironmentState {
    SystemEnvironmentState {
        install: detect_install_info(exe_path),
        modern_menu: detect_modern_menu_status(exe_path),
        explorer: detect_explorer_status(exe_path),
        cli: detect_cli_status(Some(exe_path), expected_version),
        logs: detect_logs_status(logs_dir),
    }
}

/// Constructs a `std::process::Command` that never allocates or flashes a console window on Windows.
pub fn hidden_command(program: impl AsRef<OsStr>) -> Command {
    let mut cmd = Command::new(program);
    cmd.stdin(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Executes a PowerShell script completely hidden via `-EncodedCommand` with `CREATE_NO_WINDOW`,
/// capturing both stdout and stderr so callers can inspect exit codes and report actionable errors.
pub fn run_hidden_powershell(script: &str) -> std::io::Result<Output> {
    let encoded = ps_encoded_command(script);
    hidden_command("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-EncodedCommand",
            &encoded,
        ])
        .output()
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

/// Extracts the executable path from a Windows shell command line like `"C:\Path\app.exe" "%1"`.
pub fn extract_exe_from_command(cmd_line: &str) -> Option<PathBuf> {
    let trimmed = cmd_line.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix('"') {
        let end = rest.find('"')?;
        let exe = rest[..end].trim();
        return (!exe.is_empty()).then(|| PathBuf::from(exe));
    }
    let first = trimmed.split_whitespace().next()?;
    (!first.is_empty()).then(|| PathBuf::from(first))
}

fn paths_match_windows(a: &Path, b: &Path) -> bool {
    let sa = a.to_string_lossy().replace('/', "\\").to_ascii_lowercase();
    let sb = b.to_string_lossy().replace('/', "\\").to_ascii_lowercase();
    let sa = sa.strip_prefix(r"\\?\").unwrap_or(&sa);
    let sb = sb.strip_prefix(r"\\?\").unwrap_or(&sb);
    sa == sb
}

/// Returns a deterministic 64-bit FNV-1a hex identifier for an executable path so Portable
/// and Installed builds have separate single-instance mutexes/pipes while multi-file
/// launches of the same executable always coalesce into one window.
pub fn ipc_identity_for_exe(exe_path: &Path) -> String {
    let normalized = exe_path
        .to_string_lossy()
        .replace('/', "\\")
        .to_ascii_lowercase();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in normalized.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Atomically replaces `destination` with `staged_part` using a backup-swap strategy so a
/// failed update never deletes or corrupts an existing working executable.
pub fn atomic_replace_file(staged_part: &Path, destination: &Path) -> std::io::Result<()> {
    if !destination.exists() {
        return std::fs::rename(staged_part, destination);
    }
    let backup = destination.with_file_name(format!(
        "{}.bak",
        destination
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("binary")
    ));
    let _ = std::fs::remove_file(&backup);
    std::fs::rename(destination, &backup)?;
    if let Err(err) = std::fs::rename(staged_part, destination) {
        // Restore previous working file on any failure.
        let _ = std::fs::rename(&backup, destination);
        return Err(err);
    }
    let _ = std::fs::remove_file(&backup);
    Ok(())
}

/// Computes the lowercase 64-hex SHA-256 digest of a file using native Windows `BCrypt`
/// (zero PowerShell, bounded 64 KiB streaming buffer).
#[cfg(windows)]
pub fn sha256_file_hex(path: &Path) -> std::io::Result<String> {
    use std::io::Read;
    use std::ptr;
    use windows_sys::Win32::Security::Cryptography::{
        BCRYPT_ALG_HANDLE, BCRYPT_HASH_HANDLE, BCRYPT_SHA256_ALGORITHM,
        BCryptCloseAlgorithmProvider, BCryptCreateHash, BCryptDestroyHash, BCryptFinishHash,
        BCryptHashData, BCryptOpenAlgorithmProvider,
    };

    struct AlgGuard(BCRYPT_ALG_HANDLE);
    impl Drop for AlgGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    BCryptCloseAlgorithmProvider(self.0, 0);
                }
            }
        }
    }
    struct HashGuard(BCRYPT_HASH_HANDLE);
    impl Drop for HashGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    BCryptDestroyHash(self.0);
                }
            }
        }
    }

    let mut alg: BCRYPT_ALG_HANDLE = ptr::null_mut();
    let status =
        unsafe { BCryptOpenAlgorithmProvider(&mut alg, BCRYPT_SHA256_ALGORITHM, ptr::null(), 0) };
    if status < 0 || alg.is_null() {
        return Err(std::io::Error::other(format!(
            "BCryptOpenAlgorithmProvider failed (NTSTATUS 0x{status:08x})."
        )));
    }
    let _alg_guard = AlgGuard(alg);

    let mut hash: BCRYPT_HASH_HANDLE = ptr::null_mut();
    let status = unsafe { BCryptCreateHash(alg, &mut hash, ptr::null_mut(), 0, ptr::null(), 0, 0) };
    if status < 0 || hash.is_null() {
        return Err(std::io::Error::other(format!(
            "BCryptCreateHash failed (NTSTATUS 0x{status:08x})."
        )));
    }
    let _hash_guard = HashGuard(hash);

    let mut file = std::fs::File::open(path)?;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        let status = unsafe { BCryptHashData(hash, buf.as_ptr(), n as u32, 0) };
        if status < 0 {
            return Err(std::io::Error::other(format!(
                "BCryptHashData failed (NTSTATUS 0x{status:08x})."
            )));
        }
    }

    let mut digest = [0u8; 32];
    let status = unsafe { BCryptFinishHash(hash, digest.as_mut_ptr(), digest.len() as u32, 0) };
    if status < 0 {
        return Err(std::io::Error::other(format!(
            "BCryptFinishHash failed (NTSTATUS 0x{status:08x})."
        )));
    }
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

#[cfg(not(windows))]
pub fn sha256_file_hex(_path: &Path) -> std::io::Result<String> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Native SHA-256 helper is only implemented on Windows.",
    ))
}

#[cfg(windows)]
mod reg {
    use super::*;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;
    use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, REG_EXPAND_SZ,
        REG_OPTION_NON_VOLATILE, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegCreateKeyExW,
        RegDeleteTreeW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    };
    use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
    };

    struct RegKeyGuard(HKEY);
    impl Drop for RegKeyGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    RegCloseKey(self.0);
                }
            }
        }
    }

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    pub(super) fn read_dword(root: HKEY, subkey: &str, value_name: &str) -> Option<u32> {
        let sub_w = wide(subkey);
        let mut hkey: HKEY = ptr::null_mut();
        let rc = unsafe { RegOpenKeyExW(root, sub_w.as_ptr(), 0, KEY_READ, &mut hkey) };
        if rc != ERROR_SUCCESS || hkey.is_null() {
            return None;
        }
        let _guard = RegKeyGuard(hkey);

        let name_w = wide(value_name);
        let mut val_type: REG_VALUE_TYPE = 0;
        let mut val: u32 = 0;
        let mut len: u32 = std::mem::size_of::<u32>() as u32;
        let rc = unsafe {
            RegQueryValueExW(
                hkey,
                name_w.as_ptr(),
                ptr::null(),
                &mut val_type,
                (&mut val as *mut u32).cast(),
                &mut len,
            )
        };
        if rc == ERROR_SUCCESS && len == 4 {
            Some(val)
        } else {
            None
        }
    }

    pub(super) fn read_string(
        root: HKEY,
        subkey: &str,
        value_name: Option<&str>,
    ) -> Option<(String, REG_VALUE_TYPE)> {
        let sub_w = wide(subkey);
        let mut hkey: HKEY = ptr::null_mut();
        let rc = unsafe { RegOpenKeyExW(root, sub_w.as_ptr(), 0, KEY_READ, &mut hkey) };
        if rc != ERROR_SUCCESS || hkey.is_null() {
            return None;
        }
        let _guard = RegKeyGuard(hkey);

        let name_w = value_name.map(wide);
        let name_ptr = name_w.as_ref().map_or(ptr::null(), |v| v.as_ptr());

        let mut val_type: REG_VALUE_TYPE = 0;
        let mut byte_len: u32 = 0;
        let rc = unsafe {
            RegQueryValueExW(
                hkey,
                name_ptr,
                ptr::null(),
                &mut val_type,
                ptr::null_mut(),
                &mut byte_len,
            )
        };
        if rc != ERROR_SUCCESS || (val_type != REG_SZ && val_type != REG_EXPAND_SZ) {
            return None;
        }
        if byte_len == 0 {
            return Some((String::new(), val_type));
        }
        let word_len = (byte_len as usize).div_ceil(2);
        let mut buf = vec![0u16; word_len];
        let mut actual_len = (buf.len() * 2) as u32;
        let rc = unsafe {
            RegQueryValueExW(
                hkey,
                name_ptr,
                ptr::null(),
                &mut val_type,
                buf.as_mut_ptr().cast(),
                &mut actual_len,
            )
        };
        if rc != ERROR_SUCCESS {
            return None;
        }
        let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some((String::from_utf16_lossy(&buf[..end]), val_type))
    }

    pub(super) fn key_exists(root: HKEY, subkey: &str) -> bool {
        let sub_w = wide(subkey);
        let mut hkey: HKEY = ptr::null_mut();
        let rc = unsafe { RegOpenKeyExW(root, sub_w.as_ptr(), 0, KEY_READ, &mut hkey) };
        if rc == ERROR_SUCCESS && !hkey.is_null() {
            unsafe {
                RegCloseKey(hkey);
            }
            return true;
        }
        false
    }

    pub(super) fn write_string(
        root: HKEY,
        subkey: &str,
        value_name: Option<&str>,
        value: &str,
        val_type: REG_VALUE_TYPE,
    ) -> std::io::Result<()> {
        let sub_w = wide(subkey);
        let mut hkey: HKEY = ptr::null_mut();
        let mut disp: u32 = 0;
        let rc = unsafe {
            RegCreateKeyExW(
                root,
                sub_w.as_ptr(),
                0,
                ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                ptr::null(),
                &mut hkey,
                &mut disp,
            )
        };
        if rc != ERROR_SUCCESS || hkey.is_null() {
            return Err(std::io::Error::from_raw_os_error(rc as i32));
        }
        let _guard = RegKeyGuard(hkey);

        let name_w = value_name.map(wide);
        let name_ptr = name_w.as_ref().map_or(ptr::null(), |v| v.as_ptr());
        let data_w = wide(value);
        let byte_len = (data_w.len() * 2) as u32;
        let rc = unsafe {
            RegSetValueExW(
                hkey,
                name_ptr,
                0,
                val_type,
                data_w.as_ptr().cast(),
                byte_len,
            )
        };
        if rc != ERROR_SUCCESS {
            return Err(std::io::Error::from_raw_os_error(rc as i32));
        }
        Ok(())
    }

    pub(super) fn delete_tree(root: HKEY, subkey: &str) -> std::io::Result<()> {
        let sub_w = wide(subkey);
        let rc = unsafe { RegDeleteTreeW(root, sub_w.as_ptr()) };
        if rc == ERROR_SUCCESS || rc == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }
        Err(std::io::Error::from_raw_os_error(rc as i32))
    }

    pub(super) fn notify_environment_changed() {
        let env_w = wide("Environment");
        let mut result: usize = 0;
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0,
                env_w.as_ptr() as isize,
                SMTO_ABORTIFHUNG,
                1500,
                &mut result,
            );
        }
    }

    pub(super) fn notify_shell_assoc_changed() {
        unsafe {
            SHChangeNotify(
                SHCNE_ASSOCCHANGED as i32,
                SHCNF_IDLIST,
                ptr::null(),
                ptr::null(),
            );
        }
    }

    pub(super) fn install_verb(root: HKEY, key_path: &str, exe_path: &Path) -> std::io::Result<()> {
        let exe_str = exe_path.to_string_lossy();
        let cmd_key = format!(r"{key_path}\command");
        write_string(root, key_path, None, "Convert to...", REG_SZ)?;
        write_string(
            root,
            key_path,
            Some("Icon"),
            &format!("\"{exe_str}\",0"),
            REG_SZ,
        )?;
        write_string(root, key_path, Some("MultiSelectModel"), "Player", REG_SZ)?;
        write_string(
            root,
            &cmd_key,
            None,
            &format!("\"{exe_str}\" \"%1\""),
            REG_SZ,
        )?;
        notify_shell_assoc_changed();
        Ok(())
    }

    pub(super) fn read_installer_record() -> (Option<PathBuf>, Option<String>) {
        if let Some((dir, _)) = read_string(HKEY_CURRENT_USER, INNO_META_KEY, Some("InstallDir")) {
            let ver =
                read_string(HKEY_CURRENT_USER, INNO_META_KEY, Some("Version")).map(|(v, _)| v);
            let trimmed = dir.trim().trim_end_matches('\\');
            if !trimmed.is_empty() {
                return (Some(PathBuf::from(trimmed)), ver);
            }
        }
        if let Some((dir, _)) = read_string(
            HKEY_CURRENT_USER,
            INNO_UNINSTALL_KEY,
            Some("InstallLocation"),
        ) {
            let ver = read_string(
                HKEY_CURRENT_USER,
                INNO_UNINSTALL_KEY,
                Some("DisplayVersion"),
            )
            .map(|(v, _)| v);
            let trimmed = dir.trim().trim_end_matches('\\');
            if !trimmed.is_empty() {
                return (Some(PathBuf::from(trimmed)), ver);
            }
        }
        (None, None)
    }

    pub(super) fn read_legacy_installer_record() -> (Option<PathBuf>, Option<String>) {
        if let Some((dir, _)) = read_string(
            HKEY_CURRENT_USER,
            LEGACY_UNINSTALL_KEY,
            Some("InstallLocation"),
        ) {
            let ver = read_string(
                HKEY_CURRENT_USER,
                LEGACY_UNINSTALL_KEY,
                Some("DisplayVersion"),
            )
            .map(|(v, _)| v);
            let trimmed = dir.trim().trim_end_matches('\\');
            if !trimmed.is_empty() {
                return (Some(PathBuf::from(trimmed)), ver);
            }
        }
        (None, None)
    }

    pub(super) fn read_verb_record(
        root: HKEY,
        key_path: &str,
        scope: ContextMenuScope,
        is_legacy_key: bool,
        current_exe: &Path,
    ) -> Option<ExplorerVerbRecord> {
        if !key_exists(root, key_path) {
            return None;
        }
        let target_exe = read_verb_target(root, key_path);
        let target_exists = target_exe.as_ref().is_some_and(|p| p.exists());
        let matches_current_exe = target_exe
            .as_ref()
            .is_some_and(|p| paths_match_windows(p, current_exe));
        Some(ExplorerVerbRecord {
            scope,
            key_path: key_path.to_string(),
            is_legacy_key,
            target_exe,
            target_exists,
            matches_current_exe,
        })
    }

    pub(super) fn read_verb_target(root: HKEY, key_path: &str) -> Option<PathBuf> {
        let cmd_key = format!(r"{key_path}\command");
        let (cmd_line, _) = read_string(root, &cmd_key, None)?;
        extract_exe_from_command(&cmd_line)
    }

    pub(super) fn get_context_menu_status_impl(exe_path: &Path) -> ContextMenuStatus {
        for key in [CONTEXT_MENU_VERB_KEY, LEGACY_CONTEXT_MENU_VERB_KEY] {
            if let Some(target) = read_verb_target(HKEY_CURRENT_USER, key) {
                return ContextMenuStatus::RegisteredPerUser {
                    matches_exe: paths_match_windows(&target, exe_path),
                    target,
                };
            }
        }
        for key in [CONTEXT_MENU_VERB_KEY, LEGACY_CONTEXT_MENU_VERB_KEY] {
            if let Some(target) = read_verb_target(HKEY_LOCAL_MACHINE, key) {
                return ContextMenuStatus::RegisteredSystemWide {
                    matches_exe: paths_match_windows(&target, exe_path),
                    target,
                };
            }
        }
        ContextMenuStatus::NotRegistered
    }

    pub(super) fn has_hklm_verb() -> bool {
        key_exists(HKEY_LOCAL_MACHINE, CONTEXT_MENU_VERB_KEY)
            || key_exists(HKEY_LOCAL_MACHINE, LEGACY_CONTEXT_MENU_VERB_KEY)
    }

    pub(super) fn install_hkcu(exe_path: &Path) -> std::io::Result<()> {
        install_verb(HKEY_CURRENT_USER, CONTEXT_MENU_VERB_KEY, exe_path)?;
        // Remove legacy key so users never see duplicate "Convert to..." entries.
        let _ = delete_tree(HKEY_CURRENT_USER, LEGACY_CONTEXT_MENU_VERB_KEY);
        Ok(())
    }

    pub(super) fn install_hklm(exe_path: &Path) -> std::io::Result<()> {
        install_verb(HKEY_LOCAL_MACHINE, CONTEXT_MENU_VERB_KEY, exe_path)?;
        let _ = delete_tree(HKEY_LOCAL_MACHINE, LEGACY_CONTEXT_MENU_VERB_KEY);
        Ok(())
    }

    pub(super) fn remove_hkcu() -> std::io::Result<()> {
        delete_tree(HKEY_CURRENT_USER, CONTEXT_MENU_VERB_KEY)?;
        delete_tree(HKEY_CURRENT_USER, LEGACY_CONTEXT_MENU_VERB_KEY)?;
        notify_shell_assoc_changed();
        Ok(())
    }

    pub(super) fn remove_hklm() -> std::io::Result<()> {
        delete_tree(HKEY_LOCAL_MACHINE, CONTEXT_MENU_VERB_KEY)?;
        delete_tree(HKEY_LOCAL_MACHINE, LEGACY_CONTEXT_MENU_VERB_KEY)?;
        notify_shell_assoc_changed();
        Ok(())
    }

    pub(super) fn remove_hkcu_if_owned_by(exe_path: &Path) -> std::io::Result<()> {
        let mut removed = false;
        for key in [CONTEXT_MENU_VERB_KEY, LEGACY_CONTEXT_MENU_VERB_KEY] {
            if let Some(target) = read_verb_target(HKEY_CURRENT_USER, key)
                && paths_match_windows(&target, exe_path)
            {
                let _ = delete_tree(HKEY_CURRENT_USER, key);
                removed = true;
            }
        }
        if removed {
            notify_shell_assoc_changed();
        }
        Ok(())
    }

    pub(super) fn read_user_path() -> Option<(String, REG_VALUE_TYPE)> {
        read_string(HKEY_CURRENT_USER, "Environment", Some("Path"))
    }

    pub(super) fn write_user_path(value: &str, val_type: REG_VALUE_TYPE) -> std::io::Result<()> {
        let target_type = if val_type == REG_SZ {
            REG_SZ
        } else {
            REG_EXPAND_SZ
        };
        write_string(
            HKEY_CURRENT_USER,
            "Environment",
            Some("Path"),
            value,
            target_type,
        )?;
        notify_environment_changed();
        Ok(())
    }

    pub(super) fn shell_execute_runas_hidden(exe: &Path, args: &str) -> std::io::Result<()> {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

        let verb_w = wide("runas");
        let exe_w = wide(&exe.to_string_lossy());
        let args_w = wide(args);
        // SAFETY: all wide strings are null-terminated and live across the synchronous call.
        let res = unsafe {
            ShellExecuteW(
                ptr::null_mut(),
                verb_w.as_ptr(),
                exe_w.as_ptr(),
                args_w.as_ptr(),
                ptr::null(),
                SW_HIDE,
            )
        } as isize;
        // ShellExecuteW returns > 32 on success.
        if res <= 32 {
            return Err(std::io::Error::other(format!(
                "Elevation cancelled or failed (ShellExecuteW code {res})."
            )));
        }
        Ok(())
    }
}

/// Checks whether AnyVerto's Explorer `"Convert to..."` verb is currently registered.
pub fn get_context_menu_status(exe_path: &Path) -> ContextMenuStatus {
    #[cfg(windows)]
    {
        reg::get_context_menu_status_impl(exe_path)
    }
    #[cfg(not(windows))]
    {
        let _ = exe_path;
        ContextMenuStatus::NotRegistered
    }
}

/// Registers the per-user Explorer `"Convert to..."` verb under `HKCU\Software\Classes\*\shell\AnyVertoConvert`.
/// Requires zero Admin/UAC privileges and spawns zero PowerShell processes.
pub fn install_context_menu_hkcu(exe_path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        reg::install_hkcu(exe_path)
    }
    #[cfg(not(windows))]
    {
        let _ = exe_path;
        Ok(())
    }
}

/// Registers the system-wide Explorer `"Convert to..."` verb under `HKLM` (caller must already be elevated).
pub fn install_context_menu_hklm_direct(exe_path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        reg::install_hklm(exe_path)
    }
    #[cfg(not(windows))]
    {
        let _ = exe_path;
        Ok(())
    }
}

/// Removes system-wide HKLM Explorer verbs (caller must already be elevated).
pub fn remove_context_menu_hklm_direct() -> std::io::Result<()> {
    #[cfg(windows)]
    {
        reg::remove_hklm()
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}

/// Requests Administrator elevation (legitimate UAC prompt) to register the system-wide HKLM
/// `"Convert to..."` verb silently via AnyVerto's own GUI binary — zero PowerShell window ever.
pub fn install_context_menu_elevated(exe_path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let current = std::env::current_exe().unwrap_or_else(|_| exe_path.to_path_buf());
        let args = format!("--elevated-register-menu \"{}\"", exe_path.display());
        reg::shell_execute_runas_hidden(&current, &args)
    }
    #[cfg(not(windows))]
    {
        let _ = exe_path;
        Ok(())
    }
}

/// Removes AnyVerto-owned SendTo shortcuts natively without spawning PowerShell.
fn remove_sendto_shortcuts(only_matching_exe: Option<&Path>) {
    let Some(appdata) = std::env::var_os("APPDATA").map(PathBuf::from) else {
        return;
    };
    let sendto_dir = appdata.join("Microsoft").join("Windows").join("SendTo");
    for name in ["AnyVerto.lnk", "Anyvert.lnk"] {
        let lnk = sendto_dir.join(name);
        if !lnk.exists() {
            continue;
        }
        if let Some(target_exe) = only_matching_exe {
            // Read shortcut target via hidden PowerShell only when we need conditional ownership check.
            #[cfg(windows)]
            {
                let lnk_esc = ps_single_quote_escape(&lnk.to_string_lossy());
                let script = format!(
                    "(New-Object -ComObject WScript.Shell).CreateShortcut('{lnk_esc}').TargetPath"
                );
                if let Ok(out) = run_hidden_powershell(&script)
                    && out.status.success()
                {
                    let resolved = String::from_utf8_lossy(&out.stdout);
                    let resolved_path = PathBuf::from(resolved.trim());
                    if paths_match_windows(&resolved_path, target_exe) {
                        let _ = std::fs::remove_file(&lnk);
                    }
                }
            }
            #[cfg(not(windows))]
            let _ = target_exe;
        } else {
            let _ = std::fs::remove_file(&lnk);
        }
    }
}

/// Removes only legacy `AnyvertConvert` HKCU registry entries without disturbing the canonical verb.
pub fn clean_legacy_context_menu_hkcu() -> std::io::Result<()> {
    #[cfg(windows)]
    {
        reg::delete_tree(
            windows_sys::Win32::System::Registry::HKEY_CURRENT_USER,
            LEGACY_CONTEXT_MENU_VERB_KEY,
        )?;
        reg::notify_shell_assoc_changed();
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}

/// Removes Explorer context menu entries (HKCU + SendTo immediately with zero PowerShell,
/// plus silent self-elevated HKLM removal only if a legacy/system-wide HKLM verb exists).
pub fn remove_context_menu_entries() -> std::io::Result<()> {
    #[cfg(windows)]
    {
        remove_sendto_shortcuts(None);
        reg::remove_hkcu()?;
        if reg::has_hklm_verb()
            && let Ok(current) = std::env::current_exe()
        {
            let _ = reg::shell_execute_runas_hidden(&current, "--elevated-unregister-menu");
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}

/// Removes per-user Explorer context menu / SendTo entries only if they point to `exe_path`.
/// Used when removing a Portable copy so an Installed edition's entries remain untouched.
pub fn remove_context_menu_if_owned_by(exe_path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        remove_sendto_shortcuts(Some(exe_path));
        reg::remove_hkcu_if_owned_by(exe_path)
    }
    #[cfg(not(windows))]
    {
        let _ = exe_path;
        Ok(())
    }
}

/// Triggers version-aware removal/uninstallation of AnyVerto after the app exits.
///
/// - For **Installed** builds: launches Inno Setup's `unins000.exe` (or legacy `uninstall.ps1`).
/// - For **Portable** builds: removes only Explorer entries pointing to this copy, deletes
///   `portable.flag` and schedules deletion of this executable only — preserving the Installed
///   edition's data (`%LOCALAPPDATA%\Anyvert\`), shared CLI (`bin\anyverto-cli.exe`), and any
///   unrelated files in the folder.
pub fn launch_uninstall(
    kind: InstallKind,
    exe_path: &Path,
    _data_dir: &Path,
) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        match kind {
            InstallKind::Installed => {
                if let Some(dir) = exe_path.parent() {
                    let inno = dir.join("unins000.exe");
                    if inno.exists() {
                        Command::new(inno).spawn()?;
                        return Ok(());
                    }
                    let ps_uninst = dir.join("uninstall.ps1");
                    if ps_uninst.exists() {
                        let script = format!(
                            "& '{}'",
                            ps_single_quote_escape(&ps_uninst.to_string_lossy())
                        );
                        hidden_command("powershell.exe")
                            .args([
                                "-NoProfile",
                                "-NonInteractive",
                                "-WindowStyle",
                                "Hidden",
                                "-EncodedCommand",
                                &ps_encoded_command(&script),
                            ])
                            .spawn()?;
                        return Ok(());
                    }
                }
                return Err(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    "No valid uninstaller executable was found for this installation.",
                ));
            }
            InstallKind::Development | InstallKind::Custom => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::Unsupported,
                    "Uninstall is only available for installed builds.",
                ));
            }
            InstallKind::Portable => {}
        }

        // Portable removal: only clean up entries owned by this portable executable and the exe/flag itself.
        let _ = remove_context_menu_if_owned_by(exe_path);
        if let Some(dir) = exe_path.parent() {
            let modern = detect_modern_menu_status(exe_path);
            if modern
                .registered_location
                .as_deref()
                .is_some_and(|loc| paths_match_windows(loc, dir))
            {
                let _ = remove_modern_context_menu();
            }
        }
        let exe_esc = ps_single_quote_escape(&exe_path.to_string_lossy());
        let flag_esc = exe_path
            .parent()
            .map(|d| ps_single_quote_escape(&d.join("portable.flag").to_string_lossy()))
            .unwrap_or_default();
        let flag_rm = if flag_esc.is_empty() {
            String::new()
        } else {
            format!(
                "if (Test-Path -LiteralPath '{flag_esc}') {{ Remove-Item -LiteralPath '{flag_esc}' -Force -ErrorAction SilentlyContinue }}; "
            )
        };
        let script = format!(
            "Start-Sleep -Seconds 2; {flag_rm}\
             if (Test-Path -LiteralPath '{exe_esc}') {{ Remove-Item -LiteralPath '{exe_esc}' -Force -ErrorAction SilentlyContinue }}"
        );
        hidden_command("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-EncodedCommand",
                &ps_encoded_command(&script),
            ])
            .spawn()?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (kind, exe_path, _data_dir);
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

/// Queries the installed CLI's version string via `--version` without showing a console window.
/// Returns `None` for legacy or corrupted CLI binaries that do not support `--version`.
pub fn detect_cli_version(cli_path: &Path) -> Option<String> {
    if !cli_path.exists() {
        return None;
    }
    let out = hidden_command(cli_path).arg("--version").output().ok()?;
    if !out.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&out.stdout);
    let line = stdout.lines().next()?.trim();
    let ver = line
        .strip_prefix("anyverto-cli ")
        .or_else(|| line.strip_prefix("anyvert-cli "))
        .unwrap_or(line)
        .trim_start_matches('v')
        .trim();
    (!ver.is_empty()).then(|| ver.to_string())
}

/// Compares the installed CLI version against the expected GUI version.
pub fn check_cli_version(cli_path: &Path, expected_version: &str) -> CliVersionStatus {
    let expected = expected_version.trim().trim_start_matches('v');
    match detect_cli_version(cli_path) {
        Some(installed) if installed == expected => CliVersionStatus::Matches(installed),
        Some(installed) => CliVersionStatus::Mismatch {
            installed,
            expected: expected.to_string(),
        },
        None => CliVersionStatus::Unknown,
    }
}

/// RAII cleanup guard ensuring interrupted downloads never leave stale `.part` files behind.
struct TempDownloadGuard(Vec<PathBuf>);
impl Drop for TempDownloadGuard {
    fn drop(&mut self) {
        for p in &self.0 {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// Downloads the optional `AnyVerto-CLI-v{version}-win64.exe` from GitHub Releases into
/// `%LOCALAPPDATA%\Anyvert\bin\anyverto-cli.exe` (no Admin required), verifies both its
/// SHA-256 digest against `SHA256SUMS.txt` (via native Windows `BCrypt`) and its PE header,
/// replaces any existing copy atomically without corrupting it on error, verifies `--version`,
/// and optionally adds its folder to the user's `PATH`.
pub fn download_cli_from_github(version: &str, add_to_path: bool) -> std::io::Result<PathBuf> {
    #[cfg(windows)]
    {
        let version = version.trim().trim_start_matches('v');
        let bin_dir = managed_cli_dir();
        std::fs::create_dir_all(&bin_dir)?;
        let final_path = bin_dir.join("anyverto-cli.exe");
        let part_path = bin_dir.join("anyverto-cli.exe.part");
        let sums_path = bin_dir.join("SHA256SUMS.txt.part");
        let _cleanup = TempDownloadGuard(vec![part_path.clone(), sums_path.clone()]);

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
             $ProgressPreference = 'SilentlyContinue'; \
             [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             Invoke-WebRequest -UseBasicParsing -Uri '{url_sums}' -OutFile '{sums_esc}'; \
             Invoke-WebRequest -UseBasicParsing -Uri '{url_exact}' -OutFile '{part_esc}'"
        );
        let output = run_hidden_powershell(&script)?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let detail = stderr
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with("#<"))
                .take(2)
                .collect::<Vec<_>>()
                .join(" ");
            return Err(std::io::Error::other(if detail.is_empty() {
                format!(
                    "Download failed (exit code {:?}). Check your internet connection or release v{version}.",
                    output.status.code()
                )
            } else {
                format!("Download failed for v{version}: {detail}")
            }));
        }

        let sums_text = std::fs::read_to_string(&sums_path).unwrap_or_default();
        let Some(expected_hash) = parse_sha256_sums(&sums_text, &[&asset_name]) else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("SHA256SUMS.txt did not contain a valid checksum for {asset_name}."),
            ));
        };

        // Bounded PE header check (never loads the entire binary into RAM).
        validate_pe_header(&part_path)?;

        // Native Windows BCrypt streaming SHA-256 verification (zero extra PowerShell process).
        let actual_hash = sha256_file_hex(&part_path)?;
        verify_sha256_match(&expected_hash, &actual_hash)?;

        // Atomic backup-swap so a failed replacement never corrupts a working CLI.
        atomic_replace_file(&part_path, &final_path)?;

        // Remove legacy filename in managed dir if upgrading from AnyVert.
        let legacy = bin_dir.join("anyvert-cli.exe");
        if legacy.exists() {
            let _ = std::fs::remove_file(legacy);
        }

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

/// Removes an installed `anyverto-cli.exe` (or legacy `anyvert-cli.exe`) and cleans its directory
/// out of user `PATH` when no AnyVerto CLI binary remains in that directory.
pub fn remove_installed_cli(cli_path: &Path) -> std::io::Result<()> {
    if cli_path.exists() {
        std::fs::remove_file(cli_path)?;
    }
    if let Some(dir) = cli_path.parent() {
        let managed = managed_cli_dir();
        let still_has_cli =
            dir.join("anyverto-cli.exe").exists() || dir.join("anyvert-cli.exe").exists();
        if !still_has_cli && paths_match_windows(dir, &managed) {
            let _ = set_dir_in_user_path(dir, false);
        }
    }
    Ok(())
}

/// Checks whether `dir` is currently present in the user's persistent `PATH` environment variable
/// using native Win32 Registry APIs (zero PowerShell, zero console flash).
pub fn is_dir_in_user_path(dir: &Path) -> bool {
    #[cfg(windows)]
    {
        let dir_norm = dir
            .to_string_lossy()
            .trim_end_matches('\\')
            .to_ascii_lowercase();
        let Some((current, _)) = reg::read_user_path() else {
            return false;
        };
        current
            .split(';')
            .any(|entry| entry.trim().trim_end_matches('\\').to_ascii_lowercase() == dir_norm)
    }
    #[cfg(not(windows))]
    {
        let _ = dir;
        false
    }
}

/// Adds or removes `dir` from the current user's persistent `PATH` using native Win32 Registry
/// APIs (no Admin, no PowerShell, preserves `REG_EXPAND_SZ`, broadcasts `WM_SETTINGCHANGE`).
pub fn set_dir_in_user_path(dir: &Path, add: bool) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let target_clean = dir.to_string_lossy().trim_end_matches('\\').to_string();
        let target_lower = target_clean.to_ascii_lowercase();
        let (existing, val_type) = reg::read_user_path().unwrap_or_else(|| {
            (
                String::new(),
                windows_sys::Win32::System::Registry::REG_EXPAND_SZ,
            )
        });
        let mut parts: Vec<String> = existing
            .split(';')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();

        if add {
            if parts
                .iter()
                .any(|p| p.trim_end_matches('\\').to_ascii_lowercase() == target_lower)
            {
                return Ok(());
            }
            parts.push(target_clean);
        } else {
            let before = parts.len();
            parts.retain(|p| p.trim_end_matches('\\').to_ascii_lowercase() != target_lower);
            if parts.len() == before {
                return Ok(());
            }
        }
        reg::write_user_path(&parts.join(";"), val_type)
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
        Command::new("explorer.exe")
            .arg(format!("/select,{}", path.display()))
            .spawn()?;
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
        Command::new("explorer.exe").arg(dir).spawn()?;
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
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;
    use windows_sys::Win32::Foundation::{
        CloseHandle, ERROR_ALREADY_EXISTS, ERROR_PIPE_BUSY, GENERIC_WRITE, GetLastError,
        INVALID_HANDLE_VALUE, LocalFree,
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
        PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT, WaitNamedPipeW,
    };
    use windows_sys::Win32::System::Threading::{
        CreateMutexW, GetCurrentProcess, OpenProcessToken,
    };

    const ERROR_PIPE_CONNECTED: u32 = 535;
    const PIPE_REJECT_REMOTE_CLIENTS: u32 = 0x0000_0008;
    const SDDL_REVISION_1: u32 = 1;
    const MAX_PAYLOAD_BYTES: usize = 4 * 1024 * 1024; // 4 MiB for very large multi-file selections

    pub(super) struct OwnedSecurityDescriptor(pub(super) PSECURITY_DESCRIPTOR);

    impl Drop for OwnedSecurityDescriptor {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { LocalFree(self.0) };
            }
        }
    }

    fn current_user_sid_string() -> Option<String> {
        let mut token = ptr::null_mut();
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

    pub(super) fn build_current_user_sd() -> Option<OwnedSecurityDescriptor> {
        let sid = current_user_sid_string()?;
        let sddl = format!("D:P(A;;GA;;;{sid})(A;;GA;;;SY)(A;;GA;;;BA)");
        let sddl_wide: Vec<u16> = OsStr::new(&sddl)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let mut sd: PSECURITY_DESCRIPTOR = ptr::null_mut();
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

    fn current_instance_key() -> String {
        let user = std::env::var("USERNAME").unwrap_or_else(|_| "default".to_string());
        let safe_user: String = user
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        let exe_hash = std::env::current_exe()
            .map(|p| ipc_identity_for_exe(&p))
            .unwrap_or_else(|_| "default".to_string());
        format!("{safe_user}.{exe_hash}")
    }

    pub(super) fn pipe_name_wide_for(key: &str) -> Vec<u16> {
        let name = format!(r"\\.\pipe\AnyVerto.IPC.{key}");
        OsStr::new(&name)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    pub struct SingleInstanceGuard(windows_sys::Win32::Foundation::HANDLE);

    impl Drop for SingleInstanceGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { CloseHandle(self.0) };
            }
        }
    }

    /// Acquires a per-user, per-executable named mutex. Returns `Some(guard)` if this is the
    /// primary instance, or `None` if another instance of the same executable is already running.
    pub fn try_acquire_single_instance() -> Option<SingleInstanceGuard> {
        let name = format!(r"Local\AnyVerto.SingleInstance.{}", current_instance_key());
        let wide: Vec<u16> = OsStr::new(&name)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let handle = unsafe { CreateMutexW(ptr::null(), 0, wide.as_ptr()) };
        if handle.is_null() {
            return Some(SingleInstanceGuard(ptr::null_mut()));
        }
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe { CloseHandle(handle) };
            return None;
        }
        Some(SingleInstanceGuard(handle))
    }

    pub(super) fn try_forward_to_pipe(pipe: &[u16], paths: &[PathBuf]) -> bool {
        if paths.is_empty() {
            return false;
        }
        let payload = paths
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("\n");
        let bytes = payload.as_bytes();
        if bytes.len() > MAX_PAYLOAD_BYTES {
            return false;
        }

        let mut handle = INVALID_HANDLE_VALUE;
        for _ in 0..5 {
            handle = unsafe {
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
            if handle != INVALID_HANDLE_VALUE {
                break;
            }
            if unsafe { GetLastError() } == ERROR_PIPE_BUSY {
                unsafe {
                    WaitNamedPipeW(pipe.as_ptr(), 500);
                }
                continue;
            }
            return false;
        }
        if handle == INVALID_HANDLE_VALUE {
            return false;
        }

        let mut total_written = 0usize;
        while total_written < bytes.len() {
            let chunk_len = (bytes.len() - total_written).min(64 * 1024) as u32;
            let mut written: u32 = 0;
            let ok = unsafe {
                WriteFile(
                    handle,
                    bytes[total_written..].as_ptr(),
                    chunk_len,
                    &mut written,
                    ptr::null_mut(),
                )
            };
            if ok == 0 || written == 0 {
                unsafe { CloseHandle(handle) };
                return false;
            }
            total_written += written as usize;
        }
        unsafe { CloseHandle(handle) };
        true
    }

    /// Attempts to forward newline-delimited file paths to an already-running instance.
    pub fn try_forward_to_running_instance(paths: &[PathBuf]) -> bool {
        let pipe = pipe_name_wide_for(&current_instance_key());
        try_forward_to_pipe(&pipe, paths)
    }

    /// Retries forwarding file paths for up to `max_wait` so cold-start multi-file Explorer
    /// launches never drop files while the primary instance finishes binding its IPC pipe.
    pub fn try_forward_to_running_instance_with_retry(
        paths: &[PathBuf],
        max_wait: Duration,
    ) -> bool {
        let pipe = pipe_name_wide_for(&current_instance_key());
        let deadline = std::time::Instant::now() + max_wait;
        loop {
            if try_forward_to_pipe(&pipe, paths) {
                return true;
            }
            if std::time::Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(Duration::from_millis(40));
        }
    }

    pub(super) fn start_ipc_server_on_pipe(pipe: Vec<u16>, tx: Sender<Vec<PathBuf>>) {
        std::thread::Builder::new()
            .name("anyverto-ipc".to_string())
            .spawn(move || {
                let sd = build_current_user_sd();
                let sa = sd.as_ref().map(|owned| SECURITY_ATTRIBUTES {
                    nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                    lpSecurityDescriptor: owned.0,
                    bInheritHandle: 0,
                });
                let sa_ptr = sa.as_ref().map_or(ptr::null(), |s| s as *const _);
                loop {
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

                    let connected = unsafe { ConnectNamedPipe(handle, ptr::null_mut()) };
                    let last_err =
                        std::io::Error::last_os_error().raw_os_error().unwrap_or(0) as u32;
                    if connected != 0 || last_err == ERROR_PIPE_CONNECTED {
                        let mut data = Vec::new();
                        let mut buf = [0u8; 8192];
                        while data.len() < MAX_PAYLOAD_BYTES {
                            let mut read: u32 = 0;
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

                    unsafe {
                        DisconnectNamedPipe(handle);
                        CloseHandle(handle);
                    }
                }
            })
            .ok();
    }

    /// Starts a background listener accepting forwarded file lists from secondary launches.
    pub fn start_ipc_server(tx: Sender<Vec<PathBuf>>) {
        let pipe = pipe_name_wide_for(&current_instance_key());
        start_ipc_server_on_pipe(pipe, tx);
    }
}

#[cfg(windows)]
pub use ipc::{
    SingleInstanceGuard, start_ipc_server, try_acquire_single_instance,
    try_forward_to_running_instance, try_forward_to_running_instance_with_retry,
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
pub fn try_forward_to_running_instance_with_retry(_paths: &[PathBuf], _max_wait: Duration) -> bool {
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
            "\u{feff}{valid_hash}  AnyVerto-CLI-v1.1.2-win64.exe\n\
             deadbeef  other.zip\n"
        );
        let parsed = parse_sha256_sums(&sums, &["AnyVerto-CLI-v1.1.2-win64.exe"]).unwrap();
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
    fn extracts_exe_path_from_shell_command_strings() {
        assert_eq!(
            extract_exe_from_command(r#""C:\Program Files\AnyVerto\anyverto-ui.exe" "%1""#),
            Some(PathBuf::from(r"C:\Program Files\AnyVerto\anyverto-ui.exe"))
        );
        assert_eq!(
            extract_exe_from_command(r#""C:\Users\日本語 User\AnyVerto App\anyverto-ui.exe" "%1""#),
            Some(PathBuf::from(
                r"C:\Users\日本語 User\AnyVerto App\anyverto-ui.exe"
            ))
        );
        assert_eq!(
            extract_exe_from_command(r"C:\Tools\anyverto-ui.exe %1"),
            Some(PathBuf::from(r"C:\Tools\anyverto-ui.exe"))
        );
        assert_eq!(extract_exe_from_command("   "), None);
    }

    #[test]
    fn ipc_identity_distinguishes_portable_and_installed_paths() {
        let a = ipc_identity_for_exe(Path::new(
            r"C:\Users\Me\AppData\Local\Programs\AnyVerto\anyverto-ui.exe",
        ));
        let b = ipc_identity_for_exe(Path::new(r"D:\Portable\AnyVerto\anyverto-ui.exe"));
        let a_upper = ipc_identity_for_exe(Path::new(
            r"c:\users\me\appdata\local\programs\anyverto\ANYVERTO-UI.EXE",
        ));
        assert_ne!(a, b);
        assert_eq!(a, a_upper);
    }

    #[test]
    fn rejects_invalid_or_tiny_pe_headers() {
        let dir = tempfile::tempdir().unwrap();
        let tmp = dir.path().join("anyvert-pe-test.bin");
        std::fs::write(&tmp, b"not an exe").unwrap();
        assert!(validate_pe_header(&tmp).is_err());
        let mut fake = vec![0u8; 2048];
        fake[0] = b'X';
        fake[1] = b'Y';
        std::fs::write(&tmp, &fake).unwrap();
        assert!(validate_pe_header(&tmp).is_err());
        fake[0] = b'M';
        fake[1] = b'Z';
        std::fs::write(&tmp, &fake).unwrap();
        assert!(validate_pe_header(&tmp).is_ok());
    }

    #[test]
    fn atomic_replace_preserves_existing_file_and_cleans_backup() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("anyverto-cli.exe");
        let part = dir.path().join("anyverto-cli.exe.part");
        std::fs::write(&dest, b"old-working-cli").unwrap();
        std::fs::write(&part, b"new-verified-cli").unwrap();
        atomic_replace_file(&part, &dest).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), b"new-verified-cli");
        assert!(!part.exists());
        assert!(!dir.path().join("anyverto-cli.exe.bak").exists());
    }

    #[cfg(windows)]
    #[test]
    fn native_bcrypt_sha256_matches_known_digest() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("hello.bin");
        std::fs::write(&p, b"abc").unwrap();
        assert_eq!(
            sha256_file_hex(&p).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[cfg(windows)]
    #[test]
    fn enforces_single_instance_mutex_and_multifile_unicode_ipc() {
        assert!(ipc::build_current_user_sd().is_some());

        let first = try_acquire_single_instance();
        assert!(first.is_some());
        assert!(try_acquire_single_instance().is_none());
        drop(first);
        let reacquired = try_acquire_single_instance();
        assert!(reacquired.is_some());

        // Verify multi-file, spaces, Unicode, and concurrent cold-start forwarding.
        let (tx, rx) = std::sync::mpsc::channel();
        let pipe = ipc::pipe_name_wide_for("test-multifile-coexist");
        ipc::start_ipc_server_on_pipe(pipe.clone(), tx);

        let files = vec![
            PathBuf::from(r"C:\Temp Folder\alpha photo.png"),
            PathBuf::from(r"D:\Music Collection\日本語トラック.wav"),
            PathBuf::from(r"E:\Docs\café résumé.pdf"),
            PathBuf::from(r"C:\Data\report (2026).csv"),
            PathBuf::from(r"C:\Archive\bundle v1.zip"),
        ];

        // Spawn 5 concurrent senders (simulating Explorer MultiSelectModel=Player cold start).
        let mut handles = Vec::new();
        for f in files.clone() {
            let pipe_c = pipe.clone();
            handles.push(std::thread::spawn(move || {
                let deadline = std::time::Instant::now() + Duration::from_secs(3);
                while std::time::Instant::now() < deadline {
                    if ipc::try_forward_to_pipe(&pipe_c, std::slice::from_ref(&f)) {
                        return true;
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
                false
            }));
        }
        for h in handles {
            assert!(
                h.join().unwrap(),
                "concurrent sender failed to deliver path"
            );
        }

        let mut received = Vec::new();
        for _ in 0..files.len() {
            let batch = rx
                .recv_timeout(Duration::from_secs(2))
                .expect("IPC server missed a forwarded file");
            received.extend(batch);
        }
        for expected in &files {
            assert!(
                received.contains(expected),
                "missing forwarded file: {}",
                expected.display()
            );
        }

        // Also test a large 50-file single-batch selection (SendTo mode).
        let large_batch: Vec<PathBuf> = (0..50)
            .map(|i| PathBuf::from(format!(r"C:\Large Selection\file_{i:03} 日本語.png")))
            .collect();
        assert!(ipc::try_forward_to_pipe(&pipe, &large_batch));
        let large_rx = rx
            .recv_timeout(Duration::from_secs(2))
            .expect("IPC server missed large batch");
        assert_eq!(large_rx, large_batch);
    }

    #[test]
    fn detects_install_kind_from_marker_files() {
        // Without markers or registry records, arbitrary paths are honestly classified as Custom (not Installed).
        assert_eq!(
            detect_install_kind(Path::new(r"C:\Program Files\AnyVert\anyverto-ui.exe")),
            InstallKind::Custom
        );
        assert_eq!(
            detect_install_kind(Path::new(
                r"C:\Users\Me\AppData\Local\Programs\AnyVerto\anyverto-ui.exe"
            )),
            InstallKind::Custom
        );
        // Cargo target build dirs are detected as Development.
        assert_eq!(
            detect_install_kind(Path::new(
                r"C:\Projects\AnyVert\target\release\anyverto-ui.exe"
            )),
            InstallKind::Development
        );
        assert_eq!(
            detect_install_kind(Path::new(
                r"C:\Projects\AnyVert\target\debug\anyverto-ui.exe"
            )),
            InstallKind::Development
        );
        // Matching official installer record yields Installed with has_uninstall_record = true.
        let info = classify_install_info(
            Path::new(r"C:\Users\Me\AppData\Local\Programs\AnyVerto\anyverto-ui.exe"),
            Some(Path::new(r"C:\Users\Me\AppData\Local\Programs\AnyVerto")),
            Some("1.1.2".to_string()),
            None,
            None,
        );
        assert_eq!(info.kind, InstallKind::Installed);
        assert!(info.has_uninstall_record);
        assert_eq!(info.recorded_version.as_deref(), Some("1.1.2"));
    }

    #[test]
    fn classifies_all_explorer_and_cli_dynamic_states() {
        let cur = PathBuf::from(r"C:\Apps\AnyVerto\anyverto-ui.exe");
        let other = PathBuf::from(r"D:\Other\AnyVerto\anyverto-ui.exe");

        // 1. Not registered
        let snap = classify_explorer_status(None, None, None, None, None, None, false, true);
        assert_eq!(snap.state, ExplorerIntegrationState::NotRegistered);

        // 2. Enabled per-user with legacy duplicate
        let snap = classify_explorer_status(
            Some(ExplorerVerbRecord {
                scope: ContextMenuScope::PerUser,
                key_path: CONTEXT_MENU_VERB_KEY.to_string(),
                is_legacy_key: false,
                target_exe: Some(cur.clone()),
                target_exists: true,
                matches_current_exe: true,
            }),
            Some(ExplorerVerbRecord {
                scope: ContextMenuScope::PerUser,
                key_path: LEGACY_CONTEXT_MENU_VERB_KEY.to_string(),
                is_legacy_key: true,
                target_exe: Some(other.clone()),
                target_exists: false,
                matches_current_exe: false,
            }),
            None,
            None,
            None,
            None,
            false,
            true,
        );
        assert_eq!(
            snap.state,
            ExplorerIntegrationState::EnabledPerUser {
                target: cur.clone(),
                has_legacy_duplicate: true,
            }
        );

        // 3. Enabled system-wide
        let snap = classify_explorer_status(
            None,
            None,
            Some(ExplorerVerbRecord {
                scope: ContextMenuScope::SystemWide,
                key_path: CONTEXT_MENU_VERB_KEY.to_string(),
                is_legacy_key: false,
                target_exe: Some(cur.clone()),
                target_exists: true,
                matches_current_exe: true,
            }),
            None,
            None,
            None,
            false,
            true,
        );
        assert_eq!(
            snap.state,
            ExplorerIntegrationState::EnabledSystemWide {
                target: cur.clone(),
                has_legacy_duplicate: false,
            }
        );

        // 4. Broken registration
        let broken_rec = ExplorerVerbRecord {
            scope: ContextMenuScope::PerUser,
            key_path: CONTEXT_MENU_VERB_KEY.to_string(),
            is_legacy_key: false,
            target_exe: Some(other.clone()),
            target_exists: false,
            matches_current_exe: false,
        };
        let snap = classify_explorer_status(
            Some(broken_rec.clone()),
            None,
            None,
            None,
            None,
            None,
            false,
            true,
        );
        assert_eq!(
            snap.state,
            ExplorerIntegrationState::Broken { record: broken_rec }
        );

        // 5. Conflict with another valid installation
        let conflict_rec = ExplorerVerbRecord {
            scope: ContextMenuScope::PerUser,
            key_path: CONTEXT_MENU_VERB_KEY.to_string(),
            is_legacy_key: false,
            target_exe: Some(other),
            target_exists: true,
            matches_current_exe: false,
        };
        let snap = classify_explorer_status(
            Some(conflict_rec.clone()),
            None,
            None,
            None,
            None,
            None,
            false,
            true,
        );
        assert_eq!(
            snap.state,
            ExplorerIntegrationState::ConflictOtherInstall {
                record: conflict_rec
            }
        );

        // CLI states
        let managed_dir = PathBuf::from(r"C:\Users\Me\AppData\Local\Anyvert\bin");
        let managed_cli = managed_dir.join("anyverto-cli.exe");
        let ext_cli = PathBuf::from(r"D:\Tools\anyverto-cli.exe");

        // Absent
        assert_eq!(
            classify_cli_status(
                managed_dir.clone(),
                None,
                None,
                None,
                |_| false,
                "1.1.2",
                |_| Err("missing".into()),
            )
            .state,
            CliState::NotInstalled
        );
        // Installed not in PATH
        assert_eq!(
            classify_cli_status(
                managed_dir.clone(),
                Some(managed_cli.clone()),
                None,
                None,
                |_| false,
                "1.1.2",
                |_| Ok("1.1.2".into()),
            )
            .state,
            CliState::InstalledNotInPath {
                path: managed_cli.clone(),
                version: "1.1.2".into(),
            }
        );
        // Installed in PATH
        assert_eq!(
            classify_cli_status(
                managed_dir.clone(),
                Some(managed_cli.clone()),
                None,
                Some(managed_cli.clone()),
                |_| true,
                "1.1.2",
                |_| Ok("1.1.2".into()),
            )
            .state,
            CliState::InstalledInPath {
                path: managed_cli.clone(),
                version: "1.1.2".into(),
            }
        );
        // Outdated
        assert_eq!(
            classify_cli_status(
                managed_dir.clone(),
                Some(managed_cli.clone()),
                None,
                Some(managed_cli.clone()),
                |_| true,
                "1.1.2",
                |_| Ok("1.1.1".into()),
            )
            .state,
            CliState::Outdated {
                path: managed_cli.clone(),
                installed_version: "1.1.1".into(),
                expected_version: "1.1.2".into(),
                in_path: true,
            }
        );
        // Corrupted
        assert!(matches!(
            classify_cli_status(
                managed_dir.clone(),
                Some(managed_cli),
                None,
                None,
                |_| false,
                "1.1.2",
                |_| Err("invalid PE header".into()),
            )
            .state,
            CliState::Corrupted { .. }
        ));
        // External location
        assert_eq!(
            classify_cli_status(
                managed_dir,
                None,
                Some(ext_cli.clone()),
                Some(ext_cli.clone()),
                |_| true,
                "1.1.2",
                |_| Ok("1.1.2".into()),
            )
            .state,
            CliState::ExternalLocation {
                path: ext_cli,
                version: Some("1.1.2".into()),
                in_path: true,
                version_matches: true,
            }
        );
    }
}
