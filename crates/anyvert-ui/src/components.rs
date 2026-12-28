//! Reusable, accessible UI primitives adhering to Anyvert's Fluent dark design system.
//! Every component implements clear default/hover/active states and never relies on color alone.

use crate::icons;
use crate::theme::{colors, metrics};
use anyvert_core::{FileFormat, FormatCategory, JobStatus};
use gpui::{Div, ElementId, FontWeight, SharedString, Stateful, div, prelude::*, px, rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub message: SharedString,
}

pub fn primary_btn(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_data: Option<&'static [u8]>,
) -> Stateful<Div> {
    let mut el = div()
        .id(id)
        .h(metrics::BTN_HEIGHT_MD)
        .px_3()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded(metrics::RADIUS_MD)
        .bg(colors::accent())
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(0xffffff))
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(|s| s.bg(colors::accent_hover()))
        .active(|s| s.bg(colors::accent_active()));
    if let Some(svg_data) = icon_data {
        el = el.child(icons::icon(svg_data, metrics::ICON_SM, rgb(0xffffff)));
    }
    el.child(label.into())
}

pub fn secondary_btn(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_data: Option<&'static [u8]>,
) -> Stateful<Div> {
    let mut el = div()
        .id(id)
        .h(metrics::BTN_HEIGHT_SM)
        .px_2p5()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded(metrics::RADIUS_MD)
        .bg(colors::bg_control())
        .border_1()
        .border_color(colors::border_default())
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(colors::text_primary())
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(|s| {
            s.bg(colors::bg_control_hover())
                .border_color(colors::border_strong())
        })
        .active(|s| s.bg(colors::bg_surface_active()));
    if let Some(svg_data) = icon_data {
        el = el.child(icons::icon(
            svg_data,
            metrics::ICON_SM,
            colors::text_secondary(),
        ));
    }
    el.child(label.into())
}

pub fn ghost_btn(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_data: Option<&'static [u8]>,
) -> Stateful<Div> {
    let mut el = div()
        .id(id)
        .h(metrics::BTN_HEIGHT_SM)
        .px_2()
        .flex()
        .flex_row()
        .items_center()
        .gap_1p5()
        .rounded(metrics::RADIUS_MD)
        .text_xs()
        .text_color(colors::text_secondary())
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(|s| {
            s.bg(colors::bg_surface_hover())
                .text_color(colors::text_primary())
        })
        .active(|s| s.bg(colors::bg_surface_active()));
    if let Some(svg_data) = icon_data {
        el = el.child(icons::icon(
            svg_data,
            metrics::ICON_SM,
            colors::text_secondary(),
        ));
    }
    el.child(label.into())
}

