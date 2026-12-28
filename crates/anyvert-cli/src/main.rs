use anyvert_app::{
    AnyvertService, apply_rename_plan, combine_images_to_pdf, create_7z, create_tar, create_zip,
    extract_7z_safe, extract_tar_safe, extract_zip_safe, find_duplicates, merge_csv_files,
    merge_text_files, optimize_png_lossless, plan_sequential_rename, strip_image_metadata,
};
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
        "merge-pdf" => cmd_merge_pdf(&args[1..]),
        "merge-csv" => cmd_merge_csv(&args[1..]),
        "merge-text" => cmd_merge_text(&args[1..]),
        "rename" => cmd_rename(&args[1..]),
        "dedup" => cmd_dedup(&args[1..]),
        "archive-create" => cmd_archive_create(&args[1..]),
        "archive-extract" => cmd_archive_extract(&args[1..]),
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
        "Anyvert CLI (Local-first universal file conversion utility)\n\n\
         USAGE:\n  \
           anyvert-cli engines\n  \
           anyvert-cli inspect <file>...\n  \
           anyvert-cli convert --to <format> [--out-dir <dir>] [--quality <1-100>] [--width <px>] [--height <px>] [--jobs <1-8>] [--skip-existing | --overwrite] <file>...\n  \
           anyvert-cli merge-pdf --out <output.pdf> [--quality <1-100>] <image>...\n  \
           anyvert-cli merge-csv --out <output.csv> [--keep-headers] <file.csv>...\n  \
           anyvert-cli merge-text --out <output.txt> <file>...\n  \
           anyvert-cli rename --prefix <name> [--start <n>] [--apply] <file>...\n  \
           anyvert-cli dedup <file-or-dir>...\n  \
           anyvert-cli archive-create --out <archive.zip|7z|tar|tar.gz> <file>...\n  \
           anyvert-cli archive-extract --out-dir <dir> <archive.zip|7z|tar|tar.gz>\n  \
           anyvert-cli optimize-png [--out-dir <dir>] <image.png>...\n  \
           anyvert-cli strip-meta [--out-dir <dir>] <image.jpg|png|webp|tiff>..."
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
            "--jobs" => {
                let Some(val) = args.get(i + 1) else {
                    eprintln!("--jobs requires 1..=8.");
                    return ExitCode::FAILURE;
                };
                jobs_n = val.parse::<usize>().unwrap_or(2).clamp(1, 8);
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
    let mut out: Option<PathBuf> = None;
    let mut inputs = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--out" => {
                out = args.get(i + 1).map(PathBuf::from);
                i += 2;
            }
            p => {
                inputs.push(PathBuf::from(p));
                i += 1;
            }
        }
    }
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
    let mut out: Option<PathBuf> = None;
    let mut inputs = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--out" {
            out = args.get(i + 1).map(PathBuf::from);
            i += 2;
        } else {
            inputs.push(PathBuf::from(&args[i]));
            i += 1;
        }
    }
    let Some(out_path) = out else {
        eprintln!("Missing --out <archive.zip|7z|tar|tar.gz>");
        return ExitCode::FAILURE;
    };
    let lower = out_path.to_string_lossy().to_ascii_lowercase();
    let res = if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        create_tar(&inputs, &out_path, true)
    } else if lower.ends_with(".tar") {
        create_tar(&inputs, &out_path, false)
    } else if lower.ends_with(".7z") {
        create_7z(&inputs, &out_path)
    } else if lower.ends_with(".zip") {
        create_zip(&inputs, &out_path)
    } else {
        eprintln!("Supported pure-Rust output archives: .zip, .7z, .tar, .tar.gz");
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
    let mut out_dir: Option<PathBuf> = None;
    let mut archive: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--out-dir" {
            out_dir = args.get(i + 1).map(PathBuf::from);
            i += 2;
        } else {
            archive = Some(PathBuf::from(&args[i]));
            i += 1;
        }
    }
    let (Some(out_dir), Some(archive)) = (out_dir, archive) else {
        eprintln!("Usage: anyvert-cli archive-extract --out-dir <dir> <archive.zip|7z|tar|tar.gz>");
        return ExitCode::FAILURE;
    };
    let lower = archive.to_string_lossy().to_ascii_lowercase();
    let res = if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        extract_tar_safe(&archive, &out_dir, true)
    } else if lower.ends_with(".tar") {
        extract_tar_safe(&archive, &out_dir, false)
    } else if lower.ends_with(".7z") {
        extract_7z_safe(&archive, &out_dir)
    } else if lower.ends_with(".zip") || lower.ends_with(".cbz") {
        extract_zip_safe(&archive, &out_dir)
    } else {
        eprintln!("Supported pure-Rust archives: .zip, .cbz, .7z, .tar, .tar.gz");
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

fn cmd_optimize_png(args: &[String]) -> ExitCode {
    let (out_dir, files) = parse_out_dir_and_files(args);
    if files.is_empty() {
        eprintln!("Usage: anyvert-cli optimize-png [--out-dir <dir>] <image.png>...");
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
        eprintln!("Usage: anyvert-cli strip-meta [--out-dir <dir>] <image.jpg|png|webp|tiff>...");
        return ExitCode::FAILURE;
    }
    let policy = OutputPolicy {
        output_dir: out_dir,
        collision: CollisionPolicy::AutoRename,
        protect_source: true,
    };
    let mut exit = ExitCode::SUCCESS;
    for src in files {
        let ext = src.extension().and_then(|e| e.to_str()).unwrap_or_default();
        let fmt = FileFormat::from_extension(ext);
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
