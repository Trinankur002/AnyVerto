//! Right contextual Inspector Panel:
//! - Top: **Per-file Conversion Settings** tailored strictly to the currently clicked/focused file
//!   (Image transforms & quality, Audio WAV bit-depth, Spreadsheet worksheet, Subtitle shift, or
//!   exact semantic/fidelity metadata from `EngineRegistry`).
//! - Bottom: **Queue & Batch Settings** (parallel workers, output destination, conflict policy,
//!   optional batch format override, and Smart Actions).

use crate::components::{
    ActiveSlider, category_tile, dropdown_option, floating_menu, ghost_btn, secondary_btn,
    select_trigger, slider_track, toggle_switch,
};
use crate::icons;
use crate::theme::{colors, metrics};
use crate::{AnyvertApp, RESIZE_PRESETS};
use anyvert_app::evaluate_smart_actions;
use anyvert_core::{CollisionPolicy, FileFormat, Operation, model::format_bytes};
use gpui::{Context, FontWeight, IntoElement, SharedString, div, prelude::*, px};
use std::rc::Rc;

pub fn render_inspector_panel(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    let selected_count = app.entries.iter().filter(|e| e.selected).count();
    let global_options = app.service.global_format_options(&app.entries);
    let smart_actions = evaluate_smart_actions(&app.entries);
    let workers = app.workers;
    let auto_rename = app.collision == CollisionPolicy::AutoRename;
    let out_label = app
        .output_dir
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "Same as source folder".to_string());

    let workers_frac = (workers.saturating_sub(1) as f32) / 7.0;
    let workers_bounds = Rc::clone(&app.workers_slider_bounds);
    let dragging_workers = app.active_slider == Some(ActiveSlider::Workers);

    // Resolve the currently focused file for per-file settings.
    let active_entry = app
        .active_entry_id
        .and_then(|id| app.entries.iter().find(|e| e.id == id))
        .or_else(|| app.entries.first());

    let per_file_section = if let Some(entry) = active_entry {
        let entry_id = entry.id;
        let fmt = entry.detected_format;
        let target = entry.target_format;
        let is_custom = app.has_custom_options(entry_id);
        let opts = app.effective_options(entry_id);
        let quality = opts.quality.unwrap_or(85);
        let quality_frac = (quality.saturating_sub(1) as f32) / 99.0;
        let quality_bounds = Rc::clone(&app.quality_slider_bounds);
        let dragging_quality = app.active_slider == Some(ActiveSlider::Quality);
        let quality_hint = match quality {
            1..=50 => "Smallest",
            51..=78 => "Compact",
            79..=90 => "Balanced",
            91..=99 => "High",
            _ => "Maximum",
        };
        let resize_idx = RESIZE_PRESETS
            .iter()
            .position(|&(w, _, _)| w == opts.width)
            .unwrap_or(0);
        let resize_label = RESIZE_PRESETS[resize_idx].1;
        let rotate = opts.rotate_deg.unwrap_or(0) % 360;
        let flip_h = opts.flip_horizontal;
        let flip_v = opts.flip_vertical;
        let audio_bits = opts.audio_bit_depth.unwrap_or(16);
        let sheet_idx = opts.sheet_index.unwrap_or(0);
        let sub_shift = opts.subtitle_shift_ms.unwrap_or(0);
        let comp_level = opts.compression_level.unwrap_or(6);
        let pdf_landscape = opts.pdf_landscape;
        let strip_meta = opts.strip_metadata;
        let file_collision = opts.collision;
        let sheets = app.sheet_cache.get(&entry_id).cloned().unwrap_or_default();

        let edge =
            target.and_then(|t| app.service.registry().edge_info(Operation::Convert, fmt, t));

        let is_image_like = matches!(
            fmt,
            FileFormat::Png
                | FileFormat::Jpeg
                | FileFormat::WebP
                | FileFormat::Gif
                | FileFormat::Bmp
                | FileFormat::Tiff
                | FileFormat::Ico
                | FileFormat::Qoi
                | FileFormat::Tga
                | FileFormat::Pnm
                | FileFormat::Hdr
                | FileFormat::Exr
                | FileFormat::Dds
                | FileFormat::Farbfeld
                | FileFormat::Svg
                | FileFormat::Svgz
        );
        let is_comic_pdf = matches!(fmt, FileFormat::Cbz | FileFormat::Cbt | FileFormat::Cbr)
            && target == Some(FileFormat::Pdf);
        let is_audio_to_wav = target == Some(FileFormat::Wav);
        let is_spreadsheet = matches!(fmt, FileFormat::Xlsx | FileFormat::Xls | FileFormat::Ods);
        let is_subtitle = matches!(
            fmt,
            FileFormat::Srt
                | FileFormat::Vtt
                | FileFormat::Sbv
                | FileFormat::Lrc
                | FileFormat::Ass
                | FileFormat::Ssa
        );
        let is_archive_comp = matches!(
            target,
            Some(FileFormat::Zip | FileFormat::Gzip | FileFormat::TarGz)
        );
        let is_doc_pdf = matches!(fmt, FileFormat::Markdown | FileFormat::Text)
            && target == Some(FileFormat::Pdf);
        let supports_meta_strip = matches!(
            target,
            Some(FileFormat::Jpeg | FileFormat::Png | FileFormat::WebP | FileFormat::Tiff)
        );
        let compatible_outs = app.service.compatible_outputs(fmt);
        let same_cat_others = app
            .entries
            .iter()
            .filter(|e| {
                e.selected && e.detected_format.category() == fmt.category() && e.id != entry_id
            })
            .count();

        div()
            .flex()
            .flex_col()
            .flex_none()
            .gap_4()
            // Focused file header card
            .child(
                div()
                    .p_2p5()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .rounded(metrics::RADIUS_MD)
                    .bg(colors::bg_surface())
                    .border_1()
                    .border_color(if is_custom {
                        colors::accent_border()
                    } else {
                        colors::border_subtle()
                    })
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2p5()
                            .child(category_tile(fmt))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .overflow_hidden()
                                    .gap(px(1.0))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(colors::text_primary())
                                            .truncate()
                                            .child(entry.filename.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(colors::text_muted())
                                            .truncate()
                                            .child(format!(
                                                "{} · {} · {}",
                                                fmt.display_name(),
                                                fmt.domain_label(),
                                                format_bytes(entry.size_bytes)
                                            )),
                                    ),
                            ),
                    )
                    // Semantic & fidelity badge from registry
                    .children(edge.as_ref().map(|e| {
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .pt_1()
                            .border_t_1()
                            .border_color(colors::border_subtle())
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap_1()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(colors::text_secondary())
                                            .child(e.semantic.display_name()),
                                    )
                                    .child(
                                        div()
                                            .px_1p5()
                                            .py(px(1.0))
                                            .rounded(px(999.0))
                                            .bg(colors::bg_control())
                                            .text_xs()
                                            .text_color(colors::text_secondary())
                                            .child(e.fidelity.display_name()),
                                    ),
                            )
                            .children(e.notes.as_ref().map(|n| {
                                div()
                                    .text_xs()
                                    .text_color(colors::text_muted())
                                    .child(n.clone())
                            }))
                    })),
            )
            // Image / Vector / Comic-PDF controls
            .children((is_image_like || is_comic_pdf).then(|| {
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(inspector_section(
                        if is_comic_pdf {
                            "PDF IMAGE QUALITY"
                        } else {
                            "IMAGE QUALITY"
                        },
                        div()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(colors::text_secondary())
                                            .child(quality_hint),
                                    )
                                    .child(
                                        div()
                                            .px_2()
                                            .py(px(1.0))
                                            .rounded(metrics::RADIUS_SM)
                                            .bg(colors::bg_control())
                                            .border_1()
                                            .border_color(colors::border_subtle())
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(colors::text_primary())
                                            .child(format!("{quality}%")),
                                    ),
                            )
                            .child(slider_track(
                                "insp-quality-slider",
                                quality_frac,
                                quality_bounds,
                                dragging_quality,
                                cx.listener(|this, ratio: &f32, _, cx| {
                                    this.active_slider = Some(ActiveSlider::Quality);
                                    this.update_slider_from_ratio(ActiveSlider::Quality, *ratio);
                                    cx.notify();
                                }),
                            ))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .justify_between()
                                    .text_xs()
                                    .text_color(colors::text_muted())
                                    .child("1%")
                                    .child(if target == Some(FileFormat::WebP) {
                                        "WebP stays lossless"
                                    } else {
                                        "Per-file setting"
                                    })
                                    .child("100%"),
                            ),
                    ))
                    .child(inspector_section(
                        "MAX IMAGE WIDTH",
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .child(
                                select_trigger(
                                    "insp-resize-sel",
                                    resize_label,
                                    false,
                                    app.open_resize_menu,
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        let next = !this.open_resize_menu;
                                        this.close_all_menus();
                                        this.open_resize_menu = next;
                                        cx.notify();
                                    },
                                )),
                            )
                            .children(app.open_resize_menu.then(|| {
                                floating_menu(
                                    px(244.0),
                                    div()
                                        .id("insp-resize-menu-card")
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                            this.open_resize_menu = false;
                                            cx.notify();
                                        }))
                                        .children(RESIZE_PRESETS.iter().enumerate().map(
                                            |(idx, &(w_opt, label, desc))| {
                                                dropdown_option(
                                                    SharedString::from(format!("insp-rsz-{idx}")),
                                                    label,
                                                    Some(desc.into()),
                                                    idx == resize_idx,
                                                )
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.edit_active_options(|o| o.width = w_opt);
                                                    this.open_resize_menu = false;
                                                    cx.notify();
                                                }))
                                            },
                                        )),
                                )
                            })),
                    ))
                    .children(is_image_like.then(|| {
                        inspector_section(
                            "TRANSFORM",
                            div()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(div().flex().flex_row().gap_1().children(
                                    [0u16, 90, 180, 270].into_iter().map(|deg| {
                                        let active = rotate == deg;
                                        pill_btn(
                                            SharedString::from(format!("rot-{deg}")),
                                            format!("{deg}°"),
                                            active,
                                        )
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                this.edit_active_options(|o| {
                                                    o.rotate_deg =
                                                        if deg == 0 { None } else { Some(deg) };
                                                });
                                                cx.notify();
                                            }),
                                        )
                                    }),
                                ))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .gap_1p5()
                                        .child(pill_btn("flip-h", "Flip H", flip_h).on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.edit_active_options(|o| {
                                                    o.flip_horizontal = !o.flip_horizontal;
                                                });
                                                cx.notify();
                                            }),
                                        ))
                                        .child(pill_btn("flip-v", "Flip V", flip_v).on_click(
                                            cx.listener(|this, _, _, cx| {
                                                this.edit_active_options(|o| {
                                                    o.flip_vertical = !o.flip_vertical;
                                                });
                                                cx.notify();
                                            }),
                                        )),
                                ),
                        )
                    }))
            }))
            // Audio -> WAV bit depth
            .children(is_audio_to_wav.then(|| {
                inspector_section(
                    "WAV BIT DEPTH",
                    div()
                        .flex()
                        .flex_row()
                        .gap_1p5()
                        .child(pill_btn("wav-16", "16-bit PCM", audio_bits == 16).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.edit_active_options(|o| o.audio_bit_depth = Some(16));
                                cx.notify();
                            }),
                        ))
                        .child(pill_btn("wav-24", "24-bit PCM", audio_bits == 24).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.edit_active_options(|o| o.audio_bit_depth = Some(24));
                                cx.notify();
                            }),
                        )),
                )
            }))
            // Spreadsheet worksheet picker
            .children(is_spreadsheet.then(|| {
                inspector_section(
                    "WORKSHEET",
                    div().flex().flex_col().gap_1().child(if sheets.is_empty() {
                        div()
                            .text_xs()
                            .text_color(colors::text_muted())
                            .child("Default sheet (index 0)")
                            .into_any_element()
                    } else {
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap_1()
                            .children(sheets.into_iter().enumerate().map(|(i, name)| {
                                pill_btn(
                                    SharedString::from(format!("sheet-{i}")),
                                    name,
                                    i == sheet_idx,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.edit_active_options(|o| o.sheet_index = Some(i));
                                        cx.notify();
                                    },
                                ))
                            }))
                            .into_any_element()
                    }),
                )
            }))
            // Subtitle timestamp shift
            .children(is_subtitle.then(|| {
                inspector_section(
                    "TIMESTAMP SHIFT",
                    div().flex().flex_row().flex_wrap().gap_1().children(
                        [
                            (-5000i64, "-5s"),
                            (-1000, "-1s"),
                            (0, "0s"),
                            (1000, "+1s"),
                            (5000, "+5s"),
                        ]
                        .into_iter()
                        .map(|(ms, label)| {
                            pill_btn(
                                SharedString::from(format!("shift-{ms}")),
                                label.to_string(),
                                sub_shift == ms,
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.edit_active_options(|o| {
                                        o.subtitle_shift_ms = if ms == 0 { None } else { Some(ms) };
                                    });
                                    cx.notify();
                                },
                            ))
                        }),
                    ),
                )
            }))
            // Archive / stream compression level (ZIP / GZIP / TAR.GZ)
            .children(is_archive_comp.then(|| {
                inspector_section(
                    "COMPRESSION LEVEL",
                    div().flex().flex_row().gap_1().children(
                        [(1u8, "Fast"), (6, "Default"), (9, "Max")].into_iter().map(
                            |(lvl, label)| {
                                pill_btn(
                                    SharedString::from(format!("comp-{lvl}")),
                                    label.to_string(),
                                    comp_level == lvl,
                                )
                                .on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.edit_active_options(|o| {
                                            o.compression_level = Some(lvl)
                                        });
                                        cx.notify();
                                    },
                                ))
                            },
                        ),
                    ),
                )
            }))
            // Document -> PDF page orientation
            .children(is_doc_pdf.then(|| {
                inspector_section(
                    "PDF PAGE ORIENTATION",
                    div()
                        .flex()
                        .flex_row()
                        .gap_1p5()
                        .child(
                            pill_btn("pdf-port", "A4 Portrait", !pdf_landscape).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.edit_active_options(|o| o.pdf_landscape = false);
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            pill_btn("pdf-land", "A4 Landscape", pdf_landscape).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.edit_active_options(|o| o.pdf_landscape = true);
                                    cx.notify();
                                }),
                            ),
                        ),
                )
            }))
            // Image metadata strip toggle (per file)
            .children(supports_meta_strip.then(|| {
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(colors::text_secondary())
                            .child("Strip EXIF / metadata"),
                    )
                    .child(
                        toggle_switch("insp-strip-meta", strip_meta).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.edit_active_options(|o| o.strip_metadata = !o.strip_metadata);
                                cx.notify();
                            },
                        )),
                    )
            }))
            // Per-file conflict policy override
            .child(inspector_section(
                "CONFLICT POLICY",
                div().flex().flex_row().flex_wrap().gap_1().children(
                    [
                        (None, "Inherit"),
                        (Some(CollisionPolicy::AutoRename), "Rename"),
                        (Some(CollisionPolicy::Skip), "Skip"),
                    ]
                    .into_iter()
                    .map(|(pol, label)| {
                        pill_btn(
                            SharedString::from(format!("fcol-{label}")),
                            label.to_string(),
                            file_collision == pol,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.edit_active_options(|o| o.collision = pol);
                            cx.notify();
                        }))
                    }),
                ),
            ))
            // Image metadata strip toggle (per file)
            .children(supports_meta_strip.then(|| {
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .text_color(colors::text_secondary())
                            .child("Strip EXIF / metadata"),
                    )
                    .child(
                        toggle_switch("insp-strip-meta", strip_meta).on_click(cx.listener(
                            |this, _, _, cx| {
                                this.edit_active_options(|o| o.strip_metadata = !o.strip_metadata);
                                cx.notify();
                            },
                        )),
                    )
            }))
            // Per-file conflict policy override
            .child(inspector_section(
                "CONFLICT POLICY",
                div().flex().flex_row().flex_wrap().gap_1().children(
                    [
                        (None, "Inherit"),
                        (Some(CollisionPolicy::AutoRename), "Rename"),
                        (Some(CollisionPolicy::Skip), "Skip"),
                    ]
                    .into_iter()
                    .map(|(pol, label)| {
                        pill_btn(
                            SharedString::from(format!("fcol-{label}")),
                            label.to_string(),
                            file_collision == pol,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.edit_active_options(|o| o.collision = pol);
                            cx.notify();
                        }))
                    }),
                ),
            ))
            // Inspect-only notice
            .children(compatible_outs.is_empty().then(|| {
                div()
                    .p_2p5()
                    .rounded(metrics::RADIUS_MD)
                    .bg(colors::bg_input())
                    .border_1()
                    .border_color(colors::border_subtle())
                    .text_xs()
                    .text_color(colors::text_muted())
                    .child("Inspect-only format — no direct conversion output is implemented.")
            }))
            // Per-file Reset / Copy to similar actions
            .children((is_custom || same_cat_others > 0).then(|| {
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_1p5()
                    .children(is_custom.then(|| {
                        ghost_btn("insp-reset-file", "Reset file", Some(icons::UNDO)).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.reset_active_options();
                                cx.notify();
                            }),
                        )
                    }))
                    .children((same_cat_others > 0 && is_custom).then(|| {
                        secondary_btn(
                            "insp-copy-cat",
                            format!("Apply to {same_cat_others} similar"),
                            None,
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.apply_active_options_to_same_category(cx);
                            cx.notify();
                        }))
                    }))
            }))
    } else {
        div()
            .p_3()
            .rounded(metrics::RADIUS_MD)
            .bg(colors::bg_input())
            .border_1()
            .border_color(colors::border_subtle())
            .text_xs()
            .text_color(colors::text_muted())
            .child("Click any file in the queue to configure its individual conversion settings.")
    };

    div()
        .id("inspector-panel")
        .w(metrics::INSPECTOR_WIDTH)
        .flex_none()
        .h_full()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .bg(colors::bg_inspector())
        .border_l_1()
        .border_color(colors::border_subtle())
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w_full()
                .p_4()
                .pb_6()
                .gap_5()
                // Panel header
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_1p5()
                                .child(icons::icon(
                                    icons::SLIDERS,
                                    metrics::ICON_SM,
                                    colors::accent_text(),
                                ))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(colors::text_primary())
                                        .child("File Settings"),
                                ),
                        )
                        .child(
                            div()
                                .px_2()
                                .py(px(1.5))
                                .rounded(px(999.0))
                                .bg(colors::bg_control())
                                .text_xs()
                                .text_color(colors::text_secondary())
                                .child(format!("{selected_count} checked")),
                        ),
                )
                // Active file context-aware settings
                .child(per_file_section)
                // Divider separating per-file settings from queue/batch controls
                .child(
                    div()
                        .w_full()
                        .pt_3()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .border_t_1()
                        .border_color(colors::border_subtle())
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(colors::text_muted())
                                .child("QUEUE & BATCH"),
                        )
                        .children((!app.per_file_options.is_empty()).then(|| {
                            ghost_btn("insp-reset-all", "Reset all", Some(icons::UNDO)).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.reset_all_options(cx);
                                    cx.notify();
                                }),
                            )
                        })),
                )
                // Optional Batch Output Format Dropdown
                .child(inspector_section(
                    "BATCH FORMAT",
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .child(
                            select_trigger(
                                "insp-global-fmt",
                                if selected_count > 0 {
                                    format!("Set format for {selected_count}…")
                                } else {
                                    "Select files first…".to_string()
                                },
                                selected_count == 0,
                                app.open_global_menu,
                            )
                            .on_click(cx.listener(|this, _, _, cx| {
                                let next = !this.open_global_menu;
                                this.close_all_menus();
                                this.open_global_menu = next;
                                cx.notify();
                            })),
                        )
                        .children(app.open_global_menu.then(|| {
                            floating_menu(
                                px(244.0),
                                div()
                                    .id("insp-global-menu-card")
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                        this.open_global_menu = false;
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .px_2()
                                            .py_1()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(colors::text_muted())
                                            .child("Compatible output formats"),
                                    )
                                    .child(if global_options.is_empty() {
                                        div()
                                            .px_2()
                                            .py_2()
                                            .text_xs()
                                            .text_color(colors::text_muted())
                                            .child("No compatible formats for selection.")
                                            .into_any_element()
                                    } else {
                                        div()
                                            .max_h(px(240.0))
                                            .id("insp-global-menu-scroll")
                                            .overflow_y_scroll()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .children(global_options.into_iter().map(|opt| {
                                                let fmt = opt.format;
                                                let detail = SharedString::from(format!(
                                                    "{}/{}",
                                                    opt.compatible_count, opt.total_selected
                                                ));
                                                dropdown_option(
                                                    SharedString::from(format!(
                                                        "gfmt-{}",
                                                        fmt.extension()
                                                    )),
                                                    fmt.display_name(),
                                                    Some(detail),
                                                    false,
                                                )
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.apply_global_format(fmt, cx);
                                                    cx.notify();
                                                }))
                                            }))
                                            .into_any_element()
                                    }),
                            )
                        })),
                ))
                // Parallel Workers Slider (stepped 1..=8)
                .child(inspector_section(
                    "PARALLEL WORKERS",
                    div()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(colors::text_secondary())
                                        .child("Concurrent jobs"),
                                )
                                .child(
                                    div()
                                        .px_2()
                                        .py(px(1.0))
                                        .rounded(metrics::RADIUS_SM)
                                        .bg(colors::bg_control())
                                        .border_1()
                                        .border_color(colors::border_subtle())
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(colors::text_primary())
                                        .child(format!(
                                            "{workers} thread{}",
                                            if workers == 1 { "" } else { "s" }
                                        )),
                                ),
                        )
                        .child(slider_track(
                            "insp-workers-slider",
                            workers_frac,
                            workers_bounds,
                            dragging_workers,
                            cx.listener(|this, ratio: &f32, _, cx| {
                                this.active_slider = Some(ActiveSlider::Workers);
                                this.update_slider_from_ratio(ActiveSlider::Workers, *ratio);
                                cx.notify();
                            }),
                        ))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .justify_between()
                                .text_xs()
                                .text_color(colors::text_muted())
                                .child("1")
                                .child("4")
                                .child("8"),
                        ),
                ))
                // Output Destination & Conflict Toggle
                .child(inspector_section(
                    "DESTINATION",
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(
                            div()
                                .p_2p5()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .rounded(metrics::RADIUS_MD)
                                .bg(colors::bg_input())
                                .border_1()
                                .border_color(colors::border_subtle())
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_1p5()
                                        .child(icons::icon(
                                            icons::FOLDER,
                                            metrics::ICON_XS,
                                            colors::text_muted(),
                                        ))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(colors::text_secondary())
                                                .truncate()
                                                .child(out_label),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_1p5()
                                        .child(
                                            secondary_btn("insp-pick-out", "Choose…", None)
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.prompt_output_folder(cx);
                                                })),
                                        )
                                        .children(app.output_dir.as_ref().map(|_| {
                                            ghost_btn("insp-reset-out", "Reset", None).on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.output_dir = None;
                                                    this.save_settings();
                                                    cx.notify();
                                                }),
                                            )
                                        })),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(colors::text_secondary())
                                        .child("Auto-rename conflicts"),
                                )
                                .child(toggle_switch("insp-auto-ren", auto_rename).on_click(
                                    cx.listener(|this, _, _, cx| {
                                        this.collision =
                                            if this.collision == CollisionPolicy::AutoRename {
                                                CollisionPolicy::Skip
                                            } else {
                                                CollisionPolicy::AutoRename
                                            };
                                        this.save_settings();
                                        cx.notify();
                                    }),
                                )),
                        ),
                ))
                // Contextual Smart Actions
                .children((!smart_actions.is_empty()).then(|| {
                    inspector_section(
                        "SMART ACTIONS",
                        div()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .children(smart_actions.into_iter().map(|act| {
                                let act_id = act.id;
                                if act.available {
                                    div()
                                        .id(SharedString::from(format!("sa-{act_id}")))
                                        .px_2p5()
                                        .py_2()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .gap_2()
                                        .rounded(metrics::RADIUS_MD)
                                        .bg(colors::accent_soft())
                                        .border_1()
                                        .border_color(colors::accent_border())
                                        .cursor_pointer()
                                        .hover(|s| s.bg(colors::accent_soft_hover()))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.run_smart_action(act_id, cx);
                                        }))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap_1p5()
                                                .child(icons::icon(
                                                    icons::SPARKLES,
                                                    metrics::ICON_XS,
                                                    colors::accent_text(),
                                                ))
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(colors::accent_text())
                                                        .child(act.label),
                                                ),
                                        )
                                        .child(icons::icon(
                                            icons::ARROW_RIGHT,
                                            metrics::ICON_XS,
                                            colors::accent_text(),
                                        ))
                                        .into_any_element()
                                } else {
                                    div()
                                        .px_2p5()
                                        .py_2()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .rounded(metrics::RADIUS_MD)
                                        .bg(colors::bg_surface())
                                        .border_1()
                                        .border_color(colors::border_subtle())
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(colors::text_secondary())
                                                .child(act.label),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(colors::text_muted())
                                                .child(act.requirement_note.unwrap_or("Planned")),
                                        )
                                        .into_any_element()
                                }
                            })),
                    )
                })),
        )
}

fn inspector_section(label: &'static str, content: impl IntoElement) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap_2()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors::text_muted())
                .child(label),
        )
        .child(content)
}

fn pill_btn(
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    active: bool,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id.into())
        .px_2()
        .py_1()
        .rounded(metrics::RADIUS_SM)
        .border_1()
        .cursor_pointer()
        .text_xs()
        .font_weight(if active {
            FontWeight::SEMIBOLD
        } else {
            FontWeight::NORMAL
        })
        .bg(if active {
            colors::accent_soft()
        } else {
            colors::bg_input()
        })
        .border_color(if active {
            colors::accent()
        } else {
            colors::border_subtle()
        })
        .text_color(if active {
            colors::accent_text()
        } else {
            colors::text_secondary()
        })
        .hover(|s| {
            if active {
                s
            } else {
                s.bg(colors::bg_control())
                    .border_color(colors::border_default())
            }
        })
        .child(label.into())
}
