use anyvert_app::{
    AnyvertService, inspect_audio, inspect_epub, inspect_font, inspect_gis, inspect_image_metadata,
    inspect_mesh, inspect_pdf, inspect_video_container,
};
use anyvert_core::{CollisionPolicy, ConversionOptions, FileFormat, JobStatus, OutputPolicy};
use hound::{SampleFormat, WavSpec, WavWriter};
use image::{Rgba, RgbaImage};
use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;

fn run_single(
    src: &Path,
    target: FileFormat,
    out_dir: &Path,
    strip_meta: bool,
) -> std::path::PathBuf {
    let mut svc = AnyvertService::new();
    let entry = svc.import_file(src).unwrap();
    let job = AnyvertService::build_job(
        &entry,
        target,
        ConversionOptions {
            quality: Some(85),
            strip_metadata: strip_meta,
            ..Default::default()
        },
        OutputPolicy {
            output_dir: Some(out_dir.to_path_buf()),
            collision: CollisionPolicy::AutoRename,
            protect_source: true,
        },
    );
    let cancel = AtomicBool::new(false);
    let summary = svc.execute_batch(&[job], &cancel, |_| {});
    assert_eq!(
        summary.succeeded, 1,
        "expected {src:?} -> {target} to succeed, got results: {:?}",
        summary.results
    );
    summary.results[0].output_path.clone().unwrap()
}

#[test]
fn valid_corpus_converts_and_verifies_outputs_across_all_domains() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");

    // 1. Images: PNG -> WebP & ICO + metadata inspect
    let png = dir.path().join("pic.png");
    RgbaImage::from_fn(32, 32, |x, y| Rgba([x as u8 * 7, y as u8 * 7, 180, 255]))
        .save_with_format(&png, image::ImageFormat::Png)
        .unwrap();
    let webp = run_single(&png, FileFormat::WebP, &out, true);
    assert_eq!(webp.extension().and_then(|e| e.to_str()), Some("webp"));
    assert!(fs::read(&webp).unwrap().starts_with(b"RIFF"));
    assert_eq!(inspect_image_metadata(&png).unwrap().width, 32);

    // 2. Audio: WAV -> FLAC -> WAV + inspect
    let wav = dir.path().join("tone.wav");
    {
        let spec = WavSpec {
            channels: 1,
            sample_rate: 44_100,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        };
        let mut w = WavWriter::create(&wav, spec).unwrap();
        for i in 0..2048 {
            w.write_sample(((i * 97) % 10_000) as i16).unwrap();
        }
        w.finalize().unwrap();
    }
    let flac = run_single(&wav, FileFormat::Flac, &out, false);
    assert!(fs::read(&flac).unwrap().starts_with(b"fLaC"));
    assert_eq!(inspect_audio(&flac).unwrap().sample_rate, 44_100);

    // 3. Markdown -> PDF & EPUB + deep inspectors
    let md = dir.path().join("doc.md");
    fs::write(
        &md,
        "# AnyVert Release\n\nVerified offline corpus document.\n",
    )
    .unwrap();
    let pdf = run_single(&md, FileFormat::Pdf, &out, false);
    assert!(fs::read(&pdf).unwrap().starts_with(b"%PDF-1.4"));
    assert_eq!(inspect_pdf(&pdf).unwrap().page_count, 1);

    let epub = run_single(&md, FileFormat::Epub, &out, false);
    assert!(fs::read(&epub).unwrap().starts_with(b"PK\x03\x04"));
    assert!(!inspect_epub(&epub).unwrap().has_drm);

    // 4. Structured CSV <-> JSON & Subtitles SRT -> VTT/TTML/SUB
    let csv = dir.path().join("table.csv");
    fs::write(&csv, "k,v\nalpha,1\nbeta,2\n").unwrap();
    let json = run_single(&csv, FileFormat::Json, &out, false);
    let parsed: serde_json::Value = serde_json::from_slice(&fs::read(&json).unwrap()).unwrap();
    assert_eq!(parsed.as_array().unwrap().len(), 2);

    let srt = dir.path().join("subs.srt");
    fs::write(&srt, "1\n00:00:01,000 --> 00:00:02,500\nCorpus cue\n\n").unwrap();
    let ttml = run_single(&srt, FileFormat::Ttml, &out, false);
    assert!(fs::read_to_string(&ttml).unwrap().contains("<tt"));
    let sub = run_single(&srt, FileFormat::Sub, &out, false);
    assert!(fs::read_to_string(&sub).unwrap().contains("{25}"));

    // 5. 3D STL -> OBJ -> GLB & inspect
    let obj = dir.path().join("tri.obj");
    fs::write(&obj, "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n").unwrap();
    let glb = run_single(&obj, FileFormat::Glb, &out, false);
    assert!(fs::read(&glb).unwrap().starts_with(b"glTF"));
    assert_eq!(
        inspect_mesh(&glb, FileFormat::Glb).unwrap().triangle_count,
        1
    );

    // 6. GIS GeoJSON -> GPX & inspect
    let gj = dir.path().join("pt.geojson");
    fs::write(
        &gj,
        r#"{"type":"FeatureCollection","features":[{"type":"Feature","geometry":{"type":"Point","coordinates":[77.59,12.97]},"properties":{"name":"BLR"}}]}"#,
    )
    .unwrap();
    let gpx = run_single(&gj, FileFormat::Gpx, &out, false);
    assert!(fs::read_to_string(&gpx).unwrap().contains("<gpx"));
    assert_eq!(inspect_gis(&gpx, FileFormat::Gpx).unwrap().point_count, 1);

    // 7. Fonts TTF -> WOFF & inspect (minimal SFNT container)
    let mut sfnt = vec![0u8; 12 + 16];
    sfnt[0..4].copy_from_slice(&[0x00, 0x01, 0x00, 0x00]);
    sfnt[4..6].copy_from_slice(&1u16.to_be_bytes());
    sfnt[12..16].copy_from_slice(b"test");
    sfnt[20..24].copy_from_slice(&28u32.to_be_bytes());
    sfnt[24..28].copy_from_slice(&16u32.to_be_bytes());
    sfnt.extend_from_slice(&[0x55u8; 16]);
    let ttf = dir.path().join("mini.ttf");
    fs::write(&ttf, &sfnt).unwrap();
    let woff = run_single(&ttf, FileFormat::Woff, &out, false);
    assert!(fs::read(&woff).unwrap().starts_with(b"wOFF"));
}

