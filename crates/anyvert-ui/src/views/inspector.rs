//! Right contextual Inspector Panel for batch conversion settings, sliders, dropdowns, and Smart Actions.

use crate::components::{
    ActiveSlider, dropdown_option, floating_menu, ghost_btn, secondary_btn, select_trigger,
    slider_track, toggle_switch,
};
use crate::icons;
use crate::theme::{colors, metrics};
use crate::{AnyvertApp, RESIZE_PRESETS};
use anyvert_app::evaluate_smart_actions;
use anyvert_core::CollisionPolicy;
use gpui::{Context, FontWeight, IntoElement, SharedString, div, prelude::*, px};
use std::rc::Rc;

pub fn render_inspector_panel(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    let selected_count = app.entries.iter().filter(|e| e.selected).count();
    let global_options = app.service.global_format_options(&app.entries);
    let smart_actions = evaluate_smart_actions(&app.entries);
    let quality = app.quality;
    let workers = app.workers;
    let resize_label = RESIZE_PRESETS[app.resize_idx].1;
    let auto_rename = app.collision == CollisionPolicy::AutoRename;
    let out_label = app
        .output_dir
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Same as source folder".to_string());

    let quality_frac = (quality.saturating_sub(1) as f32) / 99.0;
    let workers_frac = (workers.saturating_sub(1) as f32) / 7.0;
    let quality_bounds = Rc::clone(&app.quality_slider_bounds);
    let workers_bounds = Rc::clone(&app.workers_slider_bounds);
    let dragging_quality = app.active_slider == Some(ActiveSlider::Quality);
    let dragging_workers = app.active_slider == Some(ActiveSlider::Workers);

    let quality_hint = match quality {
        1..=50 => "Smallest",
        51..=78 => "Compact",
        79..=90 => "Balanced",
        91..=99 => "High",
        _ => "Maximum",
    };

    div()
        .id("inspector-panel")
        .w(metrics::INSPECTOR_WIDTH)
        .flex_none()
        .h_full()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .bg(colors::bg_inspector())
        .border_l_1()
        .border_color(colors::border_subtle())
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w_full()
                .p_4()
                .pb_6()
                .gap_5()
                // Panel header
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_1p5()
                                .child(icons::icon(
                                    icons::SLIDERS,
                                    metrics::ICON_SM,
                                    colors::accent_text(),
                                ))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(colors::text_primary())
                                        .child("Conversion Settings"),
                                ),
                        )
                        .child(
                            div()
                                .px_2()
                                .py(px(1.5))
                                .rounded(px(999.0))
                                .bg(colors::bg_control())
                                .text_xs()
                                .text_color(colors::text_secondary())
                                .child(format!("{selected_count} selected")),
                        ),
                )
                // Batch Output Format Dropdown
                .child(inspector_section(
                    "BATCH FORMAT",
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .child(
                            select_trigger(
                                "insp-global-fmt",
                                if selected_count > 0 {
                                    format!("Set format for {selected_count}…")
                                } else {
                                    "Select files first…".to_string()
                                },
                                selected_count == 0,
                                app.open_global_menu,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                let next = !this.open_global_menu;
                                this.close_all_menus();
                                this.open_global_menu = next;
                                cx.notify();
                            })),
                        )
                        .children(app.open_global_menu.then(|| {
                            floating_menu(
                                px(244.0),
                                div()
                                    .id("insp-global-menu-card")
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                        this.open_global_menu = false;
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .px_2()
                                            .py_1()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(colors::text_muted())
                                            .child("Compatible output formats"),
                                    )
                                    .child(if global_options.is_empty() {
                                        div()
                                            .px_2()
                                            .py_2()
                                            .text_xs()
                                            .text_color(colors::text_muted())
                                            .child("No compatible formats for selection.")
                                            .into_any_element()
                                    } else {
                                        div()
                                            .max_h(px(240.0))
                                            .id("insp-global-menu-scroll")
                                            .overflow_y_scroll()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .children(global_options.into_iter().map(|opt| {
                                                let fmt = opt.format;
                                                let detail = SharedString::from(format!(
                                                    "{}/{}",
                                                    opt.compatible_count, opt.total_selected
                                                ));
                                                dropdown_option(
                                                    SharedString::from(format!(
                                                        "gfmt-{}",
                                                        fmt.extension()
                                                    )),
                                                    fmt.display_name(),
                                                    Some(detail),
                                                    false,
                                                )
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.apply_global_format(fmt, cx);
                                                    cx.notify();
                                                }))
                                            }))
                                            .into_any_element()
                                    }),
                            )
                        })),
                ))
                // Image Quality Slider (continuous 1-100)
                .child(inspector_section(
                    "IMAGE QUALITY",
                    div()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(colors::text_secondary())
                                        .child(quality_hint),
                                )
                                .child(
                                    div()
                                        .px_2()
                                        .py(px(1.0))
                                        .rounded(metrics::RADIUS_SM)
                                        .bg(colors::bg_control())
                                        .border_1()
                                        .border_color(colors::border_subtle())
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(colors::text_primary())
                                        .child(format!("{quality}%")),
                                ),
                        )
                        .child(slider_track(
                            "insp-quality-slider",
                            quality_frac,
                            quality_bounds,
                            dragging_quality,
                            cx.listener(|this, ratio: &f32, _, cx| {
                                this.active_slider = Some(ActiveSlider::Quality);
                                this.update_slider_from_ratio(ActiveSlider::Quality, *ratio);
                                cx.notify();
                            }),
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .justify_between()
                                .text_xs()
                                .text_color(colors::text_muted())
                                .child("1%")
                                .child("WebP stays lossless")
                                .child("100%"),
                        ),
                ))
                // Max Width Dropdown
                .child(inspector_section(
                    "MAX IMAGE WIDTH",
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .child(
                            select_trigger(
                                "insp-resize-sel",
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
                                px(244.0),
                                div()
                                    .id("insp-resize-menu-card")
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
                                                SharedString::from(format!("insp-rsz-{idx}")),
                                                label,
                                                Some(desc.into()),
                                                idx == app.resize_idx,
                                            )
                                            .on_click(
                                                cx.listener(move |this, _, _, cx| {
                                                    this.resize_idx = idx;
                                                    this.open_resize_menu = false;
                                                    this.save_settings();
                                                    cx.notify();
                                                }),
                                            )
                                        },
                                    )),
                            )
                        })),
                ))
                // Parallel Workers Slider (stepped 1..=8)
                .child(inspector_section(
                    "PARALLEL WORKERS",
                    div()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(colors::text_secondary())
                                        .child("Concurrent jobs"),
                                )
                                .child(
                                    div()
                                        .px_2()
                                        .py(px(1.0))
                                        .rounded(metrics::RADIUS_SM)
                                        .bg(colors::bg_control())
                                        .border_1()
                                        .border_color(colors::border_subtle())
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(colors::text_primary())
                                        .child(format!(
                                            "{workers} thread{}",
                                            if workers == 1 { "" } else { "s" }
                                        )),
                                ),
                        )
                        .child(slider_track(
                            "insp-workers-slider",
                            workers_frac,
                            workers_bounds,
                            dragging_workers,
                            cx.listener(|this, ratio: &f32, _, cx| {
                                this.active_slider = Some(ActiveSlider::Workers);
                                this.update_slider_from_ratio(ActiveSlider::Workers, *ratio);
                                cx.notify();
                            }),
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .justify_between()
                                .text_xs()
                                .text_color(colors::text_muted())
                                .child("1")
                                .child("4")
                                .child("8"),
                        ),
                ))
                // Output Destination & Conflict Toggle
                .child(inspector_section(
                    "DESTINATION",
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .p_2p5()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .rounded(metrics::RADIUS_MD)
                                .bg(colors::bg_input())
                                .border_1()
                                .border_color(colors::border_subtle())
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_1p5()
                                        .child(icons::icon(
                                            icons::FOLDER,
                                            metrics::ICON_XS,
                                            colors::text_muted(),
                                        ))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(colors::text_secondary())
                                                .truncate()
                                                .child(out_label),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_1p5()
                                        .child(
                                            secondary_btn("insp-pick-out", "Choose…", None)
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.prompt_output_folder(cx);
                                                })),
                                        )
                                        .children(app.output_dir.as_ref().map(|_| {
                                            ghost_btn("insp-reset-out", "Reset", None).on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.output_dir = None;
                                                    this.save_settings();
                                                    cx.notify();
                                                }),
                                            )
                                        })),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(colors::text_secondary())
                                        .child("Auto-rename conflicts"),
                                )
                                .child(toggle_switch("insp-auto-ren", auto_rename).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.collision =
                                            if this.collision == CollisionPolicy::AutoRename {
                                                CollisionPolicy::Skip
                                            } else {
                                                CollisionPolicy::AutoRename
                                            };
                                        this.save_settings();
                                        cx.notify();
                                    }),
                                )),
                        ),
                ))
                // Contextual Smart Actions
                .children((!smart_actions.is_empty()).then(|| {
                    inspector_section(
                        "SMART ACTIONS",
                        div()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .children(smart_actions.into_iter().map(|act| {
                                let act_id = act.id;
                                if act.available {
                                    div()
                                        .id(SharedString::from(format!("sa-{act_id}")))
                                        .px_2p5()
                                        .py_2()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .rounded(metrics::RADIUS_MD)
                                        .bg(colors::accent_soft())
                                        .border_1()
                                        .border_color(colors::accent_border())
                                        .cursor_pointer()
                                        .hover(|s| s.bg(colors::accent_soft_hover()))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.run_smart_action(act_id, cx);
                                        }))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap_1p5()
                                                .child(icons::icon(
                                                    icons::SPARKLES,
                                                    metrics::ICON_XS,
                                                    colors::accent_text(),
                                                ))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(colors::accent_text())
                                                        .child(act.label),
                                                ),
                                        )
                                        .child(icons::icon(
                                            icons::ARROW_RIGHT,
                                            metrics::ICON_XS,
                                            colors::accent_text(),
                                        ))
                                        .into_any_element()
                                } else {
                                    div()
                                        .px_2p5()
                                        .py_2()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .rounded(metrics::RADIUS_MD)
                                        .bg(colors::bg_surface())
                                        .border_1()
                                        .border_color(colors::border_subtle())
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(colors::text_secondary())
                                                .child(act.label),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(colors::text_muted())
                                                .child(act.requirement_note.unwrap_or("Planned")),
                                        )
                                        .into_any_element()
                                }
                            })),
                    )
                })),
        )
}

fn inspector_section(label: &'static str, content: impl IntoElement) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_2()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors::text_muted())
                .child(label),
        )
        .child(content)
}
