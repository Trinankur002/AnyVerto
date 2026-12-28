use crate::AnyvertApp;
use crate::components::{danger_btn, ghost_btn, secondary_btn, status_badge};
use crate::icons;
use crate::theme::{colors, metrics};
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
        .overflow_hidden()
        .p_6()
        .gap_4()
        // Header + summary stats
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
                        .gap_1()
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(colors::text_primary())
                                .child("Conversion History"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(colors::text_secondary())
                                .child(format!("{total} total · {done} succeeded · {failed} failed")),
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
        // List or empty state
        .child(if app.store.history.is_empty() {
            div()
                .flex()
                .flex_col()
                .flex_1()
                .items_center()
                .justify_center()
                .gap_3()
                .rounded(metrics::RADIUS_XL)
                .bg(colors::bg_surface())
                .border_1()
                .border_color(colors::border_subtle())
                .child(icons::icon(icons::CLOCK, px(32.0), colors::text_muted()))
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
                        .child("Completed conversions appear here with timestamps, sizes, and quick folder links."),
                )
                .into_any_element()
        } else {
            div()
                .id("history-list")
                .flex()
                .flex_col()
                .flex_1()
                .overflow_y_scroll()
                .gap_1p5()
                .children(app.store.history.iter().enumerate().map(|(i, rec)| {
                    let out_path = rec.output_path.clone().map(PathBuf::from);
                    let src_name = PathBuf::from(&rec.source_path)
                        .file_name()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_else(|| rec.source_path.clone());

                    div()
                        .px_3()
                        .py_2p5()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .rounded(metrics::RADIUS_MD)
                        .bg(colors::bg_surface())
                        .border_1()
                        .border_color(colors::border_subtle())
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_0p5()
                                .flex_1()
                                .overflow_hidden()
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_1p5()
                                        .child(
                                            div()
                                                .text_sm()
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
