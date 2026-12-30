//! Reusable multi-theme UI primitives driven purely by semantic design tokens.
//! Zero hardcoded theme colors. Each of the 5 design languages renders genuinely distinct
//! geometry, surface treatments, navigation indicators, switches, sliders, and typographic rhythm.

use crate::icons;
use crate::theme::{
    self, ButtonStyle, CardStyle, NavStyle, SliderStyle, ToggleStyle, colors, metrics, shadows,
};
use anyvert_app::ThemePreset;
use anyvert_core::{FileFormat, FormatCategory, JobStatus};
use gpui::{
    Bounds, BoxShadow, Div, ElementId, FontWeight, MouseButton, MouseDownEvent, Pixels,
    SharedString, Stateful, anchored, canvas, deferred, div, linear_color_stop, linear_gradient,
    point, prelude::*, px, relative, rgba,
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

/// Editorial / design-language-aware page title.
pub fn page_title(title: impl Into<SharedString>) -> Div {
    let t = theme::typography();
    div()
        .font_family(t.display_family)
        .text_size(px(t.title_size))
        .font_weight(if t.display_family == "Georgia" {
            FontWeight::NORMAL
        } else {
            FontWeight::SEMIBOLD
        })
        .text_color(colors::text_primary())
        .child(title.into())
}

/// Section heading respecting each design language's typographic voice.
pub fn section_label(label: &'static str) -> Div {
    let t = theme::typography();
    let display = if t.section_tracking_wide {
        label.to_uppercase()
    } else {
        label.to_string()
    };
    div()
        .flex_none()
        .text_size(px(t.caption_size))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(colors::text_muted())
        .child(display)
}

/// Environmental studio backdrop for the Apple Liquid Glass design language.
/// Uses a restrained diagonal gradient plus three GPU-native analytical SDF Gaussian light pools
/// (zero image assets, zero banding, single draw call per pool) so translucent glass surfaces
/// have gentle, believable tonal variation to float over.
pub fn glass_ambient_backdrop() -> Div {
    let g = theme::glass();
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(linear_gradient(
            145.0,
            linear_color_stop(g.bg_base_top, 0.0),
            linear_color_stop(g.bg_base_bottom, 1.0),
        ))
        // Soft top-left steel-blue / sky ambient light pool
        .child(
            div()
                .absolute()
                .top(px(-140.0))
                .left(px(-110.0))
                .w(px(620.0))
                .h(px(500.0))
                .rounded(px(300.0))
                .shadow(vec![BoxShadow {
                    color: g.ambient_light_a,
                    offset: point(px(0.0), px(0.0)),
                    blur_radius: px(220.0),
                    spread_radius: px(30.0),
                    inset: false,
                }]),
        )
        // Quiet right-side twilight-indigo / lavender ambient light pool
        .child(
            div()
                .absolute()
                .top(px(60.0))
                .right(px(-150.0))
                .w(px(560.0))
                .h(px(520.0))
                .rounded(px(280.0))
                .shadow(vec![BoxShadow {
                    color: g.ambient_light_b,
                    offset: point(px(0.0), px(0.0)),
                    blur_radius: px(240.0),
                    spread_radius: px(20.0),
                    inset: false,
                }]),
        )
        // Delicate lower-center arctic / pearl illumination lifting the floating dock
        .child(
            div()
                .absolute()
                .bottom(px(-180.0))
                .left(px(260.0))
                .w(px(640.0))
                .h(px(360.0))
                .rounded(px(240.0))
                .shadow(vec![BoxShadow {
                    color: g.ambient_light_c,
                    offset: point(px(0.0), px(0.0)),
                    blur_radius: px(200.0),
                    spread_radius: px(10.0),
                    inset: false,
                }]),
        )
}

/// Theme-aware card container:
/// - `Layered` (Win11 Fluent): rounded 8px layered surface, hairline border, soft shadow.
/// - `Hairline` (Obsidian): slate surface, crisp 1px border, minimal shadow.
/// - `Tonal` (Material 3): borderless tonal surface ramp, large radius.
/// - `Glass` (Apple Liquid Glass): Tier-3 primary glass with directional sheen, specular inset rim & soft elevation.
/// - `OpenRule` (Minimalist): flat paper surface, hairline divider border, zero shadow.
pub fn surface_card() -> Div {
    let base = div()
        .min_w_0()
        .flex()
        .flex_col()
        .flex_none()
        .rounded(metrics::radius_lg());
    match theme::card_style() {
        CardStyle::Layered => base
            .bg(colors::bg_surface())
            .border_1()
            .border_color(colors::border_subtle())
            .shadow(shadows::card()),
        CardStyle::Hairline => base
            .bg(colors::bg_surface())
            .border_1()
            .border_color(colors::border_subtle()),
        CardStyle::Tonal => base.bg(colors::bg_surface()).shadow(shadows::card()),
        CardStyle::Glass => {
            let g = theme::glass();
            base.bg(linear_gradient(
                165.0,
                linear_color_stop(g.primary_top, 0.0),
                linear_color_stop(g.primary_bottom, 1.0),
            ))
            .border_1()
            .border_color(g.primary_border)
            .shadow(g.primary_shadows())
        }
        CardStyle::OpenRule => base
            .bg(colors::bg_surface())
            .border_1()
            .border_color(colors::border_subtle()),
    }
}

/// Primary CTA button styled uniquely for each design language.
pub fn primary_btn(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_data: Option<&'static [u8]>,
) -> Stateful<Div> {
    let on_fg = colors::on_accent();
    let mut el = div()
        .id(id)
        .h(metrics::btn_height_md())
        .px(match theme::button_style() {
            ButtonStyle::PillTonal => px(18.0),
            ButtonStyle::InkFlat => px(16.0),
            _ => px(14.0),
        })
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded(metrics::radius_btn())
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(on_fg)
        .cursor_pointer()
        .whitespace_nowrap();

    el = match theme::button_style() {
        ButtonStyle::FluentBevel => el
            .bg(colors::accent())
            .border_1()
            .border_color(colors::border_subtle())
            .hover(|s| s.bg(colors::accent_hover()))
            .active(|s| s.bg(colors::accent_active())),
        ButtonStyle::CrispFlat => el
            .bg(colors::accent())
            .border_1()
            .border_color(colors::border_specular())
            .shadow(shadows::accent_glow())
            .hover(|s| s.bg(colors::accent_hover()))
            .active(|s| s.bg(colors::accent_active())),
        ButtonStyle::PillTonal => el
            .bg(colors::accent())
            .hover(|s| s.bg(colors::accent_hover()))
            .active(|s| s.bg(colors::accent_active())),
        ButtonStyle::GlassTint => {
            let g = theme::glass();
            el.bg(linear_gradient(
                180.0,
                linear_color_stop(g.accent_btn_top, 0.0),
                linear_color_stop(g.accent_btn_bottom, 1.0),
            ))
            .shadow(g.accent_btn_shadows())
            .hover(move |s| {
                s.bg(linear_gradient(
                    180.0,
                    linear_color_stop(g.accent_btn_hover_top, 0.0),
                    linear_color_stop(g.accent_btn_hover_bottom, 1.0),
                ))
            })
            .active(|s| s.bg(colors::accent_active()))
        }
        ButtonStyle::InkFlat => el
            .bg(colors::accent())
            .hover(|s| s.bg(colors::accent_hover()))
            .active(|s| s.bg(colors::accent_active())),
    };

    if let Some(svg_data) = icon_data {
        el = el.child(icons::icon(svg_data, metrics::ICON_SM, on_fg));
    }
    el.child(label.into())
}

pub fn secondary_btn(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_data: Option<&'static [u8]>,
) -> Stateful<Div> {
    let style = theme::button_style();
    let mut el = div()
        .id(id)
        .h(metrics::btn_height_sm())
        .px(match style {
            ButtonStyle::PillTonal | ButtonStyle::GlassTint => px(14.0),
            _ => px(11.0),
        })
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded(metrics::radius_btn())
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(colors::text_primary())
        .cursor_pointer()
        .whitespace_nowrap();

    if style == ButtonStyle::GlassTint {
        let g = theme::glass();
        el = el
            .bg(linear_gradient(
                180.0,
                linear_color_stop(g.interactive_top, 0.0),
                linear_color_stop(g.interactive_bottom, 1.0),
            ))
            .border_1()
            .border_color(g.interactive_border)
            .shadow(g.interactive_shadows())
            .hover(move |s| {
                s.bg(linear_gradient(
                    180.0,
                    linear_color_stop(g.interactive_hover_top, 0.0),
                    linear_color_stop(g.interactive_hover_bottom, 1.0),
                ))
                .border_color(colors::border_strong())
            })
            .active(|s| s.bg(colors::bg_surface_active()));
    } else {
        el = el
            .bg(match style {
                ButtonStyle::InkFlat => rgba(0x00000000),
                _ => colors::bg_control(),
            })
            .border_color(colors::border_default())
            .when(style != ButtonStyle::PillTonal, |d| d.border_1())
            .hover(|s| {
                s.bg(colors::bg_control_hover())
                    .border_color(colors::border_strong())
            })
            .active(|s| s.bg(colors::bg_surface_active()));
    }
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
        .h(metrics::btn_height_sm())
        .px_2p5()
        .flex()
        .flex_row()
        .items_center()
        .gap_1p5()
        .rounded(metrics::radius_btn())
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
    let is_glass = theme::is_glass();
    div()
        .id(id)
        .size(px(28.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(if is_glass {
            metrics::radius_pill()
        } else {
            metrics::radius_sm()
        })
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
    let on_fg = colors::on_danger();
    let style = theme::button_style();
    let mut el = div()
        .id(id)
        .h(metrics::btn_height_md())
        .px(match style {
            ButtonStyle::PillTonal => px(16.0),
            _ => px(14.0),
        })
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap_1p5()
        .rounded(metrics::radius_btn())
        .bg(colors::danger())
        .when(
            style != ButtonStyle::PillTonal && style != ButtonStyle::InkFlat,
            |d| d.border_1().border_color(colors::border_subtle()),
        )
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(on_fg)
        .cursor_pointer()
        .whitespace_nowrap()
        .hover(|s| s.bg(colors::danger_hover()))
        .active(|s| s.bg(colors::danger_active()));
    if let Some(svg_data) = icon_data {
        el = el.child(icons::icon(svg_data, metrics::ICON_SM, on_fg));
    }
    el.child(label.into())
}

/// Selectable chip / segmented option button for per-file controls and polarity switches.
pub fn chip_option(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
) -> Stateful<Div> {
    let style = theme::button_style();
    div()
        .id(id)
        .h(px(28.0))
        .px_2p5()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .rounded(match style {
            ButtonStyle::PillTonal => metrics::radius_pill(),
            _ => metrics::radius_sm(),
        })
        .when(style != ButtonStyle::PillTonal, |d| d.border_1())
        .cursor_pointer()
        .text_xs()
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .whitespace_nowrap()
        .bg(if active {
            match style {
                ButtonStyle::InkFlat => colors::accent(),
                ButtonStyle::PillTonal => colors::nav_active_bg(),
                _ => colors::accent_soft(),
            }
        } else {
            match style {
                ButtonStyle::InkFlat => rgba(0x00000000),
                _ => colors::bg_input(),
            }
        })
        .border_color(if active {
            colors::accent_border()
        } else {
            colors::border_subtle()
        })
        .text_color(if active {
            match style {
                ButtonStyle::InkFlat => colors::on_accent(),
                ButtonStyle::PillTonal => colors::nav_active_fg(),
                _ => colors::accent_text(),
            }
        } else {
            colors::text_secondary()
        })
        .hover(|s| {
            if active {
                s
            } else {
                s.bg(colors::bg_control_hover())
                    .text_color(colors::text_primary())
            }
        })
        .child(label.into())
}

/// Segmented control container (e.g., Light / Dark / System polarity switcher).
pub fn segmented_group(children: Vec<impl IntoElement>) -> Div {
    let style = theme::button_style();
    div()
        .p(px(3.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .rounded(match style {
            ButtonStyle::PillTonal | ButtonStyle::GlassTint => metrics::radius_pill(),
            _ => metrics::radius_md(),
        })
        .bg(colors::bg_input())
        .when(style != ButtonStyle::PillTonal, |d| {
            d.border_1().border_color(colors::border_subtle())
        })
        .children(children)
}

/// Single option inside a `segmented_group`.
pub fn segmented_item(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
) -> Stateful<Div> {
    let style = theme::button_style();
    let mut el = div()
        .id(id)
        .h(px(28.0))
        .px_3()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .rounded(match style {
            ButtonStyle::PillTonal | ButtonStyle::GlassTint => metrics::radius_pill(),
            _ => metrics::radius_sm(),
        })
        .cursor_pointer()
        .text_xs()
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::MEDIUM
        })
        .whitespace_nowrap()
        .text_color(if active {
            match style {
                ButtonStyle::InkFlat => colors::on_accent(),
                ButtonStyle::PillTonal => colors::nav_active_fg(),
                _ => colors::text_primary(),
            }
        } else {
            colors::text_secondary()
        })
        .hover(|s| {
            if active {
                s
            } else {
                s.text_color(colors::text_primary())
                    .bg(colors::bg_surface_hover())
            }
        });

    if active && style == ButtonStyle::GlassTint {
        let g = theme::glass();
        el = el
            .bg(linear_gradient(
                180.0,
                linear_color_stop(g.nav_pill_top, 0.0),
                linear_color_stop(g.nav_pill_bottom, 1.0),
            ))
            .border_1()
            .border_color(g.nav_pill_border)
            .shadow(g.nav_pill_shadows());
    } else {
        el = el
            .bg(if active {
                match style {
                    ButtonStyle::InkFlat => colors::accent(),
                    ButtonStyle::PillTonal => colors::nav_active_bg(),
                    _ => colors::bg_surface(),
                }
            } else {
                rgba(0x00000000)
            })
            .when(
                active && style != ButtonStyle::PillTonal && style != ButtonStyle::InkFlat,
                |d| {
                    d.border_1()
                        .border_color(colors::border_default())
                        .shadow(shadows::card())
                },
            );
    }

    el.child(label.into())
}

/// Dropdown select trigger box with focus ring when open.
pub fn select_trigger(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    muted: bool,
    open: bool,
) -> Stateful<Div> {
    let style = theme::button_style();
    let is_glass = theme::is_glass();
    let mut el = div()
        .id(id)
        .h(metrics::control_height())
        .px_2p5()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .rounded(match style {
            ButtonStyle::PillTonal => metrics::radius_sm(),
            ButtonStyle::GlassTint => metrics::radius_md(),
            _ => metrics::radius_md(),
        })
        .border_1()
        .border_color(if open {
            colors::focus_ring()
        } else if is_glass {
            theme::glass().interactive_border
        } else {
            colors::border_default()
        })
        .cursor_pointer()
        .hover(|s| {
            s.border_color(if open {
                colors::focus_ring()
            } else {
                colors::border_strong()
            })
            .bg(if open {
                colors::bg_surface_active()
            } else {
                colors::bg_control()
            })
        });

    if is_glass && !open {
        let g = theme::glass();
        el = el
            .bg(linear_gradient(
                180.0,
                linear_color_stop(g.interactive_top, 0.0),
                linear_color_stop(g.interactive_bottom, 1.0),
            ))
            .shadow(g.interactive_shadows());
    } else {
        el = el.bg(if open {
            colors::bg_surface_active()
        } else {
            colors::bg_input()
        });
    }

    el.child(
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
        .rounded(metrics::radius_sm())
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
    let is_glass = theme::is_glass();
    let mut card = div()
        .mt_1()
        .w(width)
        .p_1p5()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .rounded(metrics::radius_lg())
        .border_1();

    if is_glass {
        let g = theme::glass();
        card = card
            .bg(linear_gradient(
                165.0,
                linear_color_stop(g.floating_top, 0.0),
                linear_color_stop(g.floating_bottom, 1.0),
            ))
            .border_color(g.floating_border)
            .shadow(g.floating_shadows());
    } else {
        card = card
            .bg(colors::bg_elevated())
            .border_color(colors::border_popover())
            .shadow(shadows::popover());
    }

    deferred(
        anchored()
            .snap_to_window_with_margin(px(10.0))
            .child(card.child(child)),
    )
    .with_priority(10)
}

/// Continuous interactive slider styled distinctly per design language.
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
    let s_style = theme::slider_style();

    let (rail_h, thumb_size, thumb_radius, rail_radius) = match s_style {
        SliderStyle::Fluent => (px(4.0), px(18.0), px(9.0), px(2.0)),
        SliderStyle::Compact => (px(4.0), px(14.0), px(7.0), px(2.0)),
        SliderStyle::Material3 => (px(6.0), px(20.0), px(10.0), px(3.0)),
        SliderStyle::Apple => (px(4.0), px(18.0), px(9.0), px(2.0)),
        SliderStyle::Minimal => (px(2.0), px(12.0), px(2.0), px(0.0)),
    };
    let thumb_offset = (f32::from(rail_h) - f32::from(thumb_size)) * 0.5;
    let thumb_ml = -f32::from(thumb_size) * 0.5;

    div()
        .id(id)
        .relative()
        .w_full()
        .h(px(26.0))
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
        .child(
            div()
                .relative()
                .w_full()
                .h(rail_h)
                .rounded(rail_radius)
                .bg(colors::bg_control_hover())
                .child(
                    div()
                        .h_full()
                        .w(relative(pct))
                        .rounded(rail_radius)
                        .bg(colors::accent()),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(thumb_offset))
                        .left(relative(pct))
                        .ml(px(thumb_ml))
                        .size(thumb_size)
                        .rounded(thumb_radius)
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(match s_style {
                            SliderStyle::Fluent => colors::bg_elevated(),
                            SliderStyle::Material3 => colors::accent(),
                            SliderStyle::Minimal => colors::accent(),
                            _ => colors::knob_on(),
                        })
                        .border_1()
                        .border_color(if dragging {
                            colors::accent_bright()
                        } else if matches!(s_style, SliderStyle::Fluent) {
                            colors::border_strong()
                        } else {
                            colors::accent()
                        })
                        .shadow(shadows::thumb())
                        .when(matches!(s_style, SliderStyle::Fluent), |d| {
                            d.child(
                                div()
                                    .size(if dragging { px(10.0) } else { px(8.0) })
                                    .rounded(px(5.0))
                                    .bg(colors::accent()),
                            )
                        }),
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
        .rounded(metrics::radius_checkbox())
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
        .children(checked.then(|| icons::icon(icons::CHECK, px(11.0), colors::on_accent())))
}

/// Crisp 34x34 icon tile differentiating file categories at a glance.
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

    let c_style = theme::card_style();
    div()
        .size(px(34.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(metrics::radius_md())
        .bg(bg)
        .when(c_style != CardStyle::Tonal, |d| {
            d.border_1().border_color(border)
        })
        .when(c_style == CardStyle::Glass, |d| {
            d.shadow(theme::glass().interactive_shadows())
        })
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

    let c_style = theme::card_style();
    div()
        .font_family(theme::typography().mono_family)
        .px_2()
        .py(px(2.5))
        .rounded(metrics::radius_xs())
        .bg(bg)
        .when(c_style != CardStyle::Tonal, |d| {
            d.border_1().border_color(border)
        })
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .whitespace_nowrap()
        .child(format.display_name())
}

/// Accessible queue-row status pill — distinguishes `Ready` vs `Needs format` when no
/// output target is selected, and pairs every status with an icon glyph and text label.
pub fn row_status_badge(status: JobStatus, has_target: bool) -> Div {
    if status == JobStatus::Ready && !has_target {
        let c_style = theme::card_style();
        return div()
            .px_2()
            .py(px(2.5))
            .flex()
            .flex_row()
            .items_center()
            .gap_1()
            .rounded(metrics::radius_pill())
            .bg(colors::warning_soft())
            .when(c_style != CardStyle::Tonal, |d| {
                d.border_1().border_color(colors::warning_border())
            })
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(colors::warning_text())
            .whitespace_nowrap()
            .child(icons::icon(
                icons::INFO,
                metrics::ICON_XS,
                colors::warning_text(),
            ))
            .child("Needs format");
    }
    status_badge(status)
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

    let c_style = theme::card_style();
    div()
        .px_2()
        .py(px(2.5))
        .flex()
        .flex_row()
        .items_center()
        .gap_1()
        .rounded(metrics::radius_pill())
        .bg(bg)
        .when(c_style != CardStyle::Tonal, |d| {
            d.border_1().border_color(border)
        })
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(fg)
        .whitespace_nowrap()
        .child(icons::icon(ico, metrics::ICON_XS, fg))
        .child(status.label())
}

/// Toggle switch with genuinely distinct geometry per design language.
pub fn toggle_switch(id: impl Into<ElementId>, on: bool) -> Stateful<Div> {
    match theme::toggle_style() {
        ToggleStyle::Fluent => div()
            .id(id)
            .w(px(40.0))
            .h(px(20.0))
            .px(px(3.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_start()
            .when(on, |d| d.justify_end())
            .rounded(px(10.0))
            .bg(if on {
                colors::accent()
            } else {
                rgba(0x00000000)
            })
            .border_1()
            .border_color(if on {
                colors::accent()
            } else {
                colors::border_strong()
            })
            .cursor_pointer()
            .child(
                div()
                    .size(if on { px(13.0) } else { px(12.0) })
                    .rounded(px(7.0))
                    .bg(if on {
                        colors::knob_on()
                    } else {
                        colors::knob_off()
                    }),
            ),
        ToggleStyle::Material3 => div()
            .id(id)
            .w(px(46.0))
            .h(px(26.0))
            .px(px(3.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_start()
            .when(on, |d| d.justify_end())
            .rounded(px(13.0))
            .bg(if on {
                colors::accent()
            } else {
                colors::bg_control_hover()
            })
            .border_2()
            .border_color(if on {
                colors::accent()
            } else {
                colors::border_strong()
            })
            .cursor_pointer()
            .child(
                div()
                    .size(if on { px(18.0) } else { px(12.0) })
                    .rounded(px(9.0))
                    .bg(if on {
                        colors::knob_on()
                    } else {
                        colors::knob_off()
                    }),
            ),
        ToggleStyle::Apple => {
            let track_off = if theme::active_is_dark() {
                colors::bg_control_hover()
            } else {
                rgba(0x0f172a2e)
            };
            div()
                .id(id)
                .w(px(42.0))
                .h(px(24.0))
                .p(px(2.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_start()
                .when(on, |d| d.justify_end())
                .rounded(px(12.0))
                .bg(if on { colors::accent() } else { track_off })
                .when(!on, |d| d.border_1().border_color(colors::border_default()))
                .cursor_pointer()
                .child(
                    div()
                        .size(px(18.0))
                        .rounded(px(9.0))
                        .bg(colors::knob_on())
                        .shadow(shadows::thumb()),
                )
        }
        ToggleStyle::Architectural => div()
            .id(id)
            .w(px(36.0))
            .h(px(18.0))
            .p(px(2.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_start()
            .when(on, |d| d.justify_end())
            .rounded(px(2.0))
            .bg(if on {
                colors::accent()
            } else {
                rgba(0x00000000)
            })
            .border_1()
            .border_color(if on {
                colors::accent()
            } else {
                colors::border_strong()
            })
            .cursor_pointer()
            .child(div().size(px(12.0)).rounded(px(1.0)).bg(if on {
                colors::knob_on()
            } else {
                colors::knob_off()
            })),
        ToggleStyle::Compact => div()
            .id(id)
            .w(px(34.0))
            .h(px(18.0))
            .p(px(2.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_start()
            .when(on, |d| d.justify_end())
            .rounded(px(9.0))
            .bg(if on {
                colors::accent()
            } else {
                colors::bg_control_hover()
            })
            .border_1()
            .border_color(if on {
                colors::accent_bright()
            } else {
                colors::border_default()
            })
            .cursor_pointer()
            .child(
                div()
                    .size(px(12.0))
                    .rounded(px(6.0))
                    .bg(colors::knob_on())
                    .shadow(shadows::thumb()),
            ),
    }
}

/// Navigation item implementing 5 unmistakable design-language indicator patterns.
pub fn nav_item(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    ico: &'static [u8],
    active: bool,
    badge: Option<String>,
) -> Stateful<Div> {
    let style = theme::nav_style();
    let label_str = label.into();

    let icon_color = if active {
        match style {
            NavStyle::LeftBar => colors::accent_text(),
            NavStyle::PillIndicator => colors::nav_active_fg(),
            NavStyle::GlassCapsule => colors::nav_active_fg(),
            NavStyle::InkRule => colors::text_primary(),
            NavStyle::SubtleHighlight => colors::accent_text(),
        }
    } else {
        colors::text_secondary()
    };

    let text_color = if active {
        colors::nav_active_fg()
    } else {
        colors::text_secondary()
    };

    let mut row = div()
        .id(id)
        .relative()
        .h(metrics::nav_item_height())
        .px(match style {
            NavStyle::PillIndicator => px(14.0),
            NavStyle::InkRule => px(12.0),
            _ => px(10.0),
        })
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .cursor_pointer()
        .rounded(match style {
            NavStyle::PillIndicator => metrics::radius_pill(),
            NavStyle::InkRule => px(2.0),
            NavStyle::GlassCapsule => metrics::radius_pill(),
            NavStyle::LeftBar => metrics::radius_sm(),
            NavStyle::SubtleHighlight => metrics::radius_md(),
        })
        .bg(if active {
            colors::nav_active_bg()
        } else {
            rgba(0x00000000)
        })
        .hover(|s| {
            if active {
                s
            } else {
                s.bg(colors::bg_surface_hover())
            }
        });

    // Theme-specific active decoration
    match style {
        NavStyle::LeftBar => {
            row = row.when(active, |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(9.0))
                        .w(px(3.0))
                        .h(px(18.0))
                        .rounded(px(2.0))
                        .bg(colors::accent()),
                )
            });
        }
        NavStyle::InkRule => {
            row = row.when(active, |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(0.0))
                        .top(px(8.0))
                        .w(px(2.0))
                        .h(px(18.0))
                        .bg(colors::text_primary()),
                )
            });
        }
        NavStyle::GlassCapsule => {
            row = row.when(active, |d| {
                let g = theme::glass();
                d.bg(linear_gradient(
                    180.0,
                    linear_color_stop(g.nav_pill_top, 0.0),
                    linear_color_stop(g.nav_pill_bottom, 1.0),
                ))
                .border_1()
                .border_color(g.nav_pill_border)
                .shadow(g.nav_pill_shadows())
            });
        }
        NavStyle::SubtleHighlight => {
            row = row.when(active, |d| {
                d.border_1().border_color(colors::border_default())
            });
        }
        NavStyle::PillIndicator => {}
    }

    row.child(
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap_2p5()
            .child(icons::icon(ico, metrics::ICON_MD, icon_color))
            .child(
                div()
                    .text_size(px(theme::typography().body_size))
                    .font_weight(if active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(text_color)
                    .child(label_str),
            ),
    )
    .children(badge.into_iter().map(|b| {
        div()
            .px_1p5()
            .py(px(1.0))
            .rounded(metrics::radius_pill())
            .bg(if active {
                colors::nav_badge_bg()
            } else {
                colors::bg_control()
            })
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(if active {
                colors::nav_badge_fg()
            } else {
                colors::text_muted()
            })
            .child(b)
    }))
}

/// Interactive miniature swatch card displaying a design language's real colors, radii,
/// navigation indicator, and button style in the currently active Light/Dark polarity.
pub fn theme_preview_card(
    id: impl Into<ElementId>,
    preset: ThemePreset,
    selected: bool,
    is_dark: bool,
) -> Stateful<Div> {
    let sp = theme::spec_for(preset);
    let pal = sp.palette(is_dark);
    let r = px(sp.shape.radius_lg.min(12.0));
    let btn_r = px(sp.shape.radius_btn.min(999.0));
    let nav_r = px(match sp.nav_style {
        NavStyle::PillIndicator => 999.0,
        NavStyle::InkRule => 1.0,
        _ => sp.shape.radius_sm.min(6.0),
    });

    div()
        .id(id)
        .flex_1()
        .min_w(px(150.0))
        .flex()
        .flex_col()
        .gap_2()
        .p_2()
        .rounded(metrics::radius_lg())
        .cursor_pointer()
        .bg(if selected {
            colors::accent_soft()
        } else {
            colors::bg_surface()
        })
        .border_2()
        .border_color(if selected {
            colors::accent()
        } else {
            colors::border_subtle()
        })
        .hover(|s| {
            if selected {
                s
            } else {
                s.border_color(colors::border_strong())
            }
        })
        // Mini app preview frame rendered strictly with *that* theme's real palette & geometry
        .child(
            div()
                .h(px(74.0))
                .w_full()
                .flex()
                .flex_row()
                .overflow_hidden()
                .rounded(r)
                .bg(pal.bg_canvas)
                .border_1()
                .border_color(pal.border_default)
                // Mini sidebar
                .child(
                    div()
                        .w(px(44.0))
                        .h_full()
                        .p_1p5()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .bg(pal.bg_sidebar)
                        .border_r_1()
                        .border_color(pal.border_subtle)
                        .child(
                            div()
                                .relative()
                                .h(px(12.0))
                                .w_full()
                                .rounded(nav_r)
                                .bg(pal.nav_active_bg)
                                .when(matches!(sp.nav_style, NavStyle::LeftBar), |d| {
                                    d.child(
                                        div()
                                            .absolute()
                                            .left(px(0.0))
                                            .top(px(2.0))
                                            .w(px(2.0))
                                            .h(px(8.0))
                                            .rounded(px(1.0))
                                            .bg(pal.accent),
                                    )
                                })
                                .when(matches!(sp.nav_style, NavStyle::InkRule), |d| {
                                    d.child(
                                        div()
                                            .absolute()
                                            .left(px(0.0))
                                            .top(px(2.0))
                                            .w(px(2.0))
                                            .h(px(8.0))
                                            .bg(pal.text_primary),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .h(px(8.0))
                                .w(px(24.0))
                                .rounded(nav_r)
                                .bg(pal.border_default),
                        )
                        .child(
                            div()
                                .h(px(8.0))
                                .w(px(20.0))
                                .rounded(nav_r)
                                .bg(pal.border_subtle),
                        ),
                )
                // Mini main canvas
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .p_2()
                        .flex()
                        .flex_col()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .h(px(18.0))
                                        .w_full()
                                        .rounded(px(sp.shape.radius_md.min(8.0)))
                                        .bg(pal.bg_surface)
                                        .when(pal.has_card_border, |d| {
                                            d.border_1().border_color(pal.border_subtle)
                                        }),
                                )
                                .child(
                                    div()
                                        .h(px(14.0))
                                        .w_full()
                                        .rounded(px(sp.shape.radius_md.min(8.0)))
                                        .bg(pal.bg_surface)
                                        .when(pal.has_card_border, |d| {
                                            d.border_1().border_color(pal.border_subtle)
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .h(px(6.0))
                                        .w(px(34.0))
                                        .rounded(px(2.0))
                                        .bg(pal.text_muted),
                                )
                                .child(div().h(px(12.0)).w(px(32.0)).rounded(btn_r).bg(pal.accent)),
                        ),
                ),
        )
        // Label row
        .child(
            div()
                .px_1()
                .flex()
                .flex_col()
                .gap(px(1.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(if selected {
                                    colors::accent_text()
                                } else {
                                    colors::text_primary()
                                })
                                .child(preset.label()),
                        )
                        .children(selected.then(|| {
                            icons::icon(
                                icons::CHECK_CIRCLE,
                                metrics::ICON_XS,
                                colors::accent_text(),
                            )
                        })),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(colors::text_muted())
                        .truncate()
                        .child(preset.subtitle()),
                ),
        )
}

pub fn kbd_chip(label: &'static str) -> Div {
    div()
        .font_family(theme::typography().mono_family)
        .px_1p5()
        .py(px(1.5))
        .rounded(metrics::radius_xs())
        .bg(colors::bg_control())
        .border_1()
        .border_color(colors::border_default())
        .text_size(px(10.5))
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

    let c_style = theme::card_style();
    div()
        .px_3p5()
        .py_2()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_3()
        .rounded(metrics::radius_md())
        .bg(bg)
        .when(c_style != CardStyle::Tonal, |d| {
            d.border_1().border_color(border)
        })
        .shadow(if c_style == CardStyle::Glass {
            theme::glass().primary_shadows()
        } else {
            shadows::card()
        })
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap_2()
                .flex_1()
                .min_w_0()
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

/// Sleek linear progress rail using semantic tokens.
pub fn progress_rail(fraction: f32, active: bool) -> Div {
    let pct = fraction.clamp(0.0, 1.0);
    div()
        .w_full()
        .h(px(3.0))
        .bg(colors::bg_control())
        .children((active || pct > 0.0).then(|| {
            div().h_full().w(relative(pct)).bg(if active {
                colors::accent()
            } else {
                colors::success()
            })
        }))
}

/// Visualizes normalized `0.0..=1.0` audio peak samples as crisp theme-aware waveform bars.
pub fn waveform_strip(peaks: &[f32], height_px: f32) -> Div {
    div()
        .w_full()
        .h(px(height_px))
        .px_2()
        .py_1()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(2.0))
        .rounded(metrics::radius_md())
        .bg(colors::bg_input())
        .border_1()
        .border_color(colors::border_subtle())
        .children(peaks.iter().map(|&p| {
            let bar_h = (p.clamp(0.06, 1.0) * (height_px - 8.0)).max(3.0);
            div()
                .flex_1()
                .h(px(bar_h))
                .rounded(px(1.5))
                .bg(colors::accent())
        }))
}
