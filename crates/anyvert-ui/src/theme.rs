//! Anyvert Fluent-inspired dark design system tokens.
//! Single source of truth for palette, elevation, spacing, radii, and component dimensions.

use gpui::{Pixels, Rgba, px, rgb};

/// Surface hierarchy (Windows 11 Fluent dark charcoal neutrals).
pub mod colors {
    use super::*;

    // Backgrounds & surfaces (calm, neutral slate-charcoal)
    pub fn bg_canvas() -> Rgba {
        rgb(0x141519)
    }
    pub fn bg_sidebar() -> Rgba {
        rgb(0x191b20)
    }
    pub fn bg_surface() -> Rgba {
        rgb(0x1f2228)
    }
    pub fn bg_surface_hover() -> Rgba {
        rgb(0x262a32)
    }
    pub fn bg_surface_active() -> Rgba {
        rgb(0x2d323c)
    }
    pub fn bg_row_selected() -> Rgba {
        rgb(0x1d2636)
    }
    pub fn bg_elevated() -> Rgba {
        rgb(0x242831)
    }
    pub fn bg_control() -> Rgba {
        rgb(0x2b303a)
    }
    pub fn bg_control_hover() -> Rgba {
        rgb(0x343a46)
    }

    // Borders & hairlines
    pub fn border_subtle() -> Rgba {
        rgb(0x2a2e37)
    }
    pub fn border_default() -> Rgba {
        rgb(0x343944)
    }
    pub fn border_strong() -> Rgba {
        rgb(0x454c5a)
    }

    // Text hierarchy (WCAG AA contrast on dark surfaces)
    pub fn text_primary() -> Rgba {
        rgb(0xf2f4f8)
    }
    pub fn text_secondary() -> Rgba {
        rgb(0xb4bcc9)
    }
    pub fn text_muted() -> Rgba {
        rgb(0x7c8594)
    }

    // Single primary accent (refined Windows blue)
    pub fn accent() -> Rgba {
        rgb(0x3b82f6)
    }
    pub fn accent_hover() -> Rgba {
        rgb(0x4e8ff7)
    }
    pub fn accent_active() -> Rgba {
        rgb(0x2563eb)
    }
    pub fn accent_soft() -> Rgba {
        rgb(0x1b2b48)
    }
    pub fn accent_text() -> Rgba {
        rgb(0x93c5fd)
    }

    // Semantic statuses (paired always with icon + text label)
    pub fn success() -> Rgba {
        rgb(0x22c55e)
    }
    pub fn success_soft() -> Rgba {
        rgb(0x142c1e)
    }
    pub fn success_text() -> Rgba {
        rgb(0x6ee7a0)
    }

    pub fn warning() -> Rgba {
        rgb(0xeab308)
    }
    pub fn warning_soft() -> Rgba {
        rgb(0x2f2814)
    }
    pub fn warning_text() -> Rgba {
        rgb(0xfcd34d)
    }

    pub fn danger() -> Rgba {
        rgb(0xef4444)
    }
    pub fn danger_hover() -> Rgba {
        rgb(0xf25b5b)
    }
    pub fn danger_soft() -> Rgba {
        rgb(0x331b1d)
    }
    pub fn danger_text() -> Rgba {
        rgb(0xfca5a5)
    }

    pub fn info_soft() -> Rgba {
        rgb(0x1a2638)
    }
    pub fn info_text() -> Rgba {
        rgb(0x93c5fd)
    }

    // Format category subtle tags
    pub fn cat_image_bg() -> Rgba {
        rgb(0x1c2738)
    }
    pub fn cat_image_fg() -> Rgba {
        rgb(0x93c5fd)
    }
    pub fn cat_doc_bg() -> Rgba {
        rgb(0x2d2320)
    }
    pub fn cat_doc_fg() -> Rgba {
        rgb(0xfdba74)
    }
    pub fn cat_archive_bg() -> Rgba {
        rgb(0x262335)
    }
    pub fn cat_archive_fg() -> Rgba {
        rgb(0xc4b5fd)
    }
    pub fn cat_media_bg() -> Rgba {
        rgb(0x192b28)
    }
    pub fn cat_media_fg() -> Rgba {
        rgb(0x5eead4)
    }
    pub fn cat_data_bg() -> Rgba {
        rgb(0x1d2b22)
    }
    pub fn cat_data_fg() -> Rgba {
        rgb(0x86efac)
    }
}

/// Consistent spacing & dimension tokens (4px base grid).
pub mod metrics {
    use super::*;

    pub const SIDEBAR_WIDTH: Pixels = px(208.0);
    pub const BTN_HEIGHT_SM: Pixels = px(28.0);
    pub const BTN_HEIGHT_MD: Pixels = px(32.0);
    pub const CHECKBOX_SIZE: Pixels = px(16.0);
    pub const ICON_XS: Pixels = px(12.0);
    pub const ICON_SM: Pixels = px(14.0);
    pub const ICON_MD: Pixels = px(16.0);
    pub const ICON_LG: Pixels = px(24.0);
    pub const RADIUS_SM: Pixels = px(4.0);
    pub const RADIUS_MD: Pixels = px(6.0);
    pub const RADIUS_LG: Pixels = px(8.0);
    pub const RADIUS_XL: Pixels = px(10.0);
}
