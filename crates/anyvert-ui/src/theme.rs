//! Anyvert modern Obsidian dark design system tokens.
//! Layered dark neutrals, translucent hairline borders, crisp shadows, and refined indigo-blue accent.

use gpui::{BoxShadow, Pixels, Rgba, hsla, point, px, rgb, rgba};

/// Surface hierarchy (deep obsidian canvas, elevated slate cards, translucent hairlines).
pub mod colors {
    use super::*;

    // Layered surfaces (deep-to-elevated)
    pub fn bg_canvas() -> Rgba {
        rgb(0x0c0e13)
    }
    pub fn bg_sidebar() -> Rgba {
        rgb(0x10131a)
    }
    pub fn bg_inspector() -> Rgba {
        rgb(0x10131a)
    }
    pub fn bg_surface() -> Rgba {
        rgb(0x151922)
    }
    pub fn bg_surface_hover() -> Rgba {
        rgb(0x1b202b)
    }
    pub fn bg_surface_active() -> Rgba {
        rgb(0x212736)
    }
    pub fn bg_row_selected() -> Rgba {
        rgba(0x4f7cff16)
    }
    pub fn bg_elevated() -> Rgba {
        rgb(0x181c26)
    }
    pub fn bg_control() -> Rgba {
        rgb(0x1f2431)
    }
    pub fn bg_control_hover() -> Rgba {
        rgb(0x272d3d)
    }
    pub fn bg_input() -> Rgba {
        rgb(0x11141c)
    }

    // Translucent hairline borders (crisp on dark surfaces without muddy box soup)
    pub fn border_subtle() -> Rgba {
        rgba(0xffffff0d)
    }
    pub fn border_default() -> Rgba {
        rgba(0xffffff16)
    }
    pub fn border_strong() -> Rgba {
        rgba(0xffffff26)
    }
    pub fn border_popover() -> Rgba {
        rgba(0xffffff1c)
    }

    // Text hierarchy
    pub fn text_primary() -> Rgba {
        rgb(0xf4f6fb)
    }
    pub fn text_secondary() -> Rgba {
        rgb(0xb6bfd0)
    }
    pub fn text_muted() -> Rgba {
        rgb(0x768096)
    }

    // Primary accent (refined electric indigo-blue)
    pub fn accent() -> Rgba {
        rgb(0x4f7cff)
    }
    pub fn accent_bright() -> Rgba {
        rgb(0x638dff)
    }
    pub fn accent_hover() -> Rgba {
        rgb(0x5d87ff)
    }
    pub fn accent_active() -> Rgba {
        rgb(0x3a66e8)
    }
    pub fn accent_soft() -> Rgba {
        rgba(0x4f7cff1f)
    }
    pub fn accent_soft_hover() -> Rgba {
        rgba(0x4f7cff2e)
    }
    pub fn accent_border() -> Rgba {
        rgba(0x4f7cff66)
    }
    pub fn accent_text() -> Rgba {
        rgb(0x9cb8ff)
    }

    // Semantic statuses (always paired with icon + text label)
    pub fn success() -> Rgba {
        rgb(0x22c55e)
    }
    pub fn success_soft() -> Rgba {
        rgba(0x22c55e1c)
    }
    pub fn success_border() -> Rgba {
        rgba(0x22c55e44)
    }
    pub fn success_text() -> Rgba {
        rgb(0x6ee7a0)
    }

    pub fn warning_soft() -> Rgba {
        rgba(0xf59e0b1c)
    }
    pub fn warning_border() -> Rgba {
        rgba(0xf59e0b44)
    }
    pub fn warning_text() -> Rgba {
        rgb(0xfcd34d)
    }

    pub fn danger() -> Rgba {
        rgb(0xef4444)
    }
    pub fn danger_hover() -> Rgba {
        rgb(0xf55c5c)
    }
    pub fn danger_soft() -> Rgba {
        rgba(0xef44441f)
    }
    pub fn danger_border() -> Rgba {
        rgba(0xef44444c)
    }
    pub fn danger_text() -> Rgba {
        rgb(0xfca5a5)
    }

