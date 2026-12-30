use anyvert_app::{
    AnyvertService, TarCompression, apply_rename_plan, combine_images_to_pdf, create_7z,
    create_cbz, create_contact_sheet, create_tar, create_zip, extract_7z_safe,
    extract_container_media, extract_pdf_images, extract_pdf_text, extract_rar_safe,
    extract_tar_safe, extract_zip_safe, find_duplicates, inspect_audio, inspect_epub, inspect_font,
    inspect_gis, inspect_image_metadata, inspect_mesh, inspect_pdf, inspect_video_container,
    install_panic_hook, list_archive_entries, list_spreadsheet_sheets, merge_csv_files, merge_pdfs,
    merge_text_files, optimize_png_lossless, plan_sequential_rename, rejoin_file_chunks,
    rotate_pdf_pages, split_file_chunks, split_pdf_pages, split_tiff_pages, strip_image_metadata,
    strip_pdf_metadata, unpack_ttc_faces, verify_archive_integrity,
};
use anyvert_core::{
    CollisionPolicy, ConversionOptions, FileFormat, JobStatus, OutputPolicy, ProgressEvent,
    model::format_bytes,
};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

fn main() -> ExitCode {
    install_panic_hook("anyverto-cli");
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        print_help();
        return ExitCode::SUCCESS;
    }
    if matches!(args[0].as_str(), "-V" | "--version" | "version") {
        println!("anyverto-cli {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let svc = AnyvertService::new();
    match args[0].as_str() {
        "engines" => cmd_engines(&svc),
        "matrix" => cmd_matrix(&svc, &args[1..]),
        "inspect" => cmd_inspect(&args[1..]),
        "inspect-deep" => cmd_inspect_deep(&args[1..]),
        "convert" => cmd_convert(&args[1..]),
        "merge-pdf" => cmd_merge_pdf(&args[1..]),
        "pdf-inspect" => cmd_pdf_inspect(&args[1..]),
        "pdf-merge" => cmd_pdf_merge(&args[1..]),
        "pdf-split" => cmd_pdf_split(&args[1..]),
        "pdf-rotate" => cmd_pdf_rotate(&args[1..]),
        "pdf-strip-meta" => cmd_pdf_strip_meta(&args[1..]),
        "pdf-extract-images" => cmd_pdf_extract_images(&args[1..]),
        "pdf-extract-text" => cmd_pdf_extract_text(&args[1..]),
        "office-extract-media" => cmd_office_extract_media(&args[1..]),
        "merge-csv" => cmd_merge_csv(&args[1..]),
        "merge-text" => cmd_merge_text(&args[1..]),
        "rename" => cmd_rename(&args[1..]),
        "dedup" => cmd_dedup(&args[1..]),
        "archive-create" => cmd_archive_create(&args[1..]),
        "archive-extract" => cmd_archive_extract(&args[1..]),
        "archive-list" => cmd_archive_list(&args[1..]),
        "archive-verify" => cmd_archive_verify(&args[1..]),
        "cbz-create" => cmd_cbz_create(&args[1..]),
        "chunk-split" => cmd_chunk_split(&args[1..]),
        "chunk-join" => cmd_chunk_join(&args[1..]),
        "contact-sheet" => cmd_contact_sheet(&args[1..]),
        "tiff-split" => cmd_tiff_split(&args[1..]),
        "font-unpack-ttc" => cmd_font_unpack_ttc(&args[1..]),
        "optimize-png" => cmd_optimize_png(&args[1..]),
        "strip-meta" => cmd_strip_meta(&args[1..]),
        other => {
            eprintln!("Unknown command: {other}\n");
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        "AnyVerto CLI v{} (100% self-contained offline-first Windows file utility toolkit)\n\n\
         USAGE:\n  \
           anyverto-cli --version\n  \
           anyverto-cli engines\n  \
           anyverto-cli matrix [--json | --markdown] [--out <file>]\n  \
           anyverto-cli inspect <file>...\n  \
           anyverto-cli inspect-deep <file>...\n  \
           anyverto-cli convert --to <format> [--out-dir <dir>] [--quality <1-100>] [--width <px>] [--height <px>] [--rotate <90|180|270>] [--flip-h] [--flip-v] [--crop <x,y,w,h>] [--strip-meta] [--bit-depth <16|24>] [--sample-rate <hz>] [--channels <1|2>] [--sheet <idx>] [--shift-ms <n>] [--fps-scale <f>] [--jobs <1-8>] [--skip-existing | --overwrite] <file>...\n  \
           anyverto-cli merge-pdf --out <output.pdf> [--quality <1-100>] <image>...\n  \
           anyverto-cli pdf-inspect <file.pdf>\n  \
           anyverto-cli pdf-merge --out <output.pdf> <file.pdf>...\n  \
           anyverto-cli pdf-split --out-dir <dir> <file.pdf>\n  \
           anyverto-cli pdf-rotate --deg <90|180|270> --out <output.pdf> <file.pdf>\n  \
           anyverto-cli pdf-strip-meta --out <output.pdf> <file.pdf>\n  \
           anyverto-cli pdf-extract-images --out-dir <dir> <file.pdf>\n  \
           anyverto-cli pdf-extract-text <file.pdf>\n  \
           anyverto-cli office-extract-media --out-dir <dir> <docx|pptx|xlsx|odt>\n  \
           anyverto-cli merge-csv --out <output.csv> [--keep-headers] <file.csv>...\n  \
           anyverto-cli merge-text --out <output.txt> <file>...\n  \
           anyverto-cli rename --prefix <name> [--start <n>] [--apply] <file>...\n  \
           anyverto-cli dedup <file-or-dir>...\n  \
           anyverto-cli archive-create --out <archive.zip|7z|tar|tar.gz|tar.xz> <file>...\n  \
           anyverto-cli archive-extract --out-dir <dir> <archive.zip|cbz|7z|tar|cbt|tar.gz|tar.xz>\n  \
           anyverto-cli archive-list <archive>\n  \
           anyverto-cli archive-verify <archive>\n  \
           anyverto-cli cbz-create --out <comic.cbz> <image>...\n  \
           anyverto-cli chunk-split --out-dir <dir> [--size <bytes> | --size-mb <mb>] <file>\n  \
           anyverto-cli chunk-join --out <file> <part>...\n  \
           anyverto-cli contact-sheet [--cols <n>] [--thumb <px>] --out <sheet.png> <image>...\n  \
           anyverto-cli tiff-split --out-dir <dir> <image.tiff>\n  \
           anyverto-cli font-unpack-ttc --out-dir <dir> <font.ttc|otc>\n  \
           anyverto-cli optimize-png [--out-dir <dir>] <image.png>...\n  \
           anyverto-cli strip-meta [--out-dir <dir>] <image.jpg|png|webp|tiff>...",
        env!("CARGO_PKG_VERSION")
    );
}

fn cmd_engines(svc: &AnyvertService) -> ExitCode {
    for desc in svc.engine_descriptors() {
        println!(
            "{} ({}) v{} [{}] available={}",
            desc.name, desc.id, desc.version, desc.license, desc.available
        );
        for cap in &desc.capabilities {
            let edge_count = if cap.edges.is_empty() {
                cap.input_formats.len() * cap.output_formats.len()
            } else {
                cap.edges.len()
            };
            println!(
                "  - {}: {} input(s) -> {} output(s) ({edge_count} directed edges)",
                cap.operation.display_name(),
                cap.input_formats.len(),
                cap.output_formats.len(),
            );
        }
    }
    ExitCode::SUCCESS
}

fn cmd_matrix(svc: &AnyvertService, args: &[String]) -> ExitCode {
    let mut markdown = false;
    let mut out_path: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--markdown" | "--md" => {
                markdown = true;
                i += 1;
            }
            "--json" => {
                markdown = false;
                i += 1;
            }
            "--out" => {
                out_path = args.get(i + 1).map(PathBuf::from);
                i += 2;
            }
            other => {
                eprintln!("Unknown flag: {other}");
                return ExitCode::FAILURE;
            }
        }
    }
    let matrix = svc.registry().compatibility_matrix();
    let content = if markdown {
        matrix.to_markdown()
    } else {
        serde_json::to_string_pretty(&matrix).unwrap_or_else(|_| "{}".to_string())
    };
    if let Some(dest) = out_path {
        if let Some(parent) = dest.parent()
            && !parent.as_os_str().is_empty()
        {
            let _ = fs::create_dir_all(parent);
        }
        if let Err(err) = fs::write(&dest, &content) {
            eprintln!("ERROR writing {}: {err}", dest.display());
            return ExitCode::FAILURE;
        }
        println!(
            "Wrote compatibility matrix ({} formats, {} edges) -> {}",
            matrix.total_formats,
            matrix.total_convert_edges,
            dest.display()
        );
    } else {
        print!("{content}");
    }
    ExitCode::SUCCESS
}

