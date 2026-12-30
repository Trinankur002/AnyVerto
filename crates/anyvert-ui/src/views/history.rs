//! Conversion History view with theme-aware KPI summary tiles and crisp list rows.

use crate::AnyvertApp;
use crate::components::{
    danger_btn, ghost_btn, page_title, secondary_btn, status_badge, surface_card,
};
use crate::icons;
use crate::theme::{self, colors, metrics};
use anyvert_core::{JobStatus, model::format_bytes};
use anyvert_win::reveal_in_explorer;
use gpui::{Context, FontWeight, IntoElement, SharedString, div, prelude::*, px};
use std::path::PathBuf;

pub fn render_history_view(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    let total = app.store.history.len();
    let done = app
        .store
        .history
        .iter()
        .filter(|r| r.status == JobStatus::Succeeded)
        .count();
    let failed = app
        .store
        .history
        .iter()
        .filter(|r| r.status == JobStatus::Failed)
        .count();

    div()
        .id("history-view")
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        .p_6()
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
                        .min_w(px(220.0))
                        .overflow_hidden()
                        .gap_1()
                        .child(page_title("History"))
                        .child(
                            div()
                                .text_xs()
                                .text_color(colors::text_secondary())
                                .child("Recent local conversions with timestamps, sizes, and quick folder access."),
                        ),
                )
                .children((total > 0).then(|| {
                    if app.confirm_clear_history {
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                ghost_btn("btn-hist-cancel-clear", "Cancel", None).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.confirm_clear_history = false;
                                        cx.notify();
                                    }),
                                ),
                            )
                            .child(
                                danger_btn(
                                    "btn-hist-confirm-clear",
                                    "Confirm Clear",
                                    Some(icons::TRASH),
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.clear_history();
                                    cx.notify();
                                })),
                            )
                            .into_any_element()
                    } else {
                        secondary_btn("btn-hist-clear", "Clear History", Some(icons::TRASH))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.confirm_clear_history = true;
                                cx.notify();
                            }))
                            .into_any_element()
                    }
                })),
        )
        // KPI tiles
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap_3()
                .child(kpi_tile("Total Conversions", total.to_string(), colors::text_primary()))
                .child(kpi_tile("Succeeded", done.to_string(), colors::success_text()))
                .child(kpi_tile(
                    "Failed",
                    failed.to_string(),
                    if failed > 0 {
                        colors::danger_text()
                    } else {
                        colors::text_secondary()
                    },
                )),
        )
        // List or empty state
        .child(if app.store.history.is_empty() {
            surface_card()
                .flex_1()
                .items_center()
                .justify_center()
                .gap_3()
                .child(
                    div()
                        .size(px(48.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(metrics::radius_lg())
                        .bg(colors::bg_control())
                        .child(icons::icon(icons::CLOCK, px(22.0), colors::text_muted())),
                )
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(colors::text_primary())
                        .child("No conversions recorded yet"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(colors::text_muted())
                        .child("Completed conversions appear here automatically."),
                )
                .into_any_element()
        } else {
            div()
                .id("history-list")
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .pb_4()
                .gap_2()
                .children(app.store.history.iter().enumerate().map(|(i, rec)| {
                    let out_path = rec.output_path.clone().map(PathBuf::from);
                    let src_name = PathBuf::from(&rec.source_path)
                        .file_name()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_else(|| rec.source_path.clone());

                    surface_card()
                        .w_full()
                        .px_4()
                        .py_3()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_0p5()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_1p5()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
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
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(colors::accent_text())
                                                .child(rec.target_format.clone()),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(colors::text_muted())
                                        .truncate()
                                        .child(format!(
                                            "{}{}",
                                            rec.timestamp,
                                            rec.output_size_bytes
                                                .map(|s| format!(" · {}", format_bytes(s)))
                                                .unwrap_or_default()
                                        )),
                                )
                                .children(rec.error_message.as_ref().map(|err| {
                                    div()
                                        .text_xs()
                                        .text_color(colors::danger_text())
                                        .truncate()
                                        .child(err.clone())
                                })),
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
                                        SharedString::from(format!("hrev-{i}")),
                                        "Show",
                                        Some(icons::EXTERNAL),
                                    )
                                    .on_click(cx.listener(
                                        move |_this, _, _, _cx| {
                                            let _ = reveal_in_explorer(&p);
                                        },
                                    ))
                                })),
                        )
                }))
                .into_any_element()
        })
}

fn kpi_tile(label: &'static str, value: String, color: gpui::Rgba) -> gpui::Div {
    surface_card()
        .flex_1()
        .min_w(px(140.0))
        .p_3p5()
        .gap_1()
        .child(
            div()
                .text_xs()
                .text_color(colors::text_muted())
                .child(label),
        )
        .child(
            div()
                .font_family(theme::typography().display_family)
                .text_xl()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color)
                .child(value),
        )
}
