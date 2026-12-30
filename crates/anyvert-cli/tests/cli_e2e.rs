use std::fs;
use std::process::Command;

fn cli_exe() -> &'static str {
    env!("CARGO_BIN_EXE_anyverto-cli")
}

#[test]
fn cli_version_flag_matches_workspace_version() {
    for flag in ["--version", "-V", "version"] {
        let out = Command::new(cli_exe()).arg(flag).output().unwrap();
        assert!(out.status.success(), "{flag} failed");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim(),
            format!("anyverto-cli {}", env!("CARGO_PKG_VERSION"))
        );
    }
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

    // Explicit --size splits into multiple exact chunks and rejects unknown flags
    let parts_2k = dir.path().join("parts_2k");
    assert!(
        Command::new(cli_exe())
            .args([
                "chunk-split",
                "--size",
                "4096",
                "--out-dir",
                parts_2k.to_str().unwrap(),
                bin.to_str().unwrap(),
            ])
            .status()
            .unwrap()
            .success()
    );
    assert!(parts_2k.join("blob.bin.part001").exists());
    assert!(parts_2k.join("blob.bin.part002").exists());
    assert!(parts_2k.join("blob.bin.part003").exists());
    assert!(
        !Command::new(cli_exe())
            .args([
                "chunk-split",
                "--bogus-flag",
                "1",
                "--out-dir",
                parts_2k.to_str().unwrap(),
                bin.to_str().unwrap(),
            ])
            .status()
            .unwrap()
            .success()
    );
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

    // Invalid crop / sample-rate / channels flags must fail cleanly
    for bad_args in [
        vec![
            "convert",
            "--to",
            "png",
            "--crop",
            "bad",
            json.to_str().unwrap(),
        ],
        vec![
            "convert",
            "--to",
            "flac",
            "--sample-rate",
            "999",
            json.to_str().unwrap(),
        ],
        vec![
            "convert",
            "--to",
            "flac",
            "--channels",
            "9",
            json.to_str().unwrap(),
        ],
    ] {
        let out = Command::new(cli_exe()).args(&bad_args).output().unwrap();
        assert!(!out.status.success(), "expected failure for {bad_args:?}");
    }
}

