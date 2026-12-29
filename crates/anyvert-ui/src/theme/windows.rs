//! Native Windows 11 Fluent / WinUI 3 design language (Primary Reference Theme).
//! Uses Segoe UI Variable Text, Mica-inspired layered surfaces, crisp 4px/8px radii,
//! left-rail active nav indicator bars, outlined Fluent toggles, and authentic Light/Dark palettes.

use super::tokens::{
    BackdropKind, ButtonStyle, CardStyle, NavStyle, Palette, ShapeSpec, SliderStyle, ThemeSpec,
    ToggleStyle, TypographySpec,
};
use gpui::{rgb, rgba};

pub fn spec() -> ThemeSpec {
    ThemeSpec {
        nav_style: NavStyle::LeftBar,
        button_style: ButtonStyle::FluentBevel,
        toggle_style: ToggleStyle::Fluent,
        slider_style: SliderStyle::Fluent,
        card_style: CardStyle::Layered,
        backdrop: BackdropKind::Mica,
        typography: TypographySpec {
            font_family: "Segoe UI Variable Text",
            display_family: "Segoe UI Variable Display",
            mono_family: "Cascadia Mono",
            title_size: 20.0,
            heading_size: 14.0,
            body_size: 12.5,
            caption_size: 11.5,
            section_tracking_wide: false,
        },
        shape: ShapeSpec {
            radius_xs: 3.0,
            radius_sm: 4.0,
            radius_md: 4.0,
            radius_lg: 8.0,
            radius_xl: 8.0,
            radius_btn: 4.0,
            radius_pill: 999.0,
            radius_checkbox: 4.0,
            btn_height_sm: 30.0,
            btn_height_md: 32.0,
            control_height: 32.0,
            nav_item_height: 36.0,
            sidebar_width: 222.0,
            inspector_width: 280.0,
            section_gap: 18.0,
            card_padding: 14.0,
        },
        light: Palette {
            is_dark: false,
            // Mica Light canvas with crisp layered off-white cards
            bg_window: rgba(0xf3f3f3eb),
            bg_canvas: rgba(0xf3f3f3dc),
            bg_sidebar: rgba(0xf3f3f3b8),
            bg_inspector: rgba(0xf6f6f6d4),
            bg_surface: rgba(0xfcfcfceb),
            bg_surface_hover: rgba(0xf5f5f5f5),
            bg_surface_active: rgb(0xebebeb),
            bg_row_selected: rgba(0x005fb814),
            bg_elevated: rgb(0xfcfcfc),
            bg_control: rgb(0xfefefe),
            bg_control_hover: rgb(0xf5f5f5),
            bg_input: rgb(0xffffff),

            border_subtle: rgba(0x00000012),
            border_default: rgba(0x0000001c),
            border_strong: rgba(0x00000033),
            border_popover: rgba(0x0000001f),
            border_specular: rgba(0x00000024),

            text_primary: rgb(0x1b1b1b),
            text_secondary: rgb(0x525252),
            text_muted: rgb(0x6e6e6e),
            text_disabled: rgb(0x9e9e9e),

            accent: rgb(0x005fb8),
            accent_bright: rgb(0x1975c5),
            accent_hover: rgb(0x0d6cc3),
            accent_active: rgb(0x004c94),
            on_accent: rgb(0xffffff),
            accent_soft: rgba(0x005fb814),
            accent_soft_hover: rgba(0x005fb822),
            accent_border: rgba(0x005fb855),
            accent_text: rgb(0x0054a6),
            focus_ring: rgb(0x005fb8),

            nav_active_bg: rgba(0x0000000c),
            nav_active_fg: rgb(0x1b1b1b),
            nav_badge_bg: rgba(0x0000000f),
            nav_badge_fg: rgb(0x4a4a4a),

            knob_on: rgb(0xffffff),
            knob_off: rgb(0x5c5c5c),

            success: rgb(0x0f7b0f),
            success_soft: rgba(0x0f7b0f14),
            success_border: rgba(0x0f7b0f38),
            success_text: rgb(0x0b5e0b),

            warning_soft: rgba(0x9d5d0014),
            warning_border: rgba(0x9d5d0038),
            warning_text: rgb(0x7a4800),

            danger: rgb(0xc42b1c),
            danger_hover: rgb(0xb02719),
            danger_active: rgb(0x992014),
            on_danger: rgb(0xffffff),
            danger_soft: rgba(0xc42b1c14),
            danger_border: rgba(0xc42b1c38),
            danger_text: rgb(0x9c1e12),

            cat_image_bg: rgba(0x0078d414),
            cat_image_border: rgba(0x0078d430),
            cat_image_fg: rgb(0x005fb8),

            cat_doc_bg: rgba(0xca501014),
            cat_doc_border: rgba(0xca501030),
            cat_doc_fg: rgb(0xa8400b),

            cat_archive_bg: rgba(0x8764b814),
            cat_archive_border: rgba(0x8764b830),
            cat_archive_fg: rgb(0x6b4b9c),

            cat_media_bg: rgba(0x03838714),
            cat_media_border: rgba(0x03838730),
            cat_media_fg: rgb(0x026c70),

            cat_data_bg: rgba(0x107c1014),
            cat_data_border: rgba(0x107c1030),
            cat_data_fg: rgb(0x0c630c),

            shadow_card_alpha: 0.05,
            shadow_popover_alpha: 0.16,
            shadow_thumb_alpha: 0.22,
            has_accent_glow: false,
            has_card_border: true,
        },
        dark: Palette {
            is_dark: true,
            // Mica Dark Win11 surface hierarchy
            bg_window: rgba(0x202020eb),
            bg_canvas: rgba(0x202020dc),
            bg_sidebar: rgba(0x1c1c1cb8),
            bg_inspector: rgba(0x242424d4),
            bg_surface: rgba(0x2b2b2be8),
            bg_surface_hover: rgba(0x333333f0),
            bg_surface_active: rgb(0x3b3b3b),
            bg_row_selected: rgba(0x60cdff18),
            bg_elevated: rgb(0x2c2c2c),
            bg_control: rgb(0x373737),
            bg_control_hover: rgb(0x3e3e3e),
            bg_input: rgb(0x242424),

            border_subtle: rgba(0xffffff10),
            border_default: rgba(0xffffff19),
            border_strong: rgba(0xffffff2c),
            border_popover: rgba(0xffffff1f),
            border_specular: rgba(0xffffff24),

            text_primary: rgb(0xffffff),
            text_secondary: rgb(0xd0d0d0),
            text_muted: rgb(0x9a9a9a),
            text_disabled: rgb(0x6e6e6e),

            accent: rgb(0x60cdff),
            accent_bright: rgb(0x7dd8ff),
            accent_hover: rgb(0x52beee),
            accent_active: rgb(0x41aedd),
            on_accent: rgb(0x000000),
            accent_soft: rgba(0x60cdff1c),
            accent_soft_hover: rgba(0x60cdff2c),
            accent_border: rgba(0x60cdff66),
            accent_text: rgb(0x75d5ff),
            focus_ring: rgb(0xffffff),

            nav_active_bg: rgba(0xffffff0f),
            nav_active_fg: rgb(0xffffff),
            nav_badge_bg: rgba(0xffffff14),
            nav_badge_fg: rgb(0xd6d6d6),

            knob_on: rgb(0x000000),
            knob_off: rgb(0xc8c8c8),

            success: rgb(0x6ccb5f),
            success_soft: rgba(0x6ccb5f1a),
            success_border: rgba(0x6ccb5f42),
            success_text: rgb(0x88e07c),

            warning_soft: rgba(0xfce10018),
            warning_border: rgba(0xfce10042),
            warning_text: rgb(0xfde66b),

            danger: rgb(0xc42b1c),
            danger_hover: rgb(0xd63627),
            danger_active: rgb(0xa82316),
            on_danger: rgb(0xffffff),
            danger_soft: rgba(0xff99a41a),
            danger_border: rgba(0xff99a444),
            danger_text: rgb(0xffadb6),

            cat_image_bg: rgba(0x60cdff18),
            cat_image_border: rgba(0x60cdff38),
            cat_image_fg: rgb(0x83d9ff),

            cat_doc_bg: rgba(0xf78b5618),
            cat_doc_border: rgba(0xf78b5638),
            cat_doc_fg: rgb(0xfab08a),

            cat_archive_bg: rgba(0xc29eff18),
            cat_archive_border: rgba(0xc29eff38),
            cat_archive_fg: rgb(0xd8c1ff),

            cat_media_bg: rgba(0x4fd1c518),
            cat_media_border: rgba(0x4fd1c538),
            cat_media_fg: rgb(0x7fe3da),

            cat_data_bg: rgba(0x6ccb5f18),
            cat_data_border: rgba(0x6ccb5f38),
            cat_data_fg: rgb(0x8ee082),

            shadow_card_alpha: 0.24,
            shadow_popover_alpha: 0.45,
            shadow_thumb_alpha: 0.35,
            has_accent_glow: false,
            has_card_border: true,
        },
    }
}
