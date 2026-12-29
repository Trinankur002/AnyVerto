//! Home overview dashboard — quick-start actions, live workspace KPIs, saved presets,
//! popular Toolbox shortcuts, and recent local conversion activity.

use crate::components::{
    chip_option, ghost_btn, kbd_chip, page_title, primary_btn, secondary_btn, section_label,
    status_badge, surface_card,
};
use crate::icons;
use crate::theme::{self, CardStyle, colors, metrics, shadows};
use crate::{ActivePage, AnyvertApp};
use anyvert_core::model::format_bytes;
use anyvert_win::reveal_in_explorer;
use gpui::{Context, FontWeight, IntoElement, SharedString, div, prelude::*, px};
use std::path::PathBuf;

pub fn render_home_view(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    let matrix = app.service.registry().compatibility_matrix();
    let engine_count = app.service.engine_descriptors().len();
    let queue_count = app.entries.len();
    let selected_count = app.entries.iter().filter(|e| e.selected).count();
    let hist_count = app.store.history.len();
    let c_style = theme::card_style();

    div()
        .id("home-view")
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
                .max_w(px(1080.0))
                .p_6()
                .pb_10()
                .gap(metrics::section_gap())
                // Hero header card
                .child(
                    surface_card()
                        .p_5()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_3p5()
                                .child(
                                    div()
                                        .size(px(46.0))
                                        .flex()
                                        .flex_none()
                                        .items_center()
                                        .justify_center()
                                        .rounded(metrics::radius_lg())
                                        .bg(colors::accent())
                                        .shadow(shadows::accent_glow())
                                        .child(icons::icon(
                                            icons::BRAND_LAYERS,
                                            px(22.0),
                                            colors::on_accent(),
                                        )),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_1()
                                        .child(page_title("Welcome to AnyVert"))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(colors::text_secondary())
                                                .child(
                                                    "Local, offline conversion & inspection toolbox — drop files anywhere or launch a utility.",
                                                ),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(
                                    secondary_btn("home-palette", "Quick Actions", Some(icons::SEARCH))
                                        .child(kbd_chip("Ctrl+K"))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.open_command_palette(cx);
                                        })),
                                )
                                .child(
                                    secondary_btn("home-toolbox", "Toolbox", Some(icons::WRENCH))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.page = ActivePage::Toolbox;
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    primary_btn("home-add-files", "Add Files", Some(icons::PLUS))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.prompt_add_files(cx);
                                        })),
                                ),
                        ),
                )
                // KPI summary strip
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap_3()
                        .child(kpi_card(
                            "Built-in Coverage",
                            format!("{engine_count} Engines"),
                            format!(
                                "{} formats · {} conversion paths",
                                matrix.total_formats, matrix.total_convert_edges
                            ),
                            icons::CPU,
                        ))
                        .child(kpi_card(
                            "Current Queue",
                            format!("{queue_count} Files"),
                            if selected_count > 0 {
                                format!("{selected_count} selected for batch")
                            } else {
                                "Drop files or click Add Files".to_string()
                            },
                            icons::FILES,
                        ))
                        .child(kpi_card(
                            "Local History",
                            format!("{hist_count} Logged"),
                            format!("{} presets saved", app.store.settings.presets.len()),
                            icons::CLOCK,
                        )),
                )
                // Quick-launch tools grid
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2p5()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(section_label("Featured Toolbox Utilities"))
                                .child(
                                    ghost_btn("home-all-tools", "Browse all 22 tools", Some(icons::ARROW_RIGHT))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.page = ActivePage::Toolbox;
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap_2p5()
                                .children(
                                    [
                                        ("img-inspect", "Image & EXIF", "Dimensions & metadata tags", icons::IMAGE),
                                        ("audio-inspect", "Audio & Waveform", "Codec, tags & peak graph", icons::WAVEFORM),
                                        ("pdf-inspect", "PDF Inspector", "Pages, encryption & /Info", icons::FILES),
                                        ("archive-verify", "Archive Verify", "Integrity & Zip-Slip check", icons::ARCHIVE),
                                    ]
                                    .into_iter()
                                    .map(|(tool_id, title, sub, ico)| {
                                        surface_card()
                                            .id(SharedString::from(format!("htool-{tool_id}")))
                                            .flex_1()
                                            .min_w(px(195.0))
                                            .p_3p5()
                                            .gap_2()
                                            .cursor_pointer()
                                            .hover(|s| s.border_color(colors::accent_border()))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.open_toolbox_tool(tool_id, cx);
                                            }))
                                            .child(
                                                div()
                                                    .size(px(30.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .rounded(metrics::radius_md())
                                                    .bg(colors::accent_soft())
                                                    .child(icons::icon(ico, metrics::ICON_SM, colors::accent_text())),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(colors::text_primary())
                                                    .child(title),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(colors::text_muted())
                                                    .child(sub),
                                            )
                                    }),
                                ),
                        ),
                )
                // Saved Presets (when any exist)
                .children((!app.store.settings.presets.is_empty()).then(|| {
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(section_label("Saved Conversion Presets"))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap_2()
                                .children(app.store.settings.presets.iter().enumerate().map(
                                    |(idx, preset)| {
                                        let fmt_lbl = preset
                                            .target_format
                                            .map(|f| format!(" → {}", f.display_name()))
                                            .unwrap_or_default();
                                        chip_option(
                                            SharedString::from(format!("home-pre-{idx}")),
                                            format!("{}{}", preset.name, fmt_lbl),
                                            false,
                                        )
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.apply_preset_to_checked(idx, cx);
                                            this.page = ActivePage::Workspace;
                                            cx.notify();
                                        }))
                                    },
                                )),
                        )
                }))
                // Recent Activity
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2p5()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(section_label("Recent Activity"))
                                .children((hist_count > 0).then(|| {
                                    ghost_btn("home-view-hist", "View full history", Some(icons::ARROW_RIGHT))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.page = ActivePage::History;
                                            cx.notify();
                                        }))
                                })),
                        )
                        .child(if app.store.history.is_empty() {
                            surface_card()
                                .p_5()
                                .items_center()
                                .justify_center()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(colors::text_muted())
                                        .child("No conversions yet — add files to get started."),
                                )
                                .into_any_element()
                        } else {
                            surface_card()
                                .children(app.store.history.iter().take(5).enumerate().map(
                                    |(i, rec)| {
                                        let out_path = rec.output_path.clone().map(PathBuf::from);
                                        let src_name = PathBuf::from(&rec.source_path)
                                            .file_name()
                                            .map(|s| s.to_string_lossy().into_owned())
                                            .unwrap_or_else(|| rec.source_path.clone());
                                        div()
                                            .px_4()
                                            .py_2p5()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .justify_between()
                                            .gap_3()
                                            .when(i > 0, |d| {
                                                d.border_t_1().border_color(colors::border_subtle())
                                            })
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap_2()
                                                    .flex_1()
                                                    .overflow_hidden()
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .text_color(colors::text_primary())
                                                            .truncate()
                                                            .child(src_name),
                                                    )
                                                    .child(icons::icon(
                                                        icons::ARROW_RIGHT,
                                                        metrics::ICON_XS,
                                                        colors::text_muted(),
                                                    ))
                                                    .child(
                                                        div()
                                                            .font_family(theme::typography().mono_family)
                                                            .px_1p5()
                                                            .py(px(1.0))
                                                            .rounded(metrics::radius_xs())
                                                            .bg(colors::accent_soft())
                                                            .when(c_style != CardStyle::Tonal, |d| {
                                                                d.border_1().border_color(colors::accent_border())
                                                            })
                                                            .text_xs()
                                                            .text_color(colors::accent_text())
                                                            .child(rec.target_format.clone()),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(colors::text_muted())
                                                            .truncate()
                                                            .child(
                                                                rec.output_size_bytes
                                                                    .map(format_bytes)
                                                                    .unwrap_or_else(|| rec.timestamp.clone()),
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
                                                    .child(status_badge(rec.status))
                                                    .children(out_path.into_iter().map(|p| {
                                                        ghost_btn(
                                                            SharedString::from(format!("hm-rev-{i}")),
                                                            "Show",
                                                            Some(icons::EXTERNAL),
                                                        )
                                                        .on_click(cx.listener(move |_, _, _, _| {
                                                            let _ = reveal_in_explorer(&p);
                                                        }))
                                                    })),
                                            )
                                    },
                                ))
                                .into_any_element()
                        }),
                ),
        )
}

fn kpi_card(label: &'static str, value: String, detail: String, ico: &'static [u8]) -> gpui::Div {
    surface_card()
        .flex_1()
        .min_w(px(210.0))
        .p_4()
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
                        .text_color(colors::text_muted())
                        .child(label),
                )
                .child(icons::icon(ico, metrics::ICON_SM, colors::accent_text())),
        )
        .child(
            div()
                .font_family(theme::typography().display_family)
                .text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors::text_primary())
                .child(value),
        )
        .child(
            div()
                .text_xs()
                .text_color(colors::text_secondary())
                .truncate()
                .child(detail),
        )
}
