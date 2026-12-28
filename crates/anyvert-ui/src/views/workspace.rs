use crate::components::{
    checkbox, format_chip, ghost_btn, icon_btn, primary_btn, secondary_btn, status_badge,
};
use crate::icons;
use crate::theme::{colors, metrics};
use crate::{AnyvertApp, QUALITY_PRESETS, RESIZE_PRESETS};
use anyvert_app::evaluate_smart_actions;
use anyvert_core::{WarningSeverity, model::format_bytes};
use anyvert_win::reveal_in_explorer;
use gpui::{Context, FontWeight, IntoElement, SharedString, div, prelude::*, px, rgb};

pub fn render_workspace_view(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    if app.entries.is_empty() {
        return render_empty_state(cx).into_any_element();
    }

    let selected_count = app.entries.iter().filter(|e| e.selected).count();
    let all_selected = !app.entries.is_empty() && selected_count == app.entries.len();
    let global_options = app.service.global_format_options(&app.entries);
    let smart_actions = evaluate_smart_actions(&app.entries);
    let quality = QUALITY_PRESETS[app.quality_idx];
    let resize_label = RESIZE_PRESETS[app.resize_idx]
        .map(|w| format!("≤ {w}px"))
        .unwrap_or_else(|| "Original".to_string());

    div()
        .flex()
        .flex_col()
        .flex_1()
        .overflow_hidden()
        // Top workspace action bar
        .child(
            div()
                .px_5()
                .py_3()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_3()
                .border_b_1()
                .border_color(colors::border_subtle())
                .bg(colors::bg_canvas())
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            primary_btn("ws-add-files", "Add Files", Some(icons::PLUS)).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.prompt_add_files(cx);
                                }),
                            ),
                        )
                        .child(
                            secondary_btn("ws-add-folder", "Add Folder", Some(icons::FOLDER))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.prompt_add_folder(cx);
                                })),
                        )
                        .child(
                            div()
                                .w(px(1.0))
                                .h(px(18.0))
                                .mx_1()
                                .bg(colors::border_subtle()),
                        )
                        // Global Format Selector Dropdown Trigger
                        .child(
                            secondary_btn(
                                "btn-global-menu",
                                if selected_count > 0 {
                                    format!("Set format ({selected_count})…")
                                } else {
                                    "Set format…".to_string()
                                },
                                Some(icons::CHEVRON_DOWN),
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_global_menu = !this.open_global_menu;
                                this.open_format_menu_for = None;
                                cx.notify();
                            })),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .child(
                            ghost_btn("ws-q", format!("Q: {quality}"), Some(icons::SLIDERS))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.quality_idx =
                                        (this.quality_idx + 1) % QUALITY_PRESETS.len();
                                    this.save_settings();
                                    cx.notify();
                                })),
                        )
                        .child(
                            ghost_btn("ws-rsz", resize_label, None).on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.resize_idx = (this.resize_idx + 1) % RESIZE_PRESETS.len();
                                    this.save_settings();
                                    cx.notify();
                                },
                            )),
                        )
                        .child(
                            ghost_btn("ws-dedup", "Duplicates", Some(icons::COPY)).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.run_find_duplicates(cx);
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            ghost_btn("ws-ren", "Rename", Some(icons::EDIT)).on_click(cx.listener(
                                |this, _, _, cx| {
                                    this.run_sequential_rename(cx);
                                    cx.notify();
                                },
                            )),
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
        // Global format selector elevated popover panel
        .children(app.open_global_menu.then(|| {
            div()
                .px_5()
                .py_3()
                .flex()
                .flex_col()
                .gap_2()
                .bg(colors::bg_elevated())
                .border_b_1()
                .border_color(colors::border_default())
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(colors::text_secondary())
                                .child("Apply format to compatible selected files (incompatible files stay untouched):"),
                        )
                        .child(icon_btn("close-global-menu", icons::X_CLOSE).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.open_global_menu = false;
                                cx.notify();
                            }),
                        )),
                )
                .child(if global_options.is_empty() {
                    div()
                        .text_xs()
                        .text_color(colors::text_muted())
                        .child("No compatible target formats for the current selection.")
                        .into_any_element()
                } else {
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap_1p5()
                        .children(global_options.into_iter().map(|opt| {
                            let fmt = opt.format;
                            let all_match = opt.compatible_count == opt.total_selected;
                            div()
                                .id(SharedString::from(format!("gfmt-{}", fmt.extension())))
                                .px_2p5()
                                .py_1()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_1p5()
                                .rounded(metrics::RADIUS_MD)
                                .bg(colors::bg_control())
                                .border_1()
                                .border_color(if all_match {
                                    colors::accent()
                                } else {
                                    colors::border_default()
                                })
                                .cursor_pointer()
                                .hover(|s| {
                                    s.bg(colors::accent_soft())
                                        .border_color(colors::accent())
                                })
                                .text_xs()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.apply_global_format(fmt, cx);
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(colors::text_primary())
                                        .child(fmt.display_name()),
                                )
                                .child(
                                    div()
                                        .text_color(if all_match {
                                            colors::success_text()
                                        } else {
                                            colors::warning_text()
                                        })
                                        .child(format!(
                                            "{}/{}",
                                            opt.compatible_count, opt.total_selected
                                        )),
                                )
                        }))
                        .into_any_element()
                })
        }))
        // Table header
        .child(
            div()
                .px_5()
                .py_2()
                .flex()
                .flex_row()
                .items_center()
                .gap_3()
                .border_b_1()
                .border_color(colors::border_subtle())
                .bg(colors::bg_sidebar())
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(colors::text_muted())
                .child(checkbox("chk-all", all_selected).on_click(cx.listener(
                    move |this, _, _, cx| {
                        let target = !all_selected;
                        for e in &mut this.entries {
                            e.selected = target;
                        }
                        cx.notify();
                    },
                )))
                .child(div().flex_1().child("FILE"))
                .child(div().w(px(110.0)).text_right().child("SIZE"))
                .child(div().w(px(74.0)).child("FORMAT"))
                .child(div().w(px(112.0)).child("OUTPUT"))
                .child(div().w(px(108.0)).child("STATUS"))
                .child(div().w(px(58.0)).text_right().child("ACTION")),
        )
        // File rows (scrollable)
        .child(
            div()
                .id("ws-file-list")
                .flex()
                .flex_col()
                .flex_1()
                .overflow_y_scroll()
                .children(app.entries.iter().map(|entry| {
                    let id = entry.id;
                    let selected = entry.selected;
                    let menu_open = app.open_format_menu_for == Some(id);
                    let compatible = app.service.compatible_outputs(entry.detected_format);
                    let has_warn = entry
                        .warnings
                        .iter()
                        .any(|w| w.severity == WarningSeverity::Warning);
                    let mismatch = !entry.extension_matches;
                    let target_label = entry
                        .target_format
                        .map(|f| f.display_name())
                        .unwrap_or("None");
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

                    div()
                        .flex()
                        .flex_col()
                        .border_b_1()
                        .border_color(colors::border_subtle())
                        .bg(if selected {
                            colors::bg_row_selected()
                        } else {
                            colors::bg_canvas()
                        })
                        .hover(|s| {
                            if selected {
                                s
                            } else {
                                s.bg(colors::bg_surface())
                            }
                        })
                        // Primary row
                        .child(
                            div()
                                .px_5()
                                .py_2p5()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_3()
                                .child(checkbox(SharedString::from(format!("chk-{id}")), selected).on_click(
                                    cx.listener(move |this, _, _, cx| {
                                        if let Some(e) =
                                            this.entries.iter_mut().find(|e| e.id == id)
                                        {
                                            e.selected = !e.selected;
                                            cx.notify();
                                        }
                                    }),
                                ))
                                // Filename + metadata line
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .flex_1()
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
                                                        .text_sm()
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(colors::text_primary())
                                                        .truncate()
                                                        .child(entry.filename.clone()),
                                                )
                                                .children((has_warn || mismatch).then(|| {
                                                    icons::icon(
                                                        icons::WARNING,
                                                        metrics::ICON_XS,
                                                        colors::warning_text(),
                                                    )
                                                })),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(colors::text_muted())
                                                .truncate()
                                                .child(format!(
                                                    ".{} · {}{}",
                                                    entry.extension,
                                                    entry.modified_display,
                                                    if mismatch {
                                                        " · extension mismatch"
                                                    } else {
                                                        ""
                                                    }
                                                )),
                                        ),
                                )
                                // Size
                                .child(
                                    div()
                                        .w(px(110.0))
                                        .text_xs()
                                        .text_right()
                                        .text_color(colors::text_secondary())
                                        .whitespace_nowrap()
                                        .child(size_text),
                                )
                                // Detected format chip
                                .child(div().w(px(74.0)).child(format_chip(entry.detected_format)))
                                // Per-row Output Format Dropdown
                                .child(
                                    div().w(px(112.0)).child(
                                        div()
                                            .id(SharedString::from(format!("row-fmt-{id}")))
                                            .h(px(26.0))
                                            .px_2()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .justify_between()
                                            .rounded(metrics::RADIUS_SM)
                                            .bg(if menu_open {
                                                colors::accent_soft()
                                            } else {
                                                colors::bg_control()
                                            })
                                            .border_1()
                                            .border_color(if menu_open {
                                                colors::accent()
                                            } else {
                                                colors::border_default()
                                            })
                                            .cursor_pointer()
                                            .hover(|s| s.border_color(colors::border_strong()))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.open_global_menu = false;
                                                this.open_format_menu_for =
                                                    if this.open_format_menu_for == Some(id) {
                                                        None
                                                    } else {
                                                        Some(id)
                                                    };
                                                cx.notify();
                                            }))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(if entry.target_format.is_some() {
                                                        colors::text_primary()
                                                    } else {
                                                        colors::text_muted()
                                                    })
                                                    .child(target_label),
                                            )
                                            .child(icons::icon(
                                                icons::CHEVRON_DOWN,
                                                metrics::ICON_XS,
                                                colors::text_muted(),
                                            )),
                                    ),
                                )
                                // Status pill
                                .child(div().w(px(108.0)).child(status_badge(entry.status)))
                                // Row actions: Reveal / Remove
                                .child(
                                    div()
                                        .w(px(58.0))
                                        .flex()
                                        .flex_row()
                                        .justify_end()
                                        .gap_1()
                                        .children(out_reveal.into_iter().map(|p| {
                                            icon_btn(
                                                SharedString::from(format!("rev-{id}")),
                                                icons::EXTERNAL,
                                            )
                                            .on_click(cx.listener(move |_this, _, _, _cx| {
                                                let _ = reveal_in_explorer(&p);
                                            }))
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
                        // Inline elevated format picker popover
                        .children(menu_open.then(|| {
                            div()
                                .mx_5()
                                .mb_2p5()
                                .p_2p5()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .rounded(metrics::RADIUS_MD)
                                .bg(colors::bg_elevated())
                                .border_1()
                                .border_color(colors::border_default())
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(colors::text_muted())
                                        .child(format!(
                                            "Compatible formats for {}",
                                            entry.detected_format.display_name()
                                        )),
                                )
                                .child(if compatible.is_empty() {
                                    div()
                                        .text_xs()
                                        .text_color(colors::warning_text())
                                        .child("No available engine can convert this file format yet.")
                                        .into_any_element()
                                } else {
                                    div()
                                        .flex()
                                        .flex_row()
                                        .flex_wrap()
                                        .gap_1p5()
                                        .children(compatible.into_iter().map(|fmt| {
                                            let is_curr = entry.target_format == Some(fmt);
                                            div()
                                                .id(SharedString::from(format!(
                                                    "pick-{id}-{}",
                                                    fmt.extension()
                                                )))
                                                .px_2p5()
                                                .py_1()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap_1()
                                                .rounded(metrics::RADIUS_SM)
                                                .bg(if is_curr {
                                                    colors::accent()
                                                } else {
                                                    colors::bg_control()
                                                })
                                                .cursor_pointer()
                                                .hover(|s| {
                                                    if is_curr {
                                                        s
                                                    } else {
                                                        s.bg(colors::bg_control_hover())
                                                    }
                                                })
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(if is_curr {
                                                    rgb(0xffffff)
                                                } else {
                                                    colors::text_primary()
                                                })
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.set_entry_format(id, fmt);
                                                    cx.notify();
                                                }))
                                                .children(is_curr.then(|| {
                                                    icons::icon(
                                                        icons::CHECK,
                                                        metrics::ICON_XS,
                                                        rgb(0xffffff),
                                                    )
                                                }))
                                                .child(fmt.display_name())
                                        }))
                                        .into_any_element()
                                })
                        }))
                        // Warning / error detail line (always with icon, never color alone)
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
                                .pl(px(48.0))
                                .pr_5()
                                .pb_2()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_1p5()
                                .child(icons::icon(ico, metrics::ICON_XS, fg))
                                .child(div().text_xs().text_color(fg).child(note))
                        }))
                })),
        )
        // Contextual Smart Actions bar
        .children((!smart_actions.is_empty()).then(|| {
            div()
                .px_5()
                .py_2()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap_2()
                .border_t_1()
                .border_color(colors::border_subtle())
                .bg(colors::bg_sidebar())
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1p5()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(colors::text_muted())
                        .child(icons::icon(
                            icons::SPARKLES,
                            metrics::ICON_XS,
                            colors::accent_text(),
                        ))
                        .child("Actions"),
                )
                .children(smart_actions.into_iter().map(|act| {
                    let act_id = act.id;
                    if act.available {
                        div()
                            .id(SharedString::from(format!("sa-{act_id}")))
                            .h(px(26.0))
                            .px_2p5()
                            .flex()
                            .items_center()
                            .rounded(metrics::RADIUS_MD)
                            .bg(colors::accent_soft())
                            .border_1()
                            .border_color(colors::accent())
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(colors::accent_text())
                            .cursor_pointer()
                            .hover(|s| s.bg(rgb(0x23385f)))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.run_smart_action(act_id, cx);
                            }))
                            .child(act.label)
                            .into_any_element()
                    } else {
                        div()
                            .h(px(26.0))
                            .px_2()
                            .flex()
                            .items_center()
                            .rounded(metrics::RADIUS_MD)
                            .bg(colors::bg_surface())
                            .border_1()
                            .border_color(colors::border_subtle())
                            .text_xs()
                            .text_color(colors::text_muted())
                            .child(format!(
                                "{} · {}",
                                act.label,
                                act.requirement_note.unwrap_or("Unavailable")
                            ))
                            .into_any_element()
                    }
                }))
        }))
        .into_any_element()
}

