#![cfg_attr(windows, windows_subsystem = "windows")]

mod components;
mod icons;
mod theme;
mod ui_state;
mod views;

use anyvert_app::{
    AnyvertService, AppearanceMode, ConversionPreset, HistoryRecord, LocalStore, OutputMode,
    RenameItem, SessionQueueItem, ThemePreset, apply_rename_plan, combine_images_to_pdf,
    create_cbz, create_contact_sheet, create_zip, extract_7z_safe, extract_audio_waveform,
    extract_container_media, extract_pdf_images, extract_pdf_text, extract_rar_safe,
    extract_tar_safe, extract_zip_safe, find_duplicates, inspect_audio, inspect_epub, inspect_font,
    inspect_gis, inspect_image_metadata, inspect_mesh, inspect_pdf, inspect_video_container,
    install_panic_hook, list_archive_entries, list_spreadsheet_sheets, log_error, log_info,
    logs_dir, merge_csv_files, merge_pdfs, merge_text_files, now_timestamp_display,
    optimize_png_lossless, plan_sequential_rename, rejoin_file_chunks, rotate_pdf_pages,
    split_file_chunks, split_pdf_pages, split_tiff_pages, strip_image_metadata, strip_pdf_metadata,
    undo_rename_plan, unpack_ttc_faces, verify_archive_integrity,
};
use anyvert_core::{
    CollisionPolicy, ConversionOptions, FileEntry, FileFormat, FormatCategory, JobStatus,
    OutputPolicy, ProgressEvent, model::format_bytes, plan_output_path,
};
use anyvert_win::{
    ExplorerIntegrationState, InstallKind, ModernMenuState, SystemEnvironmentState,
    clean_legacy_context_menu_hkcu, download_cli_from_github, install_context_menu_elevated,
    install_context_menu_hkcu, install_context_menu_hklm_direct, install_modern_context_menu,
    launch_uninstall, open_folder_in_explorer, probe_system_environment,
    remove_context_menu_entries, remove_context_menu_hklm_direct, remove_installed_cli,
    remove_modern_context_menu, set_dir_in_user_path, start_ipc_server,
    try_acquire_single_instance, try_forward_to_running_instance,
    try_forward_to_running_instance_with_retry,
};
use components::{
    ActiveSlider, Toast, ToastKind, danger_btn, dropdown_option, floating_menu,
    glass_ambient_backdrop, icon_btn, nav_item, primary_btn, progress_rail, secondary_btn,
    section_label, toast_banner,
};
use gpui::{
    App, Bounds, Context, ExternalPaths, FocusHandle, FontWeight, MouseButton, MouseMoveEvent,
    MouseUpEvent, PathPromptOptions, Pixels, Render, SharedString, TitlebarOptions, Window,
    WindowBounds, WindowOptions, div, linear_color_stop, linear_gradient, prelude::*, px, size,
};
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;
use theme::{colors, metrics, shadows};
use ui_state::{
    DeepInspectData, PaletteCommand, TOOLBOX_TOOLS, ToolboxCategory, filter_palette_commands,
    filter_toolbox_tools, supports_deep_inspection,
};

