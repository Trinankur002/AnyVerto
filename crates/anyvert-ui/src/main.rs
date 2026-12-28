use anyvert_app::{
    AnyvertService, ExternalToolStatus, HistoryRecord, LocalStore, RenameItem, apply_rename_plan,
    combine_images_to_pdf, create_zip, discover_all_external_tools, extract_container_media,
    find_duplicates, merge_csv_files, merge_pdfs, merge_text_files, now_timestamp_display,
    plan_sequential_rename, split_pdf_pages, strip_pdf_metadata, undo_rename_plan,
};
use anyvert_core::{
    CollisionPolicy, ConversionOptions, FileEntry, FileFormat, FormatCategory, JobStatus,
    OutputPolicy, ProgressEvent, WarningSeverity, model::format_bytes, plan_output_path,
};
use anyvert_win::{reveal_in_explorer, start_ipc_server, try_forward_to_running_instance};
use gpui::{
    App, Bounds, Context, ExternalPaths, PathPromptOptions, Render, SharedString, Window,
    WindowBounds, WindowOptions, div, prelude::*, px, rgb, size,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

const QUALITY_PRESETS: &[u8] = &[60, 75, 85, 92, 100];
const RESIZE_PRESETS: &[Option<u32>] = &[None, Some(1920), Some(1280), Some(800)];
const CONCURRENCY_PRESETS: &[usize] = &[1, 2, 4];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Workspace,
    Engines,
    History,
    Settings,
}

struct AnyvertWorkspace {
    tab: ActiveTab,
    service: AnyvertService,
    store: LocalStore,
    external_tools: Vec<ExternalToolStatus>,
    entries: Vec<FileEntry>,
    output_dir: Option<PathBuf>,
    collision: CollisionPolicy,
    quality_idx: usize,
    resize_idx: usize,
    concurrency_idx: usize,
    open_format_menu_for: Option<u64>,
    is_running: bool,
    progress_done: usize,
    progress_total: usize,
    status_message: SharedString,
    cancel_flag: Option<Arc<AtomicBool>>,
    last_rename: Option<Vec<RenameItem>>,
    ipc_rx: mpsc::Receiver<Vec<PathBuf>>,
}

impl AnyvertWorkspace {
    fn new(ipc_rx: mpsc::Receiver<Vec<PathBuf>>) -> Self {
        let store = LocalStore::load_default();
        let quality_idx = QUALITY_PRESETS
            .iter()
            .position(|&q| q == store.settings.quality)
            .unwrap_or(2);
        let resize_idx = RESIZE_PRESETS
            .iter()
            .position(|&w| w == store.settings.max_width)
            .unwrap_or(0);
        let concurrency_idx = CONCURRENCY_PRESETS
            .iter()
            .position(|&c| c == store.settings.concurrency)
            .unwrap_or(1);

        let mut workspace = Self {
            tab: ActiveTab::Workspace,
            service: AnyvertService::new(),
            output_dir: store.settings.output_dir.clone(),
            collision: store.settings.collision,
            store,
            external_tools: discover_all_external_tools(),
            entries: Vec::new(),
            quality_idx,
            resize_idx,
            concurrency_idx,
            open_format_menu_for: None,
            is_running: false,
            progress_done: 0,
            progress_total: 0,
            status_message: "Drop files here or click Add Files to begin.".into(),
            cancel_flag: None,
            last_rename: None,
            ipc_rx,
        };

        let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
        if !args.is_empty() {
            workspace.import_paths(&args);
        }

        workspace
    }

    fn save_settings(&mut self) {
        self.store.settings.output_dir = self.output_dir.clone();
        self.store.settings.collision = self.collision;
        self.store.settings.quality = QUALITY_PRESETS[self.quality_idx];
        self.store.settings.max_width = RESIZE_PRESETS[self.resize_idx];
        self.store.settings.concurrency = CONCURRENCY_PRESETS[self.concurrency_idx];
        let _ = self.store.save_settings();
    }

