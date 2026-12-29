//! Obsidian Dark design language — sophisticated developer-tool aesthetic.
//! Slate surface hierarchy, restrained indigo accent, crisp 6px/8px radii, zero loud glows.
//! Full custom Light and Dark palettes.

use super::tokens::{
    BackdropKind, ButtonStyle, CardStyle, NavStyle, Palette, ShapeSpec, SliderStyle, ThemeSpec,
    ToggleStyle, TypographySpec,
};
use gpui::{rgb, rgba};

pub fn spec() -> ThemeSpec {
    ThemeSpec {
        nav_style: NavStyle::SubtleHighlight,
        button_style: ButtonStyle::CrispFlat,
        toggle_style: ToggleStyle::Compact,
        slider_style: SliderStyle::Compact,
        card_style: CardStyle::Hairline,
        backdrop: BackdropKind::Opaque,
        typography: TypographySpec {
            font_family: "Segoe UI",
            display_family: "Segoe UI",
            mono_family: "Cascadia Code",
            title_size: 19.0,
            heading_size: 13.5,
            body_size: 12.0,
            caption_size: 11.0,
            section_tracking_wide: true,
        },
        shape: ShapeSpec {
            radius_xs: 4.0,
            radius_sm: 5.0,
            radius_md: 6.0,
            radius_lg: 8.0,
            radius_xl: 10.0,
            radius_btn: 6.0,
            radius_pill: 999.0,
            radius_checkbox: 4.0,
            btn_height_sm: 28.0,
            btn_height_md: 32.0,
            control_height: 30.0,
            nav_item_height: 32.0,
            sidebar_width: 216.0,
            inspector_width: 276.0,
            section_gap: 16.0,
            card_padding: 12.0,
        },
        light: Palette {
            is_dark: false,
            bg_window: rgb(0xf6f7f9),
            bg_canvas: rgb(0xf6f7f9),
            bg_sidebar: rgb(0xedf0f5),
            bg_inspector: rgb(0xf2f4f8),
            bg_surface: rgb(0xffffff),
            bg_surface_hover: rgb(0xf3f5f8),
            bg_surface_active: rgb(0xe7ebf2),
            bg_row_selected: rgba(0x4e5bc712),
            bg_elevated: rgb(0xffffff),
            bg_control: rgb(0xf0f2f6),
            bg_control_hover: rgb(0xe4e8ef),
            bg_input: rgb(0xf8f9fb),

            border_subtle: rgb(0xe5e8ee),
            border_default: rgb(0xd4d9e3),
            border_strong: rgb(0xbac2d0),
            border_popover: rgb(0xcbd2de),
            border_specular: rgba(0xffffffaa),

            text_primary: rgb(0x181c24),
            text_secondary: rgb(0x4a5263),
            text_muted: rgb(0x6d768a),
            text_disabled: rgb(0x9ca4b3),

            accent: rgb(0x4e5bc7),
            accent_bright: rgb(0x5e6bd6),
            accent_hover: rgb(0x4551b5),
            accent_active: rgb(0x3b469e),
            on_accent: rgb(0xffffff),
            accent_soft: rgba(0x4e5bc714),
            accent_soft_hover: rgba(0x4e5bc722),
            accent_border: rgba(0x4e5bc74d),
            accent_text: rgb(0x3f4cae),
            focus_ring: rgb(0x4e5bc7),

            nav_active_bg: rgb(0xe1e5ef),
            nav_active_fg: rgb(0x181c24),
            nav_badge_bg: rgb(0xd8dde8),
            nav_badge_fg: rgb(0x424a5c),

            knob_on: rgb(0xffffff),
            knob_off: rgb(0xffffff),

            success: rgb(0x1f8854),
            success_soft: rgba(0x1f885414),
            success_border: rgba(0x1f885438),
            success_text: rgb(0x176d42),

            warning_soft: rgba(0xb4530914),
            warning_border: rgba(0xb4530938),
            warning_text: rgb(0x8e4207),

            danger: rgb(0xc93b3b),
            danger_hover: rgb(0xb53232),
            danger_active: rgb(0x9b2828),
            on_danger: rgb(0xffffff),
            danger_soft: rgba(0xc93b3b14),
            danger_border: rgba(0xc93b3b38),
            danger_text: rgb(0x9e2a2a),

            cat_image_bg: rgba(0x3b6fd814),
            cat_image_border: rgba(0x3b6fd830),
            cat_image_fg: rgb(0x2a58b8),

            cat_doc_bg: rgba(0xc96c2a14),
            cat_doc_border: rgba(0xc96c2a30),
            cat_doc_fg: rgb(0xa3521a),

            cat_archive_bg: rgba(0x7e4fd114),
            cat_archive_border: rgba(0x7e4fd130),
            cat_archive_fg: rgb(0x6439b0),

            cat_media_bg: rgba(0x1b8f8214),
            cat_media_border: rgba(0x1b8f8230),
            cat_media_fg: rgb(0x127065),

            cat_data_bg: rgba(0x2c8a4b14),
            cat_data_border: rgba(0x2c8a4b30),
            cat_data_fg: rgb(0x1f6e39),

            shadow_card_alpha: 0.05,
            shadow_popover_alpha: 0.16,
            shadow_thumb_alpha: 0.22,
            has_accent_glow: false,
            has_card_border: true,
        },
        dark: Palette {
            is_dark: true,
            bg_window: rgb(0x0f1218),
            bg_canvas: rgb(0x0f1218),
            bg_sidebar: rgb(0x131720),
            bg_inspector: rgb(0x131720),
            bg_surface: rgb(0x181c26),
            bg_surface_hover: rgb(0x1e2431),
            bg_surface_active: rgb(0x252c3c),
            bg_row_selected: rgba(0x5e6ad21a),
            bg_elevated: rgb(0x1c212e),
            bg_control: rgb(0x212736),
            bg_control_hover: rgb(0x2a3144),
            bg_input: rgb(0x12161f),

            border_subtle: rgb(0x222836),
            border_default: rgb(0x2c3446),
            border_strong: rgb(0x3c465d),
            border_popover: rgb(0x353e54),
            border_specular: rgba(0xffffff1c),

            text_primary: rgb(0xedf0f6),
            text_secondary: rgb(0xadb6c8),
            text_muted: rgb(0x788299),
            text_disabled: rgb(0x525b70),

            accent: rgb(0x5e6ad2),
            accent_bright: rgb(0x737fe0),
            accent_hover: rgb(0x6b77db),
            accent_active: rgb(0x4d58bf),
            on_accent: rgb(0xffffff),
            accent_soft: rgba(0x5e6ad224),
            accent_soft_hover: rgba(0x5e6ad236),
            accent_border: rgba(0x5e6ad26b),
            accent_text: rgb(0xa3adf5),
            focus_ring: rgb(0x7a86e8),

            nav_active_bg: rgb(0x202636),
            nav_active_fg: rgb(0xf4f6fb),
            nav_badge_bg: rgba(0x5e6ad22b),
            nav_badge_fg: rgb(0xb0b8f7),

            knob_on: rgb(0xffffff),
            knob_off: rgb(0x98a2b8),

            success: rgb(0x34a86e),
            success_soft: rgba(0x34a86e1c),
            success_border: rgba(0x34a86e44),
            success_text: rgb(0x6ad69e),

            warning_soft: rgba(0xd99b261c),
            warning_border: rgba(0xd99b2644),
            warning_text: rgb(0xf2c96b),

            danger: rgb(0xd44b4b),
            danger_hover: rgb(0xe05a5a),
            danger_active: rgb(0xb83a3a),
            on_danger: rgb(0xffffff),
            danger_soft: rgba(0xd44b4b1f),
            danger_border: rgba(0xd44b4b4c),
            danger_text: rgb(0xf59d9d),

            cat_image_bg: rgba(0x5c8ef01a),
            cat_image_border: rgba(0x5c8ef036),
            cat_image_fg: rgb(0x8db2f7),

            cat_doc_bg: rgba(0xe0894a1a),
            cat_doc_border: rgba(0xe0894a36),
            cat_doc_fg: rgb(0xf2b17e),

            cat_archive_bg: rgba(0x9f7ce81a),
            cat_archive_border: rgba(0x9f7ce836),
            cat_archive_fg: rgb(0xc3abfa),

            cat_media_bg: rgba(0x38b2a61a),
            cat_media_border: rgba(0x38b2a636),
            cat_media_fg: rgb(0x70d4ca),

            cat_data_bg: rgba(0x4cb8761a),
            cat_data_border: rgba(0x4cb87636),
            cat_data_fg: rgb(0x82d9a2),

            shadow_card_alpha: 0.24,
            shadow_popover_alpha: 0.52,
            shadow_thumb_alpha: 0.4,
            has_accent_glow: false,
            has_card_border: true,
        },
    }
}
