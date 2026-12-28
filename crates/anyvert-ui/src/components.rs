//! Reusable modern UI primitives adhering to Anyvert's Obsidian dark design system.
//! Includes real draggable sliders, floating anchored dropdown menus, category icon tiles,
//! translucent hairline borders, elevation shadows, and accessible icon+text status pills.

use crate::icons;
use crate::theme::{colors, metrics, shadows};
use anyvert_core::{FileFormat, FormatCategory, JobStatus};
use gpui::{
    Bounds, Div, ElementId, FontWeight, MouseButton, MouseDownEvent, Pixels, SharedString,
    Stateful, anchored, canvas, deferred, div, linear_color_stop, linear_gradient, prelude::*, px,
    relative, rgb, rgba,
};
use std::cell::Cell;
use std::rc::Rc;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveSlider {
    Quality,
    Workers,
}

/// Primary gradient CTA button with refined glow elevation.
pub fn primary_btn(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_data: Option<&'static [u8]>,
) -> Stateful<Div> {
    let mut el = div()
        .id(id)
        .h(metrics::BTN_HEIGHT_MD)
        .px_3p5()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded(metrics::RADIUS_MD)
        .bg(linear_gradient(
            180.0,
            linear_color_stop(colors::accent_bright(), 0.0),
            linear_color_stop(colors::accent(), 1.0),
        ))
        .border_1()
        .border_color(rgba(0xffffff24))
        .shadow(shadows::accent_glow())
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(0xffffff))
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(|s| {
            s.bg(linear_gradient(
                180.0,
                linear_color_stop(rgb(0x6e96ff), 0.0),
                linear_color_stop(colors::accent_hover(), 1.0),
            ))
        })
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
        .px_2p5()
        .flex()
        .flex_row()
        .items_center()
        .gap_1p5()
        .rounded(metrics::RADIUS_MD)
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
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
        .size(px(28.0))
        .flex()
        .flex_none()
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
        .px_3p5()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded(metrics::RADIUS_MD)
        .bg(colors::danger())
        .border_1()
        .border_color(rgba(0xffffff20))
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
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

/// Modern dropdown select trigger box with focus ring when open.
pub fn select_trigger(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    muted: bool,
    open: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(metrics::CONTROL_HEIGHT)
        .px_2p5()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .rounded(metrics::RADIUS_MD)
        .bg(if open {
            colors::bg_surface_active()
        } else {
            colors::bg_input()
        })
        .border_1()
        .border_color(if open {
            colors::accent()
        } else {
            colors::border_default()
        })
        .cursor_pointer()
        .hover(|s| {
            s.border_color(if open {
                colors::accent_bright()
            } else {
                colors::border_strong()
            })
            .bg(if open {
                colors::bg_surface_active()
            } else {
                colors::bg_control()
            })
        })
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(if muted {
                    colors::text_muted()
                } else {
                    colors::text_primary()
                })
                .truncate()
                .child(label.into()),
        )
        .child(icons::icon(
            icons::CHEVRON_DOWN,
            metrics::ICON_XS,
            if open {
                colors::accent_text()
            } else {
                colors::text_muted()
            },
        ))
}

/// Dropdown option row inside a floating anchored menu.
pub fn dropdown_option(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    detail: Option<SharedString>,
    selected: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(30.0))
        .px_2p5()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .rounded(metrics::RADIUS_SM)
        .bg(if selected {
            colors::accent_soft()
        } else {
            rgba(0x00000000)
        })
        .cursor_pointer()
        .hover(|s| {
            if selected {
                s.bg(colors::accent_soft_hover())
            } else {
                s.bg(colors::bg_control_hover())
            }
        })
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .w(px(14.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .children(selected.then(|| {
                            icons::icon(icons::CHECK, metrics::ICON_XS, colors::accent_text())
                        })),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(if selected {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if selected {
                            colors::accent_text()
                        } else {
                            colors::text_primary()
                        })
                        .whitespace_nowrap()
                        .child(label.into()),
                ),
        )
        .children(detail.into_iter().map(|d| {
            div()
                .text_xs()
                .text_color(colors::text_muted())
                .whitespace_nowrap()
                .child(d)
        }))
}

/// Wraps a menu card inside `deferred(anchored())` so it floats above everything
/// without shifting surrounding layout rows.
pub fn floating_menu(width: Pixels, child: impl IntoElement) -> impl IntoElement {
    deferred(
        anchored().snap_to_window_with_margin(px(10.0)).child(
            div()
                .mt_1()
                .w(width)
                .p_1p5()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .rounded(metrics::RADIUS_LG)
                .bg(colors::bg_elevated())
                .border_1()
                .border_color(colors::border_popover())
                .shadow(shadows::popover())
                .child(child),
        ),
    )
    .with_priority(10)
}

