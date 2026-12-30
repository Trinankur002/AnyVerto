//! Settings view with independent Light/Dark/System polarity switcher, visual 5-theme gallery,
//! output destination modes, conflict policy, sliders, Explorer integration, and uninstall.

use crate::components::{
    ActiveSlider, danger_btn, dropdown_option, floating_menu, ghost_btn, page_title, primary_btn,
    secondary_btn, section_label, segmented_group, segmented_item, select_trigger, slider_track,
    surface_card, theme_preview_card, toggle_switch,
};
use crate::icons;
use crate::theme::{self, colors, metrics};
use crate::{AnyvertApp, RESIZE_PRESETS};
use anyvert_app::{AppearanceMode, OutputMode, ThemePreset};
use anyvert_core::CollisionPolicy;
use anyvert_win::{CliState, ExplorerIntegrationState, InstallKind, ModernMenuState};
use gpui::{Context, FontWeight, IntoElement, SharedString, div, prelude::*, px};
use std::rc::Rc;

pub fn render_settings_view(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    let out_text = app
        .output_dir
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Not set — choose a default folder".to_string());
    let quality = app.quality;
    let workers = app.workers;
    let resize_label = RESIZE_PRESETS[app.resize_idx].1;
    let conflict_label = match app.collision {
        CollisionPolicy::AutoRename => "Auto-rename (recommended)",
        CollisionPolicy::Skip => "Skip existing files",
        CollisionPolicy::Overwrite => "Overwrite (protect source)",
    };
    let auto_rename = app.collision == CollisionPolicy::AutoRename;
    let is_dark = theme::active_is_dark();

    let quality_frac = (quality.saturating_sub(1) as f32) / 99.0;
    let workers_frac = (workers.saturating_sub(1) as f32) / 7.0;
    let quality_bounds = Rc::clone(&app.quality_slider_bounds);
    let workers_bounds = Rc::clone(&app.workers_slider_bounds);
    let dragging_quality = app.active_slider == Some(ActiveSlider::Quality);
    let dragging_workers = app.active_slider == Some(ActiveSlider::Workers);

    let polarity_note = match app.appearance_mode {
        AppearanceMode::System => format!(
            "Following Windows appearance (currently {}). Independent from design language.",
            if is_dark { "Dark" } else { "Light" }
        ),
        AppearanceMode::Light => {
            "Always use Light palette for whichever design language is selected.".to_string()
        }
        AppearanceMode::Dark => {
            "Always use Dark palette for whichever design language is selected.".to_string()
        }
    };

    let env = &app.env_state;
    let settings_file_label = app
        .store
        .root_dir()
        .map(|d| d.join("settings.json").display().to_string())
        .unwrap_or_else(|| r"%LOCALAPPDATA%\Anyvert\settings.json".to_string());

    // ── Dynamic Windows 11 Modern Primary Context Menu status ─────────────────
    let (modern_badge_text, modern_badge_tone, modern_menu_desc) = if app.modern_menu_busy {
        (
            "Updating…".to_string(),
            StatusTone::Accent,
            "Updating Windows 11 Sparse Package registration (no console window)…".to_string(),
        )
    } else {
        match &env.modern_menu.state {
            ModernMenuState::UnsupportedOs { build } => (
                format!("Windows build {build}"),
                StatusTone::Muted,
                "Modern primary context menus require Windows 11 (build 22000+). Use the Classic Menu fallback below.".to_string(),
            ),
            ModernMenuState::NotRegistered {
                developer_mode,
                has_manifest,
                has_dll,
                has_msix,
            } => {
                if !has_dll || (!has_manifest && !has_msix) {
                    (
                        "Package missing".to_string(),
                        StatusTone::Warning,
                        "Modern shell extension files (anyverto_shell_ext.dll / AppxManifest.xml) are not present beside this executable.".to_string(),
                    )
                } else {
                    let mode_note = if *has_msix {
                        "Signed sparse MSIX available."
                    } else if *developer_mode {
                        "Developer Mode enabled — registers per-user with zero Admin/UAC."
                    } else {
                        ""
                    };
                    (
                        "Not registered".to_string(),
                        StatusTone::Muted,
                        format!(
                            "Places 'Convert to...' directly on the primary Windows 11 right-click menu via native IExplorerCommand COM DLL (single & multi-file). {mode_note}"
                        ),
                    )
                }
            }
            ModernMenuState::RequiresSigningOrDevMode { .. } => (
                "Needs Dev Mode / Cert".to_string(),
                StatusTone::Warning,
                "Microsoft requires either a trusted code-signed sparse MSIX or Windows Developer Mode enabled to place third-party verbs on the primary Windows 11 menu. Classic Menu below works immediately without either.".to_string(),
            ),
            ModernMenuState::Enabled {
                install_location,
                version,
                ..
            } => (
                format!("Active · v{version}"),
                StatusTone::Success,
                format!(
                    "'Convert to...' is registered on the primary Windows 11 right-click menu via native IExplorerCommand DLL ({}). Supports single & multi-file selection.",
                    install_location.display()
                ),
            ),
            ModernMenuState::ConflictOtherInstall {
                install_location, ..
            } => (
                "Other install".to_string(),
                StatusTone::Warning,
                format!(
                    "Primary Windows 11 menu is registered to a different AnyVerto copy at {}. Click Use This Copy to migrate safely or Disable.",
                    install_location.display()
                ),
            ),
            ModernMenuState::Broken { reason, .. } => (
                "Needs repair".to_string(),
                StatusTone::Danger,
                format!(
                    "Modern context menu registration needs repair: {reason} Click Repair or Disable."
                ),
            ),
        }
    };

    // ── Dynamic Windows Explorer integration status ─────────────────────────────
    let sendto_note = env.explorer.sendto_shortcut_path.as_ref().map(|p| {
        if let Some(t) = &env.explorer.sendto_target_exe {
            if env.explorer.sendto_target_exists {
                format!(" SendTo shortcut also present ({}).", t.display())
            } else {
                format!(" SendTo shortcut is broken (missing {}).", t.display())
            }
        } else {
            format!(" SendTo shortcut detected at {}.", p.display())
        }
    });
    let (ctx_badge_text, ctx_badge_tone, ctx_menu_desc) = match &env.explorer.state {
        ExplorerIntegrationState::NotRegistered => (
            "Not registered",
            StatusTone::Muted,
            format!(
                "Not registered. Enable per-user 'Convert to...' in Windows Explorer (no Admin required, multi-file supported). On Windows 11 classic verbs appear under 'Show more options'.{}",
                sendto_note.as_deref().unwrap_or("")
            ),
        ),
        ExplorerIntegrationState::EnabledPerUser {
            target,
            has_legacy_duplicate,
        } => {
            let dup = if *has_legacy_duplicate {
                " Legacy AnyvertConvert key also found — click Clean Legacy to avoid duplicate menu items."
            } else {
                ""
            };
            (
                if *has_legacy_duplicate {
                    "Enabled · Duplicate"
                } else {
                    "Enabled · Current user"
                },
                if *has_legacy_duplicate {
                    StatusTone::Warning
                } else {
                    StatusTone::Success
                },
                format!(
                    "Enabled for your user → {}. Classic shell verb appears under 'Show more options' (Shift+F10) on Windows 11.{dup}{}",
                    target.display(),
                    sendto_note.as_deref().unwrap_or("")
                ),
            )
        }
        ExplorerIntegrationState::EnabledSystemWide {
            target,
            has_legacy_duplicate,
        } => {
            let dup = if *has_legacy_duplicate {
                " Legacy HKLM AnyvertConvert key also detected."
            } else {
                ""
            };
            (
                "Enabled · All users",
                StatusTone::Success,
                format!(
                    "Enabled system-wide (HKLM) → {}. Classic shell verb appears under 'Show more options' on Windows 11. Removing requires Administrator approval (UAC).{dup}{}",
                    target.display(),
                    sendto_note.as_deref().unwrap_or("")
                ),
            )
        }
        ExplorerIntegrationState::Broken { record } => {
            let target_txt = record
                .target_exe
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "missing or unreadable path".to_string());
            (
                "Needs repair",
                StatusTone::Danger,
                format!(
                    "Registration needs repair — target executable no longer exists ({target_txt}). Click Repair to point it to this copy or Remove to clean it up."
                ),
            )
        }
        ExplorerIntegrationState::ConflictOtherInstall { record } => {
            let target_txt = record
                .target_exe
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "another location".to_string());
            let scope_lbl = match record.scope {
                anyvert_win::ContextMenuScope::PerUser => "per-user",
                anyvert_win::ContextMenuScope::SystemWide => "all-users (HKLM)",
            };
            (
                "Other install",
                StatusTone::Warning,
                format!(
                    "Registered ({scope_lbl}) to a different AnyVerto copy at {target_txt}. It will not be overwritten automatically — click Use This Copy to migrate or Remove."
                ),
            )
        }
    };

    // ── Dynamic Optional CLI status ─────────────────────────────────────────────
    let (cli_badge_text, cli_badge_tone, cli_desc) = if app.cli_installing {
        (
            "Downloading…".to_string(),
            StatusTone::Accent,
            format!(
                "Downloading & SHA-256 verifying AnyVerto-CLI-v{}-win64.exe into {}…",
                crate::views::about::APP_VERSION,
                env.cli.managed_dir.display()
            ),
        )
    } else {
        match &env.cli.state {
            CliState::NotInstalled => (
                "Not installed".to_string(),
                StatusTone::Muted,
                format!(
                    "Not installed. Optional headless CLI (installs into {} — GUI works fully without it).",
                    env.cli.managed_dir.display()
                ),
            ),
            CliState::InstalledInPath { path, version } => (
                format!("Installed · v{version}"),
                StatusTone::Success,
                format!("Ready on your user PATH · {}", path.display()),
            ),
            CliState::InstalledNotInPath { path, version } => (
                format!("v{version} · Not in PATH"),
                StatusTone::Warning,
                format!(
                    "Installed at {}, but its folder is not on your user PATH yet.",
                    path.display()
                ),
            ),
            CliState::Outdated {
                path,
                installed_version,
                expected_version,
                in_path,
            } => (
                "Update available".to_string(),
                StatusTone::Warning,
                format!(
                    "v{installed_version} at {} ({}) — running GUI is v{expected_version}. Update CLI to match versions with SHA-256 verification.",
                    path.display(),
                    if *in_path { "on PATH" } else { "not in PATH" }
                ),
            ),
            CliState::Corrupted {
                path,
                reason,
                in_path: _,
            } => (
                "Needs repair".to_string(),
                StatusTone::Danger,
                format!(
                    "CLI file at {} appears damaged or incompatible ({reason}). Click Repair / Reinstall.",
                    path.display()
                ),
            ),
            CliState::ExternalLocation {
                path,
                version,
                in_path,
                version_matches,
            } => {
                let ver_lbl = version
                    .as_deref()
                    .map(|v| format!("v{v}"))
                    .unwrap_or_else(|| "unknown version".to_string());
                let badge = if *version_matches {
                    format!("External · {ver_lbl}")
                } else {
                    "External · Update?".to_string()
                };
                (
                    badge,
                    if *version_matches {
                        StatusTone::Accent
                    } else {
                        StatusTone::Warning
                    },
                    format!(
                        "Detected {ver_lbl} outside managed folder at {} ({}). No duplicate install required.",
                        path.display(),
                        if *in_path { "on PATH" } else { "not in PATH" }
                    ),
                )
            }
        }
    };

    // ── Dynamic Diagnostic Logs status ──────────────────────────────────────────
    let (logs_badge_text, logs_badge_tone, logs_desc) = if env.logs.exists {
        let size_lbl = anyvert_core::model::format_bytes(env.logs.total_bytes);
        (
            format!("{} file(s)", env.logs.file_count),
            StatusTone::Success,
            format!(
                "Directory exists at {} ({size_lbl}, offline-only, zero telemetry).",
                env.logs.dir.display()
            ),
        )
    } else {
        (
            "Not created yet".to_string(),
            StatusTone::Muted,
            format!(
                "Expected at {} (created automatically on first diagnostic or error event; zero telemetry).",
                env.logs.dir.display()
            ),
        )
    };

    // ── Dynamic Installation & Uninstall status ─────────────────────────────────
    let (edition_title, edition_badge, edition_tone, edition_desc) = match env.install.kind {
        InstallKind::Installed => {
            let ver_note = env
                .install
                .recorded_version
                .as_deref()
                .map(|v| format!(" (v{v})"))
                .unwrap_or_default();
            let rec_note = if env.install.has_uninstall_record {
                "Registered in Windows Apps & Features."
            } else {
                "No Add/Remove Programs registry record found."
            };
            let uninst_note = match &env.install.uninstaller_path {
                Some(p) => format!(" Uninstaller verified at {}.", p.display()),
                None => {
                    " Warning: uninstaller executable is missing — reinstall to repair.".to_string()
                }
            };
            (
                "Installation & Uninstall".to_string(),
                format!("Installed{ver_note}"),
                if env.install.uninstaller_path.is_some() {
                    StatusTone::Success
                } else {
                    StatusTone::Warning
                },
                format!(
                    "Location: {}. {rec_note}{uninst_note} User settings, history, and shared CLI are preserved by default on uninstall.",
                    env.install.install_dir.display()
                ),
            )
        }
        InstallKind::Portable => (
            "Portable Mode".to_string(),
            "Portable".to_string(),
            StatusTone::Accent,
            format!(
                "Running portably from {}. No Windows installer or Add/Remove Programs entry is used. Settings are isolated under %LOCALAPPDATA%\\Anyvert\\portable\\.",
                env.install.exe_path.display()
            ),
        ),
        InstallKind::Development => (
            "Development Build".to_string(),
            "Development".to_string(),
            StatusTone::Warning,
            format!(
                "Running from build directory {}. Installer-specific uninstall actions are disabled for development builds.",
                env.install.install_dir.display()
            ),
        ),
        InstallKind::Custom => (
            "Custom Location".to_string(),
            "Custom".to_string(),
            StatusTone::Muted,
            format!(
                "Running from {} with no official installer record or portable.flag marker. Remove manually or install via AnyVerto Setup for managed uninstall.",
                env.install.exe_path.display()
            ),
        ),
    };

    div()
        .id("settings-view")
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w_full()
                .min_w_0()
                .max_w(px(1020.0))
                .p_6()
                .pb_10()
                .gap(metrics::section_gap())
                // Header
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .gap_1()
                                .child(page_title("Settings"))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(colors::text_secondary())
                                        .child(format!("Stored locally in {settings_file_label}.")),
                                ),
                        )
                        .child(
                            secondary_btn(
                                "set-env-refresh",
                                if app.env_refreshing {
                                    "Refreshing…"
                                } else {
                                    "Refresh Status"
                                },
                                Some(icons::UNDO),
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.refresh_environment_state(cx);
                            })),
                        ),
                )
                // Appearance & Theme Gallery
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .gap_2p5()
                        .child(section_label("Appearance & Theme"))
                        .child(
                            surface_card()
                                .w_full()
                                .child(setting_row(
                                    "Color Mode",
                                    &polarity_note,
                                    segmented_group(
                                        AppearanceMode::ALL
                                            .iter()
                                            .copied()
                                            .map(|mode| {
                                                let active = app.appearance_mode == mode;
                                                segmented_item(
                                                    SharedString::from(format!("pol-{mode:?}")),
                                                    mode.label(),
                                                    active,
                                                )
                                                .on_click(cx.listener(move |this, _, window, cx| {
                                                    this.set_appearance_mode(mode, window, cx);
                                                }))
                                            })
                                            .collect(),
                                    ),
                                    true,
                                ))
                                .child(
                                    div()
                                        .p_4()
                                        .flex()
                                        .flex_col()
                                        .gap_3()
                                        .child(
                                            div()
                                                .w_full()
                                                .min_w_0()
                                                .flex()
                                                .flex_row()
                                                .flex_wrap()
                                                .items_center()
                                                .justify_between()
                                                .gap_3()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_col()
                                                        .flex_1()
                                                        .min_w(px(240.0))
                                                        .overflow_hidden()
                                                        .gap_0p5()
                                                        .child(
                                                            div()
                                                                .text_sm()
                                                                .font_weight(FontWeight::MEDIUM)
                                                                .text_color(colors::text_primary())
                                                                .child("Design Language"),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(colors::text_muted())
                                                                .child(
                                                                    "Each theme changes typography, geometry, navigation style, controls, and surface treatment.",
                                                                ),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .px_2()
                                                        .py(px(2.5))
                                                        .rounded(metrics::radius_pill())
                                                        .bg(colors::accent_soft())
                                                        .border_1()
                                                        .border_color(colors::accent_border())
                                                        .text_xs()
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(colors::accent_text())
                                                        .child(app.theme_preset.label()),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .flex_wrap()
                                                .gap_2p5()
                                                .children(ThemePreset::ALL.iter().copied().map(
                                                    |preset| {
                                                        theme_preview_card(
                                                            SharedString::from(format!(
                                                                "thm-card-{preset:?}"
                                                            )),
                                                            preset,
                                                            app.theme_preset == preset,
                                                            is_dark,
                                                        )
                                                        .on_click(cx.listener(
                                                            move |this, _, window, cx| {
                                                                this.set_theme(preset, window, cx);
                                                            },
                                                        ))
                                                    },
                                                )),
                                        ),
                                ),
                        ),
                )
                // Output & Safety section
                .child(section_group(
                    "Output & Safety",
                    vec![
                        setting_row(
                            "Output Destination Mode",
                            "Choose whether to save next to each source file, into one default folder, or ask every time.",
                            div()
                                .relative()
                                .w_full()
                                .min_w(px(180.0))
                                .max_w(px(230.0))
                                .flex()
                                .flex_col()
                                .child(
                                    select_trigger(
                                        "set-outmode-sel",
                                        app.output_mode.label(),
                                        false,
                                        app.open_output_mode_menu,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let next = !this.open_output_mode_menu;
                                        this.close_all_menus();
                                        this.open_output_mode_menu = next;
                                        cx.notify();
                                    })),
                                )
                                .children(app.open_output_mode_menu.then(|| {
                                    floating_menu(
                                        px(230.0),
                                        div()
                                            .id("set-outmode-menu-card")
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                                this.open_output_mode_menu = false;
                                                cx.notify();
                                            }))
                                            .children(
                                                [
                                                    (OutputMode::SameAsSource, "Beside source"),
                                                    (OutputMode::DefaultFolder, "Fixed folder"),
                                                    (OutputMode::AskEveryTime, "Prompt each run"),
                                                ]
                                                .into_iter()
                                                .map(|(mode, desc)| {
                                                    dropdown_option(
                                                        SharedString::from(format!("om-{mode:?}")),
                                                        mode.label(),
                                                        Some(desc.into()),
                                                        app.output_mode == mode,
                                                    )
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.output_mode = mode;
                                                        this.open_output_mode_menu = false;
                                                        this.save_settings();
                                                        cx.notify();
                                                    }))
                                                }),
                                            ),
                                    )
                                })),
                            true,
                        ),
                        setting_row(
                            "Default Output Folder",
                            &out_text,
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_1p5()
                                .child(
                                    secondary_btn("set-pick-out", "Browse…", Some(icons::FOLDER))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.output_mode = OutputMode::DefaultFolder;
                                            this.prompt_output_folder(cx);
                                        })),
                                )
                                .children(app.output_dir.as_ref().map(|_| {
                                    ghost_btn("set-reset-out", "Reset", None).on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.output_dir = None;
                                            this.output_mode = OutputMode::SameAsSource;
                                            this.save_settings();
                                            this.push_toast(
                                                crate::components::ToastKind::Info,
                                                "Output mode reset to same folder as source.",
                                                cx,
                                            );
                                            cx.notify();
                                        }),
                                    )
                                })),
                            true,
                        ),
                        setting_row(
                            "Filename Conflict Policy",
                            "Controls what happens if the destination filename already exists.",
                            div()
                                .relative()
                                .w_full()
                                .min_w(px(180.0))
                                .max_w(px(230.0))
                                .flex()
                                .flex_col()
                                .child(
                                    select_trigger(
                                        "set-conflict-sel",
                                        conflict_label,
                                        false,
                                        app.open_collision_menu,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let next = !this.open_collision_menu;
                                        this.close_all_menus();
                                        this.open_collision_menu = next;
                                        cx.notify();
                                    })),
                                )
                                .children(app.open_collision_menu.then(|| {
                                    floating_menu(
                                        px(230.0),
                                        div()
                                            .id("set-conflict-menu-card")
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                                this.open_collision_menu = false;
                                                cx.notify();
                                            }))
                                            .child(
                                                dropdown_option(
                                                    "cf-rename",
                                                    "Auto-rename",
                                                    Some("Append (1)".into()),
                                                    app.collision == CollisionPolicy::AutoRename,
                                                )
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.collision = CollisionPolicy::AutoRename;
                                                    this.open_collision_menu = false;
                                                    this.save_settings();
                                                    cx.notify();
                                                })),
                                            )
                                            .child(
                                                dropdown_option(
                                                    "cf-skip",
                                                    "Skip existing",
                                                    Some("Keep file".into()),
                                                    app.collision == CollisionPolicy::Skip,
                                                )
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.collision = CollisionPolicy::Skip;
                                                    this.open_collision_menu = false;
                                                    this.save_settings();
                                                    cx.notify();
                                                })),
                                            ),
                                    )
                                })),
                            true,
                        ),
                        setting_row(
                            "Auto-rename Duplicates Quickly",
                            "Shortcut toggle for appending (1), (2) instead of skipping existing outputs.",
                            toggle_switch("set-auto-rename", auto_rename).on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.collision =
                                        if this.collision == CollisionPolicy::AutoRename {
                                            CollisionPolicy::Skip
                                        } else {
                                            CollisionPolicy::AutoRename
                                        };
                                    this.save_settings();
                                    cx.notify();
                                },
                            )),
                            false,
                        ),
                    ],
                ))
                // Image Defaults section
                .child(section_group(
                    "Image Defaults",
                    vec![
                        setting_row(
                            "JPEG & PDF Quality",
                            "Drag smoothly from 1% (smallest file) to 100% (highest fidelity). WebP stays lossless.",
                            div()
                                .w_full()
                                .max_w(px(250.0))
                                .min_w(px(180.0))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .child(div().flex_1().min_w_0().child(slider_track(
                                    "set-quality-slider",
                                    quality_frac,
                                    quality_bounds,
                                    dragging_quality,
                                    cx.listener(|this, ratio: &f32, _, cx| {
                                        this.active_slider = Some(ActiveSlider::Quality);
                                        this.update_slider_from_ratio(ActiveSlider::Quality, *ratio);
                                        cx.notify();
                                    }),
                                )))
                                .child(
                                    div()
                                        .font_family(theme::typography().mono_family)
                                        .w(px(48.0))
                                        .py(px(3.0))
                                        .flex()
                                        .justify_center()
                                        .rounded(metrics::radius_sm())
                                        .bg(colors::bg_input())
                                        .border_1()
                                        .border_color(colors::border_default())
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(colors::text_primary())
                                        .child(format!("{quality}%")),
                                ),
                            true,
                        ),
                        setting_row(
                            "Max Image Width",
                            "Downscale images wider than the chosen threshold while preserving aspect ratio.",
                            div()
                                .relative()
                                .w_full()
                                .min_w(px(180.0))
                                .max_w(px(230.0))
                                .flex()
                                .flex_col()
                                .child(
                                    select_trigger(
                                        "set-resize-sel",
                                        resize_label,
                                        false,
                                        app.open_resize_menu,
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let next = !this.open_resize_menu;
                                        this.close_all_menus();
                                        this.open_resize_menu = next;
                                        cx.notify();
                                    })),
                                )
                                .children(app.open_resize_menu.then(|| {
                                    floating_menu(
                                        px(230.0),
                                        div()
                                            .id("set-resize-menu-card")
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                                this.open_resize_menu = false;
                                                cx.notify();
                                            }))
                                            .children(RESIZE_PRESETS.iter().enumerate().map(
                                                |(idx, &(_w, label, desc))| {
                                                    dropdown_option(
                                                        SharedString::from(format!("set-rsz-{idx}")),
                                                        label,
                                                        Some(desc.into()),
                                                        idx == app.resize_idx,
                                                    )
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.resize_idx = idx;
                                                        this.open_resize_menu = false;
                                                        this.save_settings();
                                                        cx.notify();
                                                    }))
                                                },
                                            )),
                                    )
                                })),
                            false,
                        ),
                    ],
                ))
                // Performance section
                .child(section_group(
                    "Performance",
                    vec![setting_row(
                        "Parallel Worker Threads",
                        "Maximum number of batch files converted concurrently (1–8). Lower uses less RAM.",
                        div()
                            .w_full()
                            .max_w(px(250.0))
                            .min_w(px(180.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(div().flex_1().min_w_0().child(slider_track(
                                "set-workers-slider",
                                workers_frac,
                                workers_bounds,
                                dragging_workers,
                                cx.listener(|this, ratio: &f32, _, cx| {
                                    this.active_slider = Some(ActiveSlider::Workers);
                                    this.update_slider_from_ratio(ActiveSlider::Workers, *ratio);
                                    cx.notify();
                                }),
                            )))
                            .child(
                                div()
                                    .font_family(theme::typography().mono_family)
                                    .w(px(78.0))
                                    .py(px(3.0))
                                    .flex()
                                    .justify_center()
                                    .rounded(metrics::radius_sm())
                                    .bg(colors::bg_input())
                                    .border_1()
                                    .border_color(colors::border_default())
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(colors::text_primary())
                                    .child(format!(
                                        "{workers} thread{}",
                                        if workers == 1 { "" } else { "s" }
                                    )),
                            ),
                        false,
                    )],
                ))
                // Windows Explorer integration & Optional CLI
                .child(section_group(
                    "Windows Explorer & Optional CLI",
                    vec![
                        setting_row_with_badge(
                            "Windows 11 Primary Menu (Modern)",
                            Some((&modern_badge_text, modern_badge_tone)),
                            &modern_menu_desc,
                            render_modern_menu_controls(app, cx),
                            true,
                        ),
                        setting_row_with_badge(
                            "Classic Menu (\"Show more options\")",
                            Some((ctx_badge_text, ctx_badge_tone)),
                            &ctx_menu_desc,
                            render_explorer_controls(app, cx),
                            true,
                        ),
                        setting_row_with_badge(
                            "Optional CLI Tool (anyverto-cli.exe)",
                            Some((&cli_badge_text, cli_badge_tone)),
                            &cli_desc,
                            render_cli_controls(app, cx),
                            false,
                        ),
                    ],
                ))
                // Diagnostics & Installation / Uninstall
                .child(section_group(
                    "Diagnostics & Uninstall",
                    vec![
                        setting_row_with_badge(
                            "Local Diagnostic Logs",
                            Some((&logs_badge_text, logs_badge_tone)),
                            &logs_desc,
                            if env.logs.exists {
                                secondary_btn("set-open-logs", "Open Logs Folder", Some(icons::FOLDER))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open_logs_folder(cx);
                                    }))
                                    .into_any_element()
                            } else {
                                div()
                                    .px_3()
                                    .py_1p5()
                                    .rounded(metrics::radius_md())
                                    .bg(colors::bg_control())
                                    .border_1()
                                    .border_color(colors::border_subtle())
                                    .text_xs()
                                    .text_color(colors::text_muted())
                                    .child("Folder not created")
                                    .into_any_element()
                            },
                            true,
                        ),
                        setting_row_with_badge(
                            &edition_title,
                            Some((&edition_badge, edition_tone)),
                            &edition_desc,
                            render_install_controls(app, cx),
                            false,
                        ),
                    ],
                )),
        )
}