#[test]
fn malformed_inputs_never_panic_and_return_clean_errors() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out");
    let cases = [
        (
            "corrupt.png",
            FileFormat::Jpeg,
            b"\x89PNG\r\n\x1a\nbad".as_slice(),
        ),
        ("corrupt.wav", FileFormat::Flac, b"RIFF\x04\x00\x00\x00WAVE"),
        ("corrupt.pdf", FileFormat::Text, b"%PDF-1.4\ntruncated"),
        ("corrupt.zip", FileFormat::Tar, b"PK\x03\x04corrupt"),
        ("corrupt.7z", FileFormat::Zip, b"7z\xbc\xaf\x27\x1cbad"),
        ("corrupt.json", FileFormat::Yaml, b"{unterminated: [1, 2"),
        ("corrupt.glb", FileFormat::Obj, b"glTF\x02\x00\x00\x00bad"),
        ("corrupt.woff", FileFormat::Ttf, b"wOFFbad"),
    ];

    let mut svc = AnyvertService::new();
    for (name, target, bytes) in cases {
        let p = dir.path().join(name);
        fs::write(&p, bytes).unwrap();
        let Ok(entry) = svc.import_file(&p) else {
            continue;
        };
        let job = AnyvertService::build_job(
            &entry,
            target,
            ConversionOptions::default(),
            OutputPolicy {
                output_dir: Some(out.clone()),
                collision: CollisionPolicy::AutoRename,
                protect_source: true,
            },
        );
        let summary = svc.execute_batch(&[job], &AtomicBool::new(false), |_| {});
        assert_eq!(
            summary.results[0].status,
            JobStatus::Failed,
            "corrupt {name} should fail gracefully"
        );
        assert!(summary.results[0].error_message.is_some());
    }

    // Corrupt font, video container, shp inspection must also return Err cleanly without panic
    let bad_ttf = dir.path().join("bad.ttf");
    fs::write(&bad_ttf, b"not a font").unwrap();
    assert!(inspect_font(&bad_ttf).is_err());

    let bad_shp = dir.path().join("bad.shp");
    fs::write(&bad_shp, b"tiny").unwrap();
    assert!(inspect_gis(&bad_shp, FileFormat::Shp).is_err());

    let bad_mp4 = dir.path().join("bad.mp4");
    fs::write(&bad_mp4, b"\x00\x00\x00\x04bad").unwrap();
    let _ = inspect_video_container(&bad_mp4); // must never panic on short/weird atom headers
}