/// Continuous interactive slider with live bounds capture, filled accent track, and shadowed thumb.
pub fn slider_track(
    id: impl Into<ElementId>,
    fraction: f32,
    bounds_slot: Rc<Cell<Bounds<Pixels>>>,
    dragging: bool,
    on_start_drag: impl Fn(&f32, &mut gpui::Window, &mut gpui::App) + 'static,
) -> Stateful<Div> {
    let pct = fraction.clamp(0.0, 1.0);
    let slot_for_canvas = Rc::clone(&bounds_slot);
    let slot_for_down = bounds_slot;

    div()
        .id(id)
        .relative()
        .w_full()
        .h(px(24.0))
        .flex()
        .flex_row()
        .items_center()
        .cursor_pointer()
        .on_mouse_down(MouseButton::Left, move |ev: &MouseDownEvent, window, cx| {
            let b = slot_for_down.get();
            let width = f32::from(b.size.width);
            if width > 1.0 {
                let ratio = (f32::from(ev.position.x - b.origin.x) / width).clamp(0.0, 1.0);
                on_start_drag(&ratio, window, cx);
            }
        })
        // Invisible canvas solely to capture exact screen bounds each frame for smooth dragging
        .child(
            div().absolute().inset_0().child(
                canvas(
                    move |bounds, _window, _cx| {
                        slot_for_canvas.set(bounds);
                    },
                    |_, _, _, _| {},
                )
                .size_full(),
            ),
        )
        // Base rail
        .child(
            div()
                .relative()
                .w_full()
                .h(px(5.0))
                .rounded(px(3.0))
                .bg(colors::bg_control_hover())
                // Filled track
                .child(
                    div()
                        .h_full()
                        .w(relative(pct))
                        .rounded(px(3.0))
                        .bg(linear_gradient(
                            90.0,
                            linear_color_stop(colors::accent(), 0.0),
                            linear_color_stop(colors::accent_bright(), 1.0),
                        )),
                )
                // Draggable thumb
                .child(
                    div()
                        .absolute()
                        .top(px(-6.0))
                        .left(relative(pct))
                        .ml(px(-8.5))
                        .size(px(17.0))
                        .rounded(px(9.0))
                        .bg(rgb(0xffffff))
                        .border_2()
                        .border_color(if dragging {
                            colors::accent_bright()
                        } else {
                            colors::accent()
                        })
                        .shadow(shadows::thumb()),
                ),
        )
}

pub fn checkbox(id: impl Into<ElementId>, checked: bool) -> Stateful<Div> {
    div()
        .id(id)
        .size(metrics::CHECKBOX_SIZE)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(5.0))
        .border_1()
        .border_color(if checked {
            colors::accent()
        } else {
            colors::border_strong()
        })
        .bg(if checked {
            colors::accent()
        } else {
            colors::bg_input()
        })
        .cursor_pointer()
        .hover(|s| {
            s.border_color(if checked {
                colors::accent_bright()
            } else {
                colors::text_secondary()
            })
        })
        .children(checked.then(|| icons::icon(icons::CHECK, px(11.0), rgb(0xffffff))))
}