#[derive(Clone, Copy)]
enum StatusTone {
    Muted,
    Accent,
    Success,
    Warning,
    Danger,
}

fn status_pill(label: &str, tone: StatusTone) -> gpui::Div {
    let (bg, border, fg) = match tone {
        StatusTone::Muted => (
            colors::bg_control(),
            colors::border_subtle(),
            colors::text_secondary(),
        ),
        StatusTone::Accent => (
            colors::accent_soft(),
            colors::accent_border(),
            colors::accent_text(),
        ),
        StatusTone::Success => (
            colors::success_soft(),
            colors::success_border(),
            colors::success_text(),
        ),
        StatusTone::Warning => (
            colors::warning_soft(),
            colors::warning_border(),
            colors::warning_text(),
        ),
        StatusTone::Danger => (
            colors::danger_soft(),
            colors::danger_border(),
            colors::danger_text(),
        ),
    };
    div()
        .px_2()
        .py(px(1.5))
        .rounded(metrics::radius_pill())
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .child(label.to_string())
}

fn render_modern_menu_controls(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> gpui::AnyElement {
    if app.modern_menu_busy {
        return status_pill("Working…", StatusTone::Accent).into_any_element();
    }
    match &app.env_state.modern_menu.state {
        ModernMenuState::UnsupportedOs { .. } => {
            status_pill("Win11 only", StatusTone::Muted).into_any_element()
        }
        ModernMenuState::RequiresSigningOrDevMode { .. } => {
            status_pill("Use Classic below", StatusTone::Warning).into_any_element()
        }
        ModernMenuState::NotRegistered {
            has_manifest,
            has_dll,
            has_msix,
            ..
        } => {
            if !*has_dll || (!*has_manifest && !*has_msix) {
                return status_pill("Files missing", StatusTone::Warning).into_any_element();
            }
            primary_btn("set-mod-enable", "Enable Modern Menu", Some(icons::PLUS))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.enable_modern_context_menu(cx);
                }))
                .into_any_element()
        }
        ModernMenuState::Enabled { .. } => {
            secondary_btn("set-mod-disable", "Disable", Some(icons::TRASH))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.remove_modern_context_menu(cx);
                }))
                .into_any_element()
        }
        ModernMenuState::Broken { .. } => div()
            .flex()
            .flex_row()
            .flex_wrap()
            .justify_end()
            .items_center()
            .gap_2()
            .child(
                primary_btn("set-mod-repair", "Repair", Some(icons::WRENCH)).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.enable_modern_context_menu(cx);
                    },
                )),
            )
            .child(
                secondary_btn("set-mod-disable", "Disable", Some(icons::TRASH)).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.remove_modern_context_menu(cx);
                    }),
                ),
            )
            .into_any_element(),
        ModernMenuState::ConflictOtherInstall { .. } => {
            if app.confirm_modern_migrate {
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .justify_end()
                    .items_center()
                    .gap_2()
                    .child(
                        secondary_btn("set-mod-mig-cancel", "Cancel", None).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.confirm_modern_migrate = false;
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        primary_btn("set-mod-mig-confirm", "Confirm Migrate", Some(icons::CHECK))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.enable_modern_context_menu(cx);
                            })),
                    )
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .justify_end()
                    .items_center()
                    .gap_2()
                    .child(
                        primary_btn("set-mod-migrate", "Use This Copy", Some(icons::WRENCH))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.confirm_modern_migrate = true;
                                cx.notify();
                            })),
                    )
                    .child(
                        secondary_btn("set-mod-disable", "Disable", Some(icons::TRASH)).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.remove_modern_context_menu(cx);
                            }),
                        ),
                    )
                    .into_any_element()
            }
        }
    }
}

