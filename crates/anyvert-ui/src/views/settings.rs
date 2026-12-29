//! Settings view with themes, output destination modes, conflict policy, sliders,
//! elevated Explorer "Convert to..." integration, and version-aware Remove / Uninstall.

use crate::components::{
    ActiveSlider, danger_btn, dropdown_option, floating_menu, ghost_btn, primary_btn,
    secondary_btn, select_trigger, slider_track, toggle_switch,
};
use crate::icons;
use crate::theme::{colors, metrics};
use crate::{AnyvertApp, RESIZE_PRESETS};
use anyvert_app::{OutputMode, ThemePreset};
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

    let quality_frac = (quality.saturating_sub(1) as f32) / 99.0;
    let workers_frac = (workers.saturating_sub(1) as f32) / 7.0;
    let quality_bounds = Rc::clone(&app.quality_slider_bounds);
    let workers_bounds = Rc::clone(&app.workers_slider_bounds);
    let dragging_quality = app.active_slider == Some(ActiveSlider::Quality);
    let dragging_workers = app.active_slider == Some(ActiveSlider::Workers);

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
                .p_6()
                .pb_8()
                .gap_6()
                // Header
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(colors::text_primary())
                                .child("Settings"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(colors::text_secondary())
                                .child(
                                    "Stored locally in %LOCALAPPDATA%\\Anyvert\\settings.json · zero cloud sync.",
                                ),
                        ),
                )
                // Appearance & Themes
                .child(section_group(
                    "APPEARANCE & THEME",
                    vec![setting_row_last(
                        "Visual Design Style",
                        app.theme_preset.subtitle(),
                        div()
                            .relative()
                            .w(px(230.0))
                            .flex()
                            .flex_col()
                            .child(
                                select_trigger(
                                    "set-theme-sel",
                                    app.theme_preset.label(),
                                    false,
                                    app.open_theme_menu,
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let next = !this.open_theme_menu;
                                    this.close_all_menus();
                                    this.open_theme_menu = next;
                                    cx.notify();
                                })),
                            )
                            .children(app.open_theme_menu.then(|| {
                                floating_menu(
                                    px(230.0),
                                    div()
                                        .id("set-theme-menu-card")
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                            this.open_theme_menu = false;
                                            cx.notify();
                                        }))
                                        .children(ThemePreset::ALL.iter().copied().map(|preset| {
                                            dropdown_option(
                                                SharedString::from(format!("thm-{preset:?}")),
                                                preset.label(),
                                                Some(preset.subtitle().into()),
                                                app.theme_preset == preset,
                                            )
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.open_theme_menu = false;
                                                this.set_theme(preset, cx);
                                            }))
                                        })),
                                )
                            })),
                    )],
                ))
                // Output & Safety section
                .child(section_group(
                    "OUTPUT & SAFETY",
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
                        ),
                        setting_row_last(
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
                        ),
                    ],
                ))
                // Image Defaults section
                .child(section_group(
                    "IMAGE DEFAULTS",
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
                                        .w(px(46.0))
                                        .py(px(3.0))
                                        .flex()
                                        .justify_center()
                                        .rounded(metrics::RADIUS_SM)
                                        .bg(colors::bg_input())
                                        .border_1()
                                        .border_color(colors::border_default())
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(colors::text_primary())
                                        .child(format!("{quality}%")),
                                ),
                        ),
                        setting_row_last(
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
                        ),
                    ],
                ))
                // Performance section
                .child(section_group(
                    "PERFORMANCE",
                    vec![setting_row_last(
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
                                    .w(px(76.0))
                                    .py(px(3.0))
                                    .flex()
                                    .justify_center()
                                    .rounded(metrics::RADIUS_SM)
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
                    )],
                ))
                // Windows Explorer integration & Optional CLI
                .child(section_group(
                    "WINDOWS EXPLORER & OPTIONAL CLI",
                    vec![
                        setting_row(
                            "\"Convert to...\" Right-Click Menu",
                            "Select one or many files in Explorer and import them into AnyVert. Requires Admin (UAC) to register system-wide.",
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
                        ),
                        setting_row_last(
                            "Optional CLI Tool (anyvert-cli.exe)",
                            if app.cli_available {
                                if app.cli_in_path {
                                    "anyvert-cli.exe is present and its folder is on your user PATH."
                                } else {
                                    "anyvert-cli.exe is present next to this app (not yet added to user PATH)."
                                }
                            } else {
                                "Not installed alongside this GUI build. Download optional anyvert-cli.exe or run installer with -IncludeCli."
                            },
                            if app.cli_available {
                                if app.cli_in_path {
                                    secondary_btn("set-cli-path-rm", "Remove from PATH", Some(icons::TRASH))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.toggle_cli_in_path(cx);
                                        }))
                                        .into_any_element()
                                } else {
                                    primary_btn("set-cli-path-add", "Add to PATH", Some(icons::PLUS))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.toggle_cli_in_path(cx);
                                        }))
                                        .into_any_element()
                                }
                            } else {
                                div()
                                    .px_2p5()
                                    .py(px(4.0))
                                    .rounded(px(999.0))
                                    .bg(colors::bg_control())
                                    .border_1()
                                    .border_color(colors::border_subtle())
                                    .text_xs()
                                    .text_color(colors::text_muted())
                                    .child("Optional (Not bundled)")
                                    .into_any_element()
                            },
                        ),
                    ],
                ))
                // Edition & Removal / Uninstall
                .child(section_group(
                    "EDITION & UNINSTALL",
                    vec![setting_row_last(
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
                                    InstallKind::Portable => "Remove AnyVert",
                                    InstallKind::Installed => "Uninstall AnyVert",
                                },
                                Some(icons::TRASH),
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.confirm_uninstall = true;
                                cx.notify();
                            }))
                            .into_any_element()
                        },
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
        .child(
            div()
                .flex_none()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors::text_muted())
                .child(title),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .rounded(metrics::RADIUS_LG)
                .bg(colors::bg_surface())
                .border_1()
                .border_color(colors::border_subtle())
                .children(rows),
        )
}

fn setting_row(title: &str, description: &str, control: impl IntoElement) -> gpui::Div {
    div()
        .px_4()
        .py_3p5()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_5()
        .border_b_1()
        .border_color(colors::border_subtle())
        .child(
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .flex_1()
                .child(
                    div()
                        .text_sm()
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

fn setting_row_last(title: &str, description: &str, control: impl IntoElement) -> gpui::Div {
    div()
        .px_4()
        .py_3p5()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_5()
        .child(
            div()
                .flex()
                .flex_col()
                .gap_0p5()
                .flex_1()
                .child(
                    div()
                        .text_sm()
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
