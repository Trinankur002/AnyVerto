//! Modern Built-in Engines showcase with tinted icon tiles and clear status pills.

use crate::AnyvertApp;
use crate::components::{Toast, ToastKind, toast_banner};
use crate::icons;
use crate::theme::{colors, metrics, shadows};
use gpui::{Context, FontWeight, IntoElement, div, prelude::*, px};

pub fn render_engines_view(app: &AnyvertApp, _cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    let descriptors = app.service.engine_descriptors();
    let matrix = app.service.registry().compatibility_matrix();
    let count = descriptors.len();

    div()
        .id("engines-view")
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
                .gap_5()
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
                        .child("Built-in Engines"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(colors::text_secondary())
                        .child(format!(
                            "{count} self-contained pure-Rust engines · {} formats · {} directed conversion paths · zero external apps",
                            matrix.total_formats, matrix.total_convert_edges
                        )),
                ),
        )
        .child(toast_banner(&Toast {
            id: 0,
            kind: ToastKind::Success,
            message: "All active converters are compiled directly inside Anyvert and work 100% offline with zero third-party installs."
                .into(),
        }))
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2p5()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(colors::text_muted())
                        .child("ACTIVE NATIVE ENGINES"),
                )
                .children(descriptors.into_iter().map(|desc| {
                    let ico = engine_icon(&desc.id);
                    div()
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_2p5()
                        .rounded(metrics::RADIUS_LG)
                        .bg(colors::bg_surface())
                        .border_1()
                        .border_color(colors::border_subtle())
                        .shadow(shadows::card())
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
                                        .flex_row()
                                        .items_center()
                                        .gap_3()
                                        .child(
                                            div()
                                                .size(px(34.0))
                                                .flex()
                                                .flex_none()
                                                .items_center()
                                                .justify_center()
                                                .rounded(metrics::RADIUS_MD)
                                                .bg(colors::accent_soft())
                                                .border_1()
                                                .border_color(colors::accent_border())
                                                .child(icons::icon(
                                                    ico,
                                                    metrics::ICON_MD,
                                                    colors::accent_text(),
                                                )),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .gap(px(2.0))
                                                .child(
                                                    div()
                                                        .text_sm()
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(colors::text_primary())
                                                        .child(desc.name),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(colors::text_muted())
                                                        .child(format!(
                                                            "v{} · {} · {} capability group(s)",
                                                            desc.version,
                                                            desc.license,
                                                            desc.capabilities.len()
                                                        )),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .px_2p5()
                                        .py(px(3.0))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_1()
                                        .rounded(px(999.0))
                                        .bg(colors::success_soft())
                                        .border_1()
                                        .border_color(colors::success_border())
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(colors::success_text())
                                        .child(icons::icon(
                                            icons::CHECK_CIRCLE,
                                            metrics::ICON_XS,
                                            colors::success_text(),
                                        ))
                                        .child("Built-in"),
                                ),
                        )
                        .children(desc.limitations.into_iter().map(|lim| {
                            div()
                                .text_xs()
                                .text_color(colors::text_secondary())
                                .child(lim)
                        }))
                })),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(colors::text_muted())
                        .child("PLANNED NATIVE ENGINES (NO 3RD-PARTY APPS)"),
                )
                .children(
                    [
                        (
                            "Lossy Audio Encoders",
                            "Native pure-Rust MP3/AAC/Opus encoding (WAV and FLAC export are already built-in).",
                        ),
                        (
                            "Exact Office → PDF Layout",
                            "Full visual pagination for DOCX/PPTX/XLSX to PDF without LibreOffice.",
                        ),
                        (
                            "Native Video Pipeline",
                            "Long-term pure-Rust container remuxing and video codec research.",
                        ),
                    ]
                    .into_iter()
                    .map(|(name, desc)| {
                        div()
                            .p_3p5()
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
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(colors::text_primary())
                                            .child(name),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(colors::text_muted())
                                            .child(desc),
                                    ),
                            )
                            .child(
                                div()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded(px(999.0))
                                    .bg(colors::bg_control())
                                    .border_1()
                                    .border_color(colors::border_subtle())
                                    .text_xs()
                                    .text_color(colors::text_muted())
                                    .child("Planned"),
                            )
                    }),
                ),
        )
        )
}

fn engine_icon(id: &str) -> &'static [u8] {
    match id {
        "rust-image" | "rust-vector-pdf" => icons::IMAGE,
        "rust-audio" => icons::MUSIC,
        "rust-archive" => icons::ARCHIVE,
        "rust-office-writer" | "rust-ebook-doc" => icons::FILES,
        "rust-data-markup" | "rust-mesh3d" | "rust-gis" => icons::DATABASE,
        _ => icons::CPU,
    }
}