fn render_explorer_controls(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> gpui::AnyElement {
    let explorer = &app.env_state.explorer;
    let can_elevate = explorer.can_register_system_wide;

    match &explorer.state {
        ExplorerIntegrationState::NotRegistered => div()
            .flex()
            .flex_row()
            .flex_wrap()
            .justify_end()
            .items_center()
            .gap_2()
            .child(
                primary_btn("set-ctx-add", "Enable", Some(icons::PLUS)).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.enable_context_menu_per_user(cx);
                    },
                )),
            )
            .children(can_elevate.then(|| {
                secondary_btn("set-ctx-admin", "All Users", Some(icons::SHIELD)).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.enable_context_menu_elevated(cx);
                    }),
                )
            }))
            .into_any_element(),

        ExplorerIntegrationState::EnabledPerUser {
            has_legacy_duplicate,
            ..
        } => div()
            .flex()
            .flex_row()
            .flex_wrap()
            .justify_end()
            .items_center()
            .gap_2()
            .children(has_legacy_duplicate.then(|| {
                secondary_btn("set-ctx-clean-legacy", "Clean Legacy", Some(icons::TRASH)).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.clean_legacy_context_menu(cx);
                    }),
                )
            }))
            .child(
                secondary_btn("set-ctx-rm", "Disable / Remove", Some(icons::TRASH)).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.remove_context_menu(cx);
                    }),
                ),
            )
            .into_any_element(),

        ExplorerIntegrationState::EnabledSystemWide {
            has_legacy_duplicate,
            ..
        } => div()
            .flex()
            .flex_row()
            .flex_wrap()
            .justify_end()
            .items_center()
            .gap_2()
            .children(has_legacy_duplicate.then(|| {
                secondary_btn("set-ctx-clean-legacy", "Clean Legacy", Some(icons::TRASH)).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.clean_legacy_context_menu(cx);
                    }),
                )
            }))
            .child(
                secondary_btn("set-ctx-rm", "Remove (Admin)", Some(icons::SHIELD)).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.remove_context_menu(cx);
                    }),
                ),
            )
            .into_any_element(),

        ExplorerIntegrationState::Broken { .. } => div()
            .flex()
            .flex_row()
            .flex_wrap()
            .justify_end()
            .items_center()
            .gap_2()
            .child(
                primary_btn("set-ctx-repair", "Repair", Some(icons::WRENCH)).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.enable_context_menu_per_user(cx);
                    },
                )),
            )
            .child(
                secondary_btn("set-ctx-rm", "Remove", Some(icons::TRASH)).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.remove_context_menu(cx);
                    },
                )),
            )
            .into_any_element(),

        ExplorerIntegrationState::ConflictOtherInstall { .. } => {
            if app.confirm_ctx_migrate {
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .justify_end()
                    .items_center()
                    .gap_2()
                    .child(
                        secondary_btn("set-ctx-mig-cancel", "Cancel", None).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.confirm_ctx_migrate = false;
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        primary_btn("set-ctx-mig-confirm", "Confirm Migrate", Some(icons::CHECK))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.enable_context_menu_per_user(cx);
                            })),
                    )
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .justify_end()
                    .items_center()
                    .gap_2()
                    .child(
                        primary_btn("set-ctx-migrate", "Use This Copy", Some(icons::WRENCH))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.confirm_ctx_migrate = true;
                                cx.notify();
                            })),
                    )
                    .child(
                        secondary_btn("set-ctx-rm", "Remove", Some(icons::TRASH)).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.remove_context_menu(cx);
                            }),
                        ),
                    )
                    .into_any_element()
            }
        }
    }
}

