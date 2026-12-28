use crate::components::{secondary_btn, toggle_switch};
use crate::icons;
use crate::theme::{colors, metrics};
use crate::{AnyvertApp, CONCURRENCY_PRESETS, QUALITY_PRESETS, RESIZE_PRESETS};
use anyvert_core::CollisionPolicy;
use gpui::{Context, FontWeight, IntoElement, SharedString, div, prelude::*, px};

pub fn render_settings_view(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    let out_text = app
        .output_dir
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Same folder as each source file".to_string());
    let quality = QUALITY_PRESETS[app.quality_idx];
    let resize_idx = app.resize_idx;
    let concurrency_idx = app.concurrency_idx;
    let auto_rename = app.collision == CollisionPolicy::AutoRename;

    div()
        .id("settings-view")
        .flex()
        .flex_col()
        .flex_1()
        .overflow_y_scroll()
        .p_6()
        .gap_5()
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
                        .child("All preferences are stored locally in %LOCALAPPDATA%\\Anyvert\\settings.json."),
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
                        .gap_2()
                        .child(
                            secondary_btn("set-pick-out", "Browse…", Some(icons::FOLDER))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.prompt_output_folder(cx);
                                })),
                        )
                        .children(app.output_dir.as_ref().map(|_| {
                            secondary_btn("set-reset-out", "Reset", None).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.output_dir = None;
                                    this.save_settings();
                                    this.push_toast(
                                        crate::components::ToastKind::Info,
                                        "Output folder reset to source directory.",
                                        cx,
                                    );
                                    cx.notify();
                                }),
                            )
                        })),
                ),
                setting_row(
                    "Auto-rename on filename conflict",
                    "Append (1), (2), etc. instead of skipping or overwriting existing files. Original source files are always protected.",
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
        // Image Defaults section
        .child(section_group(
            "IMAGE DEFAULTS",
            vec![
                setting_row(
                    "JPEG Quality",
                    &format!("Current default: {quality} (applies to JPEG & PDF embedding; WebP is lossless)."),
                    segmented_row(
                        QUALITY_PRESETS
                            .iter()
                            .enumerate()
                            .map(|(idx, &q)| {
                                let active = idx == app.quality_idx;
                                seg_btn(
                                    SharedString::from(format!("seg-q-{q}")),
                                    format!("{q}"),
                                    active,
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.quality_idx = idx;
                                    this.save_settings();
                                    cx.notify();
                                }))
                            })
                            .collect(),
                    ),
                ),
                setting_row(
                    "Max Image Width",
                    "Downscale images exceeding the selected width while preserving aspect ratio.",
                    segmented_row(
                        RESIZE_PRESETS
                            .iter()
                            .enumerate()
                            .map(|(idx, opt)| {
                                let label = opt
                                    .map(|w| format!("{w}px"))
                                    .unwrap_or_else(|| "Original".to_string());
                                seg_btn(
                                    SharedString::from(format!("seg-r-{idx}")),
                                    label,
                                    idx == resize_idx,
                                )
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.resize_idx = idx;
                                    this.save_settings();
                                    cx.notify();
                                }))
                            })
                            .collect(),
                    ),
                ),
            ],
        ))
        // Performance section
        .child(section_group(
            "PERFORMANCE",
            vec![setting_row(
                "Parallel Worker Threads",
                "Maximum number of batch files converted simultaneously. Lower values reduce RAM usage.",
                segmented_row(
                    CONCURRENCY_PRESETS
                        .iter()
                        .enumerate()
                        .map(|(idx, &w)| {
                            seg_btn(
                                SharedString::from(format!("seg-w-{w}")),
                                format!("{w} worker{}", if w == 1 { "" } else { "s" }),
                                idx == concurrency_idx,
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.concurrency_idx = idx;
                                this.save_settings();
                                cx.notify();
                            }))
                        })
                        .collect(),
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
                            .child("Anyvert never modifies the Windows registry automatically. Run scripts\\install-context-menu.ps1 (-Mode SendTo or -Mode LegacyRegistry) to add right-click launch support."),
                    ),
            ],
        ))
}

fn section_group(title: &'static str, rows: Vec<gpui::Div>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors::text_muted())
                .child(title),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .rounded(metrics::RADIUS_LG)
                .bg(colors::bg_surface())
                .border_1()
                .border_color(colors::border_subtle())
                .overflow_hidden()
                .children(rows),
        )
}

fn setting_row(title: &str, description: &str, control: impl IntoElement) -> gpui::Div {
    div()
        .px_4()
        .py_3()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_4()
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

fn segmented_row(items: Vec<gpui::Stateful<gpui::Div>>) -> gpui::Div {
    div()
        .p(px(2.0))
        .flex()
        .flex_row()
        .gap(px(2.0))
        .rounded(metrics::RADIUS_MD)
        .bg(colors::bg_canvas())
        .border_1()
        .border_color(colors::border_default())
        .children(items)
}

fn seg_btn(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    active: bool,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .h(px(24.0))
        .px_2p5()
        .flex()
        .items_center()
        .justify_center()
        .rounded(metrics::RADIUS_SM)
        .bg(if active {
            colors::accent()
        } else {
            colors::bg_canvas()
        })
        .text_xs()
        .font_weight(if active {
            FontWeight::MEDIUM
        } else {
            FontWeight::NORMAL
        })
        .text_color(if active {
            gpui::rgb(0xffffff)
        } else {
            colors::text_secondary()
        })
        .cursor_pointer()
        .hover(|s| {
            if active {
                s
            } else {
                s.bg(colors::bg_surface_hover())
                    .text_color(colors::text_primary())
            }
        })
        .child(label.into())
}