    fn start_ipc_polling(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                let ok = this
                    .update(cx, |view, cx| {
                        let mut incoming = Vec::new();
                        while let Ok(paths) = view.ipc_rx.try_recv() {
                            incoming.extend(paths);
                        }
                        if !incoming.is_empty() {
                            view.tab = ActiveTab::Workspace;
                            view.import_paths(&incoming);
                            cx.notify();
                        }
                    })
                    .is_ok();
                if !ok {
                    break;
                }
            }
        })
        .detach();
    }

    fn import_paths(&mut self, paths: &[PathBuf]) {
        let mut added = 0usize;
        let mut skipped_dup = 0usize;
        let mut errors = 0usize;
        let mut last_err = String::new();

        for path in paths {
            if self.entries.iter().any(|e| e.path == *path) {
                skipped_dup += 1;
                continue;
            }
            match self.service.import_file(path) {
                Ok(entry) => {
                    self.entries.push(entry);
                    added += 1;
                }
                Err(err) => {
                    errors += 1;
                    last_err = err.to_string();
                }
            }
        }

        if errors > 0 {
            self.status_message =
                format!("Added {added} file(s); {errors} failed ({last_err}).").into();
        } else if skipped_dup > 0 {
            self.status_message =
                format!("Added {added} file(s); {skipped_dup} already imported.").into();
        } else {
            self.status_message = format!("Added {added} file(s). Ready.").into();
        }
    }

    fn set_entry_format(&mut self, file_id: u64, format: FileFormat) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == file_id) {
            entry.target_format = Some(format);
            entry.status = JobStatus::Ready;
            self.status_message =
                format!("Set {} → {}.", entry.filename, format.display_name()).into();
        }
        self.open_format_menu_for = None;
    }

    fn apply_global_format(&mut self, target: FileFormat) {
        let (applied, incompatible) = self.service.apply_global_format(&mut self.entries, target);
        if incompatible > 0 {
            self.status_message = format!(
                "Applied {} to {applied} compatible file(s); {incompatible} incompatible file(s) left unchanged.",
                target.display_name()
            )
            .into();
        } else {
            self.status_message = format!(
                "Applied {} to {applied} selected file(s).",
                target.display_name()
            )
            .into();
        }
        self.open_format_menu_for = None;
    }

    fn run_smart_action(&mut self, action_id: &'static str, cx: &mut Context<Self>) {
        match action_id {
            "images-convert-webp" => {
                self.apply_global_format(FileFormat::WebP);
            }
            "images-to-pdf" => {
                let sources: Vec<PathBuf> = self
                    .entries
                    .iter()
                    .filter(|e| e.selected && e.detected_format.category() == FormatCategory::Image)
                    .map(|e| e.path.clone())
                    .collect();
                if sources.len() < 2 {
                    self.status_message = "Select at least 2 images to combine into PDF.".into();
                    return;
                }
                let policy = OutputPolicy {
                    output_dir: self.output_dir.clone(),
                    collision: self.collision,
                    protect_source: true,
                };
                let seed = sources[0].clone();
                let planned = match plan_output_path(&seed, FileFormat::Pdf, &policy, &[]) {
                    Ok(p) => p,
                    Err(err) => {
                        self.status_message = format!("PDF plan failed: {err}").into();
                        return;
                    }
                };
                match combine_images_to_pdf(
                    &sources,
                    &planned.path,
                    QUALITY_PRESETS[self.quality_idx],
                    RESIZE_PRESETS[self.resize_idx],
                    self.collision == CollisionPolicy::Overwrite,
                ) {
                    Ok((size, warnings)) => {
                        self.store.record_history(HistoryRecord {
                            timestamp: now_timestamp_display(),
                            source_path: format!("{} images merged", sources.len()),
                            output_path: Some(planned.path.display().to_string()),
                            target_format: "PDF".to_string(),
                            status: JobStatus::Succeeded,
                            output_size_bytes: Some(size),
                            error_message: None,
                        });
                        let warn_suffix = if warnings.is_empty() {
                            String::new()
                        } else {
                            format!(" ({} warning(s))", warnings.len())
                        };
                        self.status_message = format!(
                            "Merged {} images → {} ({}){warn_suffix}",
                            sources.len(),
                            planned.path.display(),
                            format_bytes(size)
                        )
                        .into();
                    }
                    Err(err) => {
                        self.status_message = format!("Combine PDF failed: {err}").into();
                    }
                }
            }
            "merge-csv" => {
                let sources: Vec<PathBuf> = self
                    .entries
                    .iter()
                    .filter(|e| e.selected && e.detected_format == FileFormat::Csv)
                    .map(|e| e.path.clone())
                    .collect();
                let policy = OutputPolicy {
                    output_dir: self.output_dir.clone(),
                    collision: self.collision,
                    protect_source: true,
                };
                if let Some(seed) = sources.first()
                    && let Ok(planned) = plan_output_path(seed, FileFormat::Csv, &policy, &[])
                {
                    match merge_csv_files(
                        &sources,
                        &planned.path,
                        true,
                        self.collision == CollisionPolicy::Overwrite,
                    ) {
                        Ok(size) => {
                            self.status_message = format!(
                                "Merged {} CSVs → {} ({})",
                                sources.len(),
                                planned.path.display(),
                                format_bytes(size)
                            )
                            .into();
                        }
                        Err(err) => self.status_message = format!("CSV merge failed: {err}").into(),
                    }
                }
            }
            "merge-text" => {
                let sources: Vec<PathBuf> = self
                    .entries
                    .iter()
                    .filter(|e| {
                        e.selected
                            && matches!(e.detected_format, FileFormat::Text | FileFormat::Markdown)
                    })
                    .map(|e| e.path.clone())
                    .collect();
                let policy = OutputPolicy {
                    output_dir: self.output_dir.clone(),
                    collision: self.collision,
                    protect_source: true,
                };
                if let Some(seed) = sources.first()
                    && let Ok(planned) = plan_output_path(seed, FileFormat::Text, &policy, &[])
                {
                    match merge_text_files(
                        &sources,
                        &planned.path,
                        self.collision == CollisionPolicy::Overwrite,
                    ) {
                        Ok(size) => {
                            self.status_message = format!(
                                "Merged {} text files → {} ({})",
                                sources.len(),
                                planned.path.display(),
                                format_bytes(size)
                            )
                            .into();
                        }
                        Err(err) => {
                            self.status_message = format!("Text merge failed: {err}").into()
                        }
                    }
                }
            }
            "pdf-merge" => {
                let sources: Vec<PathBuf> = self
                    .entries
                    .iter()
                    .filter(|e| e.selected && e.detected_format == FileFormat::Pdf)
                    .map(|e| e.path.clone())
                    .collect();
                let policy = OutputPolicy {
                    output_dir: self.output_dir.clone(),
                    collision: self.collision,
                    protect_source: true,
                };
                if let Some(seed) = sources.first()
                    && let Ok(planned) = plan_output_path(seed, FileFormat::Pdf, &policy, &[])
                {
                    match merge_pdfs(
                        &sources,
                        &planned.path,
                        self.collision == CollisionPolicy::Overwrite,
                    ) {
                        Ok(size) => {
                            self.status_message = format!(
                                "Merged {} PDFs → {} ({})",
                                sources.len(),
                                planned.path.display(),
                                format_bytes(size)
                            )
                            .into();
                        }
                        Err(err) => self.status_message = format!("PDF merge failed: {err}").into(),
                    }
                }
            }
            "pdf-strip-meta" => {
                let sources: Vec<PathBuf> = self
                    .entries
                    .iter()
                    .filter(|e| e.selected && e.detected_format == FileFormat::Pdf)
                    .map(|e| e.path.clone())
                    .collect();
                let policy = OutputPolicy {
                    output_dir: self.output_dir.clone(),
                    collision: self.collision,
                    protect_source: true,
                };
                let mut ok_n = 0usize;
                for src in sources {
                    if let Ok(planned) = plan_output_path(&src, FileFormat::Pdf, &policy, &[])
                        && strip_pdf_metadata(&src, &planned.path, false).is_ok()
                    {
                        ok_n += 1;
                    }
                }
                self.status_message = format!("Stripped metadata from {ok_n} PDF(s).").into();
            }
            "pdf-split" => {
                let sources: Vec<PathBuf> = self
                    .entries
                    .iter()
                    .filter(|e| e.selected && e.detected_format == FileFormat::Pdf)
                    .map(|e| e.path.clone())
                    .collect();
                let mut total_pages = 0usize;
                for src in sources {
                    let out_dir = self
                        .output_dir
                        .clone()
                        .unwrap_or_else(|| {
                            src.parent()
                                .unwrap_or(std::path::Path::new("."))
                                .to_path_buf()
                        })
                        .join("split_pages");
                    if let Ok(pages) = split_pdf_pages(&src, &out_dir) {
                        total_pages += pages.len();
                    }
                }
                self.status_message =
                    format!("Split PDF(s) into {total_pages} single-page file(s).").into();
            }
            "office-extract-media" => {
                let sources: Vec<PathBuf> = self
                    .entries
                    .iter()
                    .filter(|e| {
                        e.selected
                            && matches!(
                                e.detected_format,
                                FileFormat::Docx
                                    | FileFormat::Pptx
                                    | FileFormat::Xlsx
                                    | FileFormat::Odt
                            )
                    })
                    .map(|e| e.path.clone())
                    .collect();
                let mut total = 0usize;
                for src in sources {
                    let out_dir = self
                        .output_dir
                        .clone()
                        .unwrap_or_else(|| {
                            src.parent()
                                .unwrap_or(std::path::Path::new("."))
                                .to_path_buf()
                        })
                        .join("extracted_media");
                    if let Ok(n) = extract_container_media(&src, &out_dir) {
                        total += n;
                    }
                }
                self.status_message = format!("Extracted {total} embedded media file(s).").into();
            }
            "zip-selected" => {
                let sources: Vec<PathBuf> = self
                    .entries
                    .iter()
                    .filter(|e| e.selected)
                    .map(|e| e.path.clone())
                    .collect();
                let policy = OutputPolicy {
                    output_dir: self.output_dir.clone(),
                    collision: self.collision,
                    protect_source: true,
                };
                if let Some(seed) = sources.first()
                    && let Ok(planned) = plan_output_path(seed, FileFormat::Zip, &policy, &[])
                {
                    match create_zip(&sources, &planned.path) {
                        Ok(()) => {
                            self.status_message = format!(
                                "Created ZIP with {} file(s) → {}",
                                sources.len(),
                                planned.path.display()
                            )
                            .into();
                        }
                        Err(err) => self.status_message = format!("ZIP failed: {err}").into(),
                    }
                }
            }
            _ => {}
        }
        cx.notify();
    }

    fn run_find_duplicates(&mut self) {
        let paths: Vec<PathBuf> = self.entries.iter().map(|e| e.path.clone()).collect();
        if paths.len() < 2 {
            self.status_message = "Import at least 2 files to check for duplicates.".into();
            return;
        }
        match find_duplicates(&paths) {
            Ok(groups) if groups.is_empty() => {
                self.status_message =
                    format!("No exact duplicates found across {} file(s).", paths.len()).into();
            }
            Ok(groups) => {
                let mut total_dup_files = 0usize;
                let mut reclaim = 0u64;
                for g in &groups {
                    total_dup_files += g.paths.len() - 1;
                    reclaim += g.size_bytes * (g.paths.len() as u64 - 1);
                    for extra in g.paths.iter().skip(1) {
                        if let Some(entry) = self.entries.iter_mut().find(|e| e.path == *extra) {
                            entry.selected = false;
                        }
                    }
                }
                self.status_message = format!(
                    "Found {} duplicate group(s) ({total_dup_files} extra file(s), ~{}). Extras deselected.",
                    groups.len(),
                    format_bytes(reclaim)
                )
                .into();
            }
            Err(err) => {
                self.status_message = format!("Duplicate scan failed: {err}").into();
            }
        }
    }

    fn run_sequential_rename(&mut self) {
        let paths: Vec<PathBuf> = self
            .entries
            .iter()
            .filter(|e| e.selected)
            .map(|e| e.path.clone())
            .collect();
        if paths.is_empty() {
            self.status_message = "Select files to rename sequentially.".into();
            return;
        }
        let plan = plan_sequential_rename(&paths, "anyvert", 1, 3);
        match apply_rename_plan(&plan) {
            Ok(applied) => {
                for item in &applied {
                    if let Some(entry) = self.entries.iter_mut().find(|e| e.path == item.original) {
                        entry.path = item.target.clone();
                        entry.filename = item
                            .target
                            .file_name()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_default();
                    }
                }
                let count = applied.len();
                self.last_rename = Some(applied);
                self.status_message = format!("Renamed {count} file(s) sequentially.").into();
            }
            Err(err) => {
                self.status_message = format!("Rename failed: {err}").into();
            }
        }
    }

    fn undo_last_rename(&mut self) {
        let Some(applied) = self.last_rename.take() else {
            return;
        };
        match undo_rename_plan(&applied) {
            Ok(()) => {
                for item in &applied {
                    if let Some(entry) = self.entries.iter_mut().find(|e| e.path == item.target) {
                        entry.path = item.original.clone();
                        entry.filename = item
                            .original
                            .file_name()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_default();
                    }
                }
                self.status_message = format!("Undid rename for {} file(s).", applied.len()).into();
            }
            Err(err) => {
                self.status_message = format!("Undo rename failed: {err}").into();
            }
        }
    }

    fn start_conversion(&mut self, cx: &mut Context<Self>) {
        if self.is_running {
            return;
        }
        self.open_format_menu_for = None;

        let options = ConversionOptions {
            quality: Some(QUALITY_PRESETS[self.quality_idx]),
            width: RESIZE_PRESETS[self.resize_idx],
            height: None,
            preserve_aspect: true,
        };
        let policy = OutputPolicy {
            output_dir: self.output_dir.clone(),
            collision: self.collision,
            protect_source: true,
        };
        let concurrency = CONCURRENCY_PRESETS[self.concurrency_idx];

        let mut jobs = Vec::new();
        let mut skipped_no_target = 0usize;
        for entry in self.entries.iter_mut().filter(|e| e.selected) {
            if let Some(target) = entry.target_format {
                entry.status = JobStatus::Queued;
                entry.error_message = None;
                jobs.push(AnyvertService::build_job(
                    entry,
                    target,
                    options.clone(),
                    policy.clone(),
                ));
            } else {
                skipped_no_target += 1;
            }
        }

        if jobs.is_empty() {
            self.status_message = if skipped_no_target > 0 {
                "No selected files have a compatible output format.".into()
            } else {
                "Select at least one file to convert.".into()
            };
            cx.notify();
            return;
        }

        let cancel_flag = Arc::new(AtomicBool::new(false));
        self.cancel_flag = Some(Arc::clone(&cancel_flag));
        self.is_running = true;
        self.progress_done = 0;
        self.progress_total = jobs.len();
        self.status_message = format!(
            "Converting {} file(s) with {concurrency} worker(s)...",
            jobs.len()
        )
        .into();
        cx.notify();

        let (tx, rx) = mpsc::channel::<ProgressEvent>();
        let worker_cancel = Arc::clone(&cancel_flag);
        std::thread::spawn(move || {
            let svc = AnyvertService::new();
            svc.execute_batch_parallel(&jobs, concurrency, &worker_cancel, |event| {
                let _ = tx.send(event);
            });
        });

        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(40))
                    .await;

                let mut batch = Vec::new();
                let mut disconnected = false;
                loop {
                    match rx.try_recv() {
                        Ok(ev) => batch.push(ev),
                        Err(mpsc::TryRecvError::Empty) => break,
                        Err(mpsc::TryRecvError::Disconnected) => {
                            disconnected = true;
                            break;
                        }
                    }
                }

                if !batch.is_empty() || disconnected {
                    let keep_going = this
                        .update(cx, |view, cx| {
                            for event in batch {
                                view.apply_progress_event(event);
                            }
                            if disconnected && view.is_running {
                                view.is_running = false;
                                view.cancel_flag = None;
                            }
                            cx.notify();
                            view.is_running
                        })
                        .unwrap_or(false);

                    if !keep_going || disconnected {
                        break;
                    }
                }
            }
        })
        .detach();
    }

    fn apply_progress_event(&mut self, event: ProgressEvent) {
        match event {
            ProgressEvent::BatchStarted { total } => {
                self.progress_total = total;
                self.progress_done = 0;
            }
            ProgressEvent::JobStarted {
                file_id, filename, ..
            } => {
                if let Some(entry) = self.entries.iter_mut().find(|e| e.id == file_id) {
                    entry.status = JobStatus::Running;
                }
                self.status_message = format!("Converting {filename}...").into();
            }
            ProgressEvent::JobFinished { total, result, .. } => {
                self.progress_done += 1;
                self.progress_total = total;
                let mut target_label = "—".to_string();
                if let Some(entry) = self.entries.iter_mut().find(|e| e.id == result.file_id) {
                    target_label = entry
                        .target_format
                        .map(|f| f.display_name().to_string())
                        .unwrap_or_else(|| "—".to_string());
                    entry.status = result.status;
                    entry.output_path = result.output_path.clone();
                    entry.output_size_bytes = result.output_size_bytes;
                    entry.error_message = result.error_message.clone();
                    for w in result.warnings {
                        if !entry
                            .warnings
                            .iter()
                            .any(|existing| existing.code == w.code)
                        {
                            entry.warnings.push(w);
                        }
                    }
                }
                self.store.record_history(HistoryRecord {
                    timestamp: now_timestamp_display(),
                    source_path: result.source_path.display().to_string(),
                    output_path: result.output_path.map(|p| p.display().to_string()),
                    target_format: target_label,
                    status: result.status,
                    output_size_bytes: result.output_size_bytes,
                    error_message: result.error_message,
                });
            }
            ProgressEvent::BatchFinished {
                succeeded,
                failed,
                skipped,
                cancelled,
            } => {
                self.is_running = false;
                self.cancel_flag = None;
                self.status_message = format!(
                    "Finished: {succeeded} done, {failed} failed, {skipped} skipped, {cancelled} cancelled."
                )
                .into();
            }
        }
    }

    fn request_cancel(&mut self, cx: &mut Context<Self>) {
        if let Some(flag) = &self.cancel_flag {
            flag.store(true, Ordering::Relaxed);
            self.status_message = "Cancelling after current step...".into();
            cx.notify();
        }
    }

    fn render_workspace_tab(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let selected_count = self.entries.iter().filter(|e| e.selected).count();
        let global_options = self.service.global_format_options(&self.entries);
        let smart_actions = anyvert_app::evaluate_smart_actions(&self.entries);
        let all_selected = !self.entries.is_empty() && selected_count == self.entries.len();

        let quality = QUALITY_PRESETS[self.quality_idx];
        let resize_label = RESIZE_PRESETS[self.resize_idx]
            .map(|w| format!("Max {w}px"))
            .unwrap_or_else(|| "Original".to_string());
        let workers = CONCURRENCY_PRESETS[self.concurrency_idx];

        div()
            .flex()
            .flex_col()
            .flex_1()
            .overflow_hidden()
            // Toolbar
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_5()
                    .py_2()
                    .border_b_1()
                    .border_color(rgb(0x20242e))
                    .bg(rgb(0x141720))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x9ca3af))
                                    .child("Set selected:"),
                            )
                            .children(if global_options.is_empty() {
                                vec![
                                    div()
                                        .id("global-none")
                                        .text_xs()
                                        .text_color(rgb(0x6b7280))
                                        .child("No compatible targets")
                                        .into_any_element(),
                                ]
                            } else {
                                global_options
                                    .into_iter()
                                    .map(|opt| {
                                        let fmt = opt.format;
                                        let label = format!(
                                            "{} ({}/{})",
                                            fmt.display_name(),
                                            opt.compatible_count,
                                            opt.total_selected
                                        );
                                        button(
                                            SharedString::from(format!(
                                                "global-fmt-{}",
                                                fmt.extension()
                                            )),
                                            label,
                                            0x1e293b,
                                            0x93c5fd,
                                        )
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.apply_global_format(fmt);
                                            cx.notify();
                                        }))
                                        .into_any_element()
                                    })
                                    .collect()
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                button("btn-q", format!("Q: {quality}"), 0x202532, 0xd1d5db)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.quality_idx =
                                            (this.quality_idx + 1) % QUALITY_PRESETS.len();
                                        this.save_settings();
                                        cx.notify();
                                    })),
                            )
                            .child(
                                button("btn-rsz", resize_label, 0x202532, 0xd1d5db).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.resize_idx =
                                            (this.resize_idx + 1) % RESIZE_PRESETS.len();
                                        this.save_settings();
                                        cx.notify();
                                    }),
                                ),
                            )
                            .child(
                                button(
                                    "btn-jobs",
                                    format!("Jobs: {workers}"),
                                    0x202532,
                                    0xd1d5db,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.concurrency_idx =
                                        (this.concurrency_idx + 1) % CONCURRENCY_PRESETS.len();
                                    this.save_settings();
                                    cx.notify();
                                })),
                            ),
                    ),
            )
            // Table header
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .px_5()
                    .py_2()
                    .border_b_1()
                    .border_color(rgb(0x232733))
                    .bg(rgb(0x13161e))
                    .text_xs()
                    .text_color(rgb(0x9ca3af))
                    .child(
                        div()
                            .id("sel-all")
                            .w(px(34.0))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let target = !all_selected;
                                for e in &mut this.entries {
                                    e.selected = target;
                                }
                                cx.notify();
                            }))
                            .child(if all_selected { "[x]" } else { "[ ]" }),
                    )
                    .child(div().flex_1().child("Filename"))
                    .child(div().w(px(110.0)).child("Size"))
                    .child(div().w(px(120.0)).child("Modified"))
                    .child(div().w(px(80.0)).child("Detected"))
                    .child(div().w(px(55.0)).child("Ext"))
                    .child(div().w(px(115.0)).child("Output"))
                    .child(div().w(px(115.0)).child("Status")),
            )
            // Rows
            .child(if self.entries.is_empty() {
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap_2()
                    .child(
                        div()
                            .text_base()
                            .text_color(rgb(0x9ca3af))
                            .child("Drag & drop files here or click Add Files"),
                    )
                    .child(
                        div().text_xs().text_color(rgb(0x6b7280)).child(
                            "Built-in engines: PNG, JPEG, WebP, GIF, BMP, TIFF, ICO · Images → PDF · CSV/TXT Merge",
                        ),
                    )
                    .into_any_element()
            } else {
                div()
                    .id("file-list")
                    .flex()
                    .flex_col()
                    .flex_1()
                    .overflow_y_scroll()
                    .children(self.entries.iter().map(|entry| {
                        let id = entry.id;
                        let selected = entry.selected;
                        let menu_open = self.open_format_menu_for == Some(id);
                        let compatible = self.service.compatible_outputs(entry.detected_format);
                        let status_color = match entry.status {
                            JobStatus::Succeeded => 0x34d399,
                            JobStatus::Failed => 0xf87171,
                            JobStatus::Running => 0x60a5fa,
                            JobStatus::Skipped | JobStatus::Cancelled => 0xfbbf24,
                            _ => 0x9ca3af,
                        };
                        let has_warn = entry
                            .warnings
                            .iter()
                            .any(|w| w.severity == WarningSeverity::Warning);
                        let target_label = entry
                            .target_format
                            .map(|f| f.display_name())
                            .unwrap_or("—");
                        let size_text = match entry.output_size_bytes {
                            Some(out_sz) => format!(
                                "{} → {}",
                                format_bytes(entry.size_bytes),
                                format_bytes(out_sz)
                            ),
                            None => format_bytes(entry.size_bytes),
                        };
                        let sub_note = entry
                            .error_message
                            .clone()
                            .or_else(|| entry.warnings.first().map(|w| w.message.clone()));
                        let out_reveal = entry.output_path.clone();

                        div()
                            .flex()
                            .flex_col()
                            .px_5()
                            .py_2()
                            .border_b_1()
                            .border_color(rgb(0x1e222d))
                            .bg(if selected {
                                rgb(0x161b26)
                            } else {
                                rgb(0x111318)
                            })
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .text_sm()
                                    .child(
                                        div()
                                            .id(SharedString::from(format!("chk-{id}")))
                                            .w(px(34.0))
                                            .cursor_pointer()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if let Some(e) =
                                                    this.entries.iter_mut().find(|e| e.id == id)
                                                {
                                                    e.selected = !e.selected;
                                                    cx.notify();
                                                }
                                            }))
                                            .child(if selected { "[x]" } else { "[ ]" }),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_color(if has_warn {
                                                rgb(0xfcd34d)
                                            } else {
                                                rgb(0xe8eaed)
                                            })
                                            .child(if has_warn {
                                                format!("{} [!]", entry.filename)
                                            } else {
                                                entry.filename.clone()
                                            }),
                                    )
                                    .child(
                                        div()
                                            .w(px(110.0))
                                            .text_xs()
                                            .text_color(rgb(0x9ca3af))
                                            .child(size_text),
                                    )
                                    .child(
                                        div()
                                            .w(px(120.0))
                                            .text_xs()
                                            .text_color(rgb(0x9ca3af))
                                            .child(entry.modified_display.clone()),
                                    )
                                    .child(
                                        div()
                                            .w(px(80.0))
                                            .text_xs()
                                            .text_color(if entry.extension_matches {
                                                rgb(0x93c5fd)
                                            } else {
                                                rgb(0xfbbf24)
                                            })
                                            .child(entry.detected_format.display_name()),
                                    )
                                    .child(
                                        div()
                                            .w(px(55.0))
                                            .text_xs()
                                            .text_color(rgb(0x9ca3af))
                                            .child(format!(".{}", entry.extension)),
                                    )
                                    .child(
                                        div().w(px(115.0)).child(
                                            button(
                                                SharedString::from(format!("fmt-{id}")),
                                                format!("{target_label} ▾"),
                                                0x23293a,
                                                0xe8eaed,
                                            )
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.open_format_menu_for =
                                                    if this.open_format_menu_for == Some(id) {
                                                        None
                                                    } else {
                                                        Some(id)
                                                    };
                                                cx.notify();
                                            })),
                                        ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_2()
                                            .w(px(115.0))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(status_color))
                                                    .child(entry.status.label()),
                                            )
                                            .children(out_reveal.into_iter().map(|path| {
                                                button(
                                                    SharedString::from(format!("rev-{id}")),
                                                    "Show",
                                                    0x1f2937,
                                                    0x93c5fd,
                                                )
                                                .on_click(cx.listener(move |_this, _, _, _cx| {
                                                    let _ = reveal_in_explorer(&path);
                                                }))
                                            })),
                                    ),
                            )
                            // Per-row dropdown format popover
                            .children(if menu_open && !compatible.is_empty() {
                                vec![
                                    div()
                                        .flex()
                                        .flex_row()
                                        .flex_wrap()
                                        .gap_1()
                                        .pl(px(34.0))
                                        .pt_1p5()
                                        .children(compatible.into_iter().map(|fmt| {
                                            let is_curr = entry.target_format == Some(fmt);
                                            button(
                                                SharedString::from(format!(
                                                    "pick-{id}-{}",
                                                    fmt.extension()
                                                )),
                                                fmt.display_name(),
                                                if is_curr { 0x2563eb } else { 0x1e2536 },
                                                0xffffff,
                                            )
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.set_entry_format(id, fmt);
                                                cx.notify();
                                            }))
                                        })),
                                ]
                            } else {
                                Vec::new()
                            })
                            .children(sub_note.into_iter().map(|note| {
                                div()
                                    .pl(px(34.0))
                                    .pt_0p5()
                                    .text_xs()
                                    .text_color(if entry.error_message.is_some() {
                                        rgb(0xf87171)
                                    } else {
                                        rgb(0xfbbf24)
                                    })
                                    .child(note)
                            }))
                    }))
                    .into_any_element()
            })
            // Smart Actions + Sequential Rename strip
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_5()
                    .py_1p5()
                    .border_t_1()
                    .border_color(rgb(0x20242e))
                    .bg(rgb(0x13161e))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(0x9ca3af))
                                    .child("Smart Actions:"),
                            )
                            .children(smart_actions.into_iter().map(|act| {
                                let act_id = act.id;
                                if act.available {
                                    button(
                                        SharedString::from(format!("sa-{act_id}")),
                                        act.label,
                                        0x1e293b,
                                        0x93c5fd,
                                    )
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.run_smart_action(act_id, cx);
                                    }))
                                    .into_any_element()
                                } else {
                                    div()
                                        .px_2()
                                        .py_0p5()
                                        .rounded_sm()
                                        .bg(rgb(0x1a1e28))
                                        .text_xs()
                                        .text_color(rgb(0x6b7280))
                                        .child(format!(
                                            "{} ({})",
                                            act.label,
                                            act.requirement_note.unwrap_or("Unavailable")
                                        ))
                                        .into_any_element()
                                }
                            })),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_2()
                            .child(
                                button("btn-dedup", "Find Dupes", 0x202532, 0xd1d5db).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.run_find_duplicates();
                                        cx.notify();
                                    }),
                                ),
                            )
                            .child(
                                button("btn-seq-ren", "Rename 001..", 0x202532, 0xd1d5db)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.run_sequential_rename();
                                        cx.notify();
                                    })),
                            )
                            .children(self.last_rename.as_ref().map(|_| {
                                button("btn-undo-ren", "Undo Rename", 0x3b2a1a, 0xfcd34d).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.undo_last_rename();
                                        cx.notify();
                                    }),
                                )
                            })),
                    ),
            )
    }

    fn render_engines_tab(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let descriptors = self.service.engine_descriptors();
        div()
            .id("engines-tab")
            .flex()
            .flex_col()
            .flex_1()
            .overflow_y_scroll()
            .p_5()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_base()
                            .text_color(rgb(0xffffff))
                            .child("Engine Registry & External Tools"),
                    )
                    .child(
                        button("btn-rescan-eng", "Rescan System", 0x2563eb, 0xffffff).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.service.refresh_engines();
                                this.external_tools = discover_all_external_tools();
                                this.status_message =
                                    "Rescanned PATH and standard install folders.".into();
                                cx.notify();
                            }),
                        ),
                    ),
            )
            .children(descriptors.into_iter().map(|desc| {
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(0x161922))
                    .border_1()
                    .border_color(rgb(0x262a34))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_between()
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(rgb(0xffffff))
                                    .child(format!("{} ({})", desc.name, desc.version)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(if desc.available {
                                        rgb(0x34d399)
                                    } else {
                                        rgb(0xfbbf24)
                                    })
                                    .child(if desc.available {
                                        "Available"
                                    } else {
                                        "Not detected"
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(0x9ca3af))
                            .child(format!("License: {}", desc.license)),
                    )
                    .children(
                        desc.limitations
                            .into_iter()
                            .map(|lim| div().text_xs().text_color(rgb(0x6b7280)).child(lim)),
                    )
            }))
            .child(
                div()
                    .pt_2()
                    .text_sm()
                    .text_color(rgb(0xd1d5db))
                    .child("Optional Unbundled CLI Install Commands"),
            )
            .children(self.external_tools.iter().map(|tool| {
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(0x141720))
                    .border_1()
                    .border_color(rgb(0x20242e))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .justify_between()
                            .child(div().text_xs().text_color(rgb(0xe8eaed)).child(tool.name))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(if tool.executable.is_some() {
                                        rgb(0x34d399)
                                    } else {
                                        rgb(0x9ca3af)
                                    })
                                    .child(
                                        tool.executable
                                            .as_ref()
                                            .map(|p| p.display().to_string())
                                            .unwrap_or_else(|| tool.install_hint.to_string()),
                                    ),
                            ),
                    )
                    .child(div().text_xs().text_color(rgb(0x6b7280)).child(tool.notes))
            }))
    }

    fn render_history_tab(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("history-tab")
            .flex()
            .flex_col()
            .flex_1()
            .overflow_y_scroll()
            .p_5()
            .gap_2()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .child(
                        div()
                            .text_base()
                            .text_color(rgb(0xffffff))
                            .child(format!("Conversion History ({})", self.store.history.len())),
                    )
                    .child(
                        button("btn-clr-hist", "Clear History", 0x262b38, 0xd1d5db).on_click(
                            cx.listener(|this, _, _, cx| {
                                let _ = this.store.clear_history();
                                this.status_message = "Cleared conversion history.".into();
                                cx.notify();
                            }),
                        ),
                    ),
            )
            .children(if self.store.history.is_empty() {
                vec![
                    div()
                        .id("hist-empty")
                        .text_sm()
                        .text_color(rgb(0x6b7280))
                        .child("No conversions recorded yet.")
                        .into_any_element(),
                ]
            } else {
                self.store
                    .history
                    .iter()
                    .enumerate()
                    .map(|(i, rec)| {
                        let out_opt = rec.output_path.clone().map(PathBuf::from);
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .p_2()
                            .rounded_sm()
                            .bg(rgb(0x161922))
                            .text_xs()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
                                    .child(div().text_color(rgb(0xe8eaed)).child(format!(
                                        "{} → {}",
                                        rec.source_path, rec.target_format
                                    )))
                                    .child(div().text_color(rgb(0x6b7280)).child(format!(
                                            "{} · {}{}",
                                            rec.timestamp,
                                            rec.status.label(),
                                            rec.output_size_bytes
                                                .map(|s| format!(" · {}", format_bytes(s)))
                                                .unwrap_or_default()
                                        ))),
                            )
                            .children(out_opt.into_iter().map(|p| {
                                button(
                                    SharedString::from(format!("hrev-{i}")),
                                    "Show",
                                    0x1f2937,
                                    0x93c5fd,
                                )
                                .on_click(cx.listener(
                                    move |_this, _, _, _cx| {
                                        let _ = reveal_in_explorer(&p);
                                    },
                                ))
                            }))
                            .into_any_element()
                    })
                    .collect()
            })
    }

    fn render_settings_tab(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let collision_label = match self.collision {
            CollisionPolicy::AutoRename => "Auto-rename (Safe Default)",
            CollisionPolicy::Skip => "Skip Existing",
            CollisionPolicy::Overwrite => "Overwrite (Source Protected)",
        };
        let out_text = self
            .output_dir
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Same folder as source file".to_string());

        div()
            .flex()
            .flex_col()
            .flex_1()
            .p_5()
            .gap_4()
            .child(
                div()
                    .text_base()
                    .text_color(rgb(0xffffff))
                    .child("Settings (Saved Locally)"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(0x161922))
                    .child(div().text_sm().child(format!("Output folder: {out_text}")))
                    .child(
                        button("btn-reset-out", "Use Source Folder", 0x262b38, 0xd1d5db).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.output_dir = None;
                                this.save_settings();
                                cx.notify();
                            }),
                        ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .p_3()
                    .rounded_md()
                    .bg(rgb(0x161922))
                    .child(div().text_sm().child(format!("Conflict policy: {collision_label}")))
                    .child(
                        button("btn-cyc-col", "Toggle", 0x262b38, 0xd1d5db).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.collision = match this.collision {
                                    CollisionPolicy::AutoRename => CollisionPolicy::Skip,
                                    CollisionPolicy::Skip => CollisionPolicy::AutoRename,
                                    CollisionPolicy::Overwrite => CollisionPolicy::AutoRename,
                                };
                                this.save_settings();
                                cx.notify();
                            },
                        )),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(0x9ca3af))
                    .child("Explorer integration is opt-in only. Run scripts\\install-context-menu.ps1 manually to enable SendTo or per-user Explorer menu."),
            )
    }
}