fn render_cli_controls(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> gpui::AnyElement {
    if app.cli_installing {
        return status_pill("Installing…", StatusTone::Accent).into_any_element();
    }

    let remove_btn_or_confirm =
        |confirm: bool| {
            if confirm {
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap_1p5()
                    .child(secondary_btn("set-cli-rm-cancel", "Cancel", None).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.confirm_cli_remove = false;
                            cx.notify();
                        }),
                    ))
                    .child(
                        danger_btn("set-cli-rm-confirm", "Confirm Remove", Some(icons::TRASH))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.remove_cli(cx);
                            })),
                    )
                    .into_any_element()
            } else {
                secondary_btn("set-cli-uninstall", "Remove CLI", Some(icons::TRASH))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.confirm_cli_remove = true;
                        cx.notify();
                    }))
                    .into_any_element()
            }
        };

    match &app.env_state.cli.state {
        CliState::NotInstalled => primary_btn("set-cli-install", "Install CLI", Some(icons::PLUS))
            .on_click(cx.listener(|this, _, _, cx| {
                this.install_cli(cx);
            }))
            .into_any_element(),

        CliState::InstalledInPath { .. } => div()
            .flex()
            .flex_row()
            .flex_wrap()
            .justify_end()
            .items_center()
            .gap_2()
            .child(
                secondary_btn("set-cli-path-rm", "Remove from PATH", None).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.toggle_cli_in_path(cx);
                    },
                )),
            )
            .child(remove_btn_or_confirm(app.confirm_cli_remove))
            .into_any_element(),

        CliState::InstalledNotInPath { .. } => div()
            .flex()
            .flex_row()
            .flex_wrap()
            .justify_end()
            .items_center()
            .gap_2()
            .child(
                primary_btn("set-cli-path-add", "Add to PATH", Some(icons::PLUS)).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.toggle_cli_in_path(cx);
                    }),
                ),
            )
            .child(remove_btn_or_confirm(app.confirm_cli_remove))
            .into_any_element(),

        CliState::Outdated { in_path, .. } => div()
            .flex()
            .flex_row()
            .flex_wrap()
            .justify_end()
            .items_center()
            .gap_2()
            .child(
                primary_btn("set-cli-update", "Update CLI", Some(icons::PLUS)).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.install_cli(cx);
                    }),
                ),
            )
            .child(
                secondary_btn(
                    "set-cli-path-toggle",
                    if *in_path {
                        "Remove from PATH"
                    } else {
                        "Add to PATH"
                    },
                    None,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_cli_in_path(cx);
                })),
            )
            .child(remove_btn_or_confirm(app.confirm_cli_remove))
            .into_any_element(),

        CliState::Corrupted { .. } => div()
            .flex()
            .flex_row()
            .flex_wrap()
            .justify_end()
            .items_center()
            .gap_2()
            .child(
                primary_btn("set-cli-repair", "Repair / Reinstall", Some(icons::WRENCH)).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.install_cli(cx);
                    }),
                ),
            )
            .child(remove_btn_or_confirm(app.confirm_cli_remove))
            .into_any_element(),

        CliState::ExternalLocation {
            in_path,
            version_matches,
            ..
        } => div()
            .flex()
            .flex_row()
            .flex_wrap()
            .justify_end()
            .items_center()
            .gap_2()
            .children((!*version_matches).then(|| {
                primary_btn("set-cli-update", "Install Managed", Some(icons::PLUS)).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.install_cli(cx);
                    }),
                )
            }))
            .child(
                secondary_btn(
                    "set-cli-path-toggle",
                    if *in_path {
                        "Remove from PATH"
                    } else {
                        "Add to PATH"
                    },
                    None,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.toggle_cli_in_path(cx);
                })),
            )
            .into_any_element(),
    }
}

