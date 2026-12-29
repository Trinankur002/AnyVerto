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
use anyvert_win::InstallKind;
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

    let edition_desc = match app.install_kind {
        InstallKind::Portable => {
            "Portable build detected. Removing deletes local settings/history and removes this executable after exit."
        }
        InstallKind::Installed => {
            "Installed build detected. Uninstalling runs the uninstaller, removes shortcuts, and cleans up Explorer entries."
        }
    };

    div()
        .id("settings-view")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w_full()
                .max_w(px(1020.0))
                .p_6()
                .pb_10()
                .gap(metrics::section_gap())
                // Header
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(page_title("Settings"))
                        .child(
                            div()
                                .text_xs()
                                .text_color(colors::text_secondary())
                                .child(
                                    "Stored locally in %LOCALAPPDATA%\\Anyvert\\settings.json.",
                                ),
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
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap_3()
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_col()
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
                                .w(px(230.0))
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
                                .w(px(230.0))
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
                                .w(px(250.0))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .child(div().flex_1().child(slider_track(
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
                                .w(px(230.0))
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
                            .w(px(250.0))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(div().flex_1().child(slider_track(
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
                        setting_row(
                            "\"Convert to...\" Right-Click Menu",
                            "Select one or many files in Explorer and import them into AnyVerto. Requires Admin (UAC) to register system-wide.",
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(
                                    primary_btn("set-ctx-add", "Add (Admin)", Some(icons::SHIELD))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.enable_context_menu_elevated(cx);
                                        })),
                                )
                                .child(
                                    secondary_btn("set-ctx-rm", "Remove", Some(icons::TRASH))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.remove_context_menu(cx);
                                        })),
                                ),
                            true,
                        ),
                        setting_row(
                            "Optional CLI Tool (anyverto-cli.exe)",
                            &match &app.cli_path {
                                Some(path) if app.cli_in_path => format!(
                                    "Installed at {} and added to your user PATH.",
                                    path.display()
                                ),
                                Some(path) => format!(
                                    "Installed at {} (not yet on your user PATH).",
                                    path.display()
                                ),
                                None if app.cli_installing => {
                                    "Downloading AnyVerto CLI from GitHub Releases into %LOCALAPPDATA%\\Anyvert\\bin…".to_string()
                                }
                                None => {
                                    "Not installed. Install the optional headless CLI for terminal/scripting workflows (works on both Portable and Installed builds).".to_string()
                                }
                            },
                            if app.cli_path.is_some() {
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(if app.cli_in_path {
                                        secondary_btn(
                                            "set-cli-path-rm",
                                            "Remove from PATH",
                                            None,
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.toggle_cli_in_path(cx);
                                        }))
                                        .into_any_element()
                                    } else {
                                        primary_btn(
                                            "set-cli-path-add",
                                            "Add to PATH",
                                            Some(icons::PLUS),
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.toggle_cli_in_path(cx);
                                        }))
                                        .into_any_element()
                                    })
                                    .child(
                                        secondary_btn(
                                            "set-cli-uninstall",
                                            "Remove CLI",
                                            Some(icons::TRASH),
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.remove_cli(cx);
                                        })),
                                    )
                                    .into_any_element()
                            } else if app.cli_installing {
                                div()
                                    .px_3()
                                    .py_1p5()
                                    .rounded(metrics::radius_pill())
                                    .bg(colors::accent_soft())
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(colors::accent_text())
                                    .child("Installing…")
                                    .into_any_element()
                            } else {
                                primary_btn(
                                    "set-cli-install",
                                    "Install CLI",
                                    Some(icons::PLUS),
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.install_cli(cx);
                                }))
                                .into_any_element()
                            },
                            false,
                        ),
                    ],
                ))
                // Diagnostics & Edition / Uninstall
                .child(section_group(
                    "Diagnostics & Uninstall",
                    vec![
                        setting_row(
                            "Local Diagnostic Logs",
                            &format!(
                                "Rotating crash and error logs at {} (offline-only, zero telemetry).",
                                anyvert_app::logs_dir().display()
                            ),
                            secondary_btn("set-open-logs", "Open Logs Folder", Some(icons::FOLDER))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open_logs_folder(cx);
                                })),
                            true,
                        ),
                        setting_row(
                            &format!("Remove / Uninstall ({})", app.install_kind.label()),
                            edition_desc,
                        if app.confirm_uninstall {
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(
                                    secondary_btn("set-uninst-cancel", "Cancel", None).on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.confirm_uninstall = false;
                                            cx.notify();
                                        }),
                                    ),
                                )
                                .child(
                                    danger_btn(
                                        "set-uninst-confirm",
                                        "Confirm Remove",
                                        Some(icons::TRASH),
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.trigger_uninstall(cx);
                                    })),
                                )
                                .into_any_element()
                        } else {
                            danger_btn(
                                "set-uninst-btn",
                                match app.install_kind {
                                    InstallKind::Portable => "Remove AnyVerto",
                                    InstallKind::Installed => "Uninstall AnyVerto",
                                },
                                Some(icons::TRASH),
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.confirm_uninstall = true;
                                cx.notify();
                            }))
                            .into_any_element()
                        },
                        false,
                    )],
                )),
        )
}

fn section_group(title: &'static str, rows: Vec<gpui::Div>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_2()
        .child(section_label(title))
        .child(surface_card().children(rows))
}

fn setting_row(
    title: &str,
    description: &str,
    control: impl IntoElement,
    has_divider: bool,
) -> gpui::Div {
    div()
        .px_4()
        .py_3p5()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_5()
        .when(has_divider, |d| {
            d.border_b_1().border_color(colors::border_subtle())
        })
        .child(
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .flex_1()
                .child(
                    div()
                        .text_size(px(theme::typography().heading_size))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(colors::text_primary())
                        .child(title.to_string()),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(colors::text_muted())
                        .child(description.to_string()),
                ),
        )
        .child(div().flex_none().child(control))
}