/// Crisp 34x34 rounded icon tile differentiating file categories at a glance.
pub fn category_tile(format: FileFormat) -> Div {
    let (bg, border, fg, ico) = match format.category() {
        FormatCategory::Image => (
            colors::cat_image_bg(),
            colors::cat_image_border(),
            colors::cat_image_fg(),
            icons::IMAGE,
        ),
        FormatCategory::Document => (
            colors::cat_doc_bg(),
            colors::cat_doc_border(),
            colors::cat_doc_fg(),
            icons::FILES,
        ),
        FormatCategory::Archive => (
            colors::cat_archive_bg(),
            colors::cat_archive_border(),
            colors::cat_archive_fg(),
            icons::ARCHIVE,
        ),
        FormatCategory::Audio => (
            colors::cat_media_bg(),
            colors::cat_media_border(),
            colors::cat_media_fg(),
            icons::MUSIC,
        ),
        FormatCategory::Video => (
            colors::cat_media_bg(),
            colors::cat_media_border(),
            colors::cat_media_fg(),
            icons::VIDEO,
        ),
        FormatCategory::Data => (
            colors::cat_data_bg(),
            colors::cat_data_border(),
            colors::cat_data_fg(),
            icons::DATABASE,
        ),
        FormatCategory::Unknown => (
            colors::bg_control(),
            colors::border_default(),
            colors::text_muted(),
            icons::FILES,
        ),
    };

    div()
        .size(px(34.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(metrics::RADIUS_MD)
        .bg(bg)
        .border_1()
        .border_color(border)
        .child(icons::icon(ico, metrics::ICON_MD, fg))
}

pub fn format_chip(format: FileFormat) -> Div {
    let (bg, border, fg) = match format.category() {
        FormatCategory::Image => (
            colors::cat_image_bg(),
            colors::cat_image_border(),
            colors::cat_image_fg(),
        ),
        FormatCategory::Document => (
            colors::cat_doc_bg(),
            colors::cat_doc_border(),
            colors::cat_doc_fg(),
        ),
        FormatCategory::Archive => (
            colors::cat_archive_bg(),
            colors::cat_archive_border(),
            colors::cat_archive_fg(),
        ),
        FormatCategory::Audio | FormatCategory::Video => (
            colors::cat_media_bg(),
            colors::cat_media_border(),
            colors::cat_media_fg(),
        ),
        FormatCategory::Data => (
            colors::cat_data_bg(),
            colors::cat_data_border(),
            colors::cat_data_fg(),
        ),
        FormatCategory::Unknown => (
            colors::bg_control(),
            colors::border_subtle(),
            colors::text_muted(),
        ),
    };

    div()
        .px_2()
        .py(px(2.0))
        .rounded(metrics::RADIUS_SM)
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .whitespace_nowrap()
        .child(format.display_name())
}

/// Accessible status pill — always pairs an icon glyph with a readable text label.
pub fn status_badge(status: JobStatus) -> Div {
    let (bg, border, fg, ico) = match status {
        JobStatus::Succeeded => (
            colors::success_soft(),
            colors::success_border(),
            colors::success_text(),
            icons::CHECK_CIRCLE,
        ),
        JobStatus::Failed => (
            colors::danger_soft(),
            colors::danger_border(),
            colors::danger_text(),
            icons::ALERT_CIRCLE,
        ),
        JobStatus::Running => (
            colors::info_soft(),
            colors::info_border(),
            colors::info_text(),
            icons::LOADER,
        ),
        JobStatus::Queued => (
            colors::bg_control(),
            colors::border_subtle(),
            colors::text_secondary(),
            icons::CLOCK,
        ),
        JobStatus::Skipped | JobStatus::Cancelled => (
            colors::warning_soft(),
            colors::warning_border(),
            colors::warning_text(),
            icons::WARNING,
        ),
        JobStatus::Ready => (
            colors::bg_control(),
            colors::border_subtle(),
            colors::text_secondary(),
            icons::INFO,
        ),
    };

    div()
        .px_2()
        .py(px(2.5))
        .flex()
        .flex_row()
        .items_center()
        .gap_1()
        .rounded(px(999.0))
        .bg(bg)
        .border_1()
        .border_color(border)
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
        .w(px(38.0))
        .h(px(22.0))
        .p(px(2.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_start()
        .when(on, |d| d.justify_end())
        .rounded(px(11.0))
        .bg(if on {
            colors::accent()
        } else {
            colors::bg_control_hover()
        })
        .border_1()
        .border_color(if on {
            colors::accent_bright()
        } else {
            colors::border_strong()
        })
        .cursor_pointer()
        .child(
            div()
                .size(px(16.0))
                .rounded(px(8.0))
                .bg(rgb(0xffffff))
                .shadow(shadows::thumb()),
        )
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
            colors::accent_soft()
        } else {
            rgba(0x00000000)
        })
        .border_1()
        .border_color(if active {
            colors::accent_border()
        } else {
            rgba(0x00000000)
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
                        colors::accent_text()
                    } else {
                        colors::text_secondary()
                    },
                ))
                .child(
                    div()
                        .text_xs()
                        .font_weight(if active {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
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
                .rounded(px(999.0))
                .bg(if active {
                    rgba(0x4f7cff33)
                } else {
                    colors::bg_control()
                })
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(if active {
                    colors::accent_text()
                } else {
                    colors::text_muted()
                })
                .child(b)
        }))
}

pub fn kbd_chip(label: &'static str) -> Div {
    div()
        .px_1p5()
        .py(px(1.0))
        .rounded(px(4.0))
        .bg(colors::bg_control())
        .border_1()
        .border_color(colors::border_default())
        .text_xs()
        .text_color(colors::text_secondary())
        .child(label)
}

pub fn toast_banner(toast: &Toast) -> Div {
    let (bg, border, fg, ico) = match toast.kind {
        ToastKind::Success => (
            colors::success_soft(),
            colors::success_border(),
            colors::success_text(),
            icons::CHECK_CIRCLE,
        ),
        ToastKind::Warning => (
            colors::warning_soft(),
            colors::warning_border(),
            colors::warning_text(),
            icons::WARNING,
        ),
        ToastKind::Error => (
            colors::danger_soft(),
            colors::danger_border(),
            colors::danger_text(),
            icons::ALERT_CIRCLE,
        ),
        ToastKind::Info => (
            colors::info_soft(),
            colors::info_border(),
            colors::info_text(),
            icons::INFO,
        ),
    };

    div()
        .px_3p5()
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
        .shadow(shadows::card())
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
