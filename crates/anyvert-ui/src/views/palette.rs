//! Floating Ctrl+K Quick-Action Command Palette overlay.

use crate::AnyvertApp;
use crate::components::kbd_chip;
use crate::icons;
use crate::theme::{self, colors, metrics, shadows};
use crate::ui_state::filter_palette_commands;
use gpui::{
    Context, FontWeight, IntoElement, SharedString, div, linear_color_stop, linear_gradient,
    prelude::*, px, rgba,
};

pub fn render_command_palette(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    let all_cmds = app.palette_commands();
    let filtered = filter_palette_commands(&all_cmds, &app.palette_query);
    let selected_idx = app
        .palette_selected_idx
        .min(filtered.len().saturating_sub(1));
    let is_glass = theme::is_glass();

    let mut dialog = div()
        .id("palette-card")
        .w_full()
        .max_w(px(560.0))
        .mx_4()
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(metrics::radius_xl())
        .border_1()
        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        });

    if is_glass {
        let g = theme::glass();
        dialog = dialog
            .bg(linear_gradient(
                165.0,
                linear_color_stop(g.floating_top, 0.0),
                linear_color_stop(g.floating_bottom, 1.0),
            ))
            .border_color(g.floating_border)
            .shadow(g.floating_shadows());
    } else {
        dialog = dialog
            .bg(colors::bg_elevated())
            .border_color(colors::border_popover())
            .shadow(shadows::popover());
    }

    div()
        .id("palette-backdrop")
        .absolute()
        .inset_0()
        .bg(rgba(0x00000058))
        .occlude()
        .flex()
        .flex_col()
        .items_center()
        .pt(px(86.0))
        .on_scroll(|_, _, cx| {
            cx.stop_propagation();
        })
        .on_click(cx.listener(|this, _, _, cx| {
            this.palette_open = false;
            cx.notify();
        }))
        .child(
            dialog
                // Search header
                .child(
                    div()
                        .px_4()
                        .py_3()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2p5()
                        .border_b_1()
                        .border_color(colors::border_subtle())
                        .child(icons::icon(
                            icons::SEARCH,
                            metrics::ICON_MD,
                            colors::accent_text(),
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_row()
                                .items_center()
                                .overflow_hidden()
                                .children(app.palette_query.is_empty().then(|| {
                                    div()
                                        .w(px(1.5))
                                        .h(px(15.0))
                                        .mr(px(2.0))
                                        .flex_none()
                                        .bg(colors::accent())
                                }))
                                .child(
                                    div()
                                        .text_sm()
                                        .text_color(if app.palette_query.is_empty() {
                                            colors::text_muted()
                                        } else {
                                            colors::text_primary()
                                        })
                                        .truncate()
                                        .child(if app.palette_query.is_empty() {
                                            "Type a command, page, theme, or tool…".to_string()
                                        } else {
                                            app.palette_query.clone()
                                        }),
                                )
                                .children((!app.palette_query.is_empty()).then(|| {
                                    div()
                                        .w(px(1.5))
                                        .h(px(15.0))
                                        .ml(px(1.0))
                                        .flex_none()
                                        .bg(colors::accent())
                                })),
                        )
                        .child(
                            div()
                                .id("palette-esc-btn")
                                .cursor_pointer()
                                .child(kbd_chip("Esc"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.palette_open = false;
                                    cx.notify();
                                })),
                        ),
                )
                // Results list
                .child(
                    div()
                        .id("palette-list")
                        .max_h(px(340.0))
                        .overflow_y_scroll()
                        .p_2()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(if filtered.is_empty() {
                            div()
                                .px_3()
                                .py_6()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_xs()
                                .text_color(colors::text_muted())
                                .child("No matching commands.")
                                .into_any_element()
                        } else {
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .children(filtered.into_iter().enumerate().map(|(i, cmd)| {
                                    let active = i == selected_idx;
                                    let cid = cmd.id.clone();
                                    div()
                                        .id(SharedString::from(format!("pal-{i}")))
                                        .px_3()
                                        .py_2()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .gap_3()
                                        .rounded(metrics::radius_md())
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
                                        .hover(|s| s.bg(colors::bg_control_hover()))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.execute_palette_command(&cid, window, cx);
                                        }))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .px_1p5()
                                                        .py(px(1.0))
                                                        .rounded(metrics::radius_xs())
                                                        .bg(colors::bg_control())
                                                        .text_size(px(10.5))
                                                        .text_color(colors::text_muted())
                                                        .child(cmd.group),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(if active {
                                                            FontWeight::SEMIBOLD
                                                        } else {
                                                            FontWeight::MEDIUM
                                                        })
                                                        .text_color(if active {
                                                            colors::accent_text()
                                                        } else {
                                                            colors::text_primary()
                                                        })
                                                        .child(cmd.title),
                                                ),
                                        )
                                        .children(cmd.shortcut.map(kbd_chip))
                                }))
                                .into_any_element()
                        }),
                ),
        )
}
