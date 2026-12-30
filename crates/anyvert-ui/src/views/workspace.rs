//! Modern Queue Workspace with rounded file cards, category icon tiles, floating anchored
//! per-row output dropdowns, right contextual Inspector Panel, and crisp drop-zone empty state.

use crate::AnyvertApp;
use crate::components::{
    category_tile, checkbox, dropdown_option, floating_menu, format_chip, ghost_btn, icon_btn,
    kbd_chip, page_title, primary_btn, row_status_badge, secondary_btn, select_trigger,
    surface_card,
};
use crate::icons;
use crate::theme::{self, CardStyle, colors, metrics, shadows};
use crate::views::inspector::render_inspector_panel;
use anyvert_core::{WarningSeverity, model::format_bytes};
use anyvert_win::reveal_in_explorer;
use gpui::{
    Context, FontWeight, IntoElement, SharedString, div, linear_color_stop, linear_gradient,
    prelude::*, px,
};

pub fn render_workspace_view(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    if app.entries.is_empty() {
        return render_empty_state(cx).into_any_element();
    }

    let selected_count = app.entries.iter().filter(|e| e.selected).count();
    let total_count = app.entries.len();
    let all_selected = total_count > 0 && selected_count == total_count;
    let total_bytes: u64 = app.entries.iter().map(|e| e.size_bytes).sum();

    div()
        .flex()
        .flex_row()
        .flex_1()
        .min_w_0()
        .overflow_hidden()
        // Center Queue Column
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .h_full()
                .overflow_hidden()
                // Clean focused header
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .px_6()
                        .pt_5()
                        .pb_3p5()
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
                                .min_w(px(200.0))
                                .overflow_hidden()
                                .gap_0p5()
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .child(page_title("Queue"))
                                        .child(
                                            div()
                                                .px_2()
                                                .py(px(1.5))
                                                .rounded(metrics::radius_pill())
                                                .bg(colors::bg_control())
                                                .when(theme::card_style() != CardStyle::Tonal, |d| {
                                                    d.border_1()
                                                        .border_color(colors::border_subtle())
                                                })
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(colors::text_secondary())
                                                .child(format!(
                                                    "{total_count} · {}",
                                                    format_bytes(total_bytes)
                                                )),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(colors::text_muted())
                                        .child(
                                            "Drop more files anywhere · click any format menu to customize",
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(
                                    secondary_btn(
                                        "ws-add-folder",
                                        "Folder",
                                        Some(icons::FOLDER),
                                    )
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.prompt_add_folder(cx);
                                    })),
                                )
                                .child(
                                    primary_btn("ws-add-files", "Add Files", Some(icons::PLUS))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.prompt_add_files(cx);
                                        })),
                                ),
                        ),
                )
                // Compact selection & utility sub-bar
                .child({
                    let is_glass = theme::is_glass();
                    let mut bar = div()
                        .mx_6()
                        .mb_2p5()
                        .px_3()
                        .py_1p5()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .rounded(if is_glass {
                            metrics::radius_lg()
                        } else {
                            metrics::radius_md()
                        });
                    if is_glass {
                        let g = theme::glass();
                        bar = bar
                            .bg(linear_gradient(
                                180.0,
                                linear_color_stop(g.primary_top, 0.0),
                                linear_color_stop(g.primary_bottom, 1.0),
                            ))
                            .border_1()
                            .border_color(g.primary_border)
                            .shadow(g.interactive_shadows());
                    } else {
                        bar = bar
                            .bg(colors::bg_surface())
                            .when(theme::card_style() != CardStyle::Tonal, |d| {
                                d.border_1().border_color(colors::border_subtle())
                            });
                    }
                    bar
                }
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2p5()
                                .child(checkbox("chk-all", all_selected).on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        let target = !all_selected;
                                        for e in &mut this.entries {
                                            e.selected = target;
                                        }
                                        cx.notify();
                                    },
                                )))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(colors::text_secondary())
                                        .child(format!(
                                            "{selected_count} of {total_count} selected"
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .child(
                                    ghost_btn("ws-dedup", "Duplicates", Some(icons::COPY))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.run_find_duplicates(cx);
                                            cx.notify();
                                        })),
                                )
                                .child(
                                    ghost_btn("ws-ren", "Rename", Some(icons::EDIT)).on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.run_sequential_rename(cx);
                                            cx.notify();
                                        }),
                                    ),
                                )
                                .children(app.last_rename.as_ref().map(|_| {
                                    ghost_btn("ws-undo-ren", "Undo", Some(icons::UNDO)).on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.undo_last_rename(cx);
                                            cx.notify();
                                        }),
                                    )
                                }))
                                .child(
                                    ghost_btn("ws-clear", "Clear", Some(icons::TRASH)).on_click(
                                        cx.listener(|this, _, _, cx| {
                                            if !this.is_running {
                                                this.clear_entries(cx);
                                                cx.notify();
                                            }
                                        }),
                                    ),
                                ),
                        ),
                )
                // Scrollable rounded queue cards
                .child(
                    div()
                        .id("ws-file-list")
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .px_6()
                        .pb_5()
                        .gap_2()
                        .children(app.entries.iter().map(|entry| {
                            let id = entry.id;
                            let selected = entry.selected;
                            let is_active = app.active_entry_id == Some(id);
                            let is_custom = app.has_custom_options(id);
                            let menu_open = app.open_format_menu_for == Some(id);
                            let compatible =
                                app.service.compatible_outputs(entry.detected_format);
                            let has_warn = entry
                                .warnings
                                .iter()
                                .any(|w| w.severity == WarningSeverity::Warning);
                            let mismatch = !entry.extension_matches;
                            let target_label = entry
                                .target_format
                                .map(|f| f.display_name())
                                .unwrap_or("Select…");
                            let size_text = match entry.output_size_bytes {
                                Some(out_sz) => format!(
                                    "{} → {}",
                                    format_bytes(entry.size_bytes),
                                    format_bytes(out_sz)
                                ),
                                None => format_bytes(entry.size_bytes),
                            };
                            let sub_msg = entry
                                .error_message
                                .clone()
                                .or_else(|| entry.warnings.first().map(|w| w.message.clone()));
                            let out_reveal = entry.output_path.clone();

                            let is_glass = theme::is_glass();
                            let mut card = div()
                                .id(SharedString::from(format!("row-card-{id}")))
                                .flex()
                                .flex_col()
                                .flex_none()
                                .p_3()
                                .gap_2()
                                .rounded(metrics::radius_lg())
                                .cursor_pointer();

                            if is_glass {
                                let g = theme::glass();
                                card = card
                                    .border_1()
                                    .border_color(if menu_open || is_active {
                                        g.primary_selected_border
                                    } else {
                                        g.primary_border
                                    })
                                    .bg(if menu_open || is_active {
                                        linear_gradient(
                                            165.0,
                                            linear_color_stop(g.primary_selected_top, 0.0),
                                            linear_color_stop(g.primary_selected_bottom, 1.0),
                                        )
                                    } else {
                                        linear_gradient(
                                            165.0,
                                            linear_color_stop(g.primary_top, 0.0),
                                            linear_color_stop(g.primary_bottom, 1.0),
                                        )
                                    })
                                    .shadow(g.primary_shadows())
                                    .hover(move |s| {
                                        if is_active {
                                            s
                                        } else {
                                            s.bg(linear_gradient(
                                                165.0,
                                                linear_color_stop(g.primary_hover_top, 0.0),
                                                linear_color_stop(g.primary_hover_bottom, 1.0),
                                            ))
                                            .border_color(colors::border_strong())
                                        }
                                    });
                            } else {
                                card = card
                                    .bg(if is_active {
                                        colors::bg_row_selected()
                                    } else {
                                        colors::bg_surface()
                                    })
                                    .when(
                                        theme::card_style() != CardStyle::Tonal
                                            || menu_open
                                            || is_active,
                                        |d| {
                                            d.border_1().border_color(if menu_open || is_active {
                                                colors::accent()
                                            } else {
                                                colors::border_subtle()
                                            })
                                        },
                                    )
                                    .hover(|s| {
                                        if is_active {
                                            s
                                        } else {
                                            s.bg(colors::bg_surface_hover())
                                                .border_color(colors::border_default())
                                        }
                                    });
                            }

                            card
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.focus_entry(id);
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_3()
                                        // Checkbox
                                        .child(
                                            checkbox(
                                                SharedString::from(format!("chk-{id}")),
                                                selected,
                                            )
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if let Some(e) =
                                                    this.entries.iter_mut().find(|e| e.id == id)
                                                {
                                                    e.selected = !e.selected;
                                                    cx.notify();
                                                }
                                            })),
                                        )
                                        // Category icon tile
                                        .child(category_tile(entry.detected_format))
                                        // Filename + metadata line
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .flex_1()
                                                .min_w_0()
                                                .overflow_hidden()
                                                .gap(px(2.0))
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
                                                                .child(entry.filename.clone()),
                                                        )
                                                        .children(is_custom.then(|| {
                                                            div()
                                                                .px_1p5()
                                                                .py(px(1.0))
                                                                .rounded(metrics::radius_pill())
                                                                .bg(colors::accent_soft())
                                                                .border_1()
                                                                .border_color(
                                                                    colors::accent_border(),
                                                                )
                                                                .text_xs()
                                                                .text_color(colors::accent_text())
                                                                .child("Custom")
                                                        }))
                                                        .children((has_warn || mismatch).then(
                                                            || {
                                                                icons::icon(
                                                                    icons::WARNING,
                                                                    metrics::ICON_XS,
                                                                    colors::warning_text(),
                                                                )
                                                            },
                                                        )),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(colors::text_muted())
                                                        .truncate()
                                                        .child(format!(
                                                            "{} · .{} · {}{}",
                                                            size_text,
                                                            entry.extension,
                                                            entry.modified_display,
                                                            if mismatch {
                                                                " · ext mismatch"
                                                            } else {
                                                                ""
                                                            }
                                                        )),
                                                ),
                                        )
                                        // Conversion pipeline chip: [SRC] -> [TARGET dropdown]
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap_1p5()
                                                .flex_none()
                                                .child(format_chip(entry.detected_format))
                                                .child(icons::icon(
                                                    icons::ARROW_RIGHT,
                                                    metrics::ICON_XS,
                                                    colors::text_muted(),
                                                ))
                                                .child(
                                                    div()
                                                        .relative()
                                                        .w(px(118.0))
                                                        .flex()
                                                        .flex_col()
                                                        .child(
                                                            select_trigger(
                                                                SharedString::from(format!(
                                                                    "row-fmt-{id}"
                                                                )),
                                                                target_label,
                                                                entry.target_format.is_none(),
                                                                menu_open,
                                                            )
                                                            .on_click(cx.listener(
                                                                move |this, _, _, cx| {
                                                                    let reopen =
                                                                        this.open_format_menu_for
                                                                            != Some(id);
                                                                    this.close_all_menus();
                                                                    this.focus_entry(id);
                                                                    if reopen {
                                                                        this.open_format_menu_for =
                                                                            Some(id);
                                                                    }
                                                                    cx.notify();
                                                                },
                                                            )),
                                                        )
                                                        .children(menu_open.then(|| {
                                                            floating_menu(
                                                                px(164.0),
                                                                div()
                                                                    .id(SharedString::from(
                                                                        format!("rfm-{id}"),
                                                                    ))
                                                                    .flex()
                                                                    .flex_col()
                                                                    .gap(px(2.0))
                                                                    .on_mouse_down_out(
                                                                        cx.listener(
                                                                            |this, _, _, cx| {
                                                                                this.open_format_menu_for =
                                                                                    None;
                                                                                cx.notify();
                                                                            },
                                                                        ),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .px_2()
                                                                            .py_1()
                                                                            .text_xs()
                                                                            .font_weight(
                                                                                FontWeight::MEDIUM,
                                                                            )
                                                                            .text_color(
                                                                                colors::text_muted(),
                                                                            )
                                                                            .child("Convert to"),
                                                                    )
                                                                    .child(if compatible.is_empty() {
                                                                        div()
                                                                            .px_2()
                                                                            .py_1p5()
                                                                            .text_xs()
                                                                            .text_color(
                                                                                colors::warning_text(),
                                                                            )
                                                                            .child("No engine available")
                                                                            .into_any_element()
                                                                    } else {
                                                                        div()
                                                                            .id(SharedString::from(
                                                                                format!(
                                                                                    "rfm-sc-{id}"
                                                                                ),
                                                                            ))
                                                                            .max_h(px(220.0))
                                                                            .overflow_y_scroll()
                                                                            .flex()
                                                                            .flex_col()
                                                                            .gap(px(2.0))
                                                                            .children(
                                                                                compatible
                                                                                    .into_iter()
                                                                                    .map(|fmt| {
                                                                                        let is_curr =
                                                                                            entry.target_format
                                                                                                == Some(fmt);
                                                                                        dropdown_option(
                                                                                            SharedString::from(
                                                                                                format!(
                                                                                                    "pick-{id}-{}",
                                                                                                    fmt.extension()
                                                                                                ),
                                                                                            ),
                                                                                            fmt.display_name(),
                                                                                            None,
                                                                                            is_curr,
                                                                                        )
                                                                                        .on_click(
                                                                                            cx.listener(
                                                                                                move |this, _, _, cx| {
                                                                                                    this.set_entry_format(
                                                                                                        id,
                                                                                                        fmt,
                                                                                                    );
                                                                                                    cx.notify();
                                                                                                },
                                                                                            ),
                                                                                        )
                                                                                    }),
                                                                            )
                                                                            .into_any_element()
                                                                    }),
                                                            )
                                                        })),
                                                ),
                                        )
                                        // Status pill
                                        .child(
                                            div()
                                                .w(px(110.0))
                                                .flex()
                                                .justify_end()
                                                .flex_none()
                                                .child(row_status_badge(
                                                    entry.status,
                                                    entry.target_format.is_some(),
                                                )),
                                        )
                                        // Row actions
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap_0p5()
                                                .flex_none()
                                                .children(out_reveal.into_iter().map(|p| {
                                                    icon_btn(
                                                        SharedString::from(format!("rev-{id}")),
                                                        icons::EXTERNAL,
                                                    )
                                                    .on_click(cx.listener(
                                                        move |_this, _, _, _cx| {
                                                            let _ = reveal_in_explorer(&p);
                                                        },
                                                    ))
                                                }))
                                                .child(
                                                    icon_btn(
                                                        SharedString::from(format!("rm-{id}")),
                                                        icons::X_CLOSE,
                                                    )
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.remove_entry(id);
                                                        cx.notify();
                                                    })),
                                                ),
                                        ),
                                )
                                // Warning / Error detail strip
                                .children(sub_msg.into_iter().map(|note| {
                                    let is_err = entry.error_message.is_some();
                                    let fg = if is_err {
                                        colors::danger_text()
                                    } else {
                                        colors::warning_text()
                                    };
                                    let ico = if is_err {
                                        icons::ALERT_CIRCLE
                                    } else {
                                        icons::WARNING
                                    };
                                    div()
                                        .ml(px(62.0))
                                        .px_2p5()
                                        .py_1()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_1p5()
                                        .rounded(metrics::radius_sm())
                                        .bg(if is_err {
                                            colors::danger_soft()
                                        } else {
                                            colors::warning_soft()
                                        })
                                        .child(icons::icon(ico, metrics::ICON_XS, fg))
                                        .child(div().text_xs().text_color(fg).child(note))
                                }))
                        })),
                ),
        )
        // Right Contextual Inspector Panel
        .child(render_inspector_panel(app, cx))
        .into_any_element()
}

