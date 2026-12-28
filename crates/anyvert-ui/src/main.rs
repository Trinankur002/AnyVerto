use anyvert_app::{AnyvertService, evaluate_smart_actions};
use anyvert_core::{
    CollisionPolicy, ConversionOptions, FileEntry, FileFormat, JobStatus, OutputPolicy,
    ProgressEvent, WarningSeverity, model::format_bytes,
};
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

struct AnyvertWorkspace {
    service: AnyvertService,
    entries: Vec<FileEntry>,
    output_dir: Option<PathBuf>,
    collision: CollisionPolicy,
    quality_idx: usize,
    resize_idx: usize,
    is_running: bool,
    progress_done: usize,
    progress_total: usize,
    status_message: SharedString,
    cancel_flag: Option<Arc<AtomicBool>>,
}

impl AnyvertWorkspace {
    fn new() -> Self {
        let mut workspace = Self {
            service: AnyvertService::new(),
            entries: Vec::new(),
            output_dir: None,
            collision: CollisionPolicy::AutoRename,
            quality_idx: 2, // 85
            resize_idx: 0,  // Original
            is_running: false,
            progress_done: 0,
            progress_total: 0,
            status_message: "Drop files here or click Add Files to begin.".into(),
            cancel_flag: None,
        };

        // Import any files passed via command-line arguments (supports future Explorer launch).
        let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
        if !args.is_empty() {
            workspace.import_paths(&args);
        }

        workspace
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
            self.status_message = format!("Added {added} file(s). Ready to convert.").into();
        }
    }

    fn cycle_entry_format(&mut self, file_id: u64) {
        let Some(entry) = self.entries.iter_mut().find(|e| e.id == file_id) else {
            return;
        };
        let compatible = self.service.compatible_outputs(entry.detected_format);
        if compatible.is_empty() {
            self.status_message = format!(
                "No available engine converts {} files yet.",
                entry.detected_format.display_name()
            )
            .into();
            return;
        }
        let next = match entry.target_format {
            Some(current) => compatible
                .iter()
                .position(|&f| f == current)
                .map(|idx| compatible[(idx + 1) % compatible.len()])
                .unwrap_or(compatible[0]),
            None => compatible[0],
        };
        entry.target_format = Some(next);
        entry.status = JobStatus::Ready;
        self.status_message = format!("Set {} → {}.", entry.filename, next.display_name()).into();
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
    }

    fn start_conversion(&mut self, cx: &mut Context<Self>) {
        if self.is_running {
            return;
        }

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
            "Converting {} file(s){}",
            jobs.len(),
            if skipped_no_target > 0 {
                format!(" ({skipped_no_target} incompatible skipped)")
            } else {
                String::new()
            }
        )
        .into();
        cx.notify();

        let (tx, rx) = mpsc::channel::<ProgressEvent>();
        let worker_cancel = Arc::clone(&cancel_flag);
        std::thread::spawn(move || {
            let svc = AnyvertService::new();
            svc.execute_batch(&jobs, &worker_cancel, |event| {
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
                file_id,
                index,
                total,
                filename,
            } => {
                if let Some(entry) = self.entries.iter_mut().find(|e| e.id == file_id) {
                    entry.status = JobStatus::Running;
                }
                self.status_message =
                    format!("Converting [{}/{}] {filename}...", index + 1, total).into();
            }
            ProgressEvent::JobFinished {
                index,
                total,
                result,
            } => {
                self.progress_done = index + 1;
                self.progress_total = total;
                if let Some(entry) = self.entries.iter_mut().find(|e| e.id == result.file_id) {
                    entry.status = result.status;
                    entry.output_path = result.output_path;
                    entry.output_size_bytes = result.output_size_bytes;
                    entry.error_message = result.error_message;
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
}

impl Render for AnyvertWorkspace {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let engine_count = self.service.engine_descriptors().len();
        let selected_count = self.entries.iter().filter(|e| e.selected).count();
        let global_options = self.service.global_format_options(&self.entries);
        let smart_actions = evaluate_smart_actions(&self.entries);
        let all_selected = !self.entries.is_empty() && selected_count == self.entries.len();

        let output_label = self
            .output_dir
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "Same folder as source".to_string());
        let quality = QUALITY_PRESETS[self.quality_idx];
        let resize_label = RESIZE_PRESETS[self.resize_idx]
            .map(|w| format!("Max {w}px"))
            .unwrap_or_else(|| "Original".to_string());
        let collision_label = match self.collision {
            CollisionPolicy::AutoRename => "Auto-rename",
            CollisionPolicy::Skip => "Skip existing",
            CollisionPolicy::Overwrite => "Overwrite",
        };

        let progress_pct = if self.progress_total > 0 {
            (self.progress_done as f32 / self.progress_total as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };

        div()
            .id("anyvert-root")
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x111318))
            .text_color(rgb(0xe8eaed))
            .on_drop::<ExternalPaths>(cx.listener(|this, paths: &ExternalPaths, _, cx| {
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
                                    .child(format!("Local-First · {engine_count} engine active")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_2()
                            .child(
                                button("btn-add-files", "Add Files", 0x2563eb, 0xffffff)
                                    .on_click(cx.listener(|_this, _, _, cx| {
                                        let rx = cx.prompt_for_paths(PathPromptOptions {
                                            files: true,
                                            directories: false,
                                            multiple: true,
                                            prompt: Some("Select files to convert".into()),
                                        });
                                        cx.spawn(async move |this, cx| {
                                            if let Ok(Ok(Some(paths))) = rx.await {
                                                let _ = this.update(cx, |view, cx| {
                                                    view.import_paths(&paths);
                                                    cx.notify();
                                                });
                                            }
                                        })
                                        .detach();
                                    })),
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
                                                    cx.notify();
                                                });
                                            }
                                        })
                                        .detach();
                                    })),
                            )
                            .child(
                                button("btn-clear", "Clear", 0x262b38, 0x9ca3af).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        if !this.is_running {
                                            this.entries.clear();
                                            this.progress_done = 0;
                                            this.progress_total = 0;
                                            this.status_message =
                                                "Cleared. Drop files or click Add Files.".into();
                                            cx.notify();
                                        }
                                    }),
                                ),
                            ),
                    ),
            )
            // Toolbar: Global format selector + quick options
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
                                    .child("Set selected to:"),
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
                                        let id = SharedString::from(format!(
                                            "global-fmt-{}",
                                            fmt.extension()
                                        ));
                                        button(id, label, 0x1e293b, 0x93c5fd)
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
                                button(
                                    "btn-quality",
                                    format!("Quality: {quality}"),
                                    0x202532,
                                    0xd1d5db,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.quality_idx =
                                        (this.quality_idx + 1) % QUALITY_PRESETS.len();
                                    cx.notify();
                                })),
                            )
                            .child(
                                button(
                                    "btn-resize",
                                    format!("Resize: {resize_label}"),
                                    0x202532,
                                    0xd1d5db,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.resize_idx = (this.resize_idx + 1) % RESIZE_PRESETS.len();
                                    cx.notify();
                                })),
                            )
                            .child(
                                button(
                                    "btn-collision",
                                    format!("On conflict: {collision_label}"),
                                    0x202532,
                                    0xd1d5db,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.collision = match this.collision {
                                        CollisionPolicy::AutoRename => CollisionPolicy::Skip,
                                        CollisionPolicy::Skip => CollisionPolicy::AutoRename,
                                        CollisionPolicy::Overwrite => CollisionPolicy::AutoRename,
                                    };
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
                    .child(div().w(px(90.0)).child("Size"))
                    .child(div().w(px(125.0)).child("Modified"))
                    .child(div().w(px(95.0)).child("Detected"))
                    .child(div().w(px(60.0)).child("Ext"))
                    .child(div().w(px(110.0)).child("Output"))
                    .child(div().w(px(95.0)).child("Status")),
            )
            // File rows or empty drop state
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
                        div()
                            .text_xs()
                            .text_color(rgb(0x6b7280))
                            .child("Phase 1 built-in engine: PNG ↔ JPEG ↔ WebP, resize, quality, magic-byte inspection"),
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
                        let name_text = if has_warn {
                            format!("{} [!]", entry.filename)
                        } else {
                            entry.filename.clone()
                        };
                        let sub_note = entry
                            .error_message
                            .clone()
                            .or_else(|| entry.warnings.first().map(|w| w.message.clone()));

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
                                            .child(name_text),
                                    )
                                    .child(
                                        div()
                                            .w(px(90.0))
                                            .text_xs()
                                            .text_color(rgb(0x9ca3af))
                                            .child(size_text),
                                    )
                                    .child(
                                        div()
                                            .w(px(125.0))
                                            .text_xs()
                                            .text_color(rgb(0x9ca3af))
                                            .child(entry.modified_display.clone()),
                                    )
                                    .child(
                                        div()
                                            .w(px(95.0))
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
                                            .w(px(60.0))
                                            .text_xs()
                                            .text_color(rgb(0x9ca3af))
                                            .child(format!(".{}", entry.extension)),
                                    )
                                    .child(
                                        div().w(px(110.0)).child(
                                            button(
                                                SharedString::from(format!("fmt-{id}")),
                                                format!("{target_label} ▾"),
                                                0x23293a,
                                                0xe8eaed,
                                            )
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.cycle_entry_format(id);
                                                cx.notify();
                                            })),
                                        ),
                                    )
                                    .child(
                                        div()
                                            .w(px(95.0))
                                            .text_xs()
                                            .text_color(rgb(status_color))
                                            .child(entry.status.label()),
                                    ),
                            )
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
            // Smart Actions strip
            .children(if smart_actions.is_empty() {
                Vec::new()
            } else {
                vec![
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .px_5()
                        .py_1p5()
                        .border_t_1()
                        .border_color(rgb(0x20242e))
                        .bg(rgb(0x13161e))
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(0x9ca3af))
                                .child("Smart Actions:"),
                        )
                        .children(smart_actions.into_iter().map(|act| {
                            let label = if act.available {
                                act.label.to_string()
                            } else {
                                format!(
                                    "{} ({})",
                                    act.label,
                                    act.requirement_note.unwrap_or("Unavailable")
                                )
                            };
                            let color = if act.available { 0x93c5fd } else { 0x6b7280 };
                            div()
                                .px_2()
                                .py_0p5()
                                .rounded_sm()
                                .bg(rgb(0x1b202c))
                                .text_xs()
                                .text_color(rgb(color))
                                .child(label)
                        })),
                ]
            })
            // Footer / progress & Convert button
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
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(980.0), px(620.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| AnyvertWorkspace::new()),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
