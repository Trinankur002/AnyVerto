//! Minimalist paper-and-ink design language.
//! Editorial typography (Georgia serif titles + crisp Segoe UI Variable body), warm neutral
//! paper/chalk surfaces, whisper-thin hairline dividers, sharp 2px/4px geometry, and zero shadows.

use super::tokens::{
    BackdropKind, ButtonStyle, CardStyle, NavStyle, Palette, ShapeSpec, SliderStyle, ThemeSpec,
    ToggleStyle, TypographySpec,
};
use gpui::{rgb, rgba};

pub fn spec() -> ThemeSpec {
    ThemeSpec {
        nav_style: NavStyle::InkRule,
        button_style: ButtonStyle::InkFlat,
        toggle_style: ToggleStyle::Architectural,
        slider_style: SliderStyle::Minimal,
        card_style: CardStyle::OpenRule,
        backdrop: BackdropKind::Opaque,
        typography: TypographySpec {
            font_family: "Segoe UI Variable Text",
            display_family: "Georgia",
            mono_family: "Consolas",
            title_size: 23.0,
            heading_size: 14.0,
            body_size: 12.5,
            caption_size: 11.0,
            section_tracking_wide: true,
        },
        shape: ShapeSpec {
            radius_xs: 2.0,
            radius_sm: 2.0,
            radius_md: 3.0,
            radius_lg: 4.0,
            radius_xl: 4.0,
            radius_btn: 2.0,
            radius_pill: 3.0,
            radius_checkbox: 2.0,
            btn_height_sm: 30.0,
            btn_height_md: 34.0,
            control_height: 32.0,
            nav_item_height: 34.0,
            sidebar_width: 210.0,
            inspector_width: 280.0,
            section_gap: 24.0,
            card_padding: 16.0,
        },
        light: Palette {
            is_dark: false,
            // Warm archival paper & carbon ink
            bg_window: rgb(0xfaf9f6),
            bg_canvas: rgb(0xfaf9f6),
            bg_sidebar: rgb(0xf4f2ed),
            bg_inspector: rgb(0xf6f5f0),
            bg_surface: rgb(0xfaf9f6),
            bg_surface_hover: rgb(0xf0eee8),
            bg_surface_active: rgb(0xe7e4dc),
            bg_row_selected: rgb(0xefede7),
            bg_elevated: rgb(0xfdfcfa),
            bg_control: rgb(0xf1efe9),
            bg_control_hover: rgb(0xe6e3dc),
            bg_input: rgb(0xfdfcfa),

            border_subtle: rgb(0xe6e3dc),
            border_default: rgb(0xd4d0c7),
            border_strong: rgb(0x9e9a90),
            border_popover: rgb(0xc8c4ba),
            border_specular: rgba(0x18181b20),

            text_primary: rgb(0x18181b),
            text_secondary: rgb(0x47474e),
            text_muted: rgb(0x706e67),
            text_disabled: rgb(0xa3a098),

            accent: rgb(0x18181b),
            accent_bright: rgb(0x27272c),
            accent_hover: rgb(0x2e2e34),
            accent_active: rgb(0x09090b),
            on_accent: rgb(0xfaf9f6),
            accent_soft: rgba(0x18181b0c),
            accent_soft_hover: rgba(0x18181b16),
            accent_border: rgba(0x18181b38),
            accent_text: rgb(0x18181b),
            focus_ring: rgb(0x18181b),

            nav_active_bg: rgba(0x00000000),
            nav_active_fg: rgb(0x18181b),
            nav_badge_bg: rgb(0xe9e6df),
            nav_badge_fg: rgb(0x42403a),

            knob_on: rgb(0xfaf9f6),
            knob_off: rgb(0x706e67),

            success: rgb(0x1f6b3b),
            success_soft: rgba(0x1f6b3b12),
            success_border: rgba(0x1f6b3b30),
            success_text: rgb(0x18572f),

            warning_soft: rgba(0x9a5b0812),
            warning_border: rgba(0x9a5b0830),
            warning_text: rgb(0x7a4706),

            danger: rgb(0xa62626),
            danger_hover: rgb(0x8f1f1f),
            danger_active: rgb(0x751818),
            on_danger: rgb(0xfaf9f6),
            danger_soft: rgba(0xa6262612),
            danger_border: rgba(0xa6262630),
            danger_text: rgb(0x821b1b),

            cat_image_bg: rgb(0xf0eee8),
            cat_image_border: rgb(0xdedad1),
            cat_image_fg: rgb(0x2d4a6e),

            cat_doc_bg: rgb(0xf0eee8),
            cat_doc_border: rgb(0xdedad1),
            cat_doc_fg: rgb(0x6e4427),

            cat_archive_bg: rgb(0xf0eee8),
            cat_archive_border: rgb(0xdedad1),
            cat_archive_fg: rgb(0x4e3b69),

            cat_media_bg: rgb(0xf0eee8),
            cat_media_border: rgb(0xdedad1),
            cat_media_fg: rgb(0x245a54),

            cat_data_bg: rgb(0xf0eee8),
            cat_data_border: rgb(0xdedad1),
            cat_data_fg: rgb(0x265938),

            shadow_card_alpha: 0.0,
            shadow_popover_alpha: 0.1,
            shadow_thumb_alpha: 0.0,
            has_accent_glow: false,
            has_card_border: true,
        },
        dark: Palette {
            is_dark: true,
            // Matte carbon charcoal & warm chalk ink
            bg_window: rgb(0x141413),
            bg_canvas: rgb(0x141413),
            bg_sidebar: rgb(0x191917),
            bg_inspector: rgb(0x181816),
            bg_surface: rgb(0x141413),
            bg_surface_hover: rgb(0x1e1e1c),
            bg_surface_active: rgb(0x262623),
            bg_row_selected: rgb(0x22221f),
            bg_elevated: rgb(0x1c1c1a),
            bg_control: rgb(0x232320),
            bg_control_hover: rgb(0x2e2e2a),
            bg_input: rgb(0x1a1a18),

            border_subtle: rgb(0x2b2a26),
            border_default: rgb(0x3a3934),
            border_strong: rgb(0x5c5a52),
            border_popover: rgb(0x42403a),
            border_specular: rgba(0xf2f0eb26),

            text_primary: rgb(0xf2f0eb),
            text_secondary: rgb(0xbcb9b0),
            text_muted: rgb(0x88847b),
            text_disabled: rgb(0x5c5952),

            accent: rgb(0xf2f0eb),
            accent_bright: rgb(0xffffff),
            accent_hover: rgb(0xe3e0d8),
            accent_active: rgb(0xd4d0c7),
            on_accent: rgb(0x141413),
            accent_soft: rgba(0xf2f0eb14),
            accent_soft_hover: rgba(0xf2f0eb22),
            accent_border: rgba(0xf2f0eb44),
            accent_text: rgb(0xf2f0eb),
            focus_ring: rgb(0xf2f0eb),

            nav_active_bg: rgba(0x00000000),
            nav_active_fg: rgb(0xf2f0eb),
            nav_badge_bg: rgb(0x2b2a26),
            nav_badge_fg: rgb(0xcac6bc),

            knob_on: rgb(0x141413),
            knob_off: rgb(0x88847b),

            success: rgb(0x6ebd8a),
            success_soft: rgba(0x6ebd8a18),
            success_border: rgba(0x6ebd8a38),
            success_text: rgb(0x95d4aa),

            warning_soft: rgba(0xd9a75a18),
            warning_border: rgba(0xd9a75a38),
            warning_text: rgb(0xebd096),

            danger: rgb(0xd96868),
            danger_hover: rgb(0xe37c7c),
            danger_active: rgb(0xbf5252),
            on_danger: rgb(0x141413),
            danger_soft: rgba(0xd968681a),
            danger_border: rgba(0xd968683a),
            danger_text: rgb(0xf0aaaa),

            cat_image_bg: rgb(0x232320),
            cat_image_border: rgb(0x363530),
            cat_image_fg: rgb(0xa3bfd9),

            cat_doc_bg: rgb(0x232320),
            cat_doc_border: rgb(0x363530),
            cat_doc_fg: rgb(0xd9b394),

            cat_archive_bg: rgb(0x232320),
            cat_archive_border: rgb(0x363530),
            cat_archive_fg: rgb(0xc3b0d9),

            cat_media_bg: rgb(0x232320),
            cat_media_border: rgb(0x363530),
            cat_media_fg: rgb(0x96ccc4),

            cat_data_bg: rgb(0x232320),
            cat_data_border: rgb(0x363530),
            cat_data_fg: rgb(0x98cba8),

            shadow_card_alpha: 0.0,
            shadow_popover_alpha: 0.35,
            shadow_thumb_alpha: 0.0,
            has_accent_glow: false,
            has_card_border: true,
        },
    }
}
