use anyvert_app::AnyvertService;
use anyvert_core::{
    CollisionPolicy, ConversionOptions, FileFormat, JobStatus, OutputPolicy, ProgressEvent,
    model::format_bytes,
};
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        print_help();
        return ExitCode::SUCCESS;
    }

    let svc = AnyvertService::new();
    match args[0].as_str() {
        "engines" => cmd_engines(&svc),
        "inspect" => cmd_inspect(&args[1..]),
        "convert" => cmd_convert(&args[1..]),
        other => {
            eprintln!("Unknown command: {other}\n");
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    println!(
        "Anyvert CLI (Phase 1 — Local-first universal file utility)\n\n\
         USAGE:\n  \
           anyvert-cli engines\n  \
           anyvert-cli inspect <file>...\n  \
           anyvert-cli convert --to <png|jpg|webp> [--out-dir <dir>] [--quality <1-100>] [--width <px>] [--height <px>] [--skip-existing | --overwrite] <file>..."
    );
}

fn cmd_engines(svc: &AnyvertService) -> ExitCode {
    for desc in svc.engine_descriptors() {
        println!(
            "{} ({}) v{} [{}] available={}",
            desc.name, desc.id, desc.version, desc.license, desc.available
        );
        for cap in &desc.capabilities {
            let inputs: Vec<&str> = cap.input_formats.iter().map(|f| f.display_name()).collect();
            let outputs: Vec<&str> = cap
                .output_formats
                .iter()
                .map(|f| f.display_name())
                .collect();
            println!(
                "  - {}: [{}] -> [{}]",
                cap.operation.display_name(),
                inputs.join(", "),
                outputs.join(", ")
            );
        }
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
                    "{} | {} | {} | detected={} | ext=.{} | match={} | targets=[{}]",
                    entry.filename,
                    format_bytes(entry.size_bytes),
                    entry.modified_display,
                    entry.detected_format.display_name(),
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

fn cmd_convert(args: &[String]) -> ExitCode {
    let mut target: Option<FileFormat> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut quality: Option<u8> = Some(85);
    let mut width: Option<u32> = None;
    let mut height: Option<u32> = None;
    let mut collision = CollisionPolicy::AutoRename;
    let mut files: Vec<PathBuf> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--to" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("--to requires a format (png, jpg, webp).");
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
                let Some(val) = args.get(i + 1) else {
                    eprintln!("--out-dir requires a directory path.");
                    return ExitCode::FAILURE;
                };
                out_dir = Some(PathBuf::from(val));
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
                let Some(val) = args.get(i + 1) else {
                    eprintln!("--width requires a positive integer.");
                    return ExitCode::FAILURE;
                };
                match val.parse::<u32>() {
                    Ok(w) if w > 0 => width = Some(w),
                    _ => {
                        eprintln!("Invalid width '{val}'.");
                        return ExitCode::FAILURE;
                    }
                }
                i += 2;
            }
            "--height" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("--height requires a positive integer.");
                    return ExitCode::FAILURE;
                };
                match val.parse::<u32>() {
                    Ok(h) if h > 0 => height = Some(h),
                    _ => {
                        eprintln!("Invalid height '{val}'.");
                        return ExitCode::FAILURE;
                    }
                }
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
        eprintln!("Missing required flag: --to <png|jpg|webp>");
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
    let summary = svc.execute_batch(&jobs, &cancel, |event| match event {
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
                _ => {
                    println!(
                        "  [{label}] {}",
                        result.error_message.unwrap_or_default()
                    );
                }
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