fn render_empty_state(cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    let c_style = theme::card_style();
    div()
        .flex()
        .flex_col()
        .flex_1()
        .items_center()
        .justify_center()
        .p_10()
        .child(
            surface_card()
                .max_w(px(580.0))
                .w_full()
                .p_10()
                .items_center()
                .gap_6()
                .rounded(metrics::radius_xl())
                .when(c_style != CardStyle::Tonal, |d| {
                    d.border_1().border_dashed().border_color(if c_style == CardStyle::Glass {
                        colors::border_default()
                    } else {
                        colors::border_strong()
                    })
                })
                .hover(|s| s.border_color(colors::accent_border()))
                // Hero upload icon well themed per design language
                .child(
                    div()
                        .size(px(62.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(if c_style == CardStyle::Glass {
                            metrics::radius_pill()
                        } else {
                            metrics::radius_xl()
                        })
                        .bg(colors::accent_soft())
                        .when(c_style != CardStyle::Tonal, |d| {
                            d.border_1().border_color(if c_style == CardStyle::Glass {
                                theme::glass().primary_selected_border
                            } else {
                                colors::accent_border()
                            })
                        })
                        .shadow(if c_style == CardStyle::Glass {
                            theme::glass().nav_pill_shadows()
                        } else {
                            shadows::accent_glow()
                        })
                        .child(icons::icon(
                            icons::UPLOAD,
                            px(26.0),
                            colors::accent_text(),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_1p5()
                        .child(page_title("Drop files to convert"))
                        .child(
                            div()
                                .text_xs()
                                .text_color(colors::text_secondary())
                                .child(
                                    "100% local & self-contained · zero cloud · originals are never overwritten",
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2p5()
                        .child(
                            primary_btn("empty-add-files", "Add Files", Some(icons::PLUS))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.prompt_add_files(cx);
                                })),
                        )
                        .child(
                            secondary_btn("empty-add-folder", "Add Folder", Some(icons::FOLDER))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.prompt_add_folder(cx);
                                })),
                        ),
                )
                // Clean capability pills
                .child(
                    div()
                        .pt_1()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .justify_center()
                        .gap_1p5()
                        .children(
                            [
                                "Images & SVG",
                                "Audio → WAV / FLAC",
                                "7Z / ZIP / TAR",
                                "PDF Tools",
                                "XLSX / DOCX / CSV",
                                "PNG Optimize",
                            ]
                            .into_iter()
                            .map(|tag| {
                                div()
                                    .px_2p5()
                                    .py_1()
                                    .rounded(metrics::radius_pill())
                                    .bg(colors::bg_input())
                                    .when(c_style != CardStyle::Tonal, |d| {
                                        d.border_1().border_color(colors::border_subtle())
                                    })
                                    .text_xs()
                                    .text_color(colors::text_secondary())
                                    .child(tag)
                            }),
                        ),
                )
                // Keyboard shortcuts row with crisp keycaps
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_4()
                        .text_xs()
                        .text_color(colors::text_muted())
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .child(kbd_chip("Ctrl+O"))
                                .child("Files"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .child(kbd_chip("Ctrl+Shift+O"))
                                .child("Folder"),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_1()
                                .child(kbd_chip("Ctrl+Enter"))
                                .child("Convert"),
                        ),
                ),
        )
}
