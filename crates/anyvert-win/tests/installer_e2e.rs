use anyvert_win::{
    CREATE_NO_WINDOW, InstallKind, atomic_replace_file, detect_install_kind,
    extract_exe_from_command, hidden_command, ps_encoded_command, validate_pe_header,
    verify_sha256_match,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
fn q7_validates_all_powershell_packaging_and_context_menu_scripts_syntax() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for rel in [
        "scripts/build-portable.ps1",
        "scripts/build-installer.ps1",
        "scripts/install-context-menu.ps1",
        "scripts/uninstall-context-menu.ps1",
    ] {
        let script_path = repo_root.join(rel);
        assert!(
            script_path.exists(),
            "missing script: {}",
            script_path.display()
        );

        let ps_check = format!(
            "$errors = $null; $null = [System.Management.Automation.Language.Parser]::ParseFile('{}', [ref]$null, [ref]$errors); if ($errors.Count -gt 0) {{ $errors | ForEach-Object {{ Write-Error $_.Message }}; exit 1 }}",
            script_path.display().to_string().replace('\'', "''")
        );
        let out = Command::new("powershell.exe")
            .args(["-NoProfile", "-Command", &ps_check])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "PowerShell AST parse failed for {rel}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn q7_validates_inno_setup_script_structure_and_defaults() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let iss_path = repo_root.join("packaging/inno/AnyVerto.iss");
    assert!(iss_path.exists(), "missing Inno Setup script");
    let iss = fs::read_to_string(&iss_path).unwrap();

    for required in [
        "AppId={{6D2F3B91-8A47-4E2D-9C64-1F3B8A0E5D72}",
        "PrivilegesRequired=lowest",
        "OutputBaseFilename=AnyVerto-Setup-v{#AppVersion}-win64",
        "DefaultDirName={localappdata}\\Programs\\AnyVerto",
        "Software\\Classes\\*\\shell\\AnyVertoConvert",
        "\"MultiSelectModel\"; ValueData: \"Player\"",
        "GetSHA256OfFile",
        "CleanupLegacyAnyVert",
        "ChangesEnvironment=yes",
        "AnyVerto-CLI-v",
    ] {
        assert!(
            iss.contains(required),
            "AnyVerto.iss missing required directive: {required}"
        );
    }
}

#[test]
fn q7_verifies_portable_vs_installed_coexistence_and_installer_pe_sha256_guards() {
    let dir = tempfile::tempdir().unwrap();
    let portable_dir = dir.path().join("Portable With Spaces 日本語");
    let installed_inno_dir = dir.path().join("Programs").join("AnyVerto");
    let installed_legacy_dir = dir.path().join("Programs").join("AnyVert");
    fs::create_dir_all(&portable_dir).unwrap();
    fs::create_dir_all(&installed_inno_dir).unwrap();
    fs::create_dir_all(&installed_legacy_dir).unwrap();

    // Portable vs Installed (Inno + legacy) coexistence must classify independently by markers.
    fs::write(portable_dir.join("portable.flag"), "portable=true\n").unwrap();
    fs::write(installed_inno_dir.join("unins000.exe"), b"MZ").unwrap();
    fs::write(installed_legacy_dir.join("uninstall.ps1"), "# uninstall\n").unwrap();
    assert_eq!(
        detect_install_kind(&portable_dir.join("anyverto-ui.exe")),
        InstallKind::Portable
    );
    assert_eq!(
        detect_install_kind(&installed_inno_dir.join("anyverto-ui.exe")),
        InstallKind::Installed
    );
    assert_eq!(
        detect_install_kind(&installed_legacy_dir.join("anyverto-ui.exe")),
        InstallKind::Installed
    );

    // Tampered / non-MZ binary must fail PE header validation.
    let fake_cli = dir.path().join("bad_cli.exe");
    fs::write(&fake_cli, b"NOT_AN_EXE_PAYLOAD_WITH_HTML_ERROR").unwrap();
    assert!(validate_pe_header(&fake_cli).is_err());

    let valid_pe = dir.path().join("ok_cli.exe");
    let mut pe_bytes = vec![0u8; 2048];
    pe_bytes[0] = b'M';
    pe_bytes[1] = b'Z';
    fs::write(&valid_pe, pe_bytes).unwrap();
    assert!(validate_pe_header(&valid_pe).is_ok());

    // Atomic replacement never drops existing file.
    let existing = dir.path().join("anyverto-cli.exe");
    let staged = dir.path().join("anyverto-cli.exe.part");
    fs::write(&existing, b"v1.1.1").unwrap();
    fs::write(&staged, b"v1.1.2").unwrap();
    atomic_replace_file(&staged, &existing).unwrap();
    assert_eq!(fs::read(&existing).unwrap(), b"v1.1.2");

    // Quoted path parsing with spaces and Unicode.
    assert_eq!(
        extract_exe_from_command(r#""C:\Tools 日本語\AnyVerto App\anyverto-ui.exe" "%1""#),
        Some(PathBuf::from(
            r"C:\Tools 日本語\AnyVerto App\anyverto-ui.exe"
        ))
    );

    // Hidden command constant & EncodedCommand round-trip.
    assert_eq!(CREATE_NO_WINDOW, 0x0800_0000);
    let out = hidden_command("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-EncodedCommand",
            &ps_encoded_command("Write-Output 'hidden-ok'"),
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "hidden-ok");

    assert!(verify_sha256_match(&"a".repeat(64), &"A".repeat(64)).is_ok());
    assert!(verify_sha256_match(&"a".repeat(64), &"b".repeat(64)).is_err());
}

#[cfg(windows)]
#[test]
fn q7_verifies_windows_subsystem_and_cli_version_flags_in_source() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let ui_main = fs::read_to_string(repo_root.join("crates/anyvert-ui/src/main.rs")).unwrap();
    assert!(
        ui_main.contains("windows_subsystem = \"windows\""),
        "GUI binary must configure windows_subsystem = \"windows\""
    );
    let cli_main = fs::read_to_string(repo_root.join("crates/anyvert-cli/src/main.rs")).unwrap();
    assert!(
        !cli_main.contains("windows_subsystem = \"windows\""),
        "CLI binary must remain a console subsystem application"
    );
    assert!(
        cli_main.contains("\"--version\""),
        "CLI binary must support --version"
    );
}

#[test]
fn q7_verifies_all_14_dynamic_environment_scenarios() {
    use anyvert_win::{
        CONTEXT_MENU_VERB_KEY, CliState, ContextMenuScope, ExplorerIntegrationState,
        ExplorerVerbRecord, LEGACY_CONTEXT_MENU_VERB_KEY, classify_cli_status,
        classify_explorer_status, classify_install_info, detect_logs_status,
    };

    let dir = tempfile::tempdir().unwrap();
    let portable_dir = dir.path().join("Portable");
    let installed_dir = dir.path().join("Programs").join("AnyVerto");
    let legacy_dir = dir.path().join("Programs").join("AnyVert");
    let dev_dir = dir.path().join("repo").join("target").join("release");
    let custom_dir = dir.path().join("Random");
    let managed_cli_dir = dir.path().join("Anyvert").join("bin");
    let ext_cli_dir = dir.path().join("OtherTools");
    for d in [
        &portable_dir,
        &installed_dir,
        &legacy_dir,
        &dev_dir,
        &custom_dir,
        &managed_cli_dir,
        &ext_cli_dir,
    ] {
        fs::create_dir_all(d).unwrap();
    }

    let portable_exe = portable_dir.join("anyverto-ui.exe");
    let installed_exe = installed_dir.join("anyverto-ui.exe");
    let legacy_exe = legacy_dir.join("anyverto-ui.exe");
    let dev_exe = dev_dir.join("anyverto-ui.exe");
    let custom_exe = custom_dir.join("anyverto-ui.exe");
    fs::write(portable_dir.join("portable.flag"), "portable=true\n").unwrap();
    fs::write(installed_dir.join("unins000.exe"), b"MZ").unwrap();
    fs::write(&installed_exe, b"MZ").unwrap();
    fs::write(&portable_exe, b"MZ").unwrap();

    // Scenario 1: Fresh portable installation
    let s1 = classify_install_info(&portable_exe, None, None, None, None);
    assert_eq!(s1.kind, InstallKind::Portable);
    assert!(!s1.has_uninstall_record);

    // Scenario 2: Fresh installer installation
    let s2 = classify_install_info(
        &installed_exe,
        Some(&installed_dir),
        Some("1.1.2".into()),
        None,
        None,
    );
    assert_eq!(s2.kind, InstallKind::Installed);
    assert!(s2.has_uninstall_record);
    assert!(s2.uninstaller_path.is_some());

    // Scenario 3: Explorer disabled
    assert_eq!(
        classify_explorer_status(None, None, None, None, None, None, false, true).state,
        ExplorerIntegrationState::NotRegistered
    );

    // Scenario 4: Explorer per-user enabled
    let hkcu_ok = ExplorerVerbRecord {
        scope: ContextMenuScope::PerUser,
        key_path: CONTEXT_MENU_VERB_KEY.into(),
        is_legacy_key: false,
        target_exe: Some(installed_exe.clone()),
        target_exists: true,
        matches_current_exe: true,
    };
    assert!(matches!(
        classify_explorer_status(Some(hkcu_ok), None, None, None, None, None, false, true).state,
        ExplorerIntegrationState::EnabledPerUser {
            has_legacy_duplicate: false,
            ..
        }
    ));

    // Scenario 5: Explorer all-users enabled
    let hklm_ok = ExplorerVerbRecord {
        scope: ContextMenuScope::SystemWide,
        key_path: CONTEXT_MENU_VERB_KEY.into(),
        is_legacy_key: false,
        target_exe: Some(installed_exe.clone()),
        target_exists: true,
        matches_current_exe: true,
    };
    assert!(matches!(
        classify_explorer_status(None, None, Some(hklm_ok), None, None, None, false, true).state,
        ExplorerIntegrationState::EnabledSystemWide { .. }
    ));

    // Scenario 6: Broken Explorer registration
    let broken = ExplorerVerbRecord {
        scope: ContextMenuScope::PerUser,
        key_path: CONTEXT_MENU_VERB_KEY.into(),
        is_legacy_key: false,
        target_exe: Some(dir.path().join("moved.exe")),
        target_exists: false,
        matches_current_exe: false,
    };
    assert!(matches!(
        classify_explorer_status(Some(broken), None, None, None, None, None, false, true).state,
        ExplorerIntegrationState::Broken { .. }
    ));

    let managed_cli = managed_cli_dir.join("anyverto-cli.exe");
    // Scenario 7: CLI completely absent
    assert_eq!(
        classify_cli_status(
            managed_cli_dir.clone(),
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

    // Scenario 8: CLI installed not in PATH
    assert!(matches!(
        classify_cli_status(
            managed_cli_dir.clone(),
            Some(managed_cli.clone()),
            None,
            None,
            |_| false,
            "1.1.2",
            |_| Ok("1.1.2".into()),
        )
        .state,
        CliState::InstalledNotInPath { .. }
    ));

    // Scenario 9: CLI installed and in PATH
    assert!(matches!(
        classify_cli_status(
            managed_cli_dir.clone(),
            Some(managed_cli.clone()),
            None,
            Some(managed_cli.clone()),
            |_| true,
            "1.1.2",
            |_| Ok("1.1.2".into()),
        )
        .state,
        CliState::InstalledInPath { .. }
    ));

    // Scenario 10: Outdated CLI
    assert!(matches!(
        classify_cli_status(
            managed_cli_dir.clone(),
            Some(managed_cli.clone()),
            None,
            Some(managed_cli.clone()),
            |_| true,
            "1.1.2",
            |_| Ok("1.1.0".into()),
        )
        .state,
        CliState::Outdated { .. }
    ));

    // Scenario 11: Corrupted CLI executable
    assert!(matches!(
        classify_cli_status(
            managed_cli_dir.clone(),
            Some(managed_cli),
            None,
            None,
            |_| false,
            "1.1.2",
            |_| Err("not a valid Windows executable".into()),
        )
        .state,
        CliState::Corrupted { .. }
    ));

    // Scenario 12: Upgraded from older legacy AnyVert record
    let s12 = classify_install_info(
        &installed_exe,
        Some(&installed_dir),
        Some("1.1.2".into()),
        Some(&legacy_dir),
        Some("1.1.1".into()),
    );
    assert_eq!(s12.kind, InstallKind::Installed);
    assert!(s12.legacy_install_detected);
    let legacy_verb = ExplorerVerbRecord {
        scope: ContextMenuScope::PerUser,
        key_path: LEGACY_CONTEXT_MENU_VERB_KEY.into(),
        is_legacy_key: true,
        target_exe: Some(legacy_exe),
        target_exists: false,
        matches_current_exe: false,
    };
    let hkcu_cur = ExplorerVerbRecord {
        scope: ContextMenuScope::PerUser,
        key_path: CONTEXT_MENU_VERB_KEY.into(),
        is_legacy_key: false,
        target_exe: Some(installed_exe.clone()),
        target_exists: true,
        matches_current_exe: true,
    };
    assert!(matches!(
        classify_explorer_status(
            Some(hkcu_cur),
            Some(legacy_verb),
            None,
            None,
            None,
            None,
            false,
            true
        )
        .state,
        ExplorerIntegrationState::EnabledPerUser {
            has_legacy_duplicate: true,
            ..
        }
    ));

    // Scenario 13: Portable and Installed coexisting (conflict clearly reported for portable copy)
    let conflict = ExplorerVerbRecord {
        scope: ContextMenuScope::PerUser,
        key_path: CONTEXT_MENU_VERB_KEY.into(),
        is_legacy_key: false,
        target_exe: Some(installed_exe),
        target_exists: true,
        matches_current_exe: false,
    };
    assert!(matches!(
        classify_explorer_status(Some(conflict), None, None, None, None, None, false, true).state,
        ExplorerIntegrationState::ConflictOtherInstall { .. }
    ));

    // Scenario 14: Development build & Custom location & Missing/Present logs dir
    assert_eq!(
        classify_install_info(&dev_exe, None, None, None, None).kind,
        InstallKind::Development
    );
    assert_eq!(
        classify_install_info(&custom_exe, None, None, None, None).kind,
        InstallKind::Custom
    );
    let logs_missing = dir.path().join("no_logs_yet");
    assert!(!detect_logs_status(&logs_missing).exists);
    let logs_dir = dir.path().join("logs");
    fs::create_dir_all(&logs_dir).unwrap();
    fs::write(logs_dir.join("anyvert.log"), b"hello").unwrap();
    let ls = detect_logs_status(&logs_dir);
    assert!(ls.exists);
    assert_eq!(ls.file_count, 1);
    assert_eq!(ls.total_bytes, 5);
}

#[test]
fn q7_verifies_modern_windows11_context_menu_state_classification() {
    use anyvert_win::{ModernMenuState, SHELL_EXT_DLL_NAME, classify_modern_menu_status};

    let dir = tempfile::tempdir().unwrap();
    let app_dir = dir.path().join("AnyVerto");
    let other_dir = dir.path().join("OtherAnyVerto");
    fs::create_dir_all(&app_dir).unwrap();
    fs::create_dir_all(&other_dir).unwrap();
    let exe = app_dir.join("anyverto-ui.exe");
    fs::write(&exe, b"MZ").unwrap();
    fs::write(app_dir.join(SHELL_EXT_DLL_NAME), b"MZ").unwrap();
    fs::write(other_dir.join("anyverto-ui.exe"), b"MZ").unwrap();
    fs::write(other_dir.join(SHELL_EXT_DLL_NAME), b"MZ").unwrap();

    // Windows 10 (< 22000)
    assert!(matches!(
        classify_modern_menu_status(&exe, 19045, true, true, true, false, None).state,
        ModernMenuState::UnsupportedOs { build: 19045 }
    ));

    // Windows 11 without Developer Mode or signed MSIX
    assert!(matches!(
        classify_modern_menu_status(&exe, 26300, false, true, true, false, None).state,
        ModernMenuState::RequiresSigningOrDevMode { .. }
    ));

    // Windows 11 with Developer Mode ready to register
    assert!(matches!(
        classify_modern_menu_status(&exe, 26300, true, true, true, false, None).state,
        ModernMenuState::NotRegistered {
            developer_mode: true,
            ..
        }
    ));

    // Active registered sparse package matching current app dir
    assert!(matches!(
        classify_modern_menu_status(
            &exe,
            26300,
            true,
            true,
            true,
            false,
            Some((
                "AnyVerto.Desktop_1.1.2.0_x64__abc".into(),
                "1.1.2.0".into(),
                app_dir.clone()
            ))
        )
        .state,
        ModernMenuState::Enabled { .. }
    ));

    // Registered to a different valid installation
    assert!(matches!(
        classify_modern_menu_status(
            &exe,
            26300,
            true,
            true,
            true,
            false,
            Some((
                "AnyVerto.Desktop_1.1.2.0_x64__abc".into(),
                "1.1.2.0".into(),
                other_dir
            ))
        )
        .state,
        ModernMenuState::ConflictOtherInstall { .. }
    ));

    // Registered to a missing directory (broken)
    assert!(matches!(
        classify_modern_menu_status(
            &exe,
            26300,
            true,
            true,
            true,
            false,
            Some((
                "AnyVerto.Desktop_1.1.2.0_x64__abc".into(),
                "1.1.2.0".into(),
                dir.path().join("Deleted")
            ))
        )
        .state,
        ModernMenuState::Broken { .. }
    ));
}