pub fn icon_btn(id: impl Into<ElementId>, icon_data: &'static [u8]) -> Stateful<Div> {
    div()
        .id(id)
        .size(px(26.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(metrics::RADIUS_SM)
        .cursor_pointer()
        .hover(|s| s.bg(colors::bg_control_hover()))
        .active(|s| s.bg(colors::bg_surface_active()))
        .child(icons::icon(
            icon_data,
            metrics::ICON_SM,
            colors::text_secondary(),
        ))
}

pub fn danger_btn(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_data: Option<&'static [u8]>,
) -> Stateful<Div> {
    let mut el = div()
        .id(id)
        .h(metrics::BTN_HEIGHT_MD)
        .px_3()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded(metrics::RADIUS_MD)
        .bg(colors::danger())
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(0xffffff))
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(|s| s.bg(colors::danger_hover()))
        .active(|s| s.bg(rgb(0xdc2626)));
    if let Some(svg_data) = icon_data {
        el = el.child(icons::icon(svg_data, metrics::ICON_SM, rgb(0xffffff)));
    }
    el.child(label.into())
}

pub fn checkbox(id: impl Into<ElementId>, checked: bool) -> Stateful<Div> {
    div()
        .id(id)
        .size(metrics::CHECKBOX_SIZE)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(metrics::RADIUS_SM)
        .border_1()
        .border_color(if checked {
            colors::accent()
        } else {
            colors::border_strong()
        })
        .bg(if checked {
            colors::accent()
        } else {
            colors::bg_canvas()
        })
        .cursor_pointer()
        .hover(|s| {
            s.border_color(if checked {
                colors::accent_hover()
            } else {
                colors::text_secondary()
            })
        })
        .children(checked.then(|| icons::icon(icons::CHECK, px(11.0), rgb(0xffffff))))
}

pub fn format_chip(format: FileFormat) -> Div {
    let (bg, fg) = match format.category() {
        FormatCategory::Image => (colors::cat_image_bg(), colors::cat_image_fg()),
        FormatCategory::Document => (colors::cat_doc_bg(), colors::cat_doc_fg()),
        FormatCategory::Archive => (colors::cat_archive_bg(), colors::cat_archive_fg()),
        FormatCategory::Audio | FormatCategory::Video => {
            (colors::cat_media_bg(), colors::cat_media_fg())
        }
        FormatCategory::Data => (colors::cat_data_bg(), colors::cat_data_fg()),
        FormatCategory::Unknown => (colors::bg_control(), colors::text_muted()),
    };

    div()
        .px_1p5()
        .py(px(2.0))
        .rounded(metrics::RADIUS_SM)
        .bg(bg)
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .whitespace_nowrap()
        .child(format.display_name())
}

/// Accessible status pill — always pairs an icon glyph with a readable text label.
pub fn status_badge(status: JobStatus) -> Div {
    let (bg, fg, ico) = match status {
        JobStatus::Succeeded => (
            colors::success_soft(),
            colors::success_text(),
            icons::CHECK_CIRCLE,
        ),
        JobStatus::Failed => (
            colors::danger_soft(),
            colors::danger_text(),
            icons::ALERT_CIRCLE,
        ),
        JobStatus::Running => (colors::info_soft(), colors::info_text(), icons::LOADER),
        JobStatus::Queued => (colors::bg_control(), colors::text_secondary(), icons::CLOCK),
        JobStatus::Skipped | JobStatus::Cancelled => (
            colors::warning_soft(),
            colors::warning_text(),
            icons::WARNING,
        ),
        JobStatus::Ready => (colors::bg_control(), colors::text_secondary(), icons::INFO),
    };

    div()
        .px_2()
        .py(px(2.0))
        .flex()
        .flex_row()
        .items_center()
        .gap_1()
        .rounded(metrics::RADIUS_SM)
        .bg(bg)
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .whitespace_nowrap()
        .child(icons::icon(ico, metrics::ICON_XS, fg))
        .child(status.label())
}

pub fn toggle_switch(id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(36.0))
        .h(px(20.0))
        .p(px(2.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_start()
        .when(on, |d| d.justify_end())
        .rounded(px(10.0))
        .bg(if on {
            colors::accent()
        } else {
            colors::bg_control_hover()
        })
        .border_1()
        .border_color(if on {
            colors::accent()
        } else {
            colors::border_strong()
        })
        .cursor_pointer()
        .child(div().size(px(14.0)).rounded(px(7.0)).bg(rgb(0xffffff)))
}

pub fn nav_item(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    ico: &'static [u8],
    active: bool,
    badge: Option<String>,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(34.0))
        .px_2p5()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .rounded(metrics::RADIUS_MD)
        .bg(if active {
            colors::bg_surface_active()
        } else {
            colors::bg_sidebar()
        })
        .border_l_2()
        .border_color(if active {
            colors::accent()
        } else {
            colors::bg_sidebar()
        })
        .cursor_pointer()
        .hover(|s| {
            if active {
                s
            } else {
                s.bg(colors::bg_surface_hover())
            }
        })
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2p5()
                .child(icons::icon(
                    ico,
                    metrics::ICON_MD,
                    if active {
                        colors::text_primary()
                    } else {
                        colors::text_secondary()
                    },
                ))
                .child(
                    div()
                        .text_sm()
                        .font_weight(if active {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if active {
                            colors::text_primary()
                        } else {
                            colors::text_secondary()
                        })
                        .child(label.into()),
                ),
        )
        .children(badge.into_iter().map(|b| {
            div()
                .px_1p5()
                .py(px(1.0))
                .rounded(metrics::RADIUS_SM)
                .bg(if active {
                    colors::accent_soft()
                } else {
                    colors::bg_control()
                })
                .text_xs()
                .text_color(if active {
                    colors::accent_text()
                } else {
                    colors::text_muted()
                })
                .child(b)
        }))
}

pub fn toast_banner(toast: &Toast) -> Div {
    let (bg, border, fg, ico) = match toast.kind {
        ToastKind::Success => (
            colors::success_soft(),
            colors::success(),
            colors::success_text(),
            icons::CHECK_CIRCLE,
        ),
        ToastKind::Warning => (
            colors::warning_soft(),
            colors::warning(),
            colors::warning_text(),
            icons::WARNING,
        ),
        ToastKind::Error => (
            colors::danger_soft(),
            colors::danger(),
            colors::danger_text(),
            icons::ALERT_CIRCLE,
        ),
        ToastKind::Info => (
            colors::info_soft(),
            colors::accent(),
            colors::info_text(),
            icons::INFO,
        ),
    };

    div()
        .px_3()
        .py_2()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .rounded(metrics::RADIUS_MD)
        .bg(bg)
        .border_1()
        .border_color(border)
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .flex_1()
                .overflow_hidden()
                .child(icons::icon(ico, metrics::ICON_SM, fg))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(fg)
                        .truncate()
                        .child(toast.message.clone()),
                ),
        )
}
