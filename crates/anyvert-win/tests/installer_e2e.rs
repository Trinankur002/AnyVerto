use anyvert_win::{
    InstallKind, detect_install_kind, ps_encoded_command, validate_pe_header, verify_sha256_match,
};
use std::fs;
use std::path::Path;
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
fn q7_verifies_portable_vs_installed_coexistence_and_installer_pe_sha256_guards() {
    let dir = tempfile::tempdir().unwrap();
    let portable_dir = dir.path().join("Portable");
    let installed_dir = dir.path().join("Programs").join("AnyVert");
    fs::create_dir_all(&portable_dir).unwrap();
    fs::create_dir_all(&installed_dir).unwrap();

    // Portable vs Installed coexistence must classify independently by marker files
    fs::write(portable_dir.join("portable.flag"), "portable=true\n").unwrap();
    fs::write(installed_dir.join("uninstall.ps1"), "# uninstall\n").unwrap();
    assert_eq!(
        detect_install_kind(&portable_dir.join("anyvert-ui.exe")),
        InstallKind::Portable
    );
    assert_eq!(
        detect_install_kind(&installed_dir.join("anyvert-ui.exe")),
        InstallKind::Installed
    );

    // Tampered / non-MZ binary must fail PE header validation
    let fake_cli = dir.path().join("bad_cli.exe");
    fs::write(&fake_cli, b"NOT_AN_EXE_PAYLOAD_WITH_HTML_ERROR").unwrap();
    assert!(validate_pe_header(&fake_cli).is_err());

    let valid_pe = dir.path().join("ok_cli.exe");
    let mut pe_bytes = vec![0u8; 2048];
    pe_bytes[0] = b'M';
    pe_bytes[1] = b'Z';
    fs::write(&valid_pe, pe_bytes).unwrap();
    assert!(validate_pe_header(&valid_pe).is_ok());

    // EncodedCommand round-trip must produce clean Base64 without quotes/spaces
    let encoded = ps_encoded_command("Write-Output 'ok'");
    assert!(!encoded.contains('\''));
    assert!(!encoded.contains(' '));
    assert!(verify_sha256_match(&"a".repeat(64), &"A".repeat(64)).is_ok());
    assert!(verify_sha256_match(&"a".repeat(64), &"b".repeat(64)).is_err());
}