    pub fn info_soft() -> Rgba {
        rgba(0x4f7cff1f)
    }
    pub fn info_border() -> Rgba {
        rgba(0x4f7cff4c)
    }
    pub fn info_text() -> Rgba {
        rgb(0x9cb8ff)
    }

    // Category icon tile colors (subtle tinted surface + crisp matching border + icon fg)
    pub fn cat_image_bg() -> Rgba {
        rgba(0x3b82f61e)
    }
    pub fn cat_image_border() -> Rgba {
        rgba(0x3b82f638)
    }
    pub fn cat_image_fg() -> Rgba {
        rgb(0x7eb6ff)
    }

    pub fn cat_doc_bg() -> Rgba {
        rgba(0xf973161e)
    }
    pub fn cat_doc_border() -> Rgba {
        rgba(0xf9731638)
    }
    pub fn cat_doc_fg() -> Rgba {
        rgb(0xfdba74)
    }

    pub fn cat_archive_bg() -> Rgba {
        rgba(0xa855f71e)
    }
    pub fn cat_archive_border() -> Rgba {
        rgba(0xa855f738)
    }
    pub fn cat_archive_fg() -> Rgba {
        rgb(0xd8b4fe)
    }

    pub fn cat_media_bg() -> Rgba {
        rgba(0x14b8a61e)
    }
    pub fn cat_media_border() -> Rgba {
        rgba(0x14b8a638)
    }
    pub fn cat_media_fg() -> Rgba {
        rgb(0x5eead4)
    }

    pub fn cat_data_bg() -> Rgba {
        rgba(0x22c55e1e)
    }
    pub fn cat_data_border() -> Rgba {
        rgba(0x22c55e38)
    }
    pub fn cat_data_fg() -> Rgba {
        rgb(0x86efac)
    }
}

/// Elevation shadows for floating popovers, thumbs, and primary CTAs.
pub mod shadows {
    use super::*;

    pub fn popover() -> Vec<BoxShadow> {
        vec![
            BoxShadow {
                color: hsla(0.0, 0.0, 0.0, 0.55),
                offset: point(px(0.0), px(12.0)),
                blur_radius: px(28.0),
                spread_radius: px(-4.0),
                inset: false,
            },
            BoxShadow {
                color: hsla(0.0, 0.0, 0.0, 0.35),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(8.0),
                spread_radius: px(0.0),
                inset: false,
            },
        ]
    }

    pub fn card() -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: hsla(0.0, 0.0, 0.0, 0.22),
            offset: point(px(0.0), px(2.0)),
            blur_radius: px(8.0),
            spread_radius: px(-2.0),
            inset: false,
        }]
    }

    pub fn accent_glow() -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: hsla(225.0 / 360.0, 1.0, 0.62, 0.32),
            offset: point(px(0.0), px(4.0)),
            blur_radius: px(14.0),
            spread_radius: px(-2.0),
            inset: false,
        }]
    }

    pub fn thumb() -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: hsla(0.0, 0.0, 0.0, 0.45),
            offset: point(px(0.0), px(1.0)),
            blur_radius: px(4.0),
            spread_radius: px(0.0),
            inset: false,
        }]
    }
}

/// Consistent spacing & dimension tokens (4px base grid).
pub mod metrics {
    use super::*;

    pub const SIDEBAR_WIDTH: Pixels = px(214.0);
    pub const INSPECTOR_WIDTH: Pixels = px(276.0);
    pub const BTN_HEIGHT_SM: Pixels = px(30.0);
    pub const BTN_HEIGHT_MD: Pixels = px(34.0);
    pub const CONTROL_HEIGHT: Pixels = px(32.0);
    pub const CHECKBOX_SIZE: Pixels = px(16.0);
    pub const ICON_XS: Pixels = px(12.0);
    pub const ICON_SM: Pixels = px(14.0);
    pub const ICON_MD: Pixels = px(16.0);
    pub const RADIUS_SM: Pixels = px(6.0);
    pub const RADIUS_MD: Pixels = px(8.0);
    pub const RADIUS_LG: Pixels = px(10.0);
    pub const RADIUS_XL: Pixels = px(14.0);
}