fn cmd_inspect(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("inspect requires at least one file path.");
        return ExitCode::FAILURE;
    }

    let mut svc = AnyvertService::new();
    let mut exit = ExitCode::SUCCESS;
    for raw in args {
        let path = PathBuf::from(raw);
        match svc.import_file(&path) {
            Ok(entry) => {
                let compat: Vec<&str> = svc
                    .compatible_outputs(entry.detected_format)
                    .into_iter()
                    .map(|f| f.display_name())
                    .collect();
                println!(
                    "{} | {} | {} | detected={} | domain={} | ext=.{} | match={} | targets=[{}]",
                    entry.filename,
                    format_bytes(entry.size_bytes),
                    entry.modified_display,
                    entry.detected_format.display_name(),
                    entry.detected_format.domain_label(),
                    entry.extension,
                    entry.extension_matches,
                    compat.join(", ")
                );
                for w in &entry.warnings {
                    println!("  [WARN:{}] {}", w.code, w.message);
                }
            }
            Err(err) => {
                eprintln!("ERROR {raw}: {err}");
                exit = ExitCode::FAILURE;
            }
        }
    }
    exit
}

fn cmd_inspect_deep(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("inspect-deep requires at least one file path.");
        return ExitCode::FAILURE;
    }
    let mut svc = AnyvertService::new();
    let mut exit = ExitCode::SUCCESS;
    for raw in args {
        let path = PathBuf::from(raw);
        let entry = match svc.import_file(&path) {
            Ok(e) => e,
            Err(err) => {
                eprintln!("ERROR {raw}: {err}");
                exit = ExitCode::FAILURE;
                continue;
            }
        };
        println!(
            "=== {} ({}, {}) ===",
            entry.filename,
            entry.detected_format.display_name(),
            format_bytes(entry.size_bytes)
        );
        let pretty = |res: std::result::Result<String, serde_json::Error>| -> String {
            res.unwrap_or_else(|e| format!("{{\"error\":\"{e}\"}}"))
        };
        let json_res = match entry.detected_format {
            FileFormat::Pdf => inspect_pdf(&path).map(|v| pretty(serde_json::to_string_pretty(&v))),
            FileFormat::Png | FileFormat::Jpeg | FileFormat::WebP | FileFormat::Tiff => {
                inspect_image_metadata(&path).map(|v| pretty(serde_json::to_string_pretty(&v)))
            }
            FileFormat::Mp3
            | FileFormat::Wav
            | FileFormat::Flac
            | FileFormat::Ogg
            | FileFormat::M4a
            | FileFormat::Aiff
            | FileFormat::Caf => {
                inspect_audio(&path).map(|v| pretty(serde_json::to_string_pretty(&v)))
            }
            FileFormat::Mp4
            | FileFormat::M4v
            | FileFormat::Mov
            | FileFormat::Mkv
            | FileFormat::Webm => {
                inspect_video_container(&path).map(|v| pretty(serde_json::to_string_pretty(&v)))
            }
            FileFormat::Epub => {
                inspect_epub(&path).map(|v| pretty(serde_json::to_string_pretty(&v)))
            }
            FileFormat::Xlsx | FileFormat::Xls | FileFormat::Ods => {
                list_spreadsheet_sheets(&path).map(|v| pretty(serde_json::to_string_pretty(&v)))
            }
            FileFormat::Zip
            | FileFormat::Cbz
            | FileFormat::Cbt
            | FileFormat::Cbr
            | FileFormat::SevenZip
            | FileFormat::Rar
            | FileFormat::Tar
            | FileFormat::TarGz
            | FileFormat::TarXz
            | FileFormat::TarBz2 => list_archive_entries(&path, entry.detected_format)
                .map(|v| pretty(serde_json::to_string_pretty(&v))),
            FileFormat::Stl
            | FileFormat::Obj
            | FileFormat::Off
            | FileFormat::Ply
            | FileFormat::Gltf
            | FileFormat::Glb
            | FileFormat::ThreeMf => inspect_mesh(&path, entry.detected_format)
                .map(|v| pretty(serde_json::to_string_pretty(&v))),
            FileFormat::GeoJson
            | FileFormat::Gpx
            | FileFormat::Kml
            | FileFormat::Kmz
            | FileFormat::Shp => inspect_gis(&path, entry.detected_format)
                .map(|v| pretty(serde_json::to_string_pretty(&v))),
            FileFormat::Ttf | FileFormat::Otf | FileFormat::Ttc | FileFormat::Woff => {
                inspect_font(&path).map(|v| pretty(serde_json::to_string_pretty(&v)))
            }
            other => {
                println!("  Capabilities: {:?}", other.capabilities());
                continue;
            }
        };
        match json_res {
            Ok(j) => println!("{j}"),
            Err(err) => {
                eprintln!("  ERROR: {err}");
                exit = ExitCode::FAILURE;
            }
        }
    }
    exit
}

