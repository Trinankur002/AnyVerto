//! About page — consolidates app identity, offline architecture, version, license,
//! install edition (Portable / Installed), and the built-in pure-Rust engine catalog.

use crate::AnyvertApp;
use crate::components::{Toast, ToastKind, toast_banner};
use crate::icons;
use crate::theme::{colors, metrics, shadows};
use gpui::{Context, FontWeight, IntoElement, div, prelude::*, px};

pub const APP_VERSION: &str = "0.5.0";

pub fn render_about_view(app: &AnyvertApp, _cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    let descriptors = app.service.engine_descriptors();
    let matrix = app.service.registry().compatibility_matrix();
    let count = descriptors.len();
    let edition = app.install_kind.label();

    div()
        .id("about-view")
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
                // Hero identity card
                .child(
                    div()
                        .p_5()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap_4()
                        .rounded(metrics::RADIUS_XL)
                        .bg(colors::bg_surface())
                        .border_1()
                        .border_color(colors::border_subtle())
                        .shadow(shadows::card())
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_3p5()
                                .child(
                                    div()
                                        .size(px(44.0))
                                        .flex()
                                        .flex_none()
                                        .items_center()
                                        .justify_center()
                                        .rounded(metrics::RADIUS_LG)
                                        .bg(colors::accent())
                                        .shadow(shadows::accent_glow())
                                        .child(icons::icon(
                                            icons::BRAND_LAYERS,
                                            px(22.0),
                                            gpui::rgb(0xffffff),
                                        )),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap_0p5()
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .text_lg()
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(colors::text_primary())
                                                        .child("AnyVert"),
                                                )
                                                .child(
                                                    div()
                                                        .px_2()
                                                        .py(px(2.0))
                                                        .rounded(px(999.0))
                                                        .bg(colors::accent_soft())
                                                        .border_1()
                                                        .border_color(colors::accent_border())
                                                        .text_xs()
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(colors::accent_text())
                                                        .child(format!("v{APP_VERSION}")),
                                                )
                                                .child(
                                                    div()
                                                        .px_2()
                                                        .py(px(2.0))
                                                        .rounded(px(999.0))
                                                        .bg(colors::bg_control())
                                                        .border_1()
                                                        .border_color(colors::border_default())
                                                        .text_xs()
                                                        .text_color(colors::text_secondary())
                                                        .child(edition),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(colors::text_secondary())
                                                .child(
                                                    "One toolbox. Every useful file operation. PolyForm Noncommercial 1.0.0.",
                                                ),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .px_2p5()
                                .py(px(4.0))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_1p5()
                                .rounded(px(999.0))
                                .bg(colors::success_soft())
                                .border_1()
                                .border_color(colors::success_border())
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(colors::success_text())
                                .child(div().size(px(7.0)).rounded(px(4.0)).bg(colors::success()))
                                .child("100% Offline"),
                        ),
                )
                // Summary stats banner
                .child(toast_banner(&Toast {
                    id: 0,
                    kind: ToastKind::Success,
                    message: format!(
                        "{count} self-contained pure-Rust engines · {} registered formats · {} directed conversion paths · zero external apps (no FFmpeg, LibreOffice, 7-Zip, or Pandoc).",
                        matrix.total_formats, matrix.total_convert_edges
                    )
                    .into(),
                }))
                // Built-in engine inventory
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
                                .child("BUILT-IN ENGINES"),
                        )
                        .children(descriptors.into_iter().map(|desc| {
                            let ico = engine_icon(&desc.id);
                            div()
                                .p_3p5()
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
                                                            ico,
                                                            metrics::ICON_SM,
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
                                                                .font_weight(FontWeight::MEDIUM)
                                                                .text_color(colors::text_primary())
                                                                .child(desc.name),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(colors::text_muted())
                                                                .child(format!(
                                                                    "v{} · {}",
                                                                    desc.version, desc.license
                                                                )),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .px_2()
                                                .py(px(2.0))
                                                .rounded(px(999.0))
                                                .bg(colors::success_soft())
                                                .border_1()
                                                .border_color(colors::success_border())
                                                .text_xs()
                                                .text_color(colors::success_text())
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
                // Roadmap / Planned native work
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
                                .child("PLANNED & LICENSE INFO"),
                        )
                        .children(
                            [
                                (
                                    "Lossy Audio & Video Transcoding",
                                    "Pure-Rust MP3/Opus/AV1 R&D tracked in docs/PHASE4_FEASIBILITY.md.",
                                ),
                                (
                                    "License",
                                    "PolyForm Noncommercial License 1.0.0 — free for personal and noncommercial use.",
                                ),
                            ]
                            .into_iter()
                            .map(|(title, desc)| {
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
                                            .text_color(colors::text_primary())
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(colors::text_muted())
                                            .child(desc),
                                    )
                            }),
                        ),
                ),
        )
}

fn engine_icon(id: &str) -> &'static [u8] {
    match id {
        "rust-image" | "rust-vector-pdf" => icons::IMAGE,
        "rust-audio" => icons::MUSIC,
        "rust-archive" => icons::ARCHIVE,
        "rust-office-writer" | "rust-ebook-doc" => icons::FILES,
        "rust-data-markup" | "rust-mesh3d" | "rust-gis" | "rust-font" => icons::DATABASE,
        _ => icons::CPU,
    }
}