pub const RESIZE_PRESETS: &[(Option<u32>, &str, &str)] = &[
    (None, "Original size", "No scaling"),
    (Some(3840), "4K · 3840px", "Ultra HD"),
    (Some(1920), "1920px", "Full HD"),
    (Some(1280), "1280px", "Standard HD"),
    (Some(800), "800px", "Web / Email"),
    (Some(640), "640px", "Compact"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivePage {
    Home,
    Workspace,
    Toolbox,
    History,
    Settings,
    About,
}

pub struct AnyvertApp {
    pub page: ActivePage,
    pub service: AnyvertService,
    pub store: LocalStore,
    pub entries: Vec<FileEntry>,
    pub active_entry_id: Option<u64>,
    pub per_file_options: HashMap<u64, ConversionOptions>,
    pub sheet_cache: HashMap<u64, Vec<String>>,
    pub sheet_pending: HashSet<u64>,
    pub deep_inspect_cache: HashMap<u64, DeepInspectData>,
    pub deep_inspect_pending: HashSet<u64>,
    pub toolbox_category: ToolboxCategory,
    pub toolbox_query: String,
    pub toolbox_search_focused: bool,
    pub toolbox_selected_tool: &'static str,
    pub toolbox_running: bool,
    pub toolbox_target_path: Option<PathBuf>,
    pub toolbox_result: Option<DeepInspectData>,
    pub palette_open: bool,
    pub palette_query: String,
    pub palette_selected_idx: usize,
    pub focus_handle: FocusHandle,
    pub preset_name_draft: String,
    pub preset_input_focused: bool,
    pub output_dir: Option<PathBuf>,
    pub output_mode: OutputMode,
    pub theme_preset: ThemePreset,
    pub appearance_mode: AppearanceMode,
    pub env_state: SystemEnvironmentState,
    pub env_refreshing: bool,
    pub show_first_run_prompt: bool,
    pub confirm_uninstall: bool,
    pub confirm_cli_remove: bool,
    pub confirm_ctx_migrate: bool,
    pub confirm_modern_migrate: bool,
    pub modern_menu_busy: bool,
    pub cli_installing: bool,
    pub collision: CollisionPolicy,
    pub quality: u8,
    pub resize_idx: usize,
    pub workers: usize,
    pub open_format_menu_for: Option<u64>,
    pub open_global_menu: bool,
    pub open_resize_menu: bool,
    pub open_collision_menu: bool,
    pub open_output_mode_menu: bool,
    pub open_theme_menu: bool,
    pub active_slider: Option<ActiveSlider>,
    pub quality_slider_bounds: Rc<Cell<Bounds<Pixels>>>,
    pub workers_slider_bounds: Rc<Cell<Bounds<Pixels>>>,
    pub confirm_clear_history: bool,
    pub is_running: bool,
    pub progress_done: usize,
    pub progress_total: usize,
    pub status_message: SharedString,
    pub toast: Option<Toast>,
    pub last_rename: Option<Vec<RenameItem>>,
    next_toast_id: u64,
    cancel_flag: Option<Arc<AtomicBool>>,
    ipc_rx: mpsc::Receiver<Vec<PathBuf>>,
}

impl AnyvertApp {
    fn new(
        ipc_rx: mpsc::Receiver<Vec<PathBuf>>,
        initial_os_appearance: gpui::WindowAppearance,
        focus_handle: FocusHandle,
    ) -> Self {
        let exe_path = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("anyverto-ui.exe"));
        let env_state = probe_system_environment(&exe_path, views::about::APP_VERSION, &logs_dir());
        let store = LocalStore::load_for_edition(env_state.install.kind == InstallKind::Portable);
        let quality = store.settings.quality.clamp(1, 100);
        let resize_idx = RESIZE_PRESETS
            .iter()
            .position(|&(w, _, _)| w == store.settings.max_width)
            .unwrap_or(0);
        let workers = store.settings.concurrency.clamp(1, 8);
        let theme_preset = store.settings.theme_preset;
        let appearance_mode = store.settings.appearance_mode;
        let is_dark = theme::resolve_is_dark(appearance_mode, initial_os_appearance);
        theme::set_active_theme(theme_preset, is_dark);
        let show_first_run_prompt = !store.settings.first_run_context_menu_prompted
            && !matches!(env_state.modern_menu.state, ModernMenuState::Enabled { .. })
            && !matches!(
                env_state.explorer.state,
                ExplorerIntegrationState::EnabledPerUser { .. }
                    | ExplorerIntegrationState::EnabledSystemWide { .. }
            );

        let mut app = Self {
            page: ActivePage::Home,
            service: AnyvertService::new(),
            output_dir: store.settings.output_dir.clone(),
            output_mode: store.settings.output_mode,
            theme_preset,
            appearance_mode,
            env_state,
            env_refreshing: false,
            show_first_run_prompt,
            confirm_uninstall: false,
            confirm_cli_remove: false,
            confirm_ctx_migrate: false,
            confirm_modern_migrate: false,
            modern_menu_busy: false,
            cli_installing: false,
            collision: store.settings.collision,
            store,
            entries: Vec::new(),
            active_entry_id: None,
            per_file_options: HashMap::new(),
            sheet_cache: HashMap::new(),
            sheet_pending: HashSet::new(),
            deep_inspect_cache: HashMap::new(),
            deep_inspect_pending: HashSet::new(),
            toolbox_category: ToolboxCategory::All,
            toolbox_query: String::new(),
            toolbox_search_focused: false,
            toolbox_selected_tool: "img-inspect",
            toolbox_running: false,
            toolbox_target_path: None,
            toolbox_result: None,
            palette_open: false,
            palette_query: String::new(),
            palette_selected_idx: 0,
            focus_handle,
            preset_name_draft: String::new(),
            preset_input_focused: false,
            quality,
            resize_idx,
            workers,
            open_format_menu_for: None,
            open_global_menu: false,
            open_resize_menu: false,
            open_collision_menu: false,
            open_output_mode_menu: false,
            open_theme_menu: false,
            active_slider: None,
            quality_slider_bounds: Rc::new(Cell::new(Bounds::default())),
            workers_slider_bounds: Rc::new(Cell::new(Bounds::default())),
            confirm_clear_history: false,
            is_running: false,
            progress_done: 0,
            progress_total: 0,
            status_message: "Ready".into(),
            toast: None,
            last_rename: None,
            next_toast_id: 1,
            cancel_flag: None,
            ipc_rx,
        };

        let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
        if !args.is_empty() {
            app.page = ActivePage::Workspace;
            app.import_paths(&args);
        } else {
            let saved = app.store.load_session();
            for item in saved {
                if let Ok(mut entry) = app.service.import_file(&item.path) {
                    let id = entry.id;
                    entry.selected = item.selected;
                    if let Some(tf) = item.target_format {
                        entry.target_format = Some(tf);
                    }
                    app.entries.push(entry);
                    if let Some(opts) = item.options {
                        app.per_file_options.insert(id, opts);
                    }
                    if app.active_entry_id.is_none() {
                        app.focus_entry(id);
                    }
                }
            }
            if !app.entries.is_empty() {
                app.page = ActivePage::Workspace;
                app.status_message =
                    format!("Restored {} file(s) from last session", app.entries.len()).into();
            }
        }

        if let Some(notice) = app.store.recovery_notices.first().cloned() {
            app.status_message = notice.clone().into();
            app.toast = Some(Toast {
                id: app.next_toast_id,
                kind: ToastKind::Warning,
                message: notice.into(),
            });
            app.next_toast_id += 1;
        }

        app
    }

    pub fn close_all_menus(&mut self) {
        self.open_format_menu_for = None;
        self.open_global_menu = false;
        self.open_resize_menu = false;
        self.open_collision_menu = false;
        self.open_output_mode_menu = false;
        self.open_theme_menu = false;
        self.toolbox_search_focused = false;
        self.preset_input_focused = false;
    }

    pub fn ensure_active_deep_inspect(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.active_entry_id else {
            return;
        };
        let Some(entry) = self.entries.iter().find(|e| e.id == id) else {
            return;
        };
        let path = entry.path.clone();
        let fmt = entry.detected_format;

        // Asynchronously fetch spreadsheet worksheet names off the UI thread.
        if matches!(fmt, FileFormat::Xlsx | FileFormat::Xls | FileFormat::Ods)
            && !self.sheet_cache.contains_key(&id)
            && !self.sheet_pending.contains(&id)
        {
            self.sheet_pending.insert(id);
            let sheet_path = path.clone();
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let sheets = list_spreadsheet_sheets(&sheet_path).unwrap_or_default();
                let _ = tx.send(sheets);
            });
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(60))
                        .await;
                    if let Ok(sheets) = rx.try_recv() {
                        let _ = this.update(cx, |app, cx| {
                            app.sheet_pending.remove(&id);
                            app.sheet_cache.insert(id, sheets);
                            cx.notify();
                        });
                        break;
                    }
                }
            })
            .detach();
        }

        if self.deep_inspect_cache.contains_key(&id) || self.deep_inspect_pending.contains(&id) {
            return;
        }
        if !supports_deep_inspection(fmt) {
            return;
        }
        self.deep_inspect_pending.insert(id);

        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let res = run_deep_inspect_for_format(&path, fmt);
            let _ = tx.send(res);
        });
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(60))
                    .await;
                if let Ok(data) = rx.try_recv() {
                    let _ = this.update(cx, |app, cx| {
                        app.deep_inspect_pending.remove(&id);
                        app.deep_inspect_cache.insert(id, data);
                        cx.notify();
                    });
                    break;
                }
            }
        })
        .detach();
    }

    pub fn save_active_as_preset(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.active_entry_id else {
            self.push_toast(
                ToastKind::Warning,
                "Focus a file first to save a preset.",
                cx,
            );
            return;
        };
        let Some(entry) = self.entries.iter().find(|e| e.id == id) else {
            return;
        };
        let raw_name = self.preset_name_draft.trim();
        let name = if raw_name.is_empty() {
            match entry.target_format {
                Some(t) => format!(
                    "{} → {}",
                    entry.detected_format.display_name(),
                    t.display_name()
                ),
                None => format!("{} Preset", entry.detected_format.display_name()),
            }
        } else {
            raw_name.to_string()
        };
        let preset = ConversionPreset {
            name: name.clone(),
            target_format: entry.target_format,
            options: self.effective_options(id),
        };
        self.store.settings.presets.retain(|p| p.name != name);
        self.store.settings.presets.insert(0, preset);
        self.preset_name_draft.clear();
        self.preset_input_focused = false;
        self.save_settings();
        self.push_toast(ToastKind::Success, format!("Saved preset \"{name}\"."), cx);
    }

    pub fn apply_preset_to_active(&mut self, idx: usize, cx: &mut Context<Self>) {
        let Some(preset) = self.store.settings.presets.get(idx).cloned() else {
            return;
        };
        let Some(id) = self.active_entry_id else {
            self.apply_preset_to_checked(idx, cx);
            return;
        };
        if let Some(target) = preset.target_format
            && let Some(entry) = self.entries.iter_mut().find(|e| e.id == id)
        {
            let compatible = self.service.compatible_outputs(entry.detected_format);
            if compatible.contains(&target) {
                entry.target_format = Some(target);
            }
        }
        self.per_file_options.insert(id, preset.options);
        self.save_session();
        self.push_toast(
            ToastKind::Info,
            format!("Applied preset \"{}\" to focused file.", preset.name),
            cx,
        );
    }

    pub fn apply_preset_to_checked(&mut self, idx: usize, cx: &mut Context<Self>) {
        let Some(preset) = self.store.settings.presets.get(idx).cloned() else {
            return;
        };
        let mut applied = 0usize;
        let ids: Vec<u64> = self
            .entries
            .iter()
            .filter(|e| e.selected)
            .map(|e| e.id)
            .collect();
        for id in ids {
            if let Some(target) = preset.target_format
                && let Some(entry) = self.entries.iter_mut().find(|e| e.id == id)
            {
                let compatible = self.service.compatible_outputs(entry.detected_format);
                if compatible.contains(&target) {
                    entry.target_format = Some(target);
                }
            }
            self.per_file_options.insert(id, preset.options.clone());
            applied += 1;
        }
        self.save_session();
        self.push_toast(
            ToastKind::Success,
            format!("Applied preset \"{}\" to {applied} file(s).", preset.name),
            cx,
        );
    }

    pub fn delete_preset(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.store.settings.presets.len() {
            let removed = self.store.settings.presets.remove(idx);
            self.save_settings();
            self.push_toast(
                ToastKind::Info,
                format!("Deleted preset \"{}\".", removed.name),
                cx,
            );
        }
    }

    pub fn open_toolbox_tool(&mut self, tool_id: &'static str, cx: &mut Context<Self>) {
        self.close_all_menus();
        self.toolbox_selected_tool = tool_id;
        if let Some(spec) = TOOLBOX_TOOLS.iter().find(|t| t.id == tool_id) {
            self.toolbox_category = spec.category;
        }
        self.page = ActivePage::Toolbox;
        cx.notify();
    }

    pub fn inspect_focused_in_toolbox(&mut self, tool_id: &'static str, cx: &mut Context<Self>) {
        let Some(id) = self.active_entry_id else {
            self.open_toolbox_tool(tool_id, cx);
            return;
        };
        let Some(path) = self
            .entries
            .iter()
            .find(|e| e.id == id)
            .map(|e| e.path.clone())
        else {
            return;
        };
        self.open_toolbox_tool(tool_id, cx);
        self.run_toolbox_tool_on_paths(tool_id, vec![path], cx);
    }

    pub fn prompt_and_run_toolbox_tool(&mut self, tool_id: &'static str, cx: &mut Context<Self>) {
        let is_multi = TOOLBOX_TOOLS
            .iter()
            .find(|t| t.id == tool_id)
            .is_some_and(|t| t.is_multi_file);
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: is_multi,
            prompt: Some("Select input file(s) for Toolbox utility".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && !paths.is_empty()
            {
                let _ = this.update(cx, |app, cx| {
                    app.run_toolbox_tool_on_paths(tool_id, paths, cx);
                });
            }
        })
        .detach();
    }

    pub fn run_toolbox_tool_on_paths(
        &mut self,
        tool_id: &'static str,
        paths: Vec<PathBuf>,
        cx: &mut Context<Self>,
    ) {
        if paths.is_empty() || self.toolbox_running {
            return;
        }
        self.toolbox_running = true;
        self.toolbox_target_path = paths.first().cloned();
        self.toolbox_result = None;
        cx.notify();

        let out_root = self.output_dir.clone();
        let collision = self.collision;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let res = execute_toolbox_tool(tool_id, &paths, out_root.as_deref(), collision);
            let _ = tx.send(res);
        });
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                if let Ok((data, toast_msg)) = rx.try_recv() {
                    let _ = this.update(cx, |app, cx| {
                        app.toolbox_running = false;
                        let is_err = matches!(&data, DeepInspectData::Error(_));
                        app.toolbox_result = Some(data);
                        if let Some(msg) = toast_msg {
                            app.push_toast(
                                if is_err {
                                    ToastKind::Error
                                } else {
                                    ToastKind::Success
                                },
                                msg,
                                cx,
                            );
                        }
                        cx.notify();
                    });
                    break;
                }
            }
        })
        .detach();
    }

    pub fn open_command_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_all_menus();
        self.palette_open = true;
        self.palette_query.clear();
        self.palette_selected_idx = 0;
        self.focus_handle.focus(window, cx);
        cx.notify();
    }

    pub fn palette_commands(&self) -> Vec<PaletteCommand> {
        let mut cmds = vec![
            PaletteCommand {
                id: "nav:home".into(),
                title: "Go to Home".into(),
                group: "Navigate".into(),
                shortcut: Some("Ctrl+1"),
            },
            PaletteCommand {
                id: "nav:queue".into(),
                title: "Go to Queue & Inspector".into(),
                group: "Navigate".into(),
                shortcut: Some("Ctrl+2"),
            },
            PaletteCommand {
                id: "nav:toolbox".into(),
                title: "Go to Toolbox".into(),
                group: "Navigate".into(),
                shortcut: Some("Ctrl+3"),
            },
            PaletteCommand {
                id: "nav:history".into(),
                title: "Go to History".into(),
                group: "Navigate".into(),
                shortcut: Some("Ctrl+4"),
            },
            PaletteCommand {
                id: "nav:settings".into(),
                title: "Go to Settings".into(),
                group: "Navigate".into(),
                shortcut: Some("Ctrl+5"),
            },
            PaletteCommand {
                id: "nav:about".into(),
                title: "Go to About".into(),
                group: "Navigate".into(),
                shortcut: Some("Ctrl+6"),
            },
            PaletteCommand {
                id: "act:add-files".into(),
                title: "Add Files to Queue".into(),
                group: "Queue".into(),
                shortcut: Some("Ctrl+O"),
            },
            PaletteCommand {
                id: "act:add-folder".into(),
                title: "Import Folder to Queue".into(),
                group: "Queue".into(),
                shortcut: Some("Ctrl+Shift+O"),
            },
            PaletteCommand {
                id: "act:convert".into(),
                title: "Start Batch Conversion".into(),
                group: "Queue".into(),
                shortcut: Some("Ctrl+Enter"),
            },
            PaletteCommand {
                id: "act:dedup".into(),
                title: "Find SHA-256 Duplicates".into(),
                group: "Queue".into(),
                shortcut: None,
            },
            PaletteCommand {
                id: "act:rename".into(),
                title: "Sequential Rename Checked Files".into(),
                group: "Queue".into(),
                shortcut: None,
            },
            PaletteCommand {
                id: "act:save-preset".into(),
                title: "Save Focused File Settings as Preset".into(),
                group: "Preset".into(),
                shortcut: None,
            },
            PaletteCommand {
                id: "act:open-logs".into(),
                title: "Open Local Diagnostic Logs Folder".into(),
                group: "Diagnostics".into(),
                shortcut: None,
            },
            PaletteCommand {
                id: "pol:light".into(),
                title: "Appearance: Light Mode".into(),
                group: "Theme".into(),
                shortcut: None,
            },
            PaletteCommand {
                id: "pol:dark".into(),
                title: "Appearance: Dark Mode".into(),
                group: "Theme".into(),
                shortcut: None,
            },
            PaletteCommand {
                id: "pol:system".into(),
                title: "Appearance: Follow Windows".into(),
                group: "Theme".into(),
                shortcut: None,
            },
        ];
        for preset in ThemePreset::ALL {
            cmds.push(PaletteCommand {
                id: format!("theme:{preset:?}"),
                title: format!("Switch Theme: {}", preset.label()),
                group: "Theme".into(),
                shortcut: None,
            });
        }
        for tool in TOOLBOX_TOOLS {
            cmds.push(PaletteCommand {
                id: format!("tool:{}", tool.id),
                title: tool.title.to_string(),
                group: format!("Toolbox · {}", tool.category.label()),
                shortcut: None,
            });
        }
        cmds
    }

    pub fn execute_palette_command(
        &mut self,
        cmd_id: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.palette_open = false;
        match cmd_id {
            "nav:home" => self.page = ActivePage::Home,
            "nav:queue" => self.page = ActivePage::Workspace,
            "nav:toolbox" => self.page = ActivePage::Toolbox,
            "nav:history" => {
                self.confirm_clear_history = false;
                self.page = ActivePage::History;
            }
            "nav:settings" => {
                self.confirm_uninstall = false;
                self.confirm_cli_remove = false;
                self.confirm_ctx_migrate = false;
                self.page = ActivePage::Settings;
                self.refresh_environment_state(cx);
            }
            "nav:about" => self.page = ActivePage::About,
            "act:add-files" => self.prompt_add_files(cx),
            "act:add-folder" => self.prompt_add_folder(cx),
            "act:convert" => {
                self.page = ActivePage::Workspace;
                self.start_conversion(cx);
            }
            "act:dedup" => {
                self.page = ActivePage::Workspace;
                self.run_find_duplicates(cx);
            }
            "act:rename" => {
                self.page = ActivePage::Workspace;
                self.run_sequential_rename(cx);
            }
            "act:save-preset" => self.save_active_as_preset(cx),
            "act:open-logs" => self.open_logs_folder(cx),
            "pol:light" => self.set_appearance_mode(AppearanceMode::Light, window, cx),
            "pol:dark" => self.set_appearance_mode(AppearanceMode::Dark, window, cx),
            "pol:system" => self.set_appearance_mode(AppearanceMode::System, window, cx),
            other => {
                if let Some(rest) = other.strip_prefix("theme:") {
                    for preset in ThemePreset::ALL {
                        if format!("{preset:?}") == rest {
                            self.set_theme(*preset, window, cx);
                            break;
                        }
                    }
                } else if let Some(tid) = other.strip_prefix("tool:")
                    && let Some(tool) = TOOLBOX_TOOLS.iter().find(|t| t.id == tid)
                {
                    self.open_toolbox_tool(tool.id, cx);
                }
            }
        }
        cx.notify();
    }

    pub fn sync_theme_with_window(&self, window: &Window) {
        let is_dark = theme::resolve_is_dark(self.appearance_mode, window.appearance());
        theme::set_active_theme(self.theme_preset, is_dark);
        window.set_background_appearance(theme::window_background_appearance());
    }

    pub fn set_theme(&mut self, preset: ThemePreset, window: &Window, cx: &mut Context<Self>) {
        self.theme_preset = preset;
        self.sync_theme_with_window(window);
        self.save_settings();
        cx.notify();
    }

    pub fn set_appearance_mode(
        &mut self,
        mode: AppearanceMode,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.appearance_mode = mode;
        self.sync_theme_with_window(window);
        self.save_settings();
        cx.notify();
    }

    pub fn refresh_environment_state(&mut self, cx: &mut Context<Self>) {
        if self.env_refreshing {
            return;
        }
        self.env_refreshing = true;
        let exe_path =
            std::env::current_exe().unwrap_or_else(|_| self.env_state.install.exe_path.clone());
        let logs = logs_dir();
        let ver = views::about::APP_VERSION;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let state = probe_system_environment(&exe_path, ver, &logs);
            let _ = tx.send(state);
        });
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(50))
                    .await;
                if let Ok(state) = rx.try_recv() {
                    let _ = this.update(cx, |app, cx| {
                        app.env_state = state;
                        app.env_refreshing = false;
                        cx.notify();
                    });
                    break;
                }
            }
        })
        .detach();
    }

    fn schedule_delayed_env_refresh(&self, delay_ms: u64, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(delay_ms))
                .await;
            let _ = this.update(cx, |app, cx| {
                app.refresh_environment_state(cx);
            });
        })
        .detach();
    }

    pub fn enable_modern_context_menu(&mut self, cx: &mut Context<Self>) {
        if self.modern_menu_busy {
            return;
        }
        self.modern_menu_busy = true;
        self.confirm_modern_migrate = false;
        self.show_first_run_prompt = false;
        self.store.settings.first_run_context_menu_prompted = true;
        self.save_settings();
        let exe = self.env_state.install.exe_path.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let res = install_modern_context_menu(&exe);
            let _ = tx.send(res);
        });
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                if let Ok(result) = rx.try_recv() {
                    let _ = this.update(cx, |app, cx| {
                        app.modern_menu_busy = false;
                        app.refresh_environment_state(cx);
                        match result {
                            Ok(()) => app.push_toast(
                                ToastKind::Success,
                                "Enabled 'Convert to...' on the primary Windows 11 context menu.",
                                cx,
                            ),
                            Err(err) => app.push_toast(
                                ToastKind::Error,
                                format!("Modern context menu setup failed: {err}"),
                                cx,
                            ),
                        }
                        cx.notify();
                    });
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    pub fn remove_modern_context_menu(&mut self, cx: &mut Context<Self>) {
        if self.modern_menu_busy {
            return;
        }
        self.modern_menu_busy = true;
        self.confirm_modern_migrate = false;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let res = remove_modern_context_menu();
            let _ = tx.send(res);
        });
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                if let Ok(result) = rx.try_recv() {
                    let _ = this.update(cx, |app, cx| {
                        app.modern_menu_busy = false;
                        app.refresh_environment_state(cx);
                        match result {
                            Ok(()) => app.push_toast(
                                ToastKind::Success,
                                "Removed AnyVerto Windows 11 primary context menu integration.",
                                cx,
                            ),
                            Err(err) => app.push_toast(
                                ToastKind::Error,
                                format!("Failed to remove modern context menu: {err}"),
                                cx,
                            ),
                        }
                        cx.notify();
                    });
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    pub fn enable_context_menu_per_user(&mut self, cx: &mut Context<Self>) {
        self.show_first_run_prompt = false;
        self.confirm_ctx_migrate = false;
        self.store.settings.first_run_context_menu_prompted = true;
        self.save_settings();
        match std::env::current_exe() {
            Ok(exe) => match install_context_menu_hkcu(&exe) {
                Ok(()) => {
                    self.refresh_environment_state(cx);
                    self.push_toast(
                        ToastKind::Success,
                        "Enabled 'Convert to...' for your Windows user (classic menu under 'Show more options' on Windows 11).",
                        cx,
                    );
                }
                Err(err) => self.push_toast(
                    ToastKind::Error,
                    format!("Failed to register Explorer menu: {err}"),
                    cx,
                ),
            },
            Err(err) => self.push_toast(
                ToastKind::Error,
                format!("Could not locate executable path: {err}"),
                cx,
            ),
        }
        cx.notify();
    }

    pub fn clean_legacy_context_menu(&mut self, cx: &mut Context<Self>) {
        match clean_legacy_context_menu_hkcu() {
            Ok(()) => {
                self.refresh_environment_state(cx);
                self.push_toast(
                    ToastKind::Success,
                    "Removed legacy AnyvertConvert Explorer registration.",
                    cx,
                );
            }
            Err(err) => self.push_toast(
                ToastKind::Error,
                format!("Failed to clean legacy registration: {err}"),
                cx,
            ),
        }
        cx.notify();
    }

    pub fn enable_context_menu_elevated(&mut self, cx: &mut Context<Self>) {
        self.show_first_run_prompt = false;
        self.confirm_ctx_migrate = false;
        self.store.settings.first_run_context_menu_prompted = true;
        self.save_settings();
        match std::env::current_exe() {
            Ok(exe) => match install_context_menu_elevated(&exe) {
                Ok(()) => {
                    self.push_toast(
                        ToastKind::Info,
                        "Approve the Administrator prompt (UAC) to register 'Convert to...' for all users.",
                        cx,
                    );
                    self.schedule_delayed_env_refresh(1800, cx);
                }
                Err(err) => self.push_toast(
                    ToastKind::Error,
                    format!("Elevated registration cancelled or failed: {err}"),
                    cx,
                ),
            },
            Err(err) => self.push_toast(
                ToastKind::Error,
                format!("Could not locate executable path: {err}"),
                cx,
            ),
        }
        cx.notify();
    }

    pub fn dismiss_first_run_prompt(&mut self, cx: &mut Context<Self>) {
        self.show_first_run_prompt = false;
        self.store.settings.first_run_context_menu_prompted = true;
        self.save_settings();
        cx.notify();
    }

    pub fn remove_context_menu(&mut self, cx: &mut Context<Self>) {
        self.confirm_ctx_migrate = false;
        match remove_context_menu_entries() {
            Ok(()) => {
                self.refresh_environment_state(cx);
                self.schedule_delayed_env_refresh(1800, cx);
                self.push_toast(
                    ToastKind::Success,
                    "Removed 'Convert to...' context menu entries (approve UAC if all-users HKLM was registered).",
                    cx,
                );
            }
            Err(err) => self.push_toast(
                ToastKind::Error,
                format!("Failed to remove context menu: {err}"),
                cx,
            ),
        }
        cx.notify();
    }

    pub fn toggle_cli_in_path(&mut self, cx: &mut Context<Self>) {
        let Some(dir) = self
            .env_state
            .cli
            .path
            .as_deref()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        else {
            return;
        };
        let add = !self.env_state.cli.in_path;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let res = set_dir_in_user_path(&dir, add);
            let _ = tx.send(res);
        });
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                if let Ok(result) = rx.try_recv() {
                    let _ = this.update(cx, |app, cx| {
                        match result {
                            Ok(()) => {
                                app.refresh_environment_state(cx);
                                app.push_toast(
                                    ToastKind::Success,
                                    if add {
                                        "Added AnyVerto CLI folder to user PATH (open a new terminal to use anyverto-cli)."
                                    } else {
                                        "Removed AnyVerto CLI folder from user PATH."
                                    },
                                    cx,
                                );
                            }
                            Err(err) => app.push_toast(
                                ToastKind::Error,
                                format!("Failed to update user PATH: {err}"),
                                cx,
                            ),
                        }
                        cx.notify();
                    });
                    break;
                }
            }
        })
        .detach();
    }

    pub fn install_cli(&mut self, cx: &mut Context<Self>) {
        if self.cli_installing {
            return;
        }
        self.cli_installing = true;
        self.confirm_cli_remove = false;
        self.push_toast(
            ToastKind::Info,
            format!("Downloading AnyVerto CLI v{}…", views::about::APP_VERSION),
            cx,
        );
        cx.notify();

        let version = views::about::APP_VERSION;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let res = download_cli_from_github(version, true);
            let _ = tx.send(res);
        });

        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(120))
                    .await;
                if let Ok(result) = rx.try_recv() {
                    let _ = this.update(cx, |app, cx| {
                        app.cli_installing = false;
                        match result {
                            Ok(_) => {
                                app.refresh_environment_state(cx);
                                app.push_toast(
                                    ToastKind::Success,
                                    "Installed and SHA-256 verified AnyVerto CLI (open a new terminal to run anyverto-cli).",
                                    cx,
                                );
                            }
                            Err(err) => {
                                app.refresh_environment_state(cx);
                                app.push_toast(
                                    ToastKind::Error,
                                    format!("Failed to install CLI: {err}"),
                                    cx,
                                );
                            }
                        }
                        cx.notify();
                    });
                    break;
                }
            }
        })
        .detach();
    }

    pub fn remove_cli(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.env_state.cli.path.clone() else {
            return;
        };
        self.confirm_cli_remove = false;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let res = remove_installed_cli(&path);
            let _ = tx.send(res);
        });
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
                if let Ok(result) = rx.try_recv() {
                    let _ = this.update(cx, |app, cx| {
                        match result {
                            Ok(()) => {
                                app.refresh_environment_state(cx);
                                app.push_toast(
                                    ToastKind::Success,
                                    "Removed AnyVerto CLI and cleaned managed PATH entry.",
                                    cx,
                                );
                            }
                            Err(err) => app.push_toast(
                                ToastKind::Error,
                                format!("Failed to remove CLI: {err}"),
                                cx,
                            ),
                        }
                        cx.notify();
                    });
                    break;
                }
            }
        })
        .detach();
    }

    pub fn open_app_folder(&mut self, cx: &mut Context<Self>) {
        let dir = self.env_state.install.install_dir.clone();
        if let Err(err) = open_folder_in_explorer(&dir) {
            self.push_toast(
                ToastKind::Error,
                format!("Could not open folder: {err}"),
                cx,
            );
        }
        cx.notify();
    }

    pub fn open_logs_folder(&mut self, cx: &mut Context<Self>) {
        let dir = self.env_state.logs.dir.clone();
        if !dir.exists() {
            self.refresh_environment_state(cx);
            self.push_toast(
                ToastKind::Info,
                "Diagnostic logs folder does not exist yet — it is created automatically when a log or error event occurs.",
                cx,
            );
            cx.notify();
            return;
        }
        log_info(
            "diagnostics",
            &format!("Opening logs folder: {}", dir.display()),
        );
        if let Err(err) = open_folder_in_explorer(&dir) {
            log_error("diagnostics", &format!("Failed to open logs folder: {err}"));
            self.push_toast(
                ToastKind::Error,
                format!("Could not open logs folder: {err}"),
                cx,
            );
        } else {
            self.push_toast(ToastKind::Info, format!("Opened {}", dir.display()), cx);
        }
        cx.notify();
    }

    pub fn trigger_uninstall(&mut self, cx: &mut Context<Self>) {
        let exe = self.env_state.install.exe_path.clone();
        let kind = self.env_state.install.kind;
        let data_dir = anyvert_app::history::data_dir();
        match launch_uninstall(kind, &exe, &data_dir) {
            Ok(()) => {
                cx.quit();
            }
            Err(err) => {
                self.confirm_uninstall = false;
                self.push_toast(ToastKind::Error, format!("Uninstall failed: {err}"), cx);
                cx.notify();
            }
        }
    }

    pub fn default_conversion_options(&self) -> ConversionOptions {
        ConversionOptions {
            quality: Some(self.quality),
            width: RESIZE_PRESETS[self.resize_idx].0,
            height: None,
            preserve_aspect: true,
            ..Default::default()
        }
    }

    pub fn effective_options(&self, file_id: u64) -> ConversionOptions {
        self.per_file_options
            .get(&file_id)
            .cloned()
            .unwrap_or_else(|| self.default_conversion_options())
    }

    pub fn has_custom_options(&self, file_id: u64) -> bool {
        self.per_file_options.contains_key(&file_id)
    }

    pub fn focus_entry(&mut self, file_id: u64) {
        self.active_entry_id = Some(file_id);
    }

    pub fn save_session(&self) {
        let items: Vec<SessionQueueItem> = self
            .entries
            .iter()
            .map(|e| SessionQueueItem {
                path: e.path.clone(),
                selected: e.selected,
                target_format: e.target_format,
                options: self.per_file_options.get(&e.id).cloned(),
            })
            .collect();
        let _ = self.store.save_session(&items);
    }

    pub fn edit_active_options(&mut self, f: impl FnOnce(&mut ConversionOptions)) {
        let Some(id) = self.active_entry_id else {
            return;
        };
        let base = self.default_conversion_options();
        let opts = self.per_file_options.entry(id).or_insert(base);
        f(opts);
        self.save_session();
    }

    pub fn reset_active_options(&mut self) {
        if let Some(id) = self.active_entry_id {
            self.per_file_options.remove(&id);
            self.save_session();
        }
    }

    pub fn reset_all_options(&mut self, cx: &mut Context<Self>) {
        let count = self.per_file_options.len();
        self.per_file_options.clear();
        self.save_session();
        self.push_toast(
            ToastKind::Info,
            format!("Reset custom settings on {count} file(s) to default."),
            cx,
        );
    }

    pub fn apply_active_options_to_same_category(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.active_entry_id else {
            return;
        };
        let Some(active) = self.entries.iter().find(|e| e.id == id) else {
            return;
        };
        let cat = active.detected_format.category();
        let opts = self.effective_options(id);
        let mut applied = 0usize;
        let ids: Vec<u64> = self
            .entries
            .iter()
            .filter(|e| e.selected && e.detected_format.category() == cat && e.id != id)
            .map(|e| e.id)
            .collect();
        for target_id in ids {
            self.per_file_options.insert(target_id, opts.clone());
            applied += 1;
        }
        self.save_session();
        self.push_toast(
            ToastKind::Success,
            format!(
                "Copied settings to {applied} other {} file(s).",
                cat.display_name()
            ),
            cx,
        );
    }

    pub fn update_slider_from_ratio(&mut self, slider: ActiveSlider, ratio: f32) {
        let r = ratio.clamp(0.0, 1.0);
        match slider {
            ActiveSlider::Quality => {
                let q = (1.0 + r * 99.0).round() as u8;
                if self.active_entry_id.is_some() {
                    self.edit_active_options(|opts| opts.quality = Some(q));
                } else {
                    self.quality = q;
                }
            }
            ActiveSlider::Workers => {
                self.workers = (1.0 + r * 7.0).round() as usize;
            }
        }
    }

    pub fn push_toast(
        &mut self,
        kind: ToastKind,
        message: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        let id = self.next_toast_id;
        self.next_toast_id += 1;
        self.toast = Some(Toast {
            id,
            kind,
            message: message.into(),
        });
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(4500))
                .await;
            let _ = this.update(cx, |app, cx| {
                if app.toast.as_ref().is_some_and(|t| t.id == id) {
                    app.toast = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub fn save_settings(&mut self) {
        self.store.settings.output_dir = self.output_dir.clone();
        self.store.settings.output_mode = self.output_mode;
        self.store.settings.theme_preset = self.theme_preset;
        self.store.settings.appearance_mode = self.appearance_mode;
        self.store.settings.collision = self.collision;
        self.store.settings.quality = self.quality;
        self.store.settings.max_width = RESIZE_PRESETS[self.resize_idx].0;
        self.store.settings.concurrency = self.workers;
        let _ = self.store.save_settings();
    }

    fn start_ipc_polling(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
                let ok = this
                    .update(cx, |app, cx| {
                        let mut incoming = Vec::new();
                        while let Ok(paths) = app.ipc_rx.try_recv() {
                            incoming.extend(paths);
                        }
                        if !incoming.is_empty() {
                            app.page = ActivePage::Workspace;
                            let count = app.import_paths(&incoming);
                            if count > 0 {
                                app.push_toast(
                                    ToastKind::Info,
                                    format!("Imported {count} file(s) from Explorer."),
                                    cx,
                                );
                            }
                            cx.activate(true);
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

    pub fn prompt_add_files(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some("Select files to convert".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await {
                let _ = this.update(cx, |app, cx| {
                    app.page = ActivePage::Workspace;
                    let added = app.import_paths(&paths);
                    if added > 0 {
                        app.push_toast(
                            ToastKind::Info,
                            format!("Added {added} file(s) to queue."),
                            cx,
                        );
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn prompt_add_folder(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Select folder to import files from".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(dirs))) = rx.await
                && let Some(dir) = dirs.into_iter().next()
            {
                let mut collected = Vec::new();
                collect_folder_files(&dir, &mut collected, 200);
                let _ = this.update(cx, |app, cx| {
                    app.page = ActivePage::Workspace;
                    let added = app.import_paths(&collected);
                    app.push_toast(
                        ToastKind::Info,
                        format!("Imported {added} file(s) from folder."),
                        cx,
                    );
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn prompt_output_folder(&mut self, cx: &mut Context<Self>) {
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
                let _ = this.update(cx, |app, cx| {
                    app.output_dir = Some(dir.clone());
                    app.save_settings();
                    app.push_toast(
                        ToastKind::Info,
                        format!("Output folder set to {}", dir.display()),
                        cx,
                    );
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub fn import_paths(&mut self, paths: &[PathBuf]) -> usize {
        let mut added = 0usize;
        let mut skipped_dup = 0usize;
        let mut errors = 0usize;

        for path in paths {
            if path.is_dir() {
                let mut inner = Vec::new();
                collect_folder_files(path, &mut inner, 200);
                added += self.import_paths(&inner);
                continue;
            }
            let key = anyvert_core::normalize_path_key(path);
            if self
                .entries
                .iter()
                .any(|e| anyvert_core::normalize_path_key(&e.path) == key)
            {
                skipped_dup += 1;
                continue;
            }
            match self.service.import_file(path) {
                Ok(entry) => {
                    let id = entry.id;
                    self.entries.push(entry);
                    if self.active_entry_id.is_none() {
                        self.focus_entry(id);
                    }
                    added += 1;
                }
                Err(_) => {
                    errors += 1;
                }
            }
        }

        if errors > 0 {
            self.status_message = format!("Added {added} · {errors} unreadable").into();
        } else if skipped_dup > 0 {
            self.status_message = format!("Added {added} · {skipped_dup} already in queue").into();
        } else {
            self.status_message = format!("Ready · {} file(s) in queue", self.entries.len()).into();
        }
        if added > 0 {
            self.save_session();
        }
        added
    }

    pub fn remove_entry(&mut self, id: u64) {
        self.entries.retain(|e| e.id != id);
        self.per_file_options.remove(&id);
        self.sheet_cache.remove(&id);
        self.sheet_pending.remove(&id);
        self.deep_inspect_cache.remove(&id);
        self.deep_inspect_pending.remove(&id);
        if self.active_entry_id == Some(id) {
            self.active_entry_id = self.entries.first().map(|e| e.id);
        }
        if self.open_format_menu_for == Some(id) {
            self.open_format_menu_for = None;
        }
        self.save_session();
        self.status_message = format!("{} file(s) remaining", self.entries.len()).into();
    }

    pub fn remove_selected(&mut self) {
        let before = self.entries.len();
        let removed_ids: Vec<u64> = self
            .entries
            .iter()
            .filter(|e| e.selected)
            .map(|e| e.id)
            .collect();
        self.entries.retain(|e| !e.selected);
        for id in removed_ids {
            self.per_file_options.remove(&id);
            self.sheet_cache.remove(&id);
            self.sheet_pending.remove(&id);
            self.deep_inspect_cache.remove(&id);
            self.deep_inspect_pending.remove(&id);
        }
        if let Some(aid) = self.active_entry_id
            && !self.entries.iter().any(|e| e.id == aid)
        {
            self.active_entry_id = self.entries.first().map(|e| e.id);
        }
        let removed = before - self.entries.len();
        self.open_format_menu_for = None;
        if removed > 0 {
            self.save_session();
        }
        self.status_message = format!("Removed {removed} file(s)").into();
    }

    pub fn clear_entries(&mut self, cx: &mut Context<Self>) {
        self.entries.clear();
        self.active_entry_id = None;
        self.per_file_options.clear();
        self.sheet_cache.clear();
        self.sheet_pending.clear();
        self.deep_inspect_cache.clear();
        self.deep_inspect_pending.clear();
        self.open_format_menu_for = None;
        self.open_global_menu = false;
        self.progress_done = 0;
        self.progress_total = 0;
        self.save_session();
        self.status_message = "Ready".into();
        self.push_toast(ToastKind::Info, "Cleared queue.", cx);
    }

    pub fn set_entry_format(&mut self, file_id: u64, format: FileFormat) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == file_id) {
            entry.target_format = Some(format);
            entry.status = JobStatus::Ready;
            self.status_message = format!("{} → {}", entry.filename, format.display_name()).into();
        }
        self.open_format_menu_for = None;
        self.save_session();
    }

    pub fn apply_global_format(&mut self, target: FileFormat, cx: &mut Context<Self>) {
        let (applied, incompatible) = self.service.apply_global_format(&mut self.entries, target);
        self.open_global_menu = false;
        if applied > 0 {
            self.save_session();
        }
        if incompatible > 0 {
            let msg = format!(
                "Applied {} to {applied} compatible file(s); {incompatible} incompatible untouched.",
                target.display_name()
            );
            self.status_message = msg.clone().into();
            self.push_toast(ToastKind::Warning, msg, cx);
        } else {
            let msg = format!(
                "Applied {} to {applied} selected file(s).",
                target.display_name()
            );
            self.status_message = msg.clone().into();
            self.push_toast(ToastKind::Success, msg, cx);
        }
    }

    pub fn clear_history(&mut self) {
        let _ = self.store.clear_history();
        self.confirm_clear_history = false;
        self.status_message = "Cleared conversion history.".into();
    }

    pub fn run_find_duplicates(&mut self, cx: &mut Context<Self>) {
        let paths: Vec<PathBuf> = self.entries.iter().map(|e| e.path.clone()).collect();
        if paths.len() < 2 {
            self.push_toast(
                ToastKind::Info,
                "Import at least 2 files to scan for duplicates.",
                cx,
            );
            return;
        }
        match find_duplicates(&paths) {
            Ok(groups) if groups.is_empty() => {
                self.push_toast(
                    ToastKind::Success,
                    format!("No exact duplicates across {} file(s).", paths.len()),
                    cx,
                );
            }
            Ok(groups) => {
                let mut extras = 0usize;
                let mut reclaim = 0u64;
                for g in &groups {
                    extras += g.paths.len() - 1;
                    reclaim += g.size_bytes * (g.paths.len() as u64 - 1);
                    for dup in g.paths.iter().skip(1) {
                        if let Some(e) = self.entries.iter_mut().find(|e| e.path == *dup) {
                            e.selected = false;
                        }
                    }
                }
                self.push_toast(
                    ToastKind::Warning,
                    format!(
                        "Found {} duplicate group(s) ({extras} extra, ~{}). Extras unchecked.",
                        groups.len(),
                        format_bytes(reclaim)
                    ),
                    cx,
                );
            }
            Err(err) => self.push_toast(ToastKind::Error, format!("Scan failed: {err}"), cx),
        }
    }

    pub fn run_sequential_rename(&mut self, cx: &mut Context<Self>) {
        let paths: Vec<PathBuf> = self
            .entries
            .iter()
            .filter(|e| e.selected)
            .map(|e| e.path.clone())
            .collect();
        if paths.is_empty() {
            self.push_toast(ToastKind::Info, "Select files to rename.", cx);
            return;
        }
        let plan = plan_sequential_rename(&paths, "anyverto", 1, 3);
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
                let n = applied.len();
                self.last_rename = Some(applied);
                self.push_toast(
                    ToastKind::Success,
                    format!("Renamed {n} file(s) sequentially. Click Undo to revert."),
                    cx,
                );
            }
            Err(err) => self.push_toast(ToastKind::Error, format!("Rename failed: {err}"), cx),
        }
    }

    pub fn undo_last_rename(&mut self, cx: &mut Context<Self>) {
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
                self.push_toast(
                    ToastKind::Info,
                    format!("Restored {} original filename(s).", applied.len()),
                    cx,
                );
            }
            Err(err) => self.push_toast(ToastKind::Error, format!("Undo failed: {err}"), cx),
        }
    }

    pub fn run_smart_action(&mut self, action_id: &'static str, cx: &mut Context<Self>) {
        let policy = OutputPolicy {
            output_dir: self.output_dir.clone(),
            collision: self.collision,
            protect_source: true,
        };
        let overwrite = self.collision == CollisionPolicy::Overwrite;

        match action_id {
            "images-convert-webp" => {
                self.apply_global_format(FileFormat::WebP, cx);
                return;
            }
            "audio-to-flac" => {
                self.apply_global_format(FileFormat::Flac, cx);
                return;
            }
            "video-extract-wav" => {
                self.apply_global_format(FileFormat::Wav, cx);
                return;
            }
            _ => {}
        }

        let quality = self.quality;
        let max_width = RESIZE_PRESETS[self.resize_idx].0;
        let out_dir_opt = self.output_dir.clone();
        let snapshot: Vec<(PathBuf, FileFormat, bool)> = self
            .entries
            .iter()
            .filter(|e| e.selected)
            .map(|e| (e.path.clone(), e.detected_format, e.selected))
            .collect();

        if snapshot.is_empty() {
            self.push_toast(ToastKind::Info, "Select at least one file first.", cx);
            cx.notify();
            return;
        }

        self.status_message = "Running smart action…".into();
        cx.notify();

        let (tx, rx) = mpsc::channel::<(ToastKind, String, Option<HistoryRecord>)>();
        std::thread::spawn(move || {
            let outcome = execute_smart_action_bg(
                action_id,
                &snapshot,
                &policy,
                overwrite,
                quality,
                max_width,
                out_dir_opt.as_deref(),
            );
            let _ = tx.send(outcome);
        });

        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(60))
                    .await;
                match rx.try_recv() {
                    Ok((kind, msg, hist)) => {
                        let _ = this.update(cx, |app, cx| {
                            if let Some(rec) = hist {
                                app.store.record_history(rec);
                            }
                            app.status_message = msg.clone().into();
                            app.push_toast(kind, msg, cx);
                            cx.notify();
                        });
                        break;
                    }
                    Err(mpsc::TryRecvError::Disconnected) => break,
                    Err(mpsc::TryRecvError::Empty) => {}
                }
            }
        })
        .detach();
    }

    pub fn start_conversion(&mut self, cx: &mut Context<Self>) {
        if self.is_running {
            return;
        }
        self.close_all_menus();

        if self.output_mode == OutputMode::AskEveryTime {
            let rx = cx.prompt_for_paths(PathPromptOptions {
                files: false,
                directories: true,
                multiple: false,
                prompt: Some("Choose destination folder for converted files".into()),
            });
            cx.spawn(async move |this, cx| {
                let Ok(Ok(Some(paths))) = rx.await else {
                    return;
                };
                if let Some(dir) = paths.into_iter().next() {
                    let _ = this.update(cx, |app, cx| {
                        app.execute_conversion_with_dir(Some(dir), cx);
                    });
                }
            })
            .detach();
            return;
        }

        let target_dir = match self.output_mode {
            OutputMode::SameAsSource => None,
            OutputMode::DefaultFolder => self.output_dir.clone(),
            OutputMode::AskEveryTime => unreachable!(),
        };
        self.execute_conversion_with_dir(target_dir, cx);
    }

    fn execute_conversion_with_dir(&mut self, target_dir: Option<PathBuf>, cx: &mut Context<Self>) {
        let policy = OutputPolicy {
            output_dir: target_dir,
            collision: self.collision,
            protect_source: true,
        };
        let concurrency = self.workers;

        let default_opts = self.default_conversion_options();
        let mut jobs = Vec::new();
        let mut no_target = 0usize;
        let mut unsupported = 0usize;
        for entry in self.entries.iter_mut().filter(|e| e.selected) {
            if let Some(target) = entry.target_format {
                if let Err(err) = self.service.registry().resolve_engine(
                    anyvert_core::Operation::Convert,
                    entry.detected_format,
                    target,
                ) {
                    entry.status = JobStatus::Failed;
                    entry.error_message = Some(err.to_string());
                    unsupported += 1;
                    continue;
                }
                entry.status = JobStatus::Queued;
                entry.error_message = None;
                let opts = self
                    .per_file_options
                    .get(&entry.id)
                    .cloned()
                    .unwrap_or_else(|| default_opts.clone());
                let mut job_policy = policy.clone();
                job_policy.collision = opts.resolve_collision(self.collision);
                jobs.push(AnyvertService::build_job(entry, target, opts, job_policy));
            } else {
                no_target += 1;
            }
        }

        if jobs.is_empty() {
            let msg = if unsupported > 0 {
                format!("{unsupported} selected file(s) have an unsupported conversion pair.")
            } else if no_target > 0 {
                "No selected files have a compatible output format.".to_string()
            } else {
                "Select at least one file to convert.".to_string()
            };
            self.push_toast(ToastKind::Warning, msg, cx);
            cx.notify();
            return;
        }

        let cancel_flag = Arc::new(AtomicBool::new(false));
        self.cancel_flag = Some(Arc::clone(&cancel_flag));
        self.is_running = true;
        self.progress_done = 0;
        self.progress_total = jobs.len();
        self.status_message =
            format!("Converting {} file(s) ({concurrency} workers)…", jobs.len()).into();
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
                        .update(cx, |app, cx| {
                            for ev in batch {
                                app.apply_progress(ev, cx);
                            }
                            if disconnected && app.is_running {
                                app.is_running = false;
                                app.cancel_flag = None;
                            }
                            cx.notify();
                            app.is_running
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

    fn apply_progress(&mut self, event: ProgressEvent, cx: &mut Context<Self>) {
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
                self.status_message = format!("Converting {filename}…").into();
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
                        if !entry.warnings.iter().any(|ex| ex.code == w.code) {
                            entry.warnings.push(w);
                        }
                    }
                }
                let opt_summary = self
                    .per_file_options
                    .get(&result.file_id)
                    .map(ConversionOptions::summary)
                    .filter(|s| !s.is_empty());
                self.store.push_history_deferred(HistoryRecord {
                    timestamp: now_timestamp_display(),
                    source_path: result.source_path.display().to_string(),
                    output_path: result.output_path.map(|p| p.display().to_string()),
                    target_format: target_label,
                    status: result.status,
                    output_size_bytes: result.output_size_bytes,
                    error_message: result.error_message,
                    options_summary: opt_summary,
                });
            }
            ProgressEvent::BatchFinished {
                succeeded,
                failed,
                skipped,
                cancelled,
            } => {
                let _ = self.store.save_history();
                self.is_running = false;
                self.cancel_flag = None;
                let summary = format!(
                    "{succeeded} done · {failed} failed · {skipped} skipped · {cancelled} cancelled"
                );
                self.status_message = summary.clone().into();
                let kind = if failed > 0 {
                    ToastKind::Error
                } else if cancelled > 0 || skipped > 0 {
                    ToastKind::Warning
                } else {
                    ToastKind::Success
                };
                self.push_toast(kind, format!("Batch complete: {summary}"), cx);
            }
        }
    }

    pub fn request_cancel(&mut self, cx: &mut Context<Self>) {
        if let Some(flag) = &self.cancel_flag {
            flag.store(true, Ordering::Relaxed);
            self.status_message = "Cancelling after active step…".into();
            cx.notify();
        }
    }
}

impl Render for AnyvertApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.ensure_active_deep_inspect(cx);
        let queue_count = self.entries.len();
        let selected_count = self.entries.iter().filter(|e| e.selected).count();
        let hist_count = self.store.history.len();

        let output_label = match self.output_mode {
            OutputMode::SameAsSource => "Same folder as source".to_string(),
            OutputMode::AskEveryTime => "Ask every time".to_string(),
            OutputMode::DefaultFolder => self
                .output_dir
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "Choose default folder…".to_string()),
        };
        let progress_pct = if self.progress_total > 0 {
            (self.progress_done as f32 / self.progress_total as f32).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let content = match self.page {
            ActivePage::Home => views::home::render_home_view(self, cx).into_any_element(),
            ActivePage::Workspace => {
                views::workspace::render_workspace_view(self, cx).into_any_element()
            }
            ActivePage::Toolbox => views::toolbox::render_toolbox_view(self, cx).into_any_element(),
            ActivePage::History => views::history::render_history_view(self, cx).into_any_element(),
            ActivePage::Settings => {
                views::settings::render_settings_view(self, cx).into_any_element()
            }
            ActivePage::About => views::about::render_about_view(self, cx).into_any_element(),
        };

        let is_glass = theme::is_glass();

        let mut sidebar_el = div()
            .w(metrics::sidebar_width())
            .flex_none()
            .flex()
            .flex_col()
            .justify_between()
            .p_3();

        if is_glass {
            let g = theme::glass();
            sidebar_el = sidebar_el
                .m_3()
                .mr_0()
                .rounded(px(18.0))
                .bg(linear_gradient(
                    165.0,
                    linear_color_stop(g.secondary_top, 0.0),
                    linear_color_stop(g.secondary_bottom, 1.0),
                ))
                .border_1()
                .border_color(g.secondary_border)
                .shadow(g.secondary_shadows());
        } else {
            sidebar_el = sidebar_el
                .h_full()
                .bg(colors::bg_sidebar())
                .border_r_1()
                .border_color(colors::border_subtle());
        }

        let mut prompt_card = div()
            .px_4()
            .py_3()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_3()
            .rounded(metrics::radius_lg())
            .border_1();

        if is_glass {
            let g = theme::glass();
            prompt_card = prompt_card
                .bg(linear_gradient(
                    165.0,
                    linear_color_stop(g.floating_top, 0.0),
                    linear_color_stop(g.floating_bottom, 1.0),
                ))
                .border_color(g.floating_border)
                .shadow(g.floating_shadows());
        } else {
            prompt_card = prompt_card
                .bg(colors::accent_soft())
                .border_color(colors::accent_border());
        }

        let mut dock_el = div().flex().flex_col().overflow_hidden();
        if is_glass {
            let g = theme::glass();
            dock_el = dock_el
                .mx_5()
                .mt_2()
                .mb_3()
                .rounded(px(18.0))
                .bg(linear_gradient(
                    175.0,
                    linear_color_stop(g.floating_top, 0.0),
                    linear_color_stop(g.floating_bottom, 1.0),
                ))
                .border_1()
                .border_color(g.floating_border)
                .shadow(g.floating_shadows());
        } else {
            dock_el = dock_el
                .bg(colors::bg_sidebar())
                .border_t_1()
                .border_color(colors::border_subtle());
        }

        div()
            .id("anyvert-root")
            .track_focus(&self.focus_handle)
            .relative()
            .font_family(theme::typography().font_family)
            .flex()
            .flex_row()
            .size_full()
            .bg(colors::bg_window())
            .text_color(colors::text_primary())
            .children(is_glass.then(glass_ambient_backdrop))
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                let Some(slider) = this.active_slider else {
                    return;
                };
                if !ev.dragging() {
                    this.active_slider = None;
                    this.save_settings();
                    cx.notify();
                    return;
                }
                let bounds = match slider {
                    ActiveSlider::Quality => this.quality_slider_bounds.get(),
                    ActiveSlider::Workers => this.workers_slider_bounds.get(),
                };
                let w = f32::from(bounds.size.width);
                if w > 1.0 {
                    let ratio = f32::from(ev.position.x - bounds.origin.x) / w;
                    this.update_slider_from_ratio(slider, ratio);
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _ev: &MouseUpEvent, _, cx| {
                    if this.active_slider.take().is_some() {
                        this.save_settings();
                        cx.notify();
                    }
                }),
            )
            .on_drop::<ExternalPaths>(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.page = ActivePage::Workspace;
                let added = this.import_paths(paths.paths());
                if added > 0 {
                    this.push_toast(
                        ToastKind::Info,
                        format!("Dropped {added} file(s) into queue."),
                        cx,
                    );
                }
                cx.notify();
            }))
            .capture_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                let ctrl = event.keystroke.modifiers.control;
                let shift = event.keystroke.modifiers.shift;
                let alt = event.keystroke.modifiers.alt;

                if ctrl && key.eq_ignore_ascii_case("k") {
                    if this.palette_open {
                        this.palette_open = false;
                    } else {
                        this.open_command_palette(window, cx);
                    }
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }

                // Command Palette modal keyboard handling
                if this.palette_open {
                    let all_cmds = this.palette_commands();
                    let filtered = filter_palette_commands(&all_cmds, &this.palette_query);
                    match key {
                        "escape" => {
                            this.palette_open = false;
                            cx.stop_propagation();
                            cx.notify();
                        }
                        "down" => {
                            if !filtered.is_empty() {
                                this.palette_selected_idx =
                                    (this.palette_selected_idx + 1).min(filtered.len() - 1);
                            }
                            cx.stop_propagation();
                            cx.notify();
                        }
                        "up" => {
                            this.palette_selected_idx = this.palette_selected_idx.saturating_sub(1);
                            cx.stop_propagation();
                            cx.notify();
                        }
                        "enter" => {
                            if let Some(cmd) = filtered.get(
                                this.palette_selected_idx
                                    .min(filtered.len().saturating_sub(1)),
                            ) {
                                let cid = cmd.id.clone();
                                this.execute_palette_command(&cid, window, cx);
                            }
                            cx.stop_propagation();
                        }
                        "backspace" => {
                            if ctrl {
                                this.palette_query.clear();
                            } else {
                                this.palette_query.pop();
                            }
                            this.palette_selected_idx = 0;
                            cx.stop_propagation();
                            cx.notify();
                        }
                        _ if ctrl && !alt && key.eq_ignore_ascii_case("v") => {
                            if let Some(text) = read_sanitized_clipboard(cx) {
                                this.palette_query.push_str(&text);
                                this.palette_selected_idx = 0;
                                cx.notify();
                            }
                            cx.stop_propagation();
                        }
                        _ if !ctrl && !alt => {
                            if let Some(ch) = extract_typed_text(event) {
                                this.palette_query.push_str(&ch);
                                this.palette_selected_idx = 0;
                                cx.stop_propagation();
                                cx.notify();
                            }
                        }
                        _ => {}
                    }
                    return;
                }

                // Ctrl+F focuses Toolbox search directly
                if ctrl
                    && !alt
                    && key.eq_ignore_ascii_case("f")
                    && !this.palette_open
                    && this.page == ActivePage::Toolbox
                {
                    this.toolbox_search_focused = true;
                    this.preset_input_focused = false;
                    this.focus_handle.focus(window, cx);
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }

                // Focused inline text input handling (Toolbox search / Preset name)
                if (this.toolbox_search_focused && this.page == ActivePage::Toolbox)
                    || (this.preset_input_focused && this.page == ActivePage::Workspace)
                {
                    match key {
                        "escape" => {
                            if this.toolbox_search_focused && !this.toolbox_query.is_empty() {
                                this.toolbox_query.clear();
                            } else {
                                this.toolbox_search_focused = false;
                                this.preset_input_focused = false;
                            }
                            cx.stop_propagation();
                            cx.notify();
                            return;
                        }
                        "down" if this.toolbox_search_focused => {
                            let filtered =
                                filter_toolbox_tools(this.toolbox_category, &this.toolbox_query);
                            if !filtered.is_empty() {
                                let next_idx = filtered
                                    .iter()
                                    .position(|t| t.id == this.toolbox_selected_tool)
                                    .map(|i| (i + 1).min(filtered.len() - 1))
                                    .unwrap_or_else(|| 1.min(filtered.len() - 1));
                                this.toolbox_selected_tool = filtered[next_idx].id;
                            }
                            cx.stop_propagation();
                            cx.notify();
                            return;
                        }
                        "up" if this.toolbox_search_focused => {
                            let filtered =
                                filter_toolbox_tools(this.toolbox_category, &this.toolbox_query);
                            if !filtered.is_empty() {
                                let prev_idx = filtered
                                    .iter()
                                    .position(|t| t.id == this.toolbox_selected_tool)
                                    .map(|i| i.saturating_sub(1))
                                    .unwrap_or(0);
                                this.toolbox_selected_tool = filtered[prev_idx].id;
                            }
                            cx.stop_propagation();
                            cx.notify();
                            return;
                        }
                        "enter" => {
                            if this.toolbox_search_focused {
                                let filtered = filter_toolbox_tools(
                                    this.toolbox_category,
                                    &this.toolbox_query,
                                );
                                if !filtered.is_empty()
                                    && !filtered.iter().any(|t| t.id == this.toolbox_selected_tool)
                                {
                                    this.toolbox_selected_tool = filtered[0].id;
                                }
                            } else if this.preset_input_focused {
                                this.save_active_as_preset(cx);
                            }
                            this.toolbox_search_focused = false;
                            this.preset_input_focused = false;
                            cx.stop_propagation();
                            cx.notify();
                            return;
                        }
                        "backspace" => {
                            if this.toolbox_search_focused {
                                if ctrl {
                                    this.toolbox_query.clear();
                                } else {
                                    this.toolbox_query.pop();
                                }
                            } else if ctrl {
                                this.preset_name_draft.clear();
                            } else {
                                this.preset_name_draft.pop();
                            }
                            cx.stop_propagation();
                            cx.notify();
                            return;
                        }
                        _ if ctrl && !alt && key.eq_ignore_ascii_case("v") => {
                            if let Some(text) = read_sanitized_clipboard(cx) {
                                if this.toolbox_search_focused {
                                    this.toolbox_query.push_str(&text);
                                } else {
                                    this.preset_name_draft.push_str(&text);
                                }
                                cx.notify();
                            }
                            cx.stop_propagation();
                            return;
                        }
                        _ if !ctrl && !alt => {
                            if let Some(ch) = extract_typed_text(event) {
                                if this.toolbox_search_focused {
                                    this.toolbox_query.push_str(&ch);
                                } else {
                                    this.preset_name_draft.push_str(&ch);
                                }
                                cx.stop_propagation();
                                cx.notify();
                                return;
                            }
                        }
                        _ => {}
                    }
                }

                if ctrl && shift && key.eq_ignore_ascii_case("o") {
                    this.prompt_add_folder(cx);
                } else if ctrl && key.eq_ignore_ascii_case("o") {
                    this.prompt_add_files(cx);
                } else if ctrl && key == "1" {
                    this.close_all_menus();
                    this.page = ActivePage::Home;
                    cx.notify();
                } else if ctrl && key == "2" {
                    this.close_all_menus();
                    this.page = ActivePage::Workspace;
                    cx.notify();
                } else if ctrl && key == "3" {
                    this.close_all_menus();
                    this.page = ActivePage::Toolbox;
                    cx.notify();
                } else if ctrl && key == "4" {
                    this.close_all_menus();
                    this.page = ActivePage::History;
                    cx.notify();
                } else if ctrl && key == "5" {
                    this.close_all_menus();
                    this.confirm_uninstall = false;
                    this.confirm_cli_remove = false;
                    this.confirm_ctx_migrate = false;
                    this.page = ActivePage::Settings;
                    this.refresh_environment_state(cx);
                    cx.notify();
                } else if ctrl && key == "6" {
                    this.close_all_menus();
                    this.page = ActivePage::About;
                    cx.notify();
                } else if ctrl
                    && key.eq_ignore_ascii_case("a")
                    && this.page == ActivePage::Workspace
                {
                    let all_sel =
                        !this.entries.is_empty() && this.entries.iter().all(|e| e.selected);
                    for e in &mut this.entries {
                        e.selected = !all_sel;
                    }
                    cx.notify();
                } else if ctrl && key == "enter" && this.page == ActivePage::Workspace {
                    this.start_conversion(cx);
                } else if key == "down" && this.page == ActivePage::Workspace && !this.entries.is_empty() {
                    let next_idx = this
                        .active_entry_id
                        .and_then(|id| this.entries.iter().position(|e| e.id == id))
                        .map(|i| (i + 1).min(this.entries.len() - 1))
                        .unwrap_or(0);
                    let next_id = this.entries[next_idx].id;
                    this.focus_entry(next_id);
                    cx.notify();
                } else if key == "up" && this.page == ActivePage::Workspace && !this.entries.is_empty() {
                    let prev_idx = this
                        .active_entry_id
                        .and_then(|id| this.entries.iter().position(|e| e.id == id))
                        .map(|i| i.saturating_sub(1))
                        .unwrap_or(0);
                    let prev_id = this.entries[prev_idx].id;
                    this.focus_entry(prev_id);
                    cx.notify();
                } else if key == "tab"
                    && !ctrl
                    && !alt
                    && !this.toolbox_search_focused
                    && !this.preset_input_focused
                {
                    let pages = [
                        ActivePage::Home,
                        ActivePage::Workspace,
                        ActivePage::Toolbox,
                        ActivePage::History,
                        ActivePage::Settings,
                        ActivePage::About,
                    ];
                    if let Some(pos) = pages.iter().position(|p| *p == this.page) {
                        let next = if shift {
                            (pos + pages.len() - 1) % pages.len()
                        } else {
                            (pos + 1) % pages.len()
                        };
                        this.close_all_menus();
                        this.page = pages[next];
                        cx.notify();
                    }
                } else if key == "escape" {
                    if this.open_format_menu_for.is_some()
                        || this.open_global_menu
                        || this.open_resize_menu
                        || this.open_collision_menu
                        || this.open_output_mode_menu
                        || this.open_theme_menu
                    {
                        this.close_all_menus();
                        cx.notify();
                    } else if this.is_running {
                        this.request_cancel(cx);
                    }
                } else if key == "delete" && this.page == ActivePage::Workspace && !this.is_running
                {
                    this.remove_selected();
                    cx.notify();
                }
            }))
            // Left Navigation Rail (floating Secondary Glass rail in Apple Liquid Glass)
            .child(
                sidebar_el
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_5()
                            // Brand mark themed per design language
                            .child(
                                div()
                                    .px_1p5()
                                    .pt_1p5()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_2p5()
                                    .child(
                                        div()
                                            .size(px(32.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .rounded(metrics::radius_md())
                                            .bg(colors::accent())
                                            .shadow(shadows::accent_glow())
                                            .child(icons::icon(
                                                icons::BRAND_LAYERS,
                                                metrics::ICON_MD,
                                                colors::on_accent(),
                                            )),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .font_family(theme::typography().display_family)
                                                    .text_sm()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(colors::text_primary())
                                                    .child("AnyVerto"),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(colors::text_muted())
                                                    .child("Local · Offline"),
                                            ),
                                    ),
                            )
                            // Navigation groups
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(div().px_2p5().pb_1().child(section_label("Workspace")))
                                    .child(
                                        nav_item(
                                            "nav-home",
                                            "Home",
                                            icons::HOME,
                                            self.page == ActivePage::Home,
                                            None,
                                        )
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.close_all_menus();
                                                this.page = ActivePage::Home;
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                    .child(
                                        nav_item(
                                            "nav-ws",
                                            "Queue",
                                            icons::FILES,
                                            self.page == ActivePage::Workspace,
                                            (queue_count > 0).then(|| queue_count.to_string()),
                                        )
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.close_all_menus();
                                                this.page = ActivePage::Workspace;
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                    .child(
                                        nav_item(
                                            "nav-toolbox",
                                            "Toolbox",
                                            icons::WRENCH,
                                            self.page == ActivePage::Toolbox,
                                            Some(TOOLBOX_TOOLS.len().to_string()),
                                        )
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.close_all_menus();
                                                this.page = ActivePage::Toolbox;
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                    .child(
                                        nav_item(
                                            "nav-hist",
                                            "History",
                                            icons::CLOCK,
                                            self.page == ActivePage::History,
                                            (hist_count > 0).then(|| hist_count.to_string()),
                                        )
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.close_all_menus();
                                                this.page = ActivePage::History;
                                                this.confirm_clear_history = false;
                                                cx.notify();
                                            }),
                                        ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(div().px_2p5().pb_1().child(section_label("System")))
                                    .child(
                                        nav_item(
                                            "nav-set",
                                            "Settings",
                                            icons::SLIDERS,
                                            self.page == ActivePage::Settings,
                                            None,
                                        )
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.close_all_menus();
                                                this.confirm_uninstall = false;
                                                this.confirm_cli_remove = false;
                                                this.confirm_ctx_migrate = false;
                                                this.page = ActivePage::Settings;
                                                this.refresh_environment_state(cx);
                                                cx.notify();
                                            }),
                                        ),
                                    )
                                    .child(
                                        nav_item(
                                            "nav-about",
                                            "About",
                                            icons::INFO,
                                            self.page == ActivePage::About,
                                            None,
                                        )
                                        .on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.close_all_menus();
                                                this.page = ActivePage::About;
                                                cx.notify();
                                            }),
                                        ),
                                    ),
                            ),
                    )
                    // Bottom sidebar controls: Quick Command trigger + anchored Theme & Polarity selector
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                secondary_btn(
                                    "sidebar-palette-btn",
                                    "Commands · Ctrl+K",
                                    Some(icons::SEARCH),
                                )
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.open_command_palette(window, cx);
                                })),
                            )
                            .child(
                                div()
                                    .relative()
                                    .flex()
                                    .flex_col()
                                    .child({
                                        let mut pill = div()
                                            .id("sidebar-theme-pill")
                                            .px_2p5()
                                            .py_2()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .justify_between()
                                            .gap_2()
                                            .rounded(metrics::radius_md())
                                            .border_1()
                                            .cursor_pointer();
                                        if is_glass {
                                            let g = theme::glass();
                                            pill = pill
                                                .bg(linear_gradient(
                                                    180.0,
                                                    linear_color_stop(g.interactive_top, 0.0),
                                                    linear_color_stop(g.interactive_bottom, 1.0),
                                                ))
                                                .border_color(if self.open_theme_menu {
                                                    colors::focus_ring()
                                                } else {
                                                    g.interactive_border
                                                })
                                                .shadow(g.interactive_shadows())
                                                .hover(move |s| {
                                                    s.bg(linear_gradient(
                                                        180.0,
                                                        linear_color_stop(
                                                            g.interactive_hover_top,
                                                            0.0,
                                                        ),
                                                        linear_color_stop(
                                                            g.interactive_hover_bottom,
                                                            1.0,
                                                        ),
                                                    ))
                                                });
                                        } else {
                                            pill = pill
                                                .bg(colors::bg_surface())
                                                .border_color(if self.open_theme_menu {
                                                    colors::focus_ring()
                                                } else {
                                                    colors::border_subtle()
                                                })
                                                .hover(|s| s.bg(colors::bg_surface_hover()));
                                        }
                                        pill
                                    }
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let next = !this.open_theme_menu;
                                        this.close_all_menus();
                                        this.open_theme_menu = next;
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .overflow_hidden()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(colors::text_primary())
                                                    .truncate()
                                                    .child(self.theme_preset.label()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(10.5))
                                                    .text_color(colors::text_muted())
                                                    .child(format!(
                                                        "{} · switch theme",
                                                        self.appearance_mode.label()
                                                    )),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .px_1p5()
                                            .py(px(1.5))
                                            .rounded(metrics::radius_pill())
                                            .bg(colors::bg_control())
                                            .text_size(px(10.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(colors::text_secondary())
                                            .child(if theme::active_is_dark() {
                                                "DARK"
                                            } else {
                                                "LIGHT"
                                            }),
                                    ))
                                    .children(self.open_theme_menu.then(|| {
                                        floating_menu(
                                            px(216.0),
                                            div()
                                                .id("sidebar-theme-menu")
                                                .flex()
                                                .flex_col()
                                                .gap(px(2.0))
                                                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                                    this.open_theme_menu = false;
                                                    cx.notify();
                                                }))
                                                .child(
                                                    div()
                                                        .px_2()
                                                        .py_1()
                                                        .text_xs()
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(colors::text_muted())
                                                        .child("Design Language"),
                                                )
                                                .children(ThemePreset::ALL.iter().copied().map(
                                                    |preset| {
                                                        dropdown_option(
                                                            SharedString::from(format!(
                                                                "sb-thm-{preset:?}"
                                                            )),
                                                            preset.label(),
                                                            None,
                                                            self.theme_preset == preset,
                                                        )
                                                        .on_click(cx.listener(
                                                            move |this, _, window, cx| {
                                                                this.set_theme(preset, window, cx);
                                                            },
                                                        ))
                                                    },
                                                ))
                                                .child(
                                                    div()
                                                        .my_1()
                                                        .border_t_1()
                                                        .border_color(colors::border_subtle()),
                                                )
                                                .child(
                                                    div()
                                                        .px_2()
                                                        .py_1()
                                                        .text_xs()
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(colors::text_muted())
                                                        .child("Color Mode"),
                                                )
                                                .children(
                                                    AppearanceMode::ALL.iter().copied().map(
                                                        |mode| {
                                                            dropdown_option(
                                                                SharedString::from(format!(
                                                                    "sb-pol-{mode:?}"
                                                                )),
                                                                mode.label(),
                                                                None,
                                                                self.appearance_mode == mode,
                                                            )
                                                            .on_click(cx.listener(
                                                                move |this, _, window, cx| {
                                                                    this.set_appearance_mode(
                                                                        mode, window, cx,
                                                                    );
                                                                },
                                                            ))
                                                        },
                                                    ),
                                                ),
                                        )
                                    })),
                            ),
                    ),
            )
            // Main Content Column
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .min_h_0()
                    .overflow_hidden()
                    .bg(colors::bg_canvas())
                    // First-run right-click context menu setup prompt
                    .children(self.show_first_run_prompt.then(|| {
                        div()
                            .w_full()
                            .min_w_0()
                            .px_5()
                            .pt_3()
                            .child(
                                prompt_card
                                    .w_full()
                                    .min_w_0()
                                    .flex_wrap()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_2p5()
                                            .flex_1()
                                            .min_w(px(240.0))
                                            .child(icons::icon(
                                                icons::SHIELD,
                                                metrics::ICON_SM,
                                                colors::accent_text(),
                                            ))
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .overflow_hidden()
                                                    .gap(px(1.0))
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(colors::text_primary())
                                                            .child("Add \"Convert to...\" to Windows right-click menu?"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(colors::text_secondary())
                                                            .child("Right-click one or many files in Explorer to import them straight into AnyVerto (per-user, no Admin required)."),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_2()
                                            .flex_none()
                                            .child(
                                                components::secondary_btn(
                                                    "fr-skip",
                                                    "Not now",
                                                    None,
                                                )
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.dismiss_first_run_prompt(cx);
                                                })),
                                            )
                                            .child(
                                                primary_btn(
                                                    "fr-enable",
                                                    "Enable",
                                                    Some(icons::SHIELD),
                                                )
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.enable_context_menu_per_user(cx);
                                                })),
                                            ),
                                    ),
                            )
                    }))
                    // Optional Toast overlay strip
                    .children(self.toast.as_ref().map(|t| {
                        div()
                            .w_full()
                            .min_w_0()
                            .px_5()
                            .pt_3()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(div().flex_1().min_w_0().child(toast_banner(t)))
                            .child(
                                icon_btn("toast-dismiss", icons::X_CLOSE).on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.toast = None;
                                        cx.notify();
                                    },
                                )),
                            )
                    }))
                    // Active page
                    .child(content)
                    // Execution Dock (shown on Queue or while a batch is actively running so other views stay unclipped)
                    .children((self.page == ActivePage::Workspace || self.is_running).then(|| {
                        dock_el
                            // Sleek progress rail
                            .child(progress_rail(progress_pct, self.is_running))
                            .child(
                                div()
                                    .px_5()
                                    .py_3()
                                    .flex()
                                    .flex_row()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_3()
                                    // Status & output folder chip
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_3()
                                            .flex_1()
                                            .min_w_0()
                                            .overflow_hidden()
                                            .child(
                                                {
                                                    let mut chip = div()
                                                        .id("footer-out-chip")
                                                        .h(px(28.0))
                                                        .px_3()
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap_1p5()
                                                        .rounded(if is_glass {
                                                            metrics::radius_pill()
                                                        } else {
                                                            metrics::radius_md()
                                                        })
                                                        .border_1()
                                                        .cursor_pointer();
                                                    if is_glass {
                                                        let g = theme::glass();
                                                        chip = chip
                                                            .bg(linear_gradient(
                                                                180.0,
                                                                linear_color_stop(
                                                                    g.interactive_top,
                                                                    0.0,
                                                                ),
                                                                linear_color_stop(
                                                                    g.interactive_bottom,
                                                                    1.0,
                                                                ),
                                                            ))
                                                            .border_color(g.interactive_border)
                                                            .shadow(g.interactive_shadows())
                                                            .hover(move |s| {
                                                                s.bg(linear_gradient(
                                                                    180.0,
                                                                    linear_color_stop(
                                                                        g.interactive_hover_top,
                                                                        0.0,
                                                                    ),
                                                                    linear_color_stop(
                                                                        g.interactive_hover_bottom,
                                                                        1.0,
                                                                    ),
                                                                ))
                                                            });
                                                    } else {
                                                        chip = chip
                                                            .bg(colors::bg_surface())
                                                            .border_color(colors::border_default())
                                                            .hover(|s| {
                                                                s.border_color(
                                                                    colors::border_strong(),
                                                                )
                                                                .bg(colors::bg_control())
                                                            });
                                                    }
                                                    chip
                                                }
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.prompt_output_folder(cx);
                                                    }))
                                                    .child(icons::icon(
                                                        icons::FOLDER,
                                                        metrics::ICON_XS,
                                                        colors::text_secondary(),
                                                    ))
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(colors::text_secondary())
                                                            .truncate()
                                                            .child(output_label),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(colors::text_muted())
                                                    .truncate()
                                                    .child(self.status_message.clone()),
                                            ),
                                    )
                                    // Primary CTA / Cancel
                                    .child(if self.is_running {
                                        danger_btn("dock-cancel", "Cancel", Some(icons::X_CLOSE))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.request_cancel(cx);
                                            }))
                                            .into_any_element()
                                    } else {
                                        primary_btn(
                                            "dock-convert",
                                            if selected_count > 0 {
                                                format!("Convert ({selected_count})")
                                            } else {
                                                "Convert".to_string()
                                            },
                                            Some(icons::PLAY),
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.start_conversion(cx);
                                        }))
                                        .into_any_element()
                                    }),
                            )
                    })),
            )
            .children(
                self.palette_open
                    .then(|| views::palette::render_command_palette(self, cx)),
            )
    }
}

