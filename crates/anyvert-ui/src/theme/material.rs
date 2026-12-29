//! Android Material 3 You design language.
//! Tonal surface roles without harsh borders, expressive pill buttons & nav indicators,
//! warm lavender/violet dynamic-inspired palettes for both Light and Dark polarity.

use super::tokens::{
    BackdropKind, ButtonStyle, CardStyle, NavStyle, Palette, ShapeSpec, SliderStyle, ThemeSpec,
    ToggleStyle, TypographySpec,
};
use gpui::{rgb, rgba};

pub fn spec() -> ThemeSpec {
    ThemeSpec {
        nav_style: NavStyle::PillIndicator,
        button_style: ButtonStyle::PillTonal,
        toggle_style: ToggleStyle::Material3,
        slider_style: SliderStyle::Material3,
        card_style: CardStyle::Tonal,
        backdrop: BackdropKind::Opaque,
        typography: TypographySpec {
            font_family: "Segoe UI Variable Text",
            display_family: "Segoe UI Variable Display",
            mono_family: "Cascadia Mono",
            title_size: 22.0,
            heading_size: 14.5,
            body_size: 13.0,
            caption_size: 11.5,
            section_tracking_wide: false,
        },
        shape: ShapeSpec {
            radius_xs: 8.0,
            radius_sm: 12.0,
            radius_md: 16.0,
            radius_lg: 20.0,
            radius_xl: 28.0,
            radius_btn: 999.0,
            radius_pill: 999.0,
            radius_checkbox: 5.0,
            btn_height_sm: 34.0,
            btn_height_md: 38.0,
            control_height: 36.0,
            nav_item_height: 40.0,
            sidebar_width: 228.0,
            inspector_width: 286.0,
            section_gap: 20.0,
            card_padding: 16.0,
        },
        light: Palette {
            is_dark: false,
            // M3 Light tonal surface ramp (surface -> container-low -> container -> container-high)
            bg_window: rgb(0xfef7ff),
            bg_canvas: rgb(0xfef7ff),
            bg_sidebar: rgb(0xf3edf7),
            bg_inspector: rgb(0xf7f2fa),
            bg_surface: rgb(0xf3edf7),
            bg_surface_hover: rgb(0xebe5f0),
            bg_surface_active: rgb(0xe4dde9),
            bg_row_selected: rgb(0xe8def8),
            bg_elevated: rgb(0xece6f0),
            bg_control: rgb(0xe6e0e9),
            bg_control_hover: rgb(0xdcd6e1),
            bg_input: rgb(0xfef7ff),

            border_subtle: rgba(0x79747e18),
            border_default: rgb(0xcac4d0),
            border_strong: rgb(0x79747e),
            border_popover: rgba(0x79747e33),
            border_specular: rgba(0x79747e28),

            text_primary: rgb(0x1d1b20),
            text_secondary: rgb(0x49454f),
            text_muted: rgb(0x6d6873),
            text_disabled: rgb(0x9a94a0),

            accent: rgb(0x6750a4),
            accent_bright: rgb(0x7c64bd),
            accent_hover: rgb(0x5c4696),
            accent_active: rgb(0x4f3a85),
            on_accent: rgb(0xffffff),
            accent_soft: rgb(0xeaddff),
            accent_soft_hover: rgb(0xdfd0fa),
            accent_border: rgb(0xb49ee6),
            accent_text: rgb(0x4f378b),
            focus_ring: rgb(0x6750a4),

            nav_active_bg: rgb(0xe8def8),
            nav_active_fg: rgb(0x1d192b),
            nav_badge_bg: rgb(0xd6cae8),
            nav_badge_fg: rgb(0x2d2444),

            knob_on: rgb(0xffffff),
            knob_off: rgb(0x79747e),

            success: rgb(0x1e6e48),
            success_soft: rgb(0xd8f3e3),
            success_border: rgba(0x1e6e4838),
            success_text: rgb(0x124d31),

            warning_soft: rgb(0xffefc7),
            warning_border: rgba(0x8d5b0038),
            warning_text: rgb(0x6e4700),

            danger: rgb(0xb3261e),
            danger_hover: rgb(0x9c2019),
            danger_active: rgb(0x871b15),
            on_danger: rgb(0xffffff),
            danger_soft: rgb(0xf9dedc),
            danger_border: rgba(0xb3261e38),
            danger_text: rgb(0x8c1d18),

            cat_image_bg: rgb(0xd8e8ff),
            cat_image_border: rgba(0x005ac128),
            cat_image_fg: rgb(0x004a9f),

            cat_doc_bg: rgb(0xffdfd0),
            cat_doc_border: rgba(0x9a460028),
            cat_doc_fg: rgb(0x7a3500),

            cat_archive_bg: rgb(0xeaddff),
            cat_archive_border: rgba(0x6750a428),
            cat_archive_fg: rgb(0x4f378b),

            cat_media_bg: rgb(0xcdf0ec),
            cat_media_border: rgba(0x006a6428),
            cat_media_fg: rgb(0x00504b),

            cat_data_bg: rgb(0xd7f2dc),
            cat_data_border: rgba(0x1b6d3428),
            cat_data_fg: rgb(0x145326),

            shadow_card_alpha: 0.04,
            shadow_popover_alpha: 0.14,
            shadow_thumb_alpha: 0.2,
            has_accent_glow: false,
            has_card_border: false,
        },
        dark: Palette {
            is_dark: true,
            // M3 Dark tonal surface ramp
            bg_window: rgb(0x141218),
            bg_canvas: rgb(0x141218),
            bg_sidebar: rgb(0x1d1b20),
            bg_inspector: rgb(0x1d1b20),
            bg_surface: rgb(0x211f26),
            bg_surface_hover: rgb(0x2b2930),
            bg_surface_active: rgb(0x36343b),
            bg_row_selected: rgb(0x4a4458),
            bg_elevated: rgb(0x2b2930),
            bg_control: rgb(0x36343b),
            bg_control_hover: rgb(0x424048),
            bg_input: rgb(0x1b1920),

            border_subtle: rgba(0x938f9922),
            border_default: rgb(0x49454f),
            border_strong: rgb(0x938f99),
            border_popover: rgba(0xd0bcff33),
            border_specular: rgba(0xd0bcff38),

            text_primary: rgb(0xe6e0e9),
            text_secondary: rgb(0xcac4d0),
            text_muted: rgb(0x9a94a3),
            text_disabled: rgb(0x6d6875),

            accent: rgb(0xd0bcff),
            accent_bright: rgb(0xdfd0ff),
            accent_hover: rgb(0xd9c9ff),
            accent_active: rgb(0xbca3f5),
            on_accent: rgb(0x381e72),
            accent_soft: rgb(0x4f378b),
            accent_soft_hover: rgb(0x5c429e),
            accent_border: rgb(0x9a82db),
            accent_text: rgb(0xeaddff),
            focus_ring: rgb(0xd0bcff),

            nav_active_bg: rgb(0x4a4458),
            nav_active_fg: rgb(0xe8def8),
            nav_badge_bg: rgb(0x625b71),
            nav_badge_fg: rgb(0xf2ecff),

            knob_on: rgb(0x381e72),
            knob_off: rgb(0x938f99),

            success: rgb(0x7fdca0),
            success_soft: rgb(0x1e3828),
            success_border: rgba(0x7fdca038),
            success_text: rgb(0xb2f2c8),

            warning_soft: rgb(0x3f2e12),
            warning_border: rgba(0xf8cf7038),
            warning_text: rgb(0xfae09b),

            danger: rgb(0xf2b8b5),
            danger_hover: rgb(0xf7cac7),
            danger_active: rgb(0xe5a29e),
            on_danger: rgb(0x601410),
            danger_soft: rgb(0x5a1d1a),
            danger_border: rgba(0xf2b8b538),
            danger_text: rgb(0xf9dedc),

            cat_image_bg: rgb(0x1f3654),
            cat_image_border: rgba(0x9ecaff24),
            cat_image_fg: rgb(0xc2dfff),

            cat_doc_bg: rgb(0x472c1a),
            cat_doc_border: rgba(0xffb68a24),
            cat_doc_fg: rgb(0xffd6bc),

            cat_archive_bg: rgb(0x3b2d59),
            cat_archive_border: rgba(0xd0bcff24),
            cat_archive_fg: rgb(0xeaddff),

            cat_media_bg: rgb(0x173c3b),
            cat_media_border: rgba(0x77dbd424),
            cat_media_fg: rgb(0xb3eee9),

            cat_data_bg: rgb(0x1e3927),
            cat_data_border: rgba(0x88dda024),
            cat_data_fg: rgb(0xbaf0c8),

            shadow_card_alpha: 0.14,
            shadow_popover_alpha: 0.36,
            shadow_thumb_alpha: 0.28,
            has_accent_glow: false,
            has_card_border: false,
        },
    }
}