#[test]
fn cli_supports_crop_strip_meta_audio_flags_contact_sheet_and_tiff_split() {
    let dir = tempfile::tempdir().unwrap();
    let out_dir = dir.path().join("out");

    // 4x4 PPM image -> TIFF + cropped/stripped PNG + contact sheet + tiff-split
    let ppm = dir.path().join("img.ppm");
    let mut ppm_bytes = b"P6\n4 4\n255\n".to_vec();
    ppm_bytes.extend_from_slice(&[200u8; 4 * 4 * 3]);
    fs::write(&ppm, &ppm_bytes).unwrap();

    let conv_png = Command::new(cli_exe())
        .args([
            "convert",
            "--to",
            "png",
            "--crop",
            "1,1,2,2",
            "--strip-meta",
            "--out-dir",
            out_dir.to_str().unwrap(),
            ppm.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        conv_png.status.success(),
        "crop convert failed: {}",
        String::from_utf8_lossy(&conv_png.stderr)
    );
    let cropped_png = out_dir.join("img.png");
    assert!(cropped_png.exists());

    let sheet = out_dir.join("sheet.png");
    assert!(
        Command::new(cli_exe())
            .args([
                "contact-sheet",
                "--cols",
                "2",
                "--thumb",
                "16",
                "--out",
                sheet.to_str().unwrap(),
                cropped_png.to_str().unwrap(),
                cropped_png.to_str().unwrap(),
            ])
            .status()
            .unwrap()
            .success()
    );
    assert!(sheet.exists());

    assert!(
        Command::new(cli_exe())
            .args([
                "convert",
                "--to",
                "tiff",
                "--out-dir",
                out_dir.to_str().unwrap(),
                ppm.to_str().unwrap(),
            ])
            .status()
            .unwrap()
            .success()
    );
    let tiff_path = out_dir.join("img.tiff");
    let split_dir = out_dir.join("split_pages");
    assert!(
        Command::new(cli_exe())
            .args([
                "tiff-split",
                "--out-dir",
                split_dir.to_str().unwrap(),
                tiff_path.to_str().unwrap(),
            ])
            .status()
            .unwrap()
            .success()
    );
    assert!(split_dir.join("img_page_001.png").exists());

    // Stereo 44.1kHz WAV -> Mono 22.05kHz FLAC via --sample-rate & --channels
    let wav = dir.path().join("tone.wav");
    let num_frames: u32 = 2048;
    let data_len: u32 = num_frames * 4;
    let mut wav_bytes = Vec::with_capacity(44 + data_len as usize);
    wav_bytes.extend_from_slice(b"RIFF");
    wav_bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav_bytes.extend_from_slice(b"WAVEfmt ");
    wav_bytes.extend_from_slice(&16u32.to_le_bytes());
    wav_bytes.extend_from_slice(&1u16.to_le_bytes());
    wav_bytes.extend_from_slice(&2u16.to_le_bytes());
    wav_bytes.extend_from_slice(&44_100u32.to_le_bytes());
    wav_bytes.extend_from_slice(&176_400u32.to_le_bytes());
    wav_bytes.extend_from_slice(&4u16.to_le_bytes());
    wav_bytes.extend_from_slice(&16u16.to_le_bytes());
    wav_bytes.extend_from_slice(b"data");
    wav_bytes.extend_from_slice(&data_len.to_le_bytes());
    for i in 0..(num_frames * 2) {
        let s = ((i * 53) % 4000) as i16;
        wav_bytes.extend_from_slice(&s.to_le_bytes());
    }
    fs::write(&wav, &wav_bytes).unwrap();

    let conv_flac = Command::new(cli_exe())
        .args([
            "convert",
            "--to",
            "flac",
            "--sample-rate",
            "22050",
            "--channels",
            "mono",
            "--out-dir",
            out_dir.to_str().unwrap(),
            wav.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        conv_flac.status.success(),
        "audio convert failed: {}",
        String::from_utf8_lossy(&conv_flac.stderr)
    );
    let flac_out = out_dir.join("tone.flac");
    assert!(flac_out.exists());

    let deep = Command::new(cli_exe())
        .args(["inspect-deep", flac_out.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(deep.status.success());
    let deep_txt = String::from_utf8_lossy(&deep.stdout);
    assert!(deep_txt.contains("22050"));
}

#[test]
fn q6_cli_and_gui_toolbox_maintain_conversion_and_utility_parity() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let cli_src = fs::read_to_string(manifest_dir.join("src/main.rs")).unwrap();
    let ui_state_src =
        fs::read_to_string(manifest_dir.join("../anyvert-ui/src/ui_state.rs")).unwrap();

    // Every Inspector conversion override must have a CLI `convert` flag
    for flag in [
        "--quality",
        "--width",
        "--height",
        "--rotate",
        "--flip-h",
        "--flip-v",
        "--crop",
        "--strip-meta",
        "--bit-depth",
        "--sample-rate",
        "--channels",
        "--sheet",
        "--shift-ms",
        "--fps-scale",
    ] {
        assert!(
            cli_src.contains(flag),
            "CLI convert missing Inspector parity flag: {flag}"
        );
    }

    // Every standalone utility must appear in both CLI commands and GUI Toolbox
    for (cli_cmd, toolbox_id) in [
        ("contact-sheet", "img-contact-sheet"),
        ("tiff-split", "img-tiff-split"),
        ("optimize-png", "img-optimize-png"),
        ("strip-meta", "img-strip-meta"),
        ("merge-pdf", "img-merge-pdf"),
        ("pdf-inspect", "pdf-inspect"),
        ("pdf-extract-text", "pdf-extract-text"),
        ("pdf-rotate", "pdf-rotate"),
        ("pdf-split", "pdf-split"),
        ("pdf-extract-images", "pdf-extract-images"),
        ("pdf-merge", "pdf-merge"),
        ("pdf-strip-meta", "pdf-strip-meta"),
        ("office-extract-media", "office-extract-media"),
        ("archive-list", "archive-list"),
        ("archive-verify", "archive-verify"),
        ("archive-extract", "archive-extract"),
        ("archive-create", "archive-create"),
        ("cbz-create", "cbz-create"),
        ("font-unpack-ttc", "font-unpack-ttc"),
        ("chunk-split", "file-split-chunks"),
        ("chunk-join", "file-rejoin-chunks"),
        ("merge-csv", "data-merge-csv"),
        ("merge-text", "data-merge-text"),
        ("dedup", "file-dedup"),
    ] {
        assert!(
            cli_src.contains(&format!("\"{cli_cmd}\"")),
            "CLI missing command: {cli_cmd}"
        );
        assert!(
            ui_state_src.contains(&format!("\"{toolbox_id}\"")),
            "GUI Toolbox missing utility: {toolbox_id}"
        );
    }
}