fn cmd_convert(args: &[String]) -> ExitCode {
    let mut target: Option<FileFormat> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut quality: Option<u8> = Some(85);
    let mut width: Option<u32> = None;
    let mut height: Option<u32> = None;
    let mut rotate_deg: Option<u16> = None;
    let mut flip_horizontal = false;
    let mut flip_vertical = false;
    let mut crop: Option<[u32; 4]> = None;
    let mut strip_metadata = false;
    let mut audio_bit_depth: Option<u16> = None;
    let mut audio_sample_rate: Option<u32> = None;
    let mut audio_channels: Option<u16> = None;
    let mut sheet_index: Option<usize> = None;
    let mut subtitle_shift_ms: Option<i64> = None;
    let mut subtitle_fps_scale: Option<f64> = None;
    let mut jobs_n: usize = 2;
    let mut collision = CollisionPolicy::AutoRename;
    let mut files: Vec<PathBuf> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--to" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("--to requires a format.");
                    return ExitCode::FAILURE;
                };
                let fmt = FileFormat::from_extension(val);
                if fmt == FileFormat::Unknown {
                    eprintln!("Unknown target format: {val}");
                    return ExitCode::FAILURE;
                }
                target = Some(fmt);
                i += 2;
            }
            "--out-dir" => {
                out_dir = args.get(i + 1).map(PathBuf::from);
                i += 2;
            }
            "--quality" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("--quality requires 1..=100.");
                    return ExitCode::FAILURE;
                };
                match val.parse::<u8>() {
                    Ok(q) if (1..=100).contains(&q) => quality = Some(q),
                    _ => {
                        eprintln!("Invalid quality '{val}': expected 1..=100.");
                        return ExitCode::FAILURE;
                    }
                }
                i += 2;
            }
            "--width" => {
                width = args
                    .get(i + 1)
                    .and_then(|s| s.parse().ok())
                    .filter(|&w| w > 0);
                i += 2;
            }
            "--height" => {
                height = args
                    .get(i + 1)
                    .and_then(|s| s.parse().ok())
                    .filter(|&h| h > 0);
                i += 2;
            }
            "--rotate" => {
                rotate_deg = args.get(i + 1).and_then(|s| s.parse().ok());
                i += 2;
            }
            "--flip-h" => {
                flip_horizontal = true;
                i += 1;
            }
            "--flip-v" => {
                flip_vertical = true;
                i += 1;
            }
            "--crop" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("--crop requires <x,y,w,h>.");
                    return ExitCode::FAILURE;
                };
                let parts: Vec<Option<u32>> = val
                    .split(',')
                    .map(|s| s.trim().parse::<u32>().ok())
                    .collect();
                if let [Some(x), Some(y), Some(w), Some(h)] = parts.as_slice()
                    && *w > 0
                    && *h > 0
                {
                    crop = Some([*x, *y, *w, *h]);
                } else {
                    eprintln!("Invalid --crop '{val}': expected x,y,w,h with w > 0, h > 0.");
                    return ExitCode::FAILURE;
                }
                i += 2;
            }
            "--strip-meta" => {
                strip_metadata = true;
                i += 1;
            }
            "--bit-depth" => {
                audio_bit_depth = args.get(i + 1).and_then(|s| s.parse().ok());
                i += 2;
            }
            "--sample-rate" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("--sample-rate requires Hz (e.g. 44100 or 48000).");
                    return ExitCode::FAILURE;
                };
                match val.parse::<u32>() {
                    Ok(sr) if (8_000..=192_000).contains(&sr) => audio_sample_rate = Some(sr),
                    _ => {
                        eprintln!("Invalid --sample-rate '{val}': expected 8000..=192000.");
                        return ExitCode::FAILURE;
                    }
                }
                i += 2;
            }
            "--channels" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("--channels requires 1 (mono) or 2 (stereo).");
                    return ExitCode::FAILURE;
                };
                match val.to_ascii_lowercase().as_str() {
                    "1" | "mono" => audio_channels = Some(1),
                    "2" | "stereo" => audio_channels = Some(2),
                    _ => {
                        eprintln!("Invalid --channels '{val}': expected 1|2|mono|stereo.");
                        return ExitCode::FAILURE;
                    }
                }
                i += 2;
            }
            "--sheet" => {
                sheet_index = args.get(i + 1).and_then(|s| s.parse().ok());
                i += 2;
            }
            "--shift-ms" => {
                subtitle_shift_ms = args.get(i + 1).and_then(|s| s.parse().ok());
                i += 2;
            }
            "--fps-scale" => {
                subtitle_fps_scale = args.get(i + 1).and_then(|s| s.parse().ok());
                i += 2;
            }
            "--jobs" => {
                jobs_n = args
                    .get(i + 1)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(2)
                    .clamp(1, 8);
                i += 2;
            }
            "--skip-existing" => {
                collision = CollisionPolicy::Skip;
                i += 1;
            }
            "--overwrite" => {
                collision = CollisionPolicy::Overwrite;
                i += 1;
            }
            flag if flag.starts_with("--") => {
                eprintln!("Unknown flag: {flag}");
                return ExitCode::FAILURE;
            }
            path => {
                files.push(PathBuf::from(path));
                i += 1;
            }
        }
    }

    let Some(target_format) = target else {
        eprintln!("Missing required flag: --to <format>");
        return ExitCode::FAILURE;
    };
    if files.is_empty() {
        eprintln!("No input files provided.");
        return ExitCode::FAILURE;
    }

    let mut svc = AnyvertService::new();
    let options = ConversionOptions {
        quality,
        width,
        height,
        preserve_aspect: true,
        rotate_deg,
        flip_horizontal,
        flip_vertical,
        crop,
        background_rgb: None,
        strip_metadata,
        audio_bit_depth,
        audio_sample_rate,
        audio_channels,
        sheet_index,
        subtitle_shift_ms,
        subtitle_fps_scale,
        ..Default::default()
    };
    let policy = OutputPolicy {
        output_dir: out_dir,
        collision,
        protect_source: true,
    };

    let mut jobs = Vec::new();
    let mut had_import_error = false;
    for path in &files {
        match svc.import_file(path) {
            Ok(entry) => jobs.push(AnyvertService::build_job(
                &entry,
                target_format,
                options.clone(),
                policy.clone(),
            )),
            Err(err) => {
                eprintln!("ERROR {}: {err}", path.display());
                had_import_error = true;
            }
        }
    }

    let cancel = AtomicBool::new(false);
    let summary = svc.execute_batch_parallel(&jobs, jobs_n, &cancel, |event| match event {
        ProgressEvent::JobStarted {
            index,
            total,
            filename,
            ..
        } => {
            println!("[{}/{}] Processing {}...", index + 1, total, filename);
        }
        ProgressEvent::JobFinished { result, .. } => {
            let label = result.status.label();
            match result.status {
                JobStatus::Succeeded => {
                    let out = result
                        .output_path
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default();
                    let sz = result.output_size_bytes.map(format_bytes).unwrap_or_default();
                    println!("  [{label}] -> {out} ({sz})");
                }
                _ => println!(
                    "  [{label}] {}",
                    result.error_message.unwrap_or_default()
                ),
            }
            for w in &result.warnings {
                println!("  [WARN:{}] {}", w.code, w.message);
            }
        }
        ProgressEvent::BatchFinished {
            succeeded,
            failed,
            skipped,
            cancelled,
        } => {
            println!(
                "Summary: {succeeded} done, {failed} failed, {skipped} skipped, {cancelled} cancelled."
            );
        }
        ProgressEvent::BatchStarted { .. } => {}
    });

    if had_import_error || summary.failed > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn cmd_merge_pdf(args: &[String]) -> ExitCode {
    let mut out: Option<PathBuf> = None;
    let mut quality: u8 = 85;
    let mut inputs = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                out = args.get(i + 1).map(PathBuf::from);
                i += 2;
            }
            "--quality" => {
                quality = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(85);
                i += 2;
            }
            p => {
                inputs.push(PathBuf::from(p));
                i += 1;
            }
        }
    }
    let Some(out_path) = out else {
        eprintln!("Missing --out <output.pdf>");
        return ExitCode::FAILURE;
    };
    match combine_images_to_pdf(&inputs, &out_path, quality, None, false) {
        Ok((size, warnings)) => {
            println!("Created {} ({})", out_path.display(), format_bytes(size));
            for w in warnings {
                println!("  [WARN:{}] {}", w.code, w.message);
            }
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_pdf_inspect(args: &[String]) -> ExitCode {
    let Some(p) = args.first() else {
        eprintln!("Usage: anyverto-cli pdf-inspect <file.pdf>");
        return ExitCode::FAILURE;
    };
    match inspect_pdf(&PathBuf::from(p)) {
        Ok(info) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&info).unwrap_or_else(|_| "{}".to_string())
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_pdf_merge(args: &[String]) -> ExitCode {
    let (out, inputs) = parse_out_and_files(args);
    let Some(out_path) = out else {
        eprintln!("Usage: anyverto-cli pdf-merge --out <output.pdf> <file.pdf>...");
        return ExitCode::FAILURE;
    };
    match merge_pdfs(&inputs, &out_path, false) {
        Ok(size) => {
            println!(
                "Merged {} PDF(s) -> {} ({})",
                inputs.len(),
                out_path.display(),
                format_bytes(size)
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_pdf_split(args: &[String]) -> ExitCode {
    let (out_dir, files) = parse_out_dir_and_files(args);
    let (Some(out_dir), Some(pdf)) = (out_dir, files.first()) else {
        eprintln!("Usage: anyverto-cli pdf-split --out-dir <dir> <file.pdf>");
        return ExitCode::FAILURE;
    };
    match split_pdf_pages(pdf, &out_dir) {
        Ok(pages) => {
            println!(
                "Split into {} page PDF(s) in {}",
                pages.len(),
                out_dir.display()
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_pdf_rotate(args: &[String]) -> ExitCode {
    let mut deg: i64 = 90;
    let mut out: Option<PathBuf> = None;
    let mut input: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--deg" => {
                deg = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(90);
                i += 2;
            }
            "--out" => {
                out = args.get(i + 1).map(PathBuf::from);
                i += 2;
            }
            p => {
                input = Some(PathBuf::from(p));
                i += 1;
            }
        }
    }
    let (Some(src), Some(dest)) = (input, out) else {
        eprintln!(
            "Usage: anyverto-cli pdf-rotate --deg <90|180|270> --out <output.pdf> <file.pdf>"
        );
        return ExitCode::FAILURE;
    };
    match rotate_pdf_pages(&src, &dest, deg, false) {
        Ok(sz) => {
            println!(
                "Rotated {} by {deg}° -> {} ({})",
                src.display(),
                dest.display(),
                format_bytes(sz)
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_pdf_strip_meta(args: &[String]) -> ExitCode {
    let (out, files) = parse_out_and_files(args);
    let (Some(dest), Some(src)) = (out, files.first()) else {
        eprintln!("Usage: anyverto-cli pdf-strip-meta --out <output.pdf> <file.pdf>");
        return ExitCode::FAILURE;
    };
    match strip_pdf_metadata(src, &dest, false) {
        Ok(sz) => {
            println!(
                "Stripped PDF metadata -> {} ({})",
                dest.display(),
                format_bytes(sz)
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_pdf_extract_images(args: &[String]) -> ExitCode {
    let (out_dir, files) = parse_out_dir_and_files(args);
    let (Some(out_dir), Some(src)) = (out_dir, files.first()) else {
        eprintln!("Usage: anyverto-cli pdf-extract-images --out-dir <dir> <file.pdf>");
        return ExitCode::FAILURE;
    };
    match extract_pdf_images(src, &out_dir) {
        Ok(imgs) => {
            println!(
                "Extracted {} JPEG image(s) into {}",
                imgs.len(),
                out_dir.display()
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_pdf_extract_text(args: &[String]) -> ExitCode {
    let Some(src) = args.first() else {
        eprintln!("Usage: anyverto-cli pdf-extract-text <file.pdf>");
        return ExitCode::FAILURE;
    };
    match extract_pdf_text(&PathBuf::from(src)) {
        Ok(txt) => {
            println!("{txt}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_office_extract_media(args: &[String]) -> ExitCode {
    let (out_dir, files) = parse_out_dir_and_files(args);
    let (Some(out_dir), Some(src)) = (out_dir, files.first()) else {
        eprintln!("Usage: anyverto-cli office-extract-media --out-dir <dir> <docx|pptx|xlsx|odt>");
        return ExitCode::FAILURE;
    };
    match extract_container_media(src, &out_dir) {
        Ok(n) => {
            println!("Extracted {n} media file(s) into {}", out_dir.display());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_merge_csv(args: &[String]) -> ExitCode {
    let mut out: Option<PathBuf> = None;
    let mut dedup = true;
    let mut inputs = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                out = args.get(i + 1).map(PathBuf::from);
                i += 2;
            }
            "--keep-headers" => {
                dedup = false;
                i += 1;
            }
            p => {
                inputs.push(PathBuf::from(p));
                i += 1;
            }
        }
    }
    let Some(out_path) = out else {
        eprintln!("Missing --out <output.csv>");
        return ExitCode::FAILURE;
    };
    match merge_csv_files(&inputs, &out_path, dedup, false) {
        Ok(size) => {
            println!("Created {} ({})", out_path.display(), format_bytes(size));
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_merge_text(args: &[String]) -> ExitCode {
    let (out, inputs) = parse_out_and_files(args);
    let Some(out_path) = out else {
        eprintln!("Missing --out <output.txt>");
        return ExitCode::FAILURE;
    };
    match merge_text_files(&inputs, &out_path, false) {
        Ok(size) => {
            println!("Created {} ({})", out_path.display(), format_bytes(size));
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_rename(args: &[String]) -> ExitCode {
    let mut prefix = "file".to_string();
    let mut start = 1usize;
    let mut apply = false;
    let mut inputs = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--prefix" => {
                if let Some(v) = args.get(i + 1) {
                    prefix = v.clone();
                }
                i += 2;
            }
            "--start" => {
                if let Some(v) = args.get(i + 1) {
                    start = v.parse().unwrap_or(1);
                }
                i += 2;
            }
            "--apply" => {
                apply = true;
                i += 1;
            }
            p => {
                inputs.push(PathBuf::from(p));
                i += 1;
            }
        }
    }
    if inputs.is_empty() {
        eprintln!("No files provided.");
        return ExitCode::FAILURE;
    }
    let plan = plan_sequential_rename(&inputs, &prefix, start, 3);
    for item in &plan {
        println!(
            "{} -> {}",
            item.original
                .file_name()
                .unwrap_or_default()
                .to_string_lossy(),
            item.target
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
        );
    }
    if !apply {
        println!("Dry run only. Re-run with --apply to rename.");
        return ExitCode::SUCCESS;
    }
    match apply_rename_plan(&plan) {
        Ok(applied) => {
            println!("Renamed {} file(s).", applied.len());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn collect_files(inputs: &[String], out: &mut Vec<PathBuf>) {
    for raw in inputs {
        let p = PathBuf::from(raw);
        if p.is_file() {
            out.push(p);
        } else if p.is_dir()
            && let Ok(entries) = std::fs::read_dir(&p)
        {
            for entry in entries.flatten() {
                let child = entry.path();
                if child.is_file() {
                    out.push(child);
                } else if child.is_dir() {
                    collect_files(&[child.to_string_lossy().into_owned()], out);
                }
            }
        }
    }
}

fn cmd_dedup(args: &[String]) -> ExitCode {
    if args.is_empty() {
        eprintln!("dedup requires at least one file or directory.");
        return ExitCode::FAILURE;
    }
    let mut files = Vec::new();
    collect_files(args, &mut files);
    match find_duplicates(&files) {
        Ok(groups) if groups.is_empty() => {
            println!("No duplicates found across {} file(s).", files.len());
            ExitCode::SUCCESS
        }
        Ok(groups) => {
            let mut reclaim: u64 = 0;
            for (i, g) in groups.iter().enumerate() {
                reclaim += g.size_bytes * (g.paths.len() as u64 - 1);
                println!(
                    "Group {} ({}, sha256={}...):",
                    i + 1,
                    format_bytes(g.size_bytes),
                    &g.sha256_hex[..12]
                );
                for p in &g.paths {
                    println!("  - {}", p.display());
                }
            }
            println!(
                "Found {} duplicate group(s), ~{} potentially reclaimable.",
                groups.len(),
                format_bytes(reclaim)
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_archive_create(args: &[String]) -> ExitCode {
    let (out, inputs) = parse_out_and_files(args);
    let Some(out_path) = out else {
        eprintln!("Missing --out <archive.zip|7z|tar|tar.gz|tar.xz>");
        return ExitCode::FAILURE;
    };
    let lower = out_path.to_string_lossy().to_ascii_lowercase();
    let res = if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        create_tar(&inputs, &out_path, TarCompression::Gzip)
    } else if lower.ends_with(".tar.xz") || lower.ends_with(".txz") {
        create_tar(&inputs, &out_path, TarCompression::Xz)
    } else if lower.ends_with(".tar") {
        create_tar(&inputs, &out_path, TarCompression::None)
    } else if lower.ends_with(".7z") {
        create_7z(&inputs, &out_path)
    } else if lower.ends_with(".zip") {
        create_zip(&inputs, &out_path)
    } else {
        eprintln!("Supported pure-Rust output archives: .zip, .7z, .tar, .tar.gz, .tar.xz");
        return ExitCode::FAILURE;
    };
    match res {
        Ok(()) => {
            println!("Created archive {}", out_path.display());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_archive_extract(args: &[String]) -> ExitCode {
    let (out_dir, files) = parse_out_dir_and_files(args);
    let (Some(out_dir), Some(archive)) = (out_dir, files.first()) else {
        eprintln!(
            "Usage: anyverto-cli archive-extract --out-dir <dir> <archive.zip|cbz|7z|tar|cbt|tar.gz|tar.xz>"
        );
        return ExitCode::FAILURE;
    };
    let lower = archive.to_string_lossy().to_ascii_lowercase();
    let res = if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        extract_tar_safe(archive, &out_dir, TarCompression::Gzip)
    } else if lower.ends_with(".tar.xz") || lower.ends_with(".txz") {
        extract_tar_safe(archive, &out_dir, TarCompression::Xz)
    } else if lower.ends_with(".tar") || lower.ends_with(".cbt") {
        extract_tar_safe(archive, &out_dir, TarCompression::None)
    } else if lower.ends_with(".7z") {
        extract_7z_safe(archive, &out_dir)
    } else if lower.ends_with(".rar") || lower.ends_with(".cbr") {
        extract_rar_safe(archive, &out_dir)
    } else if lower.ends_with(".zip") || lower.ends_with(".cbz") || lower.ends_with(".kmz") {
        extract_zip_safe(archive, &out_dir)
    } else {
        eprintln!(
            "Supported pure-Rust archives: .zip, .cbz, .kmz, .7z, .tar, .cbt, .tar.gz, .tar.xz"
        );
        return ExitCode::FAILURE;
    };
    match res {
        Ok(()) => {
            println!("Extracted {} -> {}", archive.display(), out_dir.display());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_archive_list(args: &[String]) -> ExitCode {
    let Some(raw) = args.first() else {
        eprintln!("Usage: anyverto-cli archive-list <archive>");
        return ExitCode::FAILURE;
    };
    let path = PathBuf::from(raw);
    let mut svc = AnyvertService::new();
    let fmt = svc
        .import_file(&path)
        .map(|e| e.detected_format)
        .unwrap_or(FileFormat::Unknown);
    match list_archive_entries(&path, fmt) {
        Ok(entries) => {
            for e in &entries {
                let kind = if e.is_dir { "DIR " } else { "FILE" };
                println!("[{kind}] {:>10}  {}", format_bytes(e.size_bytes), e.name);
            }
            println!("Total entries: {}", entries.len());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_archive_verify(args: &[String]) -> ExitCode {
    let Some(raw) = args.first() else {
        eprintln!("Usage: anyverto-cli archive-verify <archive>");
        return ExitCode::FAILURE;
    };
    let path = PathBuf::from(raw);
    let mut svc = AnyvertService::new();
    let fmt = svc
        .import_file(&path)
        .map(|e| e.detected_format)
        .unwrap_or(FileFormat::Unknown);
    match verify_archive_integrity(&path, fmt) {
        Ok(rep) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&rep).unwrap_or_else(|_| "{}".to_string())
            );
            if rep.valid {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_cbz_create(args: &[String]) -> ExitCode {
    let (out, images) = parse_out_and_files(args);
    let Some(dest) = out else {
        eprintln!("Usage: anyverto-cli cbz-create --out <comic.cbz> <image>...");
        return ExitCode::FAILURE;
    };
    match create_cbz(&images, &dest) {
        Ok(sz) => {
            println!("Created CBZ {} ({})", dest.display(), format_bytes(sz));
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_chunk_split(args: &[String]) -> ExitCode {
    let mut out_dir: Option<PathBuf> = None;
    let mut size_bytes: usize = 10 * 1024 * 1024;
    let mut file: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out-dir" => {
                out_dir = args.get(i + 1).map(PathBuf::from);
                i += 2;
            }
            "--size" => {
                let Some(raw) = args.get(i + 1) else {
                    eprintln!("--size requires a byte count.");
                    return ExitCode::FAILURE;
                };
                match raw.parse::<usize>() {
                    Ok(n) if n >= 1024 => size_bytes = n,
                    _ => {
                        eprintln!("Invalid --size '{raw}': expected integer bytes >= 1024.");
                        return ExitCode::FAILURE;
                    }
                }
                i += 2;
            }
            "--size-mb" => {
                let Some(raw) = args.get(i + 1) else {
                    eprintln!("--size-mb requires a positive megabyte count.");
                    return ExitCode::FAILURE;
                };
                match raw.parse::<usize>() {
                    Ok(mb) if mb >= 1 => size_bytes = mb.saturating_mul(1024 * 1024),
                    _ => {
                        eprintln!("Invalid --size-mb '{raw}': expected integer MiB >= 1.");
                        return ExitCode::FAILURE;
                    }
                }
                i += 2;
            }
            flag if flag.starts_with("--") => {
                eprintln!("Unknown flag: {flag}");
                return ExitCode::FAILURE;
            }
            p => {
                file = Some(PathBuf::from(p));
                i += 1;
            }
        }
    }
    let (Some(out_dir), Some(src)) = (out_dir, file) else {
        eprintln!(
            "Usage: anyverto-cli chunk-split --out-dir <dir> [--size <bytes> | --size-mb <mb>] <file>"
        );
        return ExitCode::FAILURE;
    };
    match split_file_chunks(&src, &out_dir, size_bytes) {
        Ok(parts) => {
            println!(
                "Split into {} chunk(s) in {}",
                parts.len(),
                out_dir.display()
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_chunk_join(args: &[String]) -> ExitCode {
    let (out, mut parts) = parse_out_and_files(args);
    let Some(dest) = out else {
        eprintln!("Usage: anyverto-cli chunk-join --out <file> <part>...");
        return ExitCode::FAILURE;
    };
    parts.sort();
    match rejoin_file_chunks(&parts, &dest) {
        Ok(sz) => {
            println!(
                "Rejoined {} chunk(s) -> {} ({})",
                parts.len(),
                dest.display(),
                format_bytes(sz)
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn parse_out_dir_and_files(args: &[String]) -> (Option<PathBuf>, Vec<PathBuf>) {
    let mut out_dir: Option<PathBuf> = None;
    let mut files = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--out-dir" {
            out_dir = args.get(i + 1).map(PathBuf::from);
            i += 2;
        } else {
            files.push(PathBuf::from(&args[i]));
            i += 1;
        }
    }
    (out_dir, files)
}

fn parse_out_and_files(args: &[String]) -> (Option<PathBuf>, Vec<PathBuf>) {
    let mut out: Option<PathBuf> = None;
    let mut files = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--out" {
            out = args.get(i + 1).map(PathBuf::from);
            i += 2;
        } else {
            files.push(PathBuf::from(&args[i]));
            i += 1;
        }
    }
    (out, files)
}

fn cmd_optimize_png(args: &[String]) -> ExitCode {
    let (out_dir, files) = parse_out_dir_and_files(args);
    if files.is_empty() {
        eprintln!("Usage: anyverto-cli optimize-png [--out-dir <dir>] <image.png>...");
        return ExitCode::FAILURE;
    }
    let policy = OutputPolicy {
        output_dir: out_dir,
        collision: CollisionPolicy::AutoRename,
        protect_source: true,
    };
    let mut exit = ExitCode::SUCCESS;
    for src in files {
        match anyvert_core::plan_output_path(&src, FileFormat::Png, &policy, &[]) {
            Ok(planned) => match optimize_png_lossless(&src, &planned.path, false) {
                Ok((orig, opt)) => {
                    let saved = orig.saturating_sub(opt);
                    println!(
                        "{} -> {} ({} -> {}, saved {})",
                        src.display(),
                        planned.path.display(),
                        format_bytes(orig),
                        format_bytes(opt),
                        format_bytes(saved)
                    );
                }
                Err(err) => {
                    eprintln!("ERROR {}: {err}", src.display());
                    exit = ExitCode::FAILURE;
                }
            },
            Err(err) => {
                eprintln!("ERROR {}: {err}", src.display());
                exit = ExitCode::FAILURE;
            }
        }
    }
    exit
}

fn cmd_strip_meta(args: &[String]) -> ExitCode {
    let (out_dir, files) = parse_out_dir_and_files(args);
    if files.is_empty() {
        eprintln!("Usage: anyverto-cli strip-meta [--out-dir <dir>] <image.jpg|png|webp|tiff>...");
        return ExitCode::FAILURE;
    }
    let policy = OutputPolicy {
        output_dir: out_dir,
        collision: CollisionPolicy::AutoRename,
        protect_source: true,
    };
    let mut exit = ExitCode::SUCCESS;
    for src in files {
        let mut svc = AnyvertService::new();
        let fmt = svc
            .import_file(&src)
            .map(|e| e.detected_format)
            .unwrap_or(FileFormat::Unknown);
        match anyvert_core::plan_output_path(&src, fmt, &policy, &[]) {
            Ok(planned) => match strip_image_metadata(&src, &planned.path, false) {
                Ok(size) => {
                    println!(
                        "{} -> {} ({})",
                        src.display(),
                        planned.path.display(),
                        format_bytes(size)
                    );
                }
                Err(err) => {
                    eprintln!("ERROR {}: {err}", src.display());
                    exit = ExitCode::FAILURE;
                }
            },
            Err(err) => {
                eprintln!("ERROR {}: {err}", src.display());
                exit = ExitCode::FAILURE;
            }
        }
    }
    exit
}

fn cmd_contact_sheet(args: &[String]) -> ExitCode {
    let mut out: Option<PathBuf> = None;
    let mut cols: u32 = 4;
    let mut thumb: u32 = 240;
    let mut files = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                out = args.get(i + 1).map(PathBuf::from);
                i += 2;
            }
            "--cols" => {
                cols = args
                    .get(i + 1)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(4)
                    .max(1);
                i += 2;
            }
            "--thumb" => {
                thumb = args
                    .get(i + 1)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(240)
                    .max(16);
                i += 2;
            }
            p => {
                files.push(PathBuf::from(p));
                i += 1;
            }
        }
    }
    let Some(out_path) = out else {
        eprintln!(
            "Usage: anyverto-cli contact-sheet [--cols <n>] [--thumb <px>] --out <sheet.png> <image>..."
        );
        return ExitCode::FAILURE;
    };
    if files.is_empty() {
        eprintln!("No input images provided for contact-sheet.");
        return ExitCode::FAILURE;
    }
    match create_contact_sheet(&files, &out_path, cols, thumb) {
        Ok((w, h)) => {
            println!("Created {w}x{h} contact sheet -> {}", out_path.display());
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_tiff_split(args: &[String]) -> ExitCode {
    let (out_dir_opt, files) = parse_out_dir_and_files(args);
    let Some(src) = files.first() else {
        eprintln!("Usage: anyverto-cli tiff-split [--out-dir <dir>] <image.tiff>");
        return ExitCode::FAILURE;
    };
    let out_dir = out_dir_opt.unwrap_or_else(|| {
        src.parent()
            .map(|p| p.join("tiff_pages"))
            .unwrap_or_else(|| PathBuf::from("tiff_pages"))
    });
    match split_tiff_pages(src, &out_dir) {
        Ok(pages) => {
            println!(
                "Extracted {} TIFF page(s) into {}",
                pages.len(),
                out_dir.display()
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_font_unpack_ttc(args: &[String]) -> ExitCode {
    let (out_dir_opt, files) = parse_out_dir_and_files(args);
    let Some(src) = files.first() else {
        eprintln!("Usage: anyverto-cli font-unpack-ttc [--out-dir <dir>] <font.ttc|otc>");
        return ExitCode::FAILURE;
    };
    let out_dir = out_dir_opt.unwrap_or_else(|| {
        src.parent()
            .map(|p| p.join("unpacked_fonts"))
            .unwrap_or_else(|| PathBuf::from("unpacked_fonts"))
    });
    match unpack_ttc_faces(src, &out_dir) {
        Ok(faces) => {
            println!(
                "Unpacked {} font face(s) into {}",
                faces.len(),
                out_dir.display()
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("ERROR: {err}");
            ExitCode::FAILURE
        }
    }
}