fn render_install_controls(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> gpui::AnyElement {
    let install = &app.env_state.install;
    match install.kind {
        InstallKind::Installed => {
            if install.uninstaller_path.is_none() {
                return div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .justify_end()
                    .items_center()
                    .gap_2()
                    .child(
                        secondary_btn("set-open-appdir", "Open Folder", Some(icons::FOLDER))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_app_folder(cx);
                            })),
                    )
                    .child(status_pill("Uninstaller missing", StatusTone::Warning))
                    .into_any_element();
            }
            if app.confirm_uninstall {
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .justify_end()
                    .items_center()
                    .gap_2()
                    .child(secondary_btn("set-uninst-cancel", "Cancel", None).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.confirm_uninstall = false;
                            cx.notify();
                        }),
                    ))
                    .child(
                        danger_btn(
                            "set-uninst-confirm",
                            "Confirm Uninstall",
                            Some(icons::TRASH),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.trigger_uninstall(cx);
                        })),
                    )
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .justify_end()
                    .items_center()
                    .gap_2()
                    .child(
                        secondary_btn("set-open-appdir", "Open Folder", Some(icons::FOLDER))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_app_folder(cx);
                            })),
                    )
                    .child(
                        danger_btn("set-uninst-btn", "Uninstall AnyVerto", Some(icons::TRASH))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.confirm_uninstall = true;
                                cx.notify();
                            })),
                    )
                    .into_any_element()
            }
        }
        InstallKind::Portable => {
            if app.confirm_uninstall {
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .justify_end()
                    .items_center()
                    .gap_2()
                    .child(secondary_btn("set-uninst-cancel", "Cancel", None).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.confirm_uninstall = false;
                            cx.notify();
                        }),
                    ))
                    .child(
                        danger_btn("set-uninst-confirm", "Confirm Remove", Some(icons::TRASH))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.trigger_uninstall(cx);
                            })),
                    )
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .justify_end()
                    .items_center()
                    .gap_2()
                    .child(
                        secondary_btn("set-open-appdir", "Open App Folder", Some(icons::FOLDER))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_app_folder(cx);
                            })),
                    )
                    .child(
                        secondary_btn("set-uninst-btn", "Remove Portable Copy", Some(icons::TRASH))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.confirm_uninstall = true;
                                cx.notify();
                            })),
                    )
                    .into_any_element()
            }
        }
        InstallKind::Development | InstallKind::Custom => {
            secondary_btn("set-open-appdir", "Open Folder", Some(icons::FOLDER))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.open_app_folder(cx);
                }))
                .into_any_element()
        }
    }
}

