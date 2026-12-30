//! Searchable Toolbox exposing all built-in deep inspectors and standalone utilities
//! (Images, Audio + Waveform, Video, PDF, Archives, eBooks, 3D Meshes, GIS, Fonts, File Chunks).

use crate::ActivePage;
use crate::AnyvertApp;
use crate::components::{
    chip_option, kbd_chip, page_title, primary_btn, secondary_btn, section_label, surface_card,
    waveform_strip,
};
use crate::icons;
use crate::theme::{self, CardStyle, colors, metrics};
use crate::ui_state::{
    DeepInspectData, TOOLBOX_TOOLS, ToolboxCategory, ToolboxToolSpec, filter_toolbox_tools,
    looks_like_conversion_query,
};
use anyvert_core::model::format_bytes;
use gpui::{
    Context, FontWeight, IntoElement, SharedString, div, linear_color_stop, linear_gradient,
    prelude::*, px,
};

pub fn render_toolbox_view(app: &AnyvertApp, cx: &mut Context<AnyvertApp>) -> impl IntoElement {
    let searching = !app.toolbox_query.trim().is_empty();
    let filtered = filter_toolbox_tools(app.toolbox_category, &app.toolbox_query);
    let shown_count = filtered.len();
    let active_selected_id = if searching {
        if filtered.iter().any(|t| t.id == app.toolbox_selected_tool) {
            app.toolbox_selected_tool
        } else {
            filtered
                .first()
                .map(|t| t.id)
                .unwrap_or(app.toolbox_selected_tool)
        }
    } else {
        app.toolbox_selected_tool
    };
    let selected_spec = TOOLBOX_TOOLS
        .iter()
        .find(|t| t.id == active_selected_id)
        .unwrap_or(&TOOLBOX_TOOLS[0]);
    let subtitle_text = if searching {
        if shown_count == 0 {
            format!("No tools match \"{}\".", app.toolbox_query.trim())
        } else {
            format!(
                "Showing {shown_count} of {} tools across all categories.",
                TOOLBOX_TOOLS.len()
            )
        }
    } else if app.toolbox_category != ToolboxCategory::All {
        format!(
            "Showing {shown_count} of {} tools in {}.",
            TOOLBOX_TOOLS.len(),
            app.toolbox_category.label()
        )
    } else {
        format!(
            "{} built-in offline utilities & deep inspectors.",
            TOOLBOX_TOOLS.len()
        )
    };
    let is_conversion_intent = searching && looks_like_conversion_query(&app.toolbox_query);
    let focused_entry = app
        .active_entry_id
        .and_then(|id| app.entries.iter().find(|e| e.id == id));

    div()
        .id("toolbox-view")
        .flex()
        .flex_row()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .overflow_hidden()
        // Left: Searchable Tool Catalog
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .h_full()
                .min_h_0()
                .overflow_hidden()
                .p_6()
                .gap_4()
                // Header + Search input
                .child(
                    div()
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
                                .gap_0p5()
                                .child(page_title("Toolbox"))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(colors::text_secondary())
                                        .child(subtitle_text),
                                ),
                        )
                        // Interactive search bar (captures keyboard input when focused/clicked)
                        .child(
                            div()
                                .id("tb-search-box")
                                .w_full()
                                .min_w(px(180.0))
                                .max_w(px(320.0))
                                .h(metrics::control_height())
                                .px_2p5()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .rounded(metrics::radius_md())
                                .bg(colors::bg_input())
                                .border_1()
                                .border_color(if app.toolbox_search_focused {
                                    colors::focus_ring()
                                } else {
                                    colors::border_default()
                                })
                                .cursor_text()
                                .on_mouse_down(
                                    gpui::MouseButton::Left,
                                    cx.listener(|this, _, window, cx| {
                                        this.toolbox_search_focused = true;
                                        this.preset_input_focused = false;
                                        this.focus_handle.focus(window, cx);
                                        cx.notify();
                                    }),
                                )
                                .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                    if this.toolbox_search_focused {
                                        this.toolbox_search_focused = false;
                                        cx.notify();
                                    }
                                }))
                                .child(icons::icon(
                                    icons::SEARCH,
                                    metrics::ICON_SM,
                                    colors::text_muted(),
                                ))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .overflow_hidden()
                                        .children(
                                            (app.toolbox_search_focused
                                                && app.toolbox_query.is_empty())
                                            .then(|| {
                                                div()
                                                    .w(px(1.5))
                                                    .h(px(13.0))
                                                    .mr(px(2.0))
                                                    .flex_none()
                                                    .bg(colors::accent())
                                            }),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(if app.toolbox_query.is_empty() {
                                                    colors::text_muted()
                                                } else {
                                                    colors::text_primary()
                                                })
                                                .truncate()
                                                .child(if app.toolbox_query.is_empty() {
                                                    if app.toolbox_search_focused {
                                                        "Type to filter tools…".to_string()
                                                    } else {
                                                        "Search tools (pdf, unzip, exif…)".to_string()
                                                    }
                                                } else {
                                                    app.toolbox_query.clone()
                                                }),
                                        )
                                        .children(
                                            (app.toolbox_search_focused
                                                && !app.toolbox_query.is_empty())
                                            .then(|| {
                                                div()
                                                    .w(px(1.5))
                                                    .h(px(13.0))
                                                    .ml(px(1.0))
                                                    .flex_none()
                                                    .bg(colors::accent())
                                            }),
                                        ),
                                )
                                .children((app.toolbox_query.is_empty()
                                    && !app.toolbox_search_focused)
                                    .then(|| kbd_chip("Ctrl+F")))
                                .children((!app.toolbox_query.is_empty()).then(|| {
                                    div()
                                        .id("tb-search-clear")
                                        .size(px(20.0))
                                        .flex_none()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(metrics::radius_sm())
                                        .cursor_pointer()
                                        .hover(|s| s.bg(colors::bg_control_hover()))
                                        .child(icons::icon(
                                            icons::X_CLOSE,
                                            px(12.0),
                                            colors::text_muted(),
                                        ))
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.toolbox_query.clear();
                                            this.toolbox_search_focused = true;
                                            this.focus_handle.focus(window, cx);
                                            cx.stop_propagation();
                                            cx.notify();
                                        }))
                                })),
                        ),
                )
                // Category filter chips (when searching, all categories are searched automatically)
                .child(div().flex().flex_row().flex_wrap().gap_1p5().children(
                    ToolboxCategory::ALL.iter().copied().map(|cat| {
                        let is_active = if searching {
                            cat == ToolboxCategory::All
                        } else {
                            app.toolbox_category == cat
                        };
                        chip_option(
                            SharedString::from(format!("tb-cat-{cat:?}")),
                            cat.label(),
                            is_active,
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toolbox_category = cat;
                            if !this.toolbox_query.is_empty() {
                                this.toolbox_query.clear();
                            }
                            this.toolbox_search_focused = false;
                            cx.notify();
                        }))
                    }),
                ))
                // Tool cards grid
                .child(
                    div()
                        .id("tb-tool-grid")
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .pb_6()
                        .child(if filtered.is_empty() {
                            surface_card()
                                .p_6()
                                .items_center()
                                .justify_center()
                                .gap_3()
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(colors::text_primary())
                                        .child(format!(
                                            "No tools match \"{}\"",
                                            app.toolbox_query.trim()
                                        )),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(colors::text_muted())
                                        .child(if is_conversion_intent {
                                            "Looking to convert, resize, crop, or rename files? Use the batch Queue & Inspector."
                                        } else {
                                            "Try shorter keywords like \"pdf\", \"unzip\", \"exif\", \"sha256\", or \"merge\"."
                                        }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .flex_wrap()
                                        .justify_center()
                                        .gap_2()
                                        .child(
                                            secondary_btn("tb-empty-clear", "Clear search", Some(icons::X_CLOSE))
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.toolbox_query.clear();
                                                    this.toolbox_search_focused = true;
                                                    this.focus_handle.focus(window, cx);
                                                    cx.notify();
                                                })),
                                        )
                                        .children(is_conversion_intent.then(|| {
                                            primary_btn(
                                                "tb-empty-queue",
                                                "Open Queue & Converter",
                                                Some(icons::ARROW_RIGHT),
                                            )
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.toolbox_search_focused = false;
                                                this.page = ActivePage::Workspace;
                                                cx.notify();
                                            }))
                                        })),
                                )
                                .into_any_element()
                        } else {
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap_2p5()
                                .children(filtered.into_iter().map(|tool| {
                                    let active = active_selected_id == tool.id;
                                    let tid = tool.id;
                                    surface_card()
                                        .id(SharedString::from(format!("tb-card-{tid}")))
                                        .flex_1()
                                        .min_w(px(210.0))
                                        .max_w(px(320.0))
                                        .p_3p5()
                                        .gap_2()
                                        .cursor_pointer()
                                        .when(active, |d| {
                                            d.border_1()
                                                .border_color(colors::accent())
                                                .bg(colors::bg_row_selected())
                                        })
                                        .hover(|s| s.border_color(colors::accent_border()))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.toolbox_selected_tool = tid;
                                            this.toolbox_search_focused = false;
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .size(px(28.0))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .rounded(metrics::radius_md())
                                                        .bg(colors::accent_soft())
                                                        .child(icons::icon(
                                                            category_icon(tool.category),
                                                            metrics::ICON_SM,
                                                            colors::accent_text(),
                                                        )),
                                                )
                                                .child(
                                                    div()
                                                        .px_2()
                                                        .py(px(1.5))
                                                        .rounded(metrics::radius_pill())
                                                        .bg(colors::bg_control())
                                                        .text_size(px(10.5))
                                                        .text_color(colors::text_secondary())
                                                        .child(tool.category.label()),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(colors::text_primary())
                                                .child(tool.title),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(colors::text_muted())
                                                .child(tool.subtitle),
                                        )
                                        .child(
                                            div()
                                                .font_family(theme::typography().mono_family)
                                                .text_size(px(10.5))
                                                .text_color(colors::text_secondary())
                                                .truncate()
                                                .child(tool.accepted_hint),
                                        )
                                }))
                                .into_any_element()
                        }),
                ),
        )
        // Right: Selected Tool Runner & Deep Output Inspector
        .child(render_toolbox_detail_panel(
            app,
            selected_spec,
            focused_entry,
            cx,
        ))
}

