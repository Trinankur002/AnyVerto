use crate::AnyvertApp;
use crate::components::{Toast, ToastKind, toast_banner};
use crate::icons;
use crate::theme::{colors, metrics};
use gpui::{Context, FontWeight, IntoElement, div, prelude::*, px};

pub fn render_engines_view(app: &AnyvertApp, _cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    let descriptors = app.service.engine_descriptors();
    let count = descriptors.len();

    div()
        .id("engines-view")
        .flex()
        .flex_col()
        .flex_1()
        .overflow_y_scroll()
        .p_6()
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
                            "{count} self-contained pure-Rust engine(s) · zero external applications required"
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
                    div()
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .rounded(metrics::RADIUS_LG)
                        .bg(colors::bg_surface())
                        .border_1()
                        .border_color(colors::border_subtle())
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
                                        .gap_2()
                                        .child(icons::icon(
                                            icons::CPU,
                                            metrics::ICON_MD,
                                            colors::accent_text(),
                                        ))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(colors::text_primary())
                                                .child(desc.name),
                                        )
                                        .child(
                                            div()
                                                .px_1p5()
                                                .py(px(1.0))
                                                .rounded(metrics::RADIUS_SM)
                                                .bg(colors::bg_control())
                                                .text_xs()
                                                .text_color(colors::text_muted())
                                                .child("Pure Rust"),
                                        ),
                                )
                                .child(
                                    div()
                                        .px_2()
                                        .py(px(2.0))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_1()
                                        .rounded(metrics::RADIUS_SM)
                                        .bg(colors::success_soft())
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
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap_3()
                                .text_xs()
                                .text_color(colors::text_secondary())
                                .child(format!("Version: {}", desc.version))
                                .child(format!("License: {}", desc.license))
                                .child(format!("Capabilities: {}", desc.capabilities.len())),
                        )
                        .children(desc.limitations.into_iter().map(|lim| {
                            div()
                                .text_xs()
                                .text_color(colors::text_muted())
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
                            .p_3()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .rounded(metrics::RADIUS_MD)
                            .bg(colors::bg_surface())
                            .border_1()
                            .border_color(colors::border_subtle())
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(colors::text_secondary())
                                    .child(name),
                            )
                            .child(div().text_xs().text_color(colors::text_muted()).child(desc))
                    }),
                ),
        )
}