fn section_group(title: &'static str, rows: Vec<gpui::Div>) -> gpui::Div {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .flex_none()
        .gap_2()
        .child(section_label(title))
        .child(surface_card().w_full().children(rows))
}

fn setting_row(
    title: &str,
    description: &str,
    control: impl IntoElement,
    has_divider: bool,
) -> gpui::Div {
    setting_row_with_badge(title, None, description, control, has_divider)
}

fn setting_row_with_badge(
    title: &str,
    badge: Option<(&str, StatusTone)>,
    description: &str,
    control: impl IntoElement,
    has_divider: bool,
) -> gpui::Div {
    div()
        .w_full()
        .min_w_0()
        .px_4()
        .py_3p5()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x_5()
        .gap_y_3()
        .when(has_divider, |d| {
            d.border_b_1().border_color(colors::border_subtle())
        })
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .flex_1()
                .min_w(px(240.0))
                .overflow_hidden()
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(theme::typography().heading_size))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(colors::text_primary())
                                .child(title.to_string()),
                        )
                        .children(badge.map(|(lbl, tone)| status_pill(lbl, tone))),
                )
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .text_xs()
                        .text_color(colors::text_muted())
                        .child(description.to_string()),
                ),
        )
        .child(
            div()
                .flex_none()
                .max_w_full()
                .flex()
                .flex_row()
                .flex_wrap()
                .justify_end()
                .items_center()
                .child(control),
        )
}