fn render_toolbox_detail_panel(
    app: &AnyvertApp,
    spec: &'static ToolboxToolSpec,
    focused: Option<&anyvert_core::FileEntry>,
    cx: &mut Context<AnyvertApp>,
) -> impl IntoElement {
    let is_glass = theme::is_glass();
    let mut panel = div()
        .id("toolbox-detail-panel")
        .w(px(320.0))
        .flex_none()
        .min_h_0()
        .overflow_y_scroll()
        .flex()
        .flex_col();

    if is_glass {
        let g = theme::glass();
        panel = panel
            .my_3()
            .mr_3()
            .rounded(px(18.0))
            .bg(linear_gradient(
                165.0,
                linear_color_stop(g.secondary_top, 0.0),
                linear_color_stop(g.secondary_bottom, 1.0),
            ))
            .border_1()
            .border_color(g.secondary_border)
            .shadow(g.secondary_shadows());
    } else {
        panel = panel
            .h_full()
            .bg(colors::bg_inspector())
            .border_l_1()
            .border_color(colors::border_subtle());
    }

    let tid = spec.id;
    let can_use_focused = focused.is_some() && !spec.is_multi_file;

    panel.child(
        div()
            .flex()
            .flex_col()
            .flex_none()
            .p_4()
            .pb_8()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .size(px(32.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(metrics::radius_md())
                            .bg(colors::accent_soft())
                            .child(icons::icon(
                                category_icon(spec.category),
                                metrics::ICON_MD,
                                colors::accent_text(),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(colors::text_primary())
                                    .child(spec.title),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(colors::text_muted())
                                    .child(spec.category.label()),
                            ),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(colors::text_secondary())
                    .child(spec.subtitle),
            )
            .child(
                div()
                    .p_2p5()
                    .rounded(metrics::radius_md())
                    .bg(colors::bg_input())
                    .border_1()
                    .border_color(colors::border_subtle())
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(section_label("Supported Formats"))
                    .child(
                        div()
                            .font_family(theme::typography().mono_family)
                            .text_xs()
                            .text_color(colors::text_primary())
                            .child(spec.accepted_hint),
                    ),
            )
            // Execution buttons
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        primary_btn(
                            "tb-pick-run",
                            if app.toolbox_running {
                                "Running…"
                            } else if spec.is_multi_file {
                                "Select Files & Run…"
                            } else {
                                "Select File & Run…"
                            },
                            Some(icons::PLAY),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.toolbox_running {
                                this.prompt_and_run_toolbox_tool(tid, cx);
                            }
                        })),
                    )
                    .children(can_use_focused.then(|| {
                        let name = focused.map(|f| f.filename.clone()).unwrap_or_default();
                        let path = focused.map(|f| f.path.clone()).unwrap_or_default();
                        secondary_btn(
                            "tb-run-focused",
                            format!("Run on \"{name}\""),
                            Some(icons::SPARKLES),
                        )
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if !this.toolbox_running {
                                this.run_toolbox_tool_on_paths(tid, vec![path.clone()], cx);
                            }
                        }))
                    })),
            )
            // Result display
            .children(app.toolbox_target_path.as_ref().map(|p| {
                div()
                    .text_xs()
                    .text_color(colors::text_muted())
                    .truncate()
                    .child(format!("Target: {}", p.display()))
            }))
            .children(app.toolbox_result.as_ref().map(render_inspect_result)),
    )
}