fn run_deep_inspect_for_format(path: &Path, fmt: FileFormat) -> DeepInspectData {
    match fmt {
        FileFormat::Pdf => match inspect_pdf(path) {
            Ok(info) => DeepInspectData::Pdf {
                info,
                text_preview: None,
            },
            Err(e) => DeepInspectData::Error(e.to_string()),
        },
        FileFormat::Epub => match inspect_epub(path) {
            Ok(info) => DeepInspectData::Epub { info },
            Err(e) => DeepInspectData::Error(e.to_string()),
        },
        FileFormat::Stl
        | FileFormat::Obj
        | FileFormat::Off
        | FileFormat::Ply
        | FileFormat::Gltf
        | FileFormat::Glb
        | FileFormat::ThreeMf => match inspect_mesh(path, fmt) {
            Ok(info) => DeepInspectData::Mesh { info },
            Err(e) => DeepInspectData::Error(e.to_string()),
        },
        FileFormat::GeoJson
        | FileFormat::Gpx
        | FileFormat::Kml
        | FileFormat::Kmz
        | FileFormat::Shp => match inspect_gis(path, fmt) {
            Ok(info) => DeepInspectData::Gis { info },
            Err(e) => DeepInspectData::Error(e.to_string()),
        },
        FileFormat::Ttf | FileFormat::Otf | FileFormat::Ttc | FileFormat::Woff => {
            match inspect_font(path) {
                Ok(info) => DeepInspectData::Font { info },
                Err(e) => DeepInspectData::Error(e.to_string()),
            }
        }
        _ => match fmt.category() {
            FormatCategory::Image => match inspect_image_metadata(path) {
                Ok(info) => DeepInspectData::Image { info },
                Err(e) => DeepInspectData::Error(e.to_string()),
            },
            FormatCategory::Audio => match inspect_audio(path) {
                Ok(info) => {
                    let waveform = extract_audio_waveform(path, 48).unwrap_or_default();
                    DeepInspectData::Audio { info, waveform }
                }
                Err(e) => DeepInspectData::Error(e.to_string()),
            },
            FormatCategory::Video => match inspect_video_container(path) {
                Ok(info) => DeepInspectData::Video { info },
                Err(e) => DeepInspectData::Error(e.to_string()),
            },
            FormatCategory::Archive => match list_archive_entries(path, fmt) {
                Ok(entries) => DeepInspectData::Archive {
                    format_label: fmt.display_name().to_string(),
                    entries,
                    integrity: None,
                },
                Err(e) => DeepInspectData::Error(e.to_string()),
            },
            _ => DeepInspectData::Error("Deep inspection not available for this format.".into()),
        },
    }
}

