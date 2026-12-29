use std::fs;
use std::process::Command;

fn cli_exe() -> &'static str {
    env!("CARGO_BIN_EXE_anyvert-cli")
}

#[test]
fn cli_engines_and_matrix_json_succeed() {
    let engines_out = Command::new(cli_exe()).arg("engines").output().unwrap();
    assert!(engines_out.status.success());
    let stdout = String::from_utf8_lossy(&engines_out.stdout);
    assert!(stdout.contains("rust-image"));
    assert!(stdout.contains("rust-archive"));

    let matrix_out = Command::new(cli_exe())
        .args(["matrix", "--json"])
        .output()
        .unwrap();
    assert!(matrix_out.status.success());
    let val: serde_json::Value = serde_json::from_slice(&matrix_out.stdout).unwrap();
    assert!(val.is_object() || val.is_array());
}

#[test]
fn cli_convert_archive_and_chunk_workflows_end_to_end() {
    let dir = tempfile::tempdir().unwrap();
    let csv = dir.path().join("records.csv");
    fs::write(&csv, "id,name\n1,Alice\n2,Bob\n").unwrap();

    let out_dir = dir.path().join("out");
    let conv = Command::new(cli_exe())
        .args([
            "convert",
            "--to",
            "tsv",
            "--out-dir",
            out_dir.to_str().unwrap(),
            csv.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        conv.status.success(),
        "convert failed: {}",
        String::from_utf8_lossy(&conv.stderr)
    );
    let tsv = out_dir.join("records.tsv");
    assert!(tsv.exists());
    let tsv_txt = fs::read_to_string(&tsv).unwrap();
    assert!(tsv_txt.contains("1\tAlice"));

    // Skip-existing respects existing output without overwriting
    fs::write(&tsv, "PRESERVED").unwrap();
    let skip_conv = Command::new(cli_exe())
        .args([
            "convert",
            "--to",
            "tsv",
            "--skip-existing",
            "--out-dir",
            out_dir.to_str().unwrap(),
            csv.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(skip_conv.status.success());
    assert_eq!(fs::read_to_string(&tsv).unwrap(), "PRESERVED");

    // Archive create -> list -> verify -> extract
    let zip_path = dir.path().join("bundle.zip");
    let arc_create = Command::new(cli_exe())
        .args([
            "archive-create",
            "--out",
            zip_path.to_str().unwrap(),
            csv.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(arc_create.status.success());
    assert!(
        Command::new(cli_exe())
            .args(["archive-list", zip_path.to_str().unwrap()])
            .status()
            .unwrap()
            .success()
    );
    assert!(
        Command::new(cli_exe())
            .args(["archive-verify", zip_path.to_str().unwrap()])
            .status()
            .unwrap()
            .success()
    );
    let arc_extract_dir = dir.path().join("extracted");
    assert!(
        Command::new(cli_exe())
            .args([
                "archive-extract",
                "--out-dir",
                arc_extract_dir.to_str().unwrap(),
                zip_path.to_str().unwrap(),
            ])
            .status()
            .unwrap()
            .success()
    );
    assert!(arc_extract_dir.join("records.csv").exists());

    // Chunk split & rejoin roundtrip
    let bin = dir.path().join("blob.bin");
    let payload: Vec<u8> = (0..10_000u32).map(|i| (i % 251) as u8).collect();
    fs::write(&bin, &payload).unwrap();
    let parts_dir = dir.path().join("parts");
    assert!(
        Command::new(cli_exe())
            .args([
                "chunk-split",
                "--size-mb",
                "1",
                "--out-dir",
                parts_dir.to_str().unwrap(),
                bin.to_str().unwrap(),
            ])
            .status()
            .unwrap()
            .success()
    );
    let part1 = parts_dir.join("blob.bin.part001");
    assert!(part1.exists());
    let joined = dir.path().join("rejoined.bin");
    assert!(
        Command::new(cli_exe())
            .args([
                "chunk-join",
                "--out",
                joined.to_str().unwrap(),
                part1.to_str().unwrap(),
            ])
            .status()
            .unwrap()
            .success()
    );
    assert_eq!(fs::read(&joined).unwrap(), payload);
}

#[test]
fn cli_inspect_and_error_exit_codes() {
    let dir = tempfile::tempdir().unwrap();
    let json = dir.path().join("sample.json");
    fs::write(&json, r#"{"hello":"world"}"#).unwrap();

    let inspect_out = Command::new(cli_exe())
        .args(["inspect", json.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(inspect_out.status.success());

    let bad_cmd = Command::new(cli_exe())
        .arg("not-a-real-subcommand")
        .output()
        .unwrap();
    assert!(!bad_cmd.status.success());

    let missing_file = dir.path().join("does_not_exist.png");
    let bad_conv = Command::new(cli_exe())
        .args(["convert", "--to", "webp", missing_file.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(!bad_conv.status.success());
}