pub fn render_inspect_result(data: &DeepInspectData) -> gpui::Div {
    let c_style = theme::card_style();
    match data {
        DeepInspectData::Error(err) => surface_card()
            .p_3()
            .gap_1()
            .border_color(colors::danger_border())
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors::danger_text())
                    .child("Inspection / Tool Failed"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(colors::danger_text())
                    .child(err.clone()),
            ),
        DeepInspectData::Image { info } => {
            let mut card = surface_card().p_3().gap_2();
            card = card
                .child(section_label("Image Metadata"))
                .child(kv_row("Format", info.format.clone()))
                .child(kv_row(
                    "Dimensions",
                    format!("{} × {} px", info.width, info.height),
                ))
                .child(kv_row("File Size", format_bytes(info.file_size_bytes)))
                .child(kv_row(
                    "EXIF Tags",
                    if info.has_exif {
                        format!("{} tag(s)", info.exif_tag_count)
                    } else {
                        "None detected".to_string()
                    },
                ));
            for (k, v) in info.tags.iter().take(16) {
                card = card.child(kv_row_owned(k.clone(), v.clone()));
            }
            card
        }
        DeepInspectData::Audio { info, waveform } => {
            let mut card = surface_card().p_3().gap_2();
            card = card
                .child(section_label("Audio Metadata & Waveform"))
                .child(kv_row("Codec", info.codec.clone()))
                .child(kv_row("Sample Rate", format!("{} Hz", info.sample_rate)))
                .child(kv_row("Channels", format!("{}", info.channels)))
                .child(kv_row(
                    "Duration",
                    info.duration_secs
                        .map(|d| format!("{d:.2} s"))
                        .unwrap_or_else(|| "Unknown".to_string()),
                ));
            if !waveform.is_empty() {
                card = card.child(waveform_strip(waveform, 64.0));
            }
            for (k, v) in info.tags.iter().take(12) {
                card = card.child(kv_row_owned(k.clone(), v.clone()));
            }
            card
        }
        DeepInspectData::Video { info } => {
            let mut card = surface_card().p_3().gap_2();
            card = card
                .child(section_label("Video Container"))
                .child(kv_row("Container", info.container.clone()))
                .child(kv_row(
                    "Brand",
                    info.major_brand.clone().unwrap_or_else(|| "—".to_string()),
                ))
                .child(kv_row("File Size", format_bytes(info.file_size_bytes)))
                .child(kv_row(
                    "Duration",
                    info.duration_secs
                        .map(|d| format!("{d:.2} s"))
                        .unwrap_or_else(|| "Unknown".to_string()),
                ))
                .child(kv_row(
                    "Audio Stream",
                    info.audio_codec
                        .as_ref()
                        .map(|c| {
                            format!(
                                "{c} · {} Hz · {} ch",
                                info.audio_sample_rate.unwrap_or(0),
                                info.audio_channels.unwrap_or(0)
                            )
                        })
                        .unwrap_or_else(|| "None detected".to_string()),
                ));
            if !info.top_level_boxes.is_empty() {
                card = card.child(kv_row("Boxes", info.top_level_boxes.join(", ")));
            }
            for note in &info.notes {
                card = card.child(
                    div()
                        .text_xs()
                        .text_color(colors::text_muted())
                        .child(note.clone()),
                );
            }
            card
        }
        DeepInspectData::Pdf { info, text_preview } => {
            let mut card = surface_card().p_3().gap_2();
            card = card
                .child(section_label("PDF Metadata"))
                .child(kv_row("Version", info.version.clone()))
                .child(kv_row("Pages", info.page_count.to_string()))
                .child(kv_row(
                    "Encrypted",
                    if info.is_encrypted { "Yes" } else { "No" }.to_string(),
                ));
            if let Some(t) = &info.title {
                card = card.child(kv_row("Title", t.clone()));
            }
            if let Some(a) = &info.author {
                card = card.child(kv_row("Author", a.clone()));
            }
            if let Some(c) = &info.creator {
                card = card.child(kv_row("Creator", c.clone()));
            }
            if let Some(txt) = text_preview {
                card = card.child(
                    div()
                        .p_2()
                        .max_h(px(220.0))
                        .id("tb-pdf-text-preview")
                        .overflow_y_scroll()
                        .rounded(metrics::radius_sm())
                        .bg(colors::bg_input())
                        .text_xs()
                        .text_color(colors::text_secondary())
                        .child(txt.clone()),
                );
            }
            card
        }
        DeepInspectData::Archive {
            format_label,
            entries,
            integrity,
        } => {
            let mut card = surface_card().p_3().gap_2();
            card = card
                .child(section_label("Archive Details"))
                .child(kv_row("Format", format_label.clone()))
                .child(kv_row("Entries", entries.len().to_string()));
            if let Some(rep) = integrity {
                card = card.child(
                    div()
                        .px_2p5()
                        .py_1p5()
                        .rounded(metrics::radius_sm())
                        .bg(if rep.valid {
                            colors::success_soft()
                        } else {
                            colors::danger_soft()
                        })
                        .when(c_style != CardStyle::Tonal, |d| {
                            d.border_1().border_color(if rep.valid {
                                colors::success_border()
                            } else {
                                colors::danger_border()
                            })
                        })
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if rep.valid {
                            colors::success_text()
                        } else {
                            colors::danger_text()
                        })
                        .child(if rep.valid {
                            format!(
                                "Integrity OK · {} entries · {}",
                                rep.entry_count,
                                format_bytes(rep.total_uncompressed_bytes)
                            )
                        } else {
                            rep.error
                                .clone()
                                .unwrap_or_else(|| "Integrity check failed".to_string())
                        }),
                );
            }
            if !entries.is_empty() {
                card = card.child(
                    div()
                        .id("tb-arch-entries")
                        .max_h(px(240.0))
                        .overflow_y_scroll()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .children(entries.iter().take(100).map(|e| {
                            div()
                                .px_2()
                                .py_1()
                                .rounded(metrics::radius_xs())
                                .bg(colors::bg_input())
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(colors::text_primary())
                                        .truncate()
                                        .child(e.name.clone()),
                                )
                                .child(
                                    div()
                                        .font_family(theme::typography().mono_family)
                                        .text_size(px(10.5))
                                        .text_color(colors::text_muted())
                                        .flex_none()
                                        .child(if e.is_dir {
                                            "dir".to_string()
                                        } else {
                                            format_bytes(e.size_bytes)
                                        }),
                                )
                        })),
                );
            }
            card
        }
        DeepInspectData::Epub { info } => surface_card()
            .p_3()
            .gap_2()
            .child(section_label("EPUB Metadata"))
            .child(kv_row(
                "Title",
                info.title.clone().unwrap_or_else(|| "—".to_string()),
            ))
            .child(kv_row(
                "Creator",
                info.creator.clone().unwrap_or_else(|| "—".to_string()),
            ))
            .child(kv_row(
                "Language",
                info.language.clone().unwrap_or_else(|| "—".to_string()),
            ))
            .child(kv_row("Chapters", info.chapter_count.to_string()))
            .child(kv_row(
                "DRM Status",
                if info.has_drm {
                    "DRM Detected"
                } else {
                    "DRM-Free"
                }
                .to_string(),
            )),
        DeepInspectData::Mesh { info } => surface_card()
            .p_3()
            .gap_2()
            .child(section_label("3D Mesh Geometry"))
            .child(kv_row("Vertices", info.vertex_count.to_string()))
            .child(kv_row("Triangles", info.triangle_count.to_string()))
            .child(kv_row(
                "Min Bounds",
                format!(
                    "({:.2}, {:.2}, {:.2})",
                    info.min_bounds[0], info.min_bounds[1], info.min_bounds[2]
                ),
            ))
            .child(kv_row(
                "Max Bounds",
                format!(
                    "({:.2}, {:.2}, {:.2})",
                    info.max_bounds[0], info.max_bounds[1], info.max_bounds[2]
                ),
            )),
        DeepInspectData::Gis { info } => surface_card()
            .p_3()
            .gap_2()
            .child(section_label("GIS Vector Dataset"))
            .child(kv_row("CRS", info.crs.clone()))
            .child(kv_row("Points", info.point_count.to_string()))
            .child(kv_row("Lines", info.line_count.to_string()))
            .child(kv_row(
                "Lon Bounds",
                match (info.min_lon, info.max_lon) {
                    (Some(a), Some(b)) => format!("{a:.4} .. {b:.4}"),
                    _ => "—".to_string(),
                },
            ))
            .child(kv_row(
                "Lat Bounds",
                match (info.min_lat, info.max_lat) {
                    (Some(a), Some(b)) => format!("{a:.4} .. {b:.4}"),
                    _ => "—".to_string(),
                },
            )),
        DeepInspectData::Font { info } => surface_card()
            .p_3()
            .gap_2()
            .child(section_label("Font Tables & Metadata"))
            .child(kv_row("Faces", info.face_count.to_string()))
            .child(kv_row(
                "Family",
                info.family.clone().unwrap_or_else(|| "—".to_string()),
            ))
            .child(kv_row(
                "Subfamily",
                info.subfamily.clone().unwrap_or_else(|| "—".to_string()),
            ))
            .child(kv_row("Glyphs", info.glyph_count.to_string()))
            .child(kv_row("UPEM", info.units_per_em.to_string()))
            .child(kv_row(
                "Variable",
                if info.is_variable { "Yes" } else { "No" }.to_string(),
            ))
            .child(kv_row("Tables", info.tables.join(", "))),
        DeepInspectData::TextPreview { title, body } => surface_card()
            .p_3()
            .gap_2()
            .child(section_label("Output"))
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors::text_primary())
                    .child(title.clone()),
            )
            .child(
                div()
                    .id("tb-text-out")
                    .max_h(px(260.0))
                    .overflow_y_scroll()
                    .p_2()
                    .rounded(metrics::radius_sm())
                    .bg(colors::bg_input())
                    .text_xs()
                    .text_color(colors::text_secondary())
                    .child(body.clone()),
            ),
    }
}

fn kv_row(key: &'static str, val: String) -> gpui::Div {
    kv_row_owned(key.to_string(), val)
}

fn kv_row_owned(key: String, val: String) -> gpui::Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap_2()
        .child(
            div()
                .text_xs()
                .text_color(colors::text_muted())
                .flex_none()
                .child(key),
        )
        .child(
            div()
                .font_family(theme::typography().mono_family)
                .text_xs()
                .text_color(colors::text_primary())
                .truncate()
                .child(val),
        )
}

fn category_icon(cat: ToolboxCategory) -> &'static [u8] {
    match cat {
        ToolboxCategory::Images => icons::IMAGE,
        ToolboxCategory::Audio => icons::WAVEFORM,
        ToolboxCategory::Video => icons::VIDEO,
        ToolboxCategory::Documents => icons::FILES,
        ToolboxCategory::Archives => icons::ARCHIVE,
        ToolboxCategory::Ebooks => icons::BOOKMARK,
        ToolboxCategory::ThreeD => icons::CUBE,
        ToolboxCategory::Gis => icons::GLOBE,
        ToolboxCategory::Fonts => icons::TYPE_FONT,
        ToolboxCategory::FileUtilities | ToolboxCategory::All => icons::WRENCH,
    }
}