fn render_empty_state(cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .items_center()
        .justify_center()
        .p_8()
        .child(
            div()
                .max_w(px(520.0))
                .w_full()
                .p_8()
                .flex()
                .flex_col()
                .items_center()
                .gap_4()
                .rounded(metrics::RADIUS_XL)
                .bg(colors::bg_surface())
                .border_1()
                .border_color(colors::border_default())
                .child(
                    div()
                        .size(px(52.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(metrics::RADIUS_LG)
                        .bg(colors::accent_soft())
                        .child(icons::icon(
                            icons::UPLOAD,
                            metrics::ICON_LG,
                            colors::accent_text(),
                        )),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(colors::text_primary())
                                .child("Drop files to convert"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(colors::text_secondary())
                                .child("100% local & offline. Originals are never overwritten."),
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
                .child(
                    div()
                        .pt_2()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .justify_center()
                        .gap_1p5()
                        .children(
                            [
                                "Images & SVG",
                                "PDF",
                                "ZIP / TAR / 7Z",
                                "XLSX / CSV / JSON",
                                "Markdown / Subtitles",
                                "Audio / Video",
                            ]
                            .into_iter()
                            .map(|tag| {
                                div()
                                    .px_2()
                                    .py(px(2.0))
                                    .rounded(metrics::RADIUS_SM)
                                    .bg(colors::bg_canvas())
                                    .border_1()
                                    .border_color(colors::border_subtle())
                                    .text_xs()
                                    .text_color(colors::text_muted())
                                    .child(tag)
                            }),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(colors::text_muted())
                        .child("Ctrl+O Add Files · Ctrl+Shift+O Add Folder · Ctrl+Enter Convert"),
                ),
        )
}