fn execute_toolbox_tool(
    tool_id: &str,
    paths: &[PathBuf],
    out_root: Option<&Path>,
    collision: CollisionPolicy,
) -> (DeepInspectData, Option<String>) {
    let first = &paths[0];
    let mut svc = AnyvertService::new();
    let detected = svc
        .import_file(first)
        .map(|e| e.detected_format)
        .unwrap_or(FileFormat::Unknown);
    let policy = OutputPolicy {
        output_dir: out_root.map(Path::to_path_buf),
        collision,
        protect_source: true,
    };
    let overwrite = collision == CollisionPolicy::Overwrite;
    let base_dir = out_root
        .map(Path::to_path_buf)
        .or_else(|| first.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."));

    match tool_id {
        "img-inspect" => match inspect_image_metadata(first) {
            Ok(info) => (DeepInspectData::Image { info }, None),
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        "img-contact-sheet" => {
            let dest = plan_output_path(first, FileFormat::Png, &policy, &[])
                .map(|p| p.path)
                .unwrap_or_else(|_| base_dir.join("contact_sheet.png"));
            match create_contact_sheet(paths, &dest, 4, 240) {
                Ok((w, h)) => {
                    let msg = format!(
                        "Created {w}×{h} contact sheet → {}",
                        dest.file_name().unwrap_or_default().to_string_lossy()
                    );
                    (
                        DeepInspectData::TextPreview {
                            title: "Contact Sheet Created".into(),
                            body: format!("Saved {w}×{h} PNG grid to:\n{}", dest.display()),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "img-tiff-split" => {
            let out_dir = base_dir.join("tiff_pages");
            match split_tiff_pages(first, &out_dir) {
                Ok(files) => {
                    let msg = format!(
                        "Extracted {} TIFF frame(s) into {}",
                        files.len(),
                        out_dir.display()
                    );
                    (
                        DeepInspectData::TextPreview {
                            title: "TIFF Split Complete".into(),
                            body: files
                                .iter()
                                .map(|p| p.display().to_string())
                                .collect::<Vec<_>>()
                                .join("\n"),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "img-optimize-png" => match plan_output_path(first, FileFormat::Png, &policy, &[]) {
            Ok(planned) => match optimize_png_lossless(first, &planned.path, overwrite) {
                Ok((orig, opt)) => {
                    let saved = orig.saturating_sub(opt);
                    let msg = format!(
                        "Optimized PNG: {} → {} (saved {})",
                        format_bytes(orig),
                        format_bytes(opt),
                        format_bytes(saved)
                    );
                    (
                        DeepInspectData::TextPreview {
                            title: "PNG Optimization Complete".into(),
                            body: format!("{msg}\nSaved to: {}", planned.path.display()),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            },
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        "img-strip-meta" => match plan_output_path(first, detected, &policy, &[]) {
            Ok(planned) => match strip_image_metadata(first, &planned.path, overwrite) {
                Ok(sz) => {
                    let msg = format!(
                        "Stripped metadata → {} ({})",
                        planned
                            .path
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy(),
                        format_bytes(sz)
                    );
                    (
                        DeepInspectData::TextPreview {
                            title: "Metadata Stripped".into(),
                            body: format!("Clean output written to:\n{}", planned.path.display()),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            },
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        "audio-inspect" => match inspect_audio(first) {
            Ok(info) => {
                let waveform = extract_audio_waveform(first, 64).unwrap_or_default();
                (DeepInspectData::Audio { info, waveform }, None)
            }
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        "video-inspect" => match inspect_video_container(first) {
            Ok(info) => (DeepInspectData::Video { info }, None),
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        "img-merge-pdf" => {
            let dest = plan_output_path(first, FileFormat::Pdf, &policy, &[])
                .map(|p| p.path)
                .unwrap_or_else(|_| base_dir.join("combined.pdf"));
            match combine_images_to_pdf(paths, &dest, 85, None, overwrite) {
                Ok((sz, _warns)) => {
                    let msg = format!("Combined {} image(s) -> {}", paths.len(), format_bytes(sz));
                    (
                        DeepInspectData::TextPreview {
                            title: "Images Combined into PDF".into(),
                            body: format!("Saved PDF ({}):\n{}", format_bytes(sz), dest.display()),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "pdf-inspect" => match inspect_pdf(first) {
            Ok(info) => (
                DeepInspectData::Pdf {
                    info,
                    text_preview: None,
                },
                None,
            ),
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        "pdf-extract-text" => match inspect_pdf(first) {
            Ok(info) => match extract_pdf_text(first) {
                Ok(text) => (
                    DeepInspectData::Pdf {
                        info,
                        text_preview: Some(if text.trim().is_empty() {
                            "(No extractable embedded text found on PDF pages.)".to_string()
                        } else {
                            text.chars().take(12_000).collect()
                        }),
                    },
                    None,
                ),
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            },
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        "pdf-rotate" => match plan_output_path(first, FileFormat::Pdf, &policy, &[]) {
            Ok(planned) => match rotate_pdf_pages(first, &planned.path, 90, overwrite) {
                Ok(sz) => {
                    let msg = format!(
                        "Rotated PDF 90° → {} ({})",
                        planned
                            .path
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy(),
                        format_bytes(sz)
                    );
                    (
                        DeepInspectData::TextPreview {
                            title: "PDF Rotated 90° CW".into(),
                            body: format!("Saved to:\n{}", planned.path.display()),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            },
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        "pdf-split" => {
            let out_dir = base_dir.join("split_pages");
            match split_pdf_pages(first, &out_dir) {
                Ok(pages) => {
                    let msg = format!("Split PDF into {} single-page file(s).", pages.len());
                    (
                        DeepInspectData::TextPreview {
                            title: "PDF Split Complete".into(),
                            body: pages
                                .iter()
                                .map(|p| p.display().to_string())
                                .collect::<Vec<_>>()
                                .join("\n"),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "pdf-extract-images" => {
            let out_dir = base_dir.join("pdf_images");
            match extract_pdf_images(first, &out_dir) {
                Ok(imgs) => {
                    let msg = format!("Extracted {} JPEG image(s) from PDF.", imgs.len());
                    (
                        DeepInspectData::TextPreview {
                            title: "PDF Images Extracted".into(),
                            body: if imgs.is_empty() {
                                "No embedded DCTDecode (JPEG) images found.".to_string()
                            } else {
                                imgs.iter()
                                    .map(|p| p.display().to_string())
                                    .collect::<Vec<_>>()
                                    .join("\n")
                            },
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "pdf-merge" => {
            let dest = plan_unique_named_output(&base_dir, "merged", "pdf", overwrite);
            match merge_pdfs(paths, &dest, overwrite) {
                Ok(sz) => {
                    let msg = format!("Merged {} PDF(s) ({})", paths.len(), format_bytes(sz));
                    (
                        DeepInspectData::TextPreview {
                            title: "PDFs Merged".into(),
                            body: format!("Output PDF:\n{}", dest.display()),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "pdf-strip-meta" => match plan_output_path(first, FileFormat::Pdf, &policy, &[]) {
            Ok(planned) => match strip_pdf_metadata(first, &planned.path, overwrite) {
                Ok(sz) => {
                    let msg = format!("Stripped PDF metadata ({})", format_bytes(sz));
                    (
                        DeepInspectData::TextPreview {
                            title: "PDF Metadata Stripped".into(),
                            body: format!("Clean PDF written to:\n{}", planned.path.display()),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            },
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        "office-extract-media" => {
            let out_dir = base_dir.join("extracted_media");
            match extract_container_media(first, &out_dir) {
                Ok(count) => {
                    let msg = format!("Extracted {count} media file(s).");
                    (
                        DeepInspectData::TextPreview {
                            title: "Container Media Extracted".into(),
                            body: format!("Extracted {count} file(s) into:\n{}", out_dir.display()),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "archive-list" => match list_archive_entries(first, detected) {
            Ok(entries) => (
                DeepInspectData::Archive {
                    format_label: detected.display_name().to_string(),
                    entries,
                    integrity: None,
                },
                None,
            ),
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        "archive-verify" => {
            let entries = list_archive_entries(first, detected).unwrap_or_default();
            match verify_archive_integrity(first, detected) {
                Ok(rep) => (
                    DeepInspectData::Archive {
                        format_label: detected.display_name().to_string(),
                        entries,
                        integrity: Some(rep),
                    },
                    None,
                ),
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "archive-extract" => {
            let stem = anyvert_core::sanitize_filename_stem(
                &first
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "extracted".to_string()),
            );
            let out_dir = base_dir.join(format!("{stem}_extracted"));
            let res = match detected {
                FileFormat::Zip | FileFormat::Cbz | FileFormat::Kmz => {
                    extract_zip_safe(first, &out_dir)
                }
                FileFormat::SevenZip => extract_7z_safe(first, &out_dir),
                FileFormat::Tar | FileFormat::Cbt => {
                    extract_tar_safe(first, &out_dir, anyvert_app::TarCompression::None)
                }
                FileFormat::TarGz => {
                    extract_tar_safe(first, &out_dir, anyvert_app::TarCompression::Gzip)
                }
                FileFormat::TarXz => {
                    extract_tar_safe(first, &out_dir, anyvert_app::TarCompression::Xz)
                }
                FileFormat::TarBz2 => {
                    extract_tar_safe(first, &out_dir, anyvert_app::TarCompression::Bzip2)
                }
                FileFormat::Rar | FileFormat::Cbr => extract_rar_safe(first, &out_dir),
                other => Err(anyvert_core::AnyvertError::UnsupportedConversion {
                    from: other.display_name().to_string(),
                    to: "extracted folder".to_string(),
                    reason: "not a supported multi-file archive".to_string(),
                }),
            };
            match res {
                Ok(()) => {
                    let msg = format!("Extracted archive safely to {}", out_dir.display());
                    (
                        DeepInspectData::TextPreview {
                            title: "Archive Extracted Safely".into(),
                            body: format!("Output folder:\n{}", out_dir.display()),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "archive-create" => {
            let dest = plan_unique_named_output(&base_dir, "archive", "zip", overwrite);
            let res = anyvert_core::AtomicStage::create(&dest).and_then(|stage| {
                create_zip(paths, stage.temp_path())?;
                stage.commit(overwrite)
            });
            match res {
                Ok(sz) => {
                    let msg = format!(
                        "Created ZIP archive ({}) at {}",
                        format_bytes(sz),
                        dest.display()
                    );
                    (
                        DeepInspectData::TextPreview {
                            title: "ZIP Archive Created".into(),
                            body: format!(
                                "Packed {} file(s) ({}) into:\n{}",
                                paths.len(),
                                format_bytes(sz),
                                dest.display()
                            ),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "cbz-create" => {
            let dest = plan_unique_named_output(&base_dir, "comic", "cbz", overwrite);
            match create_cbz(paths, &dest) {
                Ok(sz) => {
                    let msg = format!("Created CBZ ({})", format_bytes(sz));
                    (
                        DeepInspectData::TextPreview {
                            title: "Comic CBZ Created".into(),
                            body: format!(
                                "Bundled {} image(s) ({}) into:\n{}",
                                paths.len(),
                                format_bytes(sz),
                                dest.display()
                            ),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "epub-inspect" => match inspect_epub(first) {
            Ok(info) => (DeepInspectData::Epub { info }, None),
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        "mesh-inspect" => match inspect_mesh(first, detected) {
            Ok(info) => (DeepInspectData::Mesh { info }, None),
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        "gis-inspect" => match inspect_gis(first, detected) {
            Ok(info) => (DeepInspectData::Gis { info }, None),
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        "font-inspect" => match inspect_font(first) {
            Ok(info) => (DeepInspectData::Font { info }, None),
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        "font-unpack-ttc" => {
            let out_dir = base_dir.join("unpacked_fonts");
            match unpack_ttc_faces(first, &out_dir) {
                Ok(faces) => {
                    let msg = format!("Unpacked {} font face(s).", faces.len());
                    (
                        DeepInspectData::TextPreview {
                            title: "TTC Font Faces Unpacked".into(),
                            body: faces
                                .iter()
                                .map(|p| p.display().to_string())
                                .collect::<Vec<_>>()
                                .join("\n"),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "file-split-chunks" => {
            let out_dir = base_dir.join("chunks");
            match split_file_chunks(first, &out_dir, 10 * 1024 * 1024) {
                Ok(parts) => {
                    let msg = format!("Split file into {} × 10 MiB chunk(s).", parts.len());
                    (
                        DeepInspectData::TextPreview {
                            title: "File Split Complete".into(),
                            body: parts
                                .iter()
                                .map(|p| p.display().to_string())
                                .collect::<Vec<_>>()
                                .join("\n"),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "file-rejoin-chunks" => {
            let mut sorted = paths.to_vec();
            sorted.sort();
            let stem = first
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "rejoined.bin".to_string());
            let clean_name = stem
                .rsplit_once(".part")
                .map(|(prefix, _)| prefix.to_string())
                .unwrap_or_else(|| format!("rejoined_{stem}"));
            let clean_path = Path::new(&clean_name);
            let c_stem = anyvert_core::sanitize_filename_stem(
                &clean_path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "rejoined".to_string()),
            );
            let c_ext = clean_path
                .extension()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default();
            let dest = plan_unique_named_output(&base_dir, &c_stem, &c_ext, false);
            match rejoin_file_chunks(&sorted, &dest) {
                Ok(sz) => {
                    let msg = format!("Rejoined {} chunk(s) ({})", sorted.len(), format_bytes(sz));
                    (
                        DeepInspectData::TextPreview {
                            title: "Chunks Rejoined".into(),
                            body: format!(
                                "Reassembled {} into:\n{}",
                                format_bytes(sz),
                                dest.display()
                            ),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "data-merge-csv" => {
            let dest = plan_unique_named_output(&base_dir, "merged", "csv", overwrite);
            match merge_csv_files(paths, &dest, true, overwrite) {
                Ok(sz) => {
                    let msg = format!("Merged {} CSV file(s) ({})", paths.len(), format_bytes(sz));
                    (
                        DeepInspectData::TextPreview {
                            title: "CSV Files Merged".into(),
                            body: format!("Merged output:\n{}", dest.display()),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "data-merge-text" => {
            let dest = plan_unique_named_output(&base_dir, "merged", "txt", overwrite);
            match merge_text_files(paths, &dest, overwrite) {
                Ok(sz) => {
                    let msg = format!("Merged {} text file(s) ({})", paths.len(), format_bytes(sz));
                    (
                        DeepInspectData::TextPreview {
                            title: "Text Files Merged".into(),
                            body: format!("Merged output:\n{}", dest.display()),
                        },
                        Some(msg),
                    )
                }
                Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
            }
        }
        "file-dedup" => match find_duplicates(paths) {
            Ok(groups) => {
                let total_extra: usize =
                    groups.iter().map(|g| g.paths.len().saturating_sub(1)).sum();
                let body = if groups.is_empty() {
                    format!(
                        "Scanned {} file(s): no exact SHA-256 duplicates found.",
                        paths.len()
                    )
                } else {
                    groups
                        .iter()
                        .enumerate()
                        .map(|(idx, g)| {
                            format!(
                                "Group #{} ({}, {} copies):\n{}",
                                idx + 1,
                                format_bytes(g.size_bytes),
                                g.paths.len(),
                                g.paths
                                    .iter()
                                    .map(|p| format!("  - {}", p.display()))
                                    .collect::<Vec<_>>()
                                    .join("\n")
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n\n")
                };
                (
                    DeepInspectData::TextPreview {
                        title: format!("SHA-256 Duplicate Scan ({total_extra} duplicate(s))"),
                        body,
                    },
                    Some(format!(
                        "Found {total_extra} duplicate file(s) across {} group(s).",
                        groups.len()
                    )),
                )
            }
            Err(e) => (DeepInspectData::Error(e.to_string()), Some(e.to_string())),
        },
        _ => (
            DeepInspectData::Error(format!("Unknown utility '{tool_id}'")),
            None,
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn execute_smart_action_bg(
    action_id: &str,
    snapshot: &[(PathBuf, FileFormat, bool)],
    policy: &OutputPolicy,
    overwrite: bool,
    quality: u8,
    max_width: Option<u32>,
    out_dir_opt: Option<&Path>,
) -> (ToastKind, String, Option<HistoryRecord>) {
    match action_id {
        "images-to-pdf" => {
            let sources: Vec<PathBuf> = snapshot
                .iter()
                .filter(|(_, fmt, _)| fmt.category() == FormatCategory::Image)
                .map(|(p, _, _)| p.clone())
                .collect();
            if let Some(seed) = sources.first()
                && let Ok(planned) = plan_output_path(seed, FileFormat::Pdf, policy, &[])
            {
                match combine_images_to_pdf(&sources, &planned.path, quality, max_width, overwrite)
                {
                    Ok((size, _)) => (
                        ToastKind::Success,
                        format!(
                            "Combined {} images → {} ({})",
                            sources.len(),
                            planned
                                .path
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy(),
                            format_bytes(size)
                        ),
                        Some(HistoryRecord {
                            timestamp: now_timestamp_display(),
                            source_path: format!("{} images combined", sources.len()),
                            output_path: Some(planned.path.display().to_string()),
                            target_format: "PDF".to_string(),
                            status: JobStatus::Succeeded,
                            output_size_bytes: Some(size),
                            error_message: None,
                            options_summary: None,
                        }),
                    ),
                    Err(err) => (ToastKind::Error, format!("PDF failed: {err}"), None),
                }
            } else {
                (
                    ToastKind::Warning,
                    "No compatible images selected.".to_string(),
                    None,
                )
            }
        }
        "png-optimize" => {
            let sources: Vec<PathBuf> = snapshot
                .iter()
                .filter(|(_, fmt, _)| *fmt == FileFormat::Png)
                .map(|(p, _, _)| p.clone())
                .collect();
            let mut ok = 0usize;
            let mut failed = 0usize;
            let mut saved_total = 0u64;
            for src in sources {
                if let Ok(planned) = plan_output_path(&src, FileFormat::Png, policy, &[]) {
                    match optimize_png_lossless(&src, &planned.path, false) {
                        Ok((orig, opt)) => {
                            ok += 1;
                            saved_total += orig.saturating_sub(opt);
                        }
                        Err(_) => failed += 1,
                    }
                }
            }
            let kind = if failed > 0 && ok == 0 {
                ToastKind::Error
            } else if failed > 0 {
                ToastKind::Warning
            } else {
                ToastKind::Success
            };
            (
                kind,
                format!(
                    "Optimized {ok} PNG(s), saved {}{}.",
                    format_bytes(saved_total),
                    if failed > 0 {
                        format!(" ({failed} failed)")
                    } else {
                        String::new()
                    }
                ),
                None,
            )
        }
        "img-strip-meta" => {
            let sources: Vec<(PathBuf, FileFormat)> = snapshot
                .iter()
                .filter(|(_, fmt, _)| {
                    matches!(
                        fmt,
                        FileFormat::Jpeg | FileFormat::Png | FileFormat::WebP | FileFormat::Tiff
                    )
                })
                .map(|(p, fmt, _)| (p.clone(), *fmt))
                .collect();
            let mut ok = 0usize;
            let mut failed = 0usize;
            for (src, fmt) in sources {
                if let Ok(planned) = plan_output_path(&src, fmt, policy, &[]) {
                    match strip_image_metadata(&src, &planned.path, false) {
                        Ok(_) => ok += 1,
                        Err(_) => failed += 1,
                    }
                }
            }
            let kind = if failed > 0 {
                ToastKind::Warning
            } else {
                ToastKind::Success
            };
            (
                kind,
                format!("Stripped metadata from {ok} image(s) ({failed} failed)."),
                None,
            )
        }
        "pdf-merge" => {
            let sources: Vec<PathBuf> = snapshot
                .iter()
                .filter(|(_, fmt, _)| *fmt == FileFormat::Pdf)
                .map(|(p, _, _)| p.clone())
                .collect();
            if let Some(seed) = sources.first()
                && let Ok(planned) = plan_output_path(seed, FileFormat::Pdf, policy, &[])
            {
                match merge_pdfs(&sources, &planned.path, overwrite) {
                    Ok(size) => (
                        ToastKind::Success,
                        format!("Merged {} PDFs ({}).", sources.len(), format_bytes(size)),
                        None,
                    ),
                    Err(err) => (ToastKind::Error, format!("Merge failed: {err}"), None),
                }
            } else {
                (
                    ToastKind::Warning,
                    "Select at least 2 PDF files to merge.".to_string(),
                    None,
                )
            }
        }
        "pdf-strip-meta" => {
            let sources: Vec<PathBuf> = snapshot
                .iter()
                .filter(|(_, fmt, _)| *fmt == FileFormat::Pdf)
                .map(|(p, _, _)| p.clone())
                .collect();
            let mut ok = 0usize;
            let mut failed = 0usize;
            for src in sources {
                if let Ok(planned) = plan_output_path(&src, FileFormat::Pdf, policy, &[]) {
                    match strip_pdf_metadata(&src, &planned.path, false) {
                        Ok(_) => ok += 1,
                        Err(_) => failed += 1,
                    }
                }
            }
            (
                if failed > 0 {
                    ToastKind::Warning
                } else {
                    ToastKind::Success
                },
                format!(
                    "Stripped metadata from {ok} PDF(s){}.",
                    if failed > 0 {
                        format!(" ({failed} failed)")
                    } else {
                        String::new()
                    }
                ),
                None,
            )
        }
        "pdf-split" => {
            let sources: Vec<PathBuf> = snapshot
                .iter()
                .filter(|(_, fmt, _)| *fmt == FileFormat::Pdf)
                .map(|(p, _, _)| p.clone())
                .collect();
            let mut pages = 0usize;
            let mut failed = 0usize;
            for src in sources {
                let out_dir = out_dir_opt
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| src.parent().unwrap_or(Path::new(".")).to_path_buf())
                    .join("split_pages");
                match split_pdf_pages(&src, &out_dir) {
                    Ok(list) => pages += list.len(),
                    Err(_) => failed += 1,
                }
            }
            (
                if failed > 0 && pages == 0 {
                    ToastKind::Error
                } else if failed > 0 {
                    ToastKind::Warning
                } else {
                    ToastKind::Success
                },
                format!(
                    "Split PDF(s) into {pages} single-page file(s){}.",
                    if failed > 0 {
                        format!(" ({failed} failed)")
                    } else {
                        String::new()
                    }
                ),
                None,
            )
        }
        "office-extract-media" => {
            let sources: Vec<PathBuf> = snapshot
                .iter()
                .filter(|(_, fmt, _)| {
                    matches!(
                        fmt,
                        FileFormat::Docx | FileFormat::Pptx | FileFormat::Xlsx | FileFormat::Odt
                    )
                })
                .map(|(p, _, _)| p.clone())
                .collect();
            let mut total = 0usize;
            let mut failed = 0usize;
            for src in sources {
                let out_dir = out_dir_opt
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| src.parent().unwrap_or(Path::new(".")).to_path_buf())
                    .join("extracted_media");
                match extract_container_media(&src, &out_dir) {
                    Ok(n) => total += n,
                    Err(_) => failed += 1,
                }
            }
            (
                if failed > 0 {
                    ToastKind::Warning
                } else {
                    ToastKind::Success
                },
                format!(
                    "Extracted {total} embedded media file(s){}.",
                    if failed > 0 {
                        format!(" ({failed} failed)")
                    } else {
                        String::new()
                    }
                ),
                None,
            )
        }
        "merge-csv" => {
            let sources: Vec<PathBuf> = snapshot
                .iter()
                .filter(|(_, fmt, _)| *fmt == FileFormat::Csv)
                .map(|(p, _, _)| p.clone())
                .collect();
            if let Some(seed) = sources.first()
                && let Ok(planned) = plan_output_path(seed, FileFormat::Csv, policy, &[])
            {
                match merge_csv_files(&sources, &planned.path, true, overwrite) {
                    Ok(size) => (
                        ToastKind::Success,
                        format!("Merged {} CSVs ({}).", sources.len(), format_bytes(size)),
                        None,
                    ),
                    Err(err) => (ToastKind::Error, format!("CSV merge failed: {err}"), None),
                }
            } else {
                (
                    ToastKind::Warning,
                    "Select at least 2 CSV files to merge.".to_string(),
                    None,
                )
            }
        }
        "merge-text" => {
            let sources: Vec<PathBuf> = snapshot
                .iter()
                .filter(|(_, fmt, _)| matches!(fmt, FileFormat::Text | FileFormat::Markdown))
                .map(|(p, _, _)| p.clone())
                .collect();
            if let Some(seed) = sources.first()
                && let Ok(planned) = plan_output_path(seed, FileFormat::Text, policy, &[])
            {
                match merge_text_files(&sources, &planned.path, overwrite) {
                    Ok(size) => (
                        ToastKind::Success,
                        format!(
                            "Merged {} text files ({}).",
                            sources.len(),
                            format_bytes(size)
                        ),
                        None,
                    ),
                    Err(err) => (ToastKind::Error, format!("Text merge failed: {err}"), None),
                }
            } else {
                (
                    ToastKind::Warning,
                    "Select at least 2 text/markdown files to merge.".to_string(),
                    None,
                )
            }
        }
        "zip-selected" => {
            let sources: Vec<PathBuf> = snapshot.iter().map(|(p, _, _)| p.clone()).collect();
            if let Some(seed) = sources.first()
                && let Ok(planned) = plan_output_path(seed, FileFormat::Zip, policy, &[])
            {
                let res = anyvert_core::AtomicStage::create(&planned.path).and_then(|stage| {
                    create_zip(&sources, stage.temp_path())?;
                    stage.commit(overwrite)
                });
                match res {
                    Ok(size) => (
                        ToastKind::Success,
                        format!(
                            "Created ZIP archive with {} file(s) ({}).",
                            sources.len(),
                            format_bytes(size)
                        ),
                        None,
                    ),
                    Err(err) => (ToastKind::Error, format!("ZIP failed: {err}"), None),
                }
            } else {
                (ToastKind::Warning, "No files selected.".to_string(), None)
            }
        }
        other => (
            ToastKind::Warning,
            format!("Unknown smart action: {other}"),
            None,
        ),
    }
}

fn plan_unique_named_output(
    base_dir: &Path,
    stem: &str,
    ext: &str,
    allow_overwrite: bool,
) -> PathBuf {
    let make = |name: &str| {
        if ext.is_empty() {
            base_dir.join(name)
        } else {
            base_dir.join(format!("{name}.{ext}"))
        }
    };
    let candidate = make(stem);
    if allow_overwrite || !anyvert_core::to_extended_length_path(&candidate).exists() {
        return candidate;
    }
    for n in 1..=10_000u32 {
        let next = make(&format!("{stem} ({n})"));
        if !anyvert_core::to_extended_length_path(&next).exists() {
            return next;
        }
    }
    candidate
}

fn collect_folder_files(dir: &Path, out: &mut Vec<PathBuf>, limit: usize) {
    if out.len() >= limit {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= limit {
            break;
        }
        let path = entry.path();
        if path.is_file() {
            out.push(path);
        } else if path.is_dir() {
            collect_folder_files(&path, out, limit);
        }
    }
}

fn extract_typed_text(event: &gpui::KeyDownEvent) -> Option<String> {
    if let Some(ch) = event.keystroke.key_char.as_deref()
        && !ch.is_empty()
        && !ch.chars().any(char::is_control)
    {
        return Some(ch.to_string());
    }
    let key = event.keystroke.key.as_str();
    if key == "space" {
        return Some(" ".to_string());
    }
    let mut chars = key.chars();
    let first = chars.next()?;
    if chars.next().is_some() || first.is_control() {
        return None;
    }
    if event.keystroke.modifiers.shift {
        Some(first.to_uppercase().collect())
    } else {
        Some(first.to_string())
    }
}

fn read_sanitized_clipboard(cx: &App) -> Option<String> {
    let raw = cx.read_from_clipboard()?.text()?;
    let cleaned: String = raw.chars().filter(|c| !c.is_control()).collect();
    (!cleaned.is_empty()).then_some(cleaned)
}

fn main() {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    // Handle silent self-elevated HKLM context menu operations (zero PowerShell window).
    if let Some(flag) = raw_args.first().map(String::as_str) {
        if flag == "--elevated-register-menu" {
            if let Some(exe) = raw_args.get(1) {
                let _ = install_context_menu_hklm_direct(Path::new(exe));
            }
            return;
        }
        if flag == "--elevated-unregister-menu" {
            let _ = remove_context_menu_hklm_direct();
            return;
        }
    }

    install_panic_hook("anyverto-ui");
    log_info(
        "startup",
        &format!("AnyVerto UI v{} starting", env!("CARGO_PKG_VERSION")),
    );
    let cli_paths: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if !cli_paths.is_empty() && try_forward_to_running_instance(&cli_paths) {
        return;
    }

    let Some(_instance_guard) = try_acquire_single_instance() else {
        // Another instance of this executable is already running.
        // Retry IPC handoff so cold-start multi-file Explorer launches never drop files
        // while the primary instance finishes binding its named pipe.
        if !cli_paths.is_empty() {
            let _ = try_forward_to_running_instance_with_retry(&cli_paths, Duration::from_secs(3));
        }
        return;
    };

    let (ipc_tx, ipc_rx) = mpsc::channel();
    start_ipc_server(ipc_tx);

    gpui_platform::application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1220.0), px(760.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(940.0), px(580.0))),
                titlebar: Some(TitlebarOptions {
                    title: Some("AnyVerto".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |window, cx| {
                let initial_appearance = window.appearance();
                cx.new(|cx| {
                    let app = AnyvertApp::new(ipc_rx, initial_appearance, cx.focus_handle());
                    app.focus_handle.focus(window, cx);
                    window.set_background_appearance(theme::window_background_appearance());
                    let handle = cx.entity().downgrade();
                    window
                        .observe_window_appearance(move |window, cx| {
                            let _ = handle.update(cx, |app: &mut AnyvertApp, cx| {
                                if app.appearance_mode == AppearanceMode::System {
                                    app.sync_theme_with_window(window);
                                    cx.notify();
                                }
                            });
                        })
                        .detach();
                    app.start_ipc_polling(cx);
                    app
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use super::extract_typed_text;
    use gpui::{KeyDownEvent, Keystroke, Modifiers};

    fn key_event(key: &str, key_char: Option<&str>, shift: bool) -> KeyDownEvent {
        KeyDownEvent {
            keystroke: Keystroke {
                modifiers: Modifiers {
                    shift,
                    ..Modifiers::default()
                },
                key: key.to_string(),
                key_char: key_char.map(str::to_string),
            },
            is_held: false,
            prefer_character_input: false,
        }
    }

    #[test]
    fn extracts_typed_text_from_key_char_and_key_fallbacks() {
        assert_eq!(
            extract_typed_text(&key_event("p", Some("p"), false)),
            Some("p".to_string())
        );
        assert_eq!(
            extract_typed_text(&key_event("p", None, false)),
            Some("p".to_string())
        );
        assert_eq!(
            extract_typed_text(&key_event("p", None, true)),
            Some("P".to_string())
        );
        assert_eq!(
            extract_typed_text(&key_event("space", None, false)),
            Some(" ".to_string())
        );
        assert_eq!(extract_typed_text(&key_event("shift", None, true)), None);
        assert_eq!(extract_typed_text(&key_event("left", None, false)), None);
        assert_eq!(
            extract_typed_text(&key_event("enter", Some("\r"), false)),
            None
        );
    }
}
