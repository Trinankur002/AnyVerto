use crate::AnyvertApp;
use crate::components::{Toast, ToastKind, secondary_btn, toast_banner};
use crate::icons;
use crate::theme::{colors, metrics};
use gpui::{Context, FontWeight, IntoElement, div, prelude::*, px};

pub fn render_engines_view(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    let descriptors = app.service.engine_descriptors();
    let built_in_count = descriptors
        .iter()
        .filter(|d| d.external_dependencies.is_empty())
        .count();
    let ext_ready_count = descriptors
        .iter()
        .filter(|d| !d.external_dependencies.is_empty() && d.available)
        .count();
    let ext_total = descriptors
        .iter()
        .filter(|d| !d.external_dependencies.is_empty())
        .count();

    div()
        .id("engines-view")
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
                                .child("Conversion Engines"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(colors::text_secondary())
                                .child(format!(
                                    "{built_in_count} built-in pure-Rust engine(s) · {ext_ready_count}/{ext_total} optional external tools detected"
                                )),
                        ),
                )
                .child(
                    secondary_btn("btn-rescan-eng", "Rescan System", Some(icons::REFRESH)).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.rescan_engines();
                            cx.notify();
                        }),
                    ),
                ),
        )
        // Engine summary banner
        .child(toast_banner(&Toast {
            id: 0,
            kind: ToastKind::Info,
            message: "Built-in engines run offline inside Anyvert. External CLI tools run as isolated processes only when invoked."
                .into(),
        }))
        // Registered engine cards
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
                        .child("REGISTERED ENGINES"),
                )
                .children(descriptors.into_iter().map(|desc| {
                    let is_builtin = desc.external_dependencies.is_empty();
                    let status_bg = if desc.available {
                        colors::success_soft()
                    } else {
                        colors::warning_soft()
                    };
                    let status_fg = if desc.available {
                        colors::success_text()
                    } else {
                        colors::warning_text()
                    };
                    let status_ico = if desc.available {
                        icons::CHECK_CIRCLE
                    } else {
                        icons::WARNING
                    };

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
                                            if desc.available {
                                                colors::accent_text()
                                            } else {
                                                colors::text_muted()
                                            },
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
                                                .child(if is_builtin { "Built-in" } else { "External CLI" }),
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
                                        .bg(status_bg)
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(status_fg)
                                        .child(icons::icon(status_ico, metrics::ICON_XS, status_fg))
                                        .child(if desc.available {
                                            "Active"
                                        } else {
                                            "Not detected"
                                        }),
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
        // External paths & install hints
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
                        .child("EXTERNAL TOOL LOCATIONS & INSTALL COMMANDS"),
                )
                .children(app.external_tools.iter().map(|tool| {
                    let found = tool.executable.is_some();
                    div()
                        .p_3()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .rounded(metrics::RADIUS_MD)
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
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(colors::text_primary())
                                        .child(tool.name),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(if found {
                                            colors::success_text()
                                        } else {
                                            colors::accent_text()
                                        })
                                        .truncate()
                                        .child(
                                            tool.executable
                                                .as_ref()
                                                .map(|p| p.display().to_string())
                                                .unwrap_or_else(|| tool.install_hint.to_string()),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(colors::text_muted())
                                .child(tool.notes),
                        )
                })),
        )
}