impl Render for AnyvertWorkspace {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let active_engines = self
            .service
            .engine_descriptors()
            .iter()
            .filter(|e| e.available)
            .count();
        let selected_count = self.entries.iter().filter(|e| e.selected).count();
        let output_label = self
            .output_dir
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Same folder as source".to_string());
        let progress_pct = if self.progress_total > 0 {
            (self.progress_done as f32 / self.progress_total as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let body = match self.tab {
            ActiveTab::Workspace => self.render_workspace_tab(cx).into_any_element(),
            ActiveTab::Engines => self.render_engines_tab(cx).into_any_element(),
            ActiveTab::History => self.render_history_tab(cx).into_any_element(),
            ActiveTab::Settings => self.render_settings_tab(cx).into_any_element(),
        };

        div()
            .id("anyvert-root")
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x111318))
            .text_color(rgb(0xe8eaed))
            .on_drop::<ExternalPaths>(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.tab = ActiveTab::Workspace;
                this.import_paths(paths.paths());
                cx.notify();
            }))
            // Header
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_5()
                    .py_3()
                    .border_b_1()
                    .border_color(rgb(0x262a34))
                    .bg(rgb(0x161922))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(div().text_lg().text_color(rgb(0xffffff)).child("Anyvert"))
                            .child(
                                div()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgb(0x232a3b))
                                    .text_xs()
                                    .text_color(rgb(0x93c5fd))
                                    .child(format!("Local-First · {active_engines} engine(s)")),
                            )
                            .child(
                                div().flex().flex_row().gap_1().children(
                                    [
                                        (ActiveTab::Workspace, "Workspace", "tab-ws"),
                                        (ActiveTab::Engines, "Engines", "tab-eng"),
                                        (ActiveTab::History, "History", "tab-hist"),
                                        (ActiveTab::Settings, "Settings", "tab-set"),
                                    ]
                                    .into_iter()
                                    .map(|(tab, label, id)| {
                                        let active = self.tab == tab;
                                        button(
                                            id,
                                            label,
                                            if active { 0x2563eb } else { 0x202532 },
                                            if active { 0xffffff } else { 0x9ca3af },
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.tab = tab;
                                                cx.notify();
                                            }),
                                        )
                                    }),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_2()
                            .child(
                                button("btn-add-files", "Add Files", 0x2563eb, 0xffffff).on_click(
                                    cx.listener(|_this, _, _, cx| {
                                        let rx = cx.prompt_for_paths(PathPromptOptions {
                                            files: true,
                                            directories: false,
                                            multiple: true,
                                            prompt: Some("Select files to convert".into()),
                                        });
                                        cx.spawn(async move |this, cx| {
                                            if let Ok(Ok(Some(paths))) = rx.await {
                                                let _ = this.update(cx, |view, cx| {
                                                    view.tab = ActiveTab::Workspace;
                                                    view.import_paths(&paths);
                                                    cx.notify();
                                                });
                                            }
                                        })
                                        .detach();
                                    }),
                                ),
                            )
                            .child(
                                button("btn-out-dir", "Output Folder", 0x262b38, 0xe8eaed)
                                    .on_click(cx.listener(|_this, _, _, cx| {
                                        let rx = cx.prompt_for_paths(PathPromptOptions {
                                            files: false,
                                            directories: true,
                                            multiple: false,
                                            prompt: Some("Choose output folder".into()),
                                        });
                                        cx.spawn(async move |this, cx| {
                                            if let Ok(Ok(Some(paths))) = rx.await
                                                && let Some(dir) = paths.into_iter().next()
                                            {
                                                let _ = this.update(cx, |view, cx| {
                                                    view.output_dir = Some(dir);
                                                    view.save_settings();
                                                    cx.notify();
                                                });
                                            }
                                        })
                                        .detach();
                                    })),
                            )
                            .child(button("btn-clear", "Clear", 0x262b38, 0x9ca3af).on_click(
                                cx.listener(|this, _, _, cx| {
                                    if !this.is_running {
                                        this.entries.clear();
                                        this.open_format_menu_for = None;
                                        this.progress_done = 0;
                                        this.progress_total = 0;
                                        this.status_message =
                                            "Cleared. Drop files or click Add Files.".into();
                                        cx.notify();
                                    }
                                }),
                            )),
                    ),
            )
            // Main tab body
            .child(body)
            // Footer
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .px_5()
                    .py_3()
                    .border_t_1()
                    .border_color(rgb(0x262a34))
                    .bg(rgb(0x161922))
                    .child(
                        div()
                            .w_full()
                            .h(px(4.0))
                            .rounded_sm()
                            .bg(rgb(0x262b38))
                            .child(
                                div()
                                    .h_full()
                                    .rounded_sm()
                                    .bg(rgb(0x10b981))
                                    .w(gpui::relative(progress_pct)),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0xd1d5db))
                                            .child(self.status_message.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0x6b7280))
                                            .child(format!("Output: {output_label}")),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap_2()
                                    .children(if self.is_running {
                                        vec![
                                            button("btn-cancel", "Cancel", 0xb91c1c, 0xffffff)
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.request_cancel(cx);
                                                }))
                                                .into_any_element(),
                                        ]
                                    } else {
                                        vec![
                                            button(
                                                "btn-convert",
                                                format!("Convert ({selected_count})"),
                                                0x10b981,
                                                0x062016,
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.start_conversion(cx);
                                            }))
                                            .into_any_element(),
                                        ]
                                    }),
                            ),
                    ),
            )
    }
}

fn button(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    bg_hex: u32,
    fg_hex: u32,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .px_3()
        .py_1()
        .rounded_md()
        .bg(rgb(bg_hex))
        .text_xs()
        .text_color(rgb(fg_hex))
        .cursor_pointer()
        .child(label.into())
}

fn main() {
    // Coalesce multi-file Explorer launches into the already-running instance via named pipe.
    let cli_paths: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if !cli_paths.is_empty() && try_forward_to_running_instance(&cli_paths) {
        return;
    }

    let (ipc_tx, ipc_rx) = mpsc::channel();
    start_ipc_server(ipc_tx);

    gpui_platform::application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1080.0), px(680.0)), cx);
        let ipc_rx = ipc_rx;
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|cx| {
                    let ws = AnyvertWorkspace::new(ipc_rx);
                    ws.start_ipc_polling(cx);
                    ws
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
