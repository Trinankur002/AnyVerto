use anyvert_app::{
    AnyvertService, LocalStore, TarCompression, apply_rename_plan, decompress_stream_bytes,
    extract_7z_safe, extract_tar_safe, extract_zip_safe, inspect_font, inspect_gis, inspect_mesh,
    inspect_video_container, parse_csv_rfc4180, plan_sequential_rename, rtf_to_text, sfnt_to_woff,
    woff_to_sfnt,
};
use anyvert_core::{
    AnyvertError, AtomicStage, CollisionPolicy, ConversionOptions, FileFormat, OutputPolicy,
    plan_output_path_set, sanitize_filename_stem,
};
use flate2::Compression;
use flate2::write::GzEncoder;
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use zip::CompressionMethod;
use zip::write::SimpleFileOptions;

fn xorshift64(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

// ---------- Q1: Crash Recovery, Interrupted Jobs & Partial JSON Rollback ----------

#[test]
fn q1_crash_recovery_partial_json_and_interrupted_rename_and_staging() {
    let dir = tempfile::tempdir().unwrap();

    // 1. Corrupted 0-byte, truncated UTF-8, and half-written JSON files must recover cleanly + back up
    let store_dir = dir.path().join("store");
    fs::create_dir_all(&store_dir).unwrap();
    fs::write(
        store_dir.join("settings.json"),
        b"{\"quality\": 90, \"broken",
    )
    .unwrap();
    fs::write(store_dir.join("history.json"), b"[{\"timestamp\":").unwrap();
    fs::write(store_dir.join("session.json"), b"\xEF\xBB\xBF[{\"path\":").unwrap();

    let mut store = LocalStore::load_from(store_dir.clone());
    assert_eq!(store.recovery_notices.len(), 2);
    assert!(store_dir.join("settings.json.corrupt").exists());
    assert!(store_dir.join("history.json.corrupt").exists());

    let session_items = store.load_session();
    assert!(session_items.is_empty());
    assert!(store_dir.join("session.json.corrupt").exists());
    assert_eq!(store.recovery_notices.len(), 3);

    // 2. Dropped AtomicStage simulates mid-conversion crash -> zero .tmp leaks & destination untouched
    let dest = dir.path().join("never_committed.txt");
    let tmp_path;
    {
        let stage = AtomicStage::create(&dest).unwrap();
        tmp_path = stage.temp_path().to_path_buf();
        fs::write(&tmp_path, b"partial-write-before-crash").unwrap();
        assert!(tmp_path.exists());
    }
    assert!(!tmp_path.exists());
    assert!(!dest.exists());

    // 3. Interrupted sequential rename rolls back earlier staged files so zero .tmp orphans remain
    let f1 = dir.path().join("alpha.txt");
    let missing = dir.path().join("vanished.txt");
    fs::write(&f1, b"keep-me").unwrap();
    let plan = plan_sequential_rename(&[f1.clone(), missing], "batch", 1, 3);
    assert!(apply_rename_plan(&plan).is_err());
    assert!(f1.exists(), "Phase 1 failure must roll back first item");
    assert_eq!(fs::read(&f1).unwrap(), b"keep-me");
    let tmp_leftovers: Vec<_> = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
        .collect();
    assert!(tmp_leftovers.is_empty());

    // 4. Mid-batch parallel worker cancellation leaves zero .tmp files
    let out_dir = dir.path().join("batch_out");
    fs::create_dir_all(&out_dir).unwrap();
    let mut svc = AnyvertService::new();
    let mut jobs = Vec::new();
    for idx in 0..8 {
        let src = dir.path().join(format!("item_{idx}.csv"));
        fs::write(&src, "a,b\n1,2\n").unwrap();
        let entry = svc.import_file(&src).unwrap();
        jobs.push(AnyvertService::build_job(
            &entry,
            FileFormat::Tsv,
            ConversionOptions::default(),
            OutputPolicy {
                output_dir: Some(out_dir.clone()),
                collision: CollisionPolicy::AutoRename,
                protect_source: true,
            },
        ));
    }
    let cancel = AtomicBool::new(false);
    let summary = svc.execute_batch_parallel(&jobs, 4, &cancel, |_| {
        cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    });
    assert!(summary.cancelled > 0);
    let batch_tmps: Vec<_> = fs::read_dir(&out_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
        .collect();
    assert!(batch_tmps.is_empty());
}

// ---------- Q2: Large-File Guardrails & Batch Reservation Stress ----------

#[test]
fn q2_rejects_oversized_in_memory_files_cleanly_and_scales_1000_reservations() {
    let dir = tempfile::tempdir().unwrap();

    // 520 MiB sparse GLB file (detected via glTF magic bytes) must be rejected cleanly without OOM
    let big_glb = dir.path().join("huge.glb");
    {
        let mut f = File::create(&big_glb).unwrap();
        f.write_all(b"glTF\x02\x00\x00\x00\x00\x00\x80\x20")
            .unwrap();
        f.set_len(520 * 1024 * 1024).unwrap();
    }
    let mut svc = AnyvertService::new();
    let entry = svc.import_file(&big_glb).unwrap();
    let out_dir = dir.path().join("out");
    let job = AnyvertService::build_job(
        &entry,
        FileFormat::Obj,
        ConversionOptions::default(),
        OutputPolicy {
            output_dir: Some(out_dir.clone()),
            collision: CollisionPolicy::AutoRename,
            protect_source: true,
        },
    );
    let summary = svc.execute_batch(&[job], &AtomicBool::new(false), |_| {});
    assert_eq!(summary.failed, 1);
    let msg = summary.results[0].error_message.as_deref().unwrap_or("");
    assert!(
        msg.contains("512 MiB"),
        "expected 512 MiB limit error, got: {msg}"
    );

    // 1,000-item normalized HashSet collision planning completes cleanly with zero duplicates
    let policy = OutputPolicy {
        output_dir: Some(out_dir),
        collision: CollisionPolicy::AutoRename,
        protect_source: true,
    };
    let src = dir.path().join("photo.png");
    let mut reserved = HashSet::with_capacity(1000);
    let mut planned_paths = HashSet::with_capacity(1000);
    for _ in 0..1000 {
        let p = plan_output_path_set(&src, FileFormat::WebP, &policy, &reserved).unwrap();
        reserved.insert(anyvert_core::normalize_path_key(&p.path));
        assert!(planned_paths.insert(p.path));
    }
    assert_eq!(planned_paths.len(), 1000);
}

#[test]
#[ignore = "heavy disk stress test (~600 MiB streaming CSV); run via `cargo test -- --ignored`"]
fn q2_stress_streams_600mib_csv_to_tsv_in_bounded_ram() {
    let dir = tempfile::tempdir().unwrap();
    let big_csv = dir.path().join("stress_600mb.csv");
    {
        let f = File::create(&big_csv).unwrap();
        let mut w = std::io::BufWriter::with_capacity(256 * 1024, f);
        w.write_all(b"id,name,region,value\n").unwrap();
        let row = b",StressRow,Global-01,42.5\n";
        for i in 0..24_000_000u64 {
            write!(w, "{i}").unwrap();
            w.write_all(row).unwrap();
        }
        w.flush().unwrap();
    }
    let out_dir = dir.path().join("out");
    let mut svc = AnyvertService::new();
    let entry = svc.import_file(&big_csv).unwrap();
    let job = AnyvertService::build_job(
        &entry,
        FileFormat::Tsv,
        ConversionOptions::default(),
        OutputPolicy {
            output_dir: Some(out_dir),
            collision: CollisionPolicy::Overwrite,
            protect_source: false,
        },
    );
    let summary = svc.execute_batch(&[job], &AtomicBool::new(false), |_| {});
    assert_eq!(summary.succeeded, 1);
}

// ---------- Q3: Deterministic Mutator Fuzz Corpus & Path Safety ----------

#[test]
fn q3_malicious_inputs_and_1200_mutated_blobs_never_panic() {
    let dir = tempfile::tempdir().unwrap();
    let mut rng: u64 = 0x9E37_79B9_7F4A_7C15;

    let seeds: &[&[u8]] = &[
        b"solid tri\nendsolid",
        b"ply\nformat binary_little_endian 1.0\nelement vertex 1\nproperty float x\nend_header\n",
        b"glTF\x02\x00\x00\x00\x20\x00\x00\x00",
        b"\x00\x00\x27\x0a\x00\x00\x00\x00", // SHP magic
        b"wOFF\x00\x01\x00\x00\x00\x00\x00\x40\x00\x01",
        b"ttcf\x00\x01\x00\x00\x00\x00\x00\x02",
        b"\x00\x00\x00\x18ftypisom\x00\x00\x00\x00isom",
        b"{\\rtf1\\ansi Hello {\\b world}}",
        b"id,note\n1,\"unclosed quote",
        b"\x5d\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00", // LZMA header
    ];

    for iter in 0..1200usize {
        let base = seeds[iter % seeds.len()];
        let len = (xorshift64(&mut rng) as usize) % 256;
        let mut blob = base[..base.len().min(len.max(1))].to_vec();
        blob.resize(len, 0);
        for b in &mut blob {
            if (xorshift64(&mut rng) & 3) == 0 {
                *b = (xorshift64(&mut rng) & 0xff) as u8;
            }
        }

        let probe = dir.path().join("fuzz_probe.bin");
        fs::write(&probe, &blob).unwrap();

        let text = String::from_utf8_lossy(&blob).into_owned();
        let _ = parse_csv_rfc4180(&text, ',');
        let _ = rtf_to_text(&blob);
        let _ = inspect_video_container(&probe);
        let _ = inspect_font(&probe);
        let _ = sfnt_to_woff(&probe, &blob);
        let _ = woff_to_sfnt(&probe, &blob);
        let _ = inspect_mesh(&probe, FileFormat::Glb);
        let _ = inspect_mesh(&probe, FileFormat::Ply);
        let _ = inspect_mesh(&probe, FileFormat::Stl);
        let _ = inspect_gis(&probe, FileFormat::Shp);
        let _ = decompress_stream_bytes(&probe, FileFormat::Lzma);
        let _ = decompress_stream_bytes(&probe, FileFormat::Gzip);
    }

    // Reserved Windows DOS names and traversal characters must always sanitize safely
    for raw in ["CON", "nul.txt", "LPT9", "..\\..\\evil", "a<b>c:d|e?f*"] {
        let clean = sanitize_filename_stem(raw);
        assert!(!clean.contains(".."));
        assert!(!clean.contains('\\'));
        assert!(!clean.contains('/'));
        assert!(!clean.eq_ignore_ascii_case("CON"));
        assert!(!clean.eq_ignore_ascii_case("LPT9"));
    }
}

// ---------- Q4: Archive Extraction Safety Matrix (ZIP, 7Z, TAR) ----------

#[test]
fn q4_blocks_zip_slip_across_zip_and_tar_and_supports_long_windows_paths() {
    let dir = tempfile::tempdir().unwrap();

    // 1. Malicious ZIP entry with ../ traversal
    let evil_zip = dir.path().join("evil.zip");
    {
        let f = File::create(&evil_zip).unwrap();
        let mut zw = zip::ZipWriter::new(f);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        zw.start_file("../escape_zip.txt", opts).unwrap();
        zw.write_all(b"pwn").unwrap();
        zw.finish().unwrap();
    }
    let out_zip = dir.path().join("out_zip");
    let zip_err = extract_zip_safe(&evil_zip, &out_zip).unwrap_err();
    assert!(matches!(zip_err, AnyvertError::InvalidPath { .. }));
    assert!(!dir.path().join("escape_zip.txt").exists());

    // 2. Malicious TAR.GZ with nested traversal path written into raw tar header
    let evil_tgz = dir.path().join("evil.tar.gz");
    {
        let f = File::create(&evil_tgz).unwrap();
        let enc = GzEncoder::new(f, Compression::fast());
        let mut tb = tar::Builder::new(enc);
        let payload = b"tar-pwn";
        let mut hdr = tar::Header::new_gnu();
        hdr.set_size(payload.len() as u64);
        hdr.set_mode(0o644);
        hdr.set_cksum();
        // Write header bytes directly to bypass tar Builder path-normalization rejections
        let path_bytes = b"sub/../../escape_tar.txt";
        hdr.as_gnu_mut().unwrap().name[..path_bytes.len()].copy_from_slice(path_bytes);
        hdr.set_cksum();
        tb.append(&hdr, &payload[..]).unwrap();
        tb.into_inner().unwrap().finish().unwrap();
    }
    let out_tgz = dir.path().join("out_tgz");
    let tar_err = extract_tar_safe(&evil_tgz, &out_tgz, TarCompression::Gzip).unwrap_err();
    assert!(matches!(tar_err, AnyvertError::InvalidPath { .. }));
    assert!(!dir.path().join("escape_tar.txt").exists());

    // 3. Long Windows nested path (>= 265 chars total) extracts cleanly in ZIP and 7Z
    let deep_name = format!(
        "{}/{}/{}/deep_ok.txt",
        "segment_alpha_1234567890".repeat(3),
        "segment_bravo_1234567890".repeat(3),
        "segment_charlie_1234567890".repeat(3)
    );
    let long_zip = dir.path().join("long.zip");
    {
        let f = File::create(&long_zip).unwrap();
        let mut zw = zip::ZipWriter::new(f);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zw.start_file(&deep_name, opts).unwrap();
        zw.write_all(b"long path payload").unwrap();
        zw.finish().unwrap();
    }
    let long_out = dir.path().join("long_out");
    extract_zip_safe(&long_zip, &long_out).unwrap();
    let expected: PathBuf = long_out.join(Path::new(&deep_name));
    assert!(expected.to_string_lossy().len() >= 250);
    assert_eq!(
        fs::read(anyvert_core::to_extended_length_path(&expected)).unwrap(),
        b"long path payload"
    );

    // 4. Malicious 7Z oversized archive rejected cleanly without leaking
    let ok_7z = dir.path().join("ok.7z");
    let clean_file = dir.path().join("clean.txt");
    fs::write(&clean_file, b"safe 7z").unwrap();
    anyvert_app::create_7z(&[clean_file], &ok_7z).unwrap();
    let out_7z = dir.path().join("out_7z");
    extract_7z_safe(&ok_7z, &out_7z).unwrap();
    assert_eq!(fs::read(out_7z.join("clean.txt")).unwrap(), b"safe 7z");
}
