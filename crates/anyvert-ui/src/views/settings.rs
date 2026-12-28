//! Modern Settings view using real interactive sliders, floating dropdown selects, and toggles.

use crate::components::{
    ActiveSlider, dropdown_option, floating_menu, ghost_btn, secondary_btn, select_trigger,
    slider_track, toggle_switch,
};
use crate::icons;
use crate::theme::{colors, metrics};
use crate::{AnyvertApp, RESIZE_PRESETS};
use anyvert_core::CollisionPolicy;
use gpui::{Context, FontWeight, IntoElement, SharedString, div, prelude::*, px};
use std::rc::Rc;

pub fn render_settings_view(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    let out_text = app
        .output_dir
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Same folder as each source file".to_string());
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
        // Output & Safety section
        .child(section_group(
            "OUTPUT & SAFETY",
            vec![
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
                                    this.prompt_output_folder(cx);
                                })),
                        )
                        .children(app.output_dir.as_ref().map(|_| {
                            ghost_btn("set-reset-out", "Reset", None).on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.output_dir = None;
                                    this.save_settings();
                                    this.push_toast(
                                        crate::components::ToastKind::Info,
                                        "Output folder reset to source directory.",
                                        cx,
                                    );
                                    cx.notify();
                                },
                            ))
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
                            this.collision = if this.collision == CollisionPolicy::AutoRename {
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
        // Image Defaults section (Slider + Dropdown)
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
                        .child(
                            div().flex_1().child(slider_track(
                                "set-quality-slider",
                                quality_frac,
                                quality_bounds,
                                dragging_quality,
                                cx.listener(|this, ratio: &f32, _, cx| {
                                    this.active_slider = Some(ActiveSlider::Quality);
                                    this.update_slider_from_ratio(ActiveSlider::Quality, *ratio);
                                    cx.notify();
                                }),
                            )),
                        )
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
        // Performance section (Slider)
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
                    .child(
                        div().flex_1().child(slider_track(
                            "set-workers-slider",
                            workers_frac,
                            workers_bounds,
                            dragging_workers,
                            cx.listener(|this, ratio: &f32, _, cx| {
                                this.active_slider = Some(ActiveSlider::Workers);
                                this.update_slider_from_ratio(ActiveSlider::Workers, *ratio);
                                cx.notify();
                            }),
                        )),
                    )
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
        // Windows integration info
        .child(section_group(
            "WINDOWS EXPLORER INTEGRATION",
            vec![
                div()
                    .p_4()
                    .flex()
                    .flex_row()
                    .items_start()
                    .gap_3()
                    .child(
                        div()
                            .size(px(32.0))
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .rounded(metrics::RADIUS_MD)
                            .bg(colors::accent_soft())
                            .border_1()
                            .border_color(colors::accent_border())
                            .child(icons::icon(
                                icons::SHIELD,
                                metrics::ICON_SM,
                                colors::accent_text(),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(colors::text_primary())
                                    .child("Opt-in Context Menu Setup"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(colors::text_secondary())
                                    .child(
                                        "Anyvert never modifies the Windows registry automatically. Run scripts\\install-context-menu.ps1 (-Mode SendTo or -Mode LegacyRegistry) to add right-click launch support.",
                                    ),
                            ),
                    ),
            ],
        ))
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
