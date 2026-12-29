//! Anyvert dynamic multi-theme design system.
//! Supports 5 live-switching visual design languages:
//! - Obsidian Dark (signature dark slate & electric indigo)
//! - Native Windows (Win11 Fluent / WinUI style)
//! - Material 3 You (Android Jetpack expressive tonal palette)
//! - Apple Glass (translucent layered frosted glassmorphism)
//! - Minimalist (clean light paper & graphite ink)

use anyvert_app::ThemePreset;
use gpui::{BoxShadow, Pixels, Rgba, hsla, point, px, rgb, rgba};
use std::sync::atomic::{AtomicU8, Ordering};

static ACTIVE_THEME: AtomicU8 = AtomicU8::new(0);

pub fn set_active_theme(preset: ThemePreset) {
    let idx = match preset {
        ThemePreset::Obsidian => 0,
        ThemePreset::NativeWindows => 1,
        ThemePreset::Material3You => 2,
        ThemePreset::AppleGlass => 3,
        ThemePreset::Minimalist => 4,
    };
    ACTIVE_THEME.store(idx, Ordering::Relaxed);
}

/// Returns the active theme index (`0..=4`) for compact match dispatch.
#[inline]
fn t() -> u8 {
    ACTIVE_THEME.load(Ordering::Relaxed)
}

/// Surface, border, text, accent, and category palette tokens resolved from the active theme.
pub mod colors {
    use super::*;

    // Layered surfaces (deep-to-elevated)
    pub fn bg_canvas() -> Rgba {
        match t() {
            1 => rgb(0x1c1c1e),    // Native Windows Mica-dark
            2 => rgb(0x141218),    // Material 3 You dark surface
            3 => rgba(0x0b1020f2), // Apple Glass deep translucent navy
            4 => rgb(0xf6f7f9),    // Minimalist light paper
            _ => rgb(0x0c0e13),    // Obsidian
        }
    }
    pub fn bg_sidebar() -> Rgba {
        match t() {
            1 => rgb(0x202022),
            2 => rgb(0x1d1b20),
            3 => rgba(0x131a2ec8),
            4 => rgb(0xffffff),
            _ => rgb(0x10131a),
        }
    }
    pub fn bg_inspector() -> Rgba {
        match t() {
            1 => rgb(0x202022),
            2 => rgb(0x1d1b20),
            3 => rgba(0x131a2ec8),
            4 => rgb(0xffffff),
            _ => rgb(0x10131a),
        }
    }
    pub fn bg_surface() -> Rgba {
        match t() {
            1 => rgb(0x27272a),
            2 => rgb(0x211f26),
            3 => rgba(0xffffff14),
            4 => rgb(0xffffff),
            _ => rgb(0x151922),
        }
    }
    pub fn bg_surface_hover() -> Rgba {
        match t() {
            1 => rgb(0x2f2f33),
            2 => rgb(0x2b2930),
            3 => rgba(0xffffff1e),
            4 => rgb(0xf1f3f6),
            _ => rgb(0x1b202b),
        }
    }
    pub fn bg_surface_active() -> Rgba {
        match t() {
            1 => rgb(0x36363b),
            2 => rgb(0x36343b),
            3 => rgba(0xffffff28),
            4 => rgb(0xe7ebf0),
            _ => rgb(0x212736),
        }
    }
    pub fn bg_row_selected() -> Rgba {
        match t() {
            1 => rgba(0x0078d424),
            2 => rgba(0xd0bcff24),
            3 => rgba(0x0a84ff24),
            4 => rgba(0x18181b12),
            _ => rgba(0x4f7cff16),
        }
    }
    pub fn bg_elevated() -> Rgba {
        match t() {
            1 => rgb(0x2b2b2f),
            2 => rgb(0x2b2930),
            3 => rgba(0x1c2540e8),
            4 => rgb(0xffffff),
            _ => rgb(0x181c26),
        }
    }
    pub fn bg_control() -> Rgba {
        match t() {
            1 => rgb(0x323236),
            2 => rgb(0x332d41),
            3 => rgba(0xffffff1c),
            4 => rgb(0xeef0f3),
            _ => rgb(0x1f2431),
        }
    }
    pub fn bg_control_hover() -> Rgba {
        match t() {
            1 => rgb(0x3d3d42),
            2 => rgb(0x403950),
            3 => rgba(0xffffff28),
            4 => rgb(0xe3e6eb),
            _ => rgb(0x272d3d),
        }
    }
    pub fn bg_input() -> Rgba {
        match t() {
            1 => rgb(0x1f1f22),
            2 => rgb(0x1a1820),
            3 => rgba(0x00000044),
            4 => rgb(0xf4f5f7),
            _ => rgb(0x11141c),
        }
    }

    // Hairline borders
    pub fn border_subtle() -> Rgba {
        match t() {
            1 => rgba(0xffffff12),
            2 => rgba(0xe6e0e914),
            3 => rgba(0xffffff22),
            4 => rgba(0x11182712),
            _ => rgba(0xffffff0d),
        }
    }
    pub fn border_default() -> Rgba {
        match t() {
            1 => rgba(0xffffff1c),
            2 => rgba(0x938f9940),
            3 => rgba(0xffffff30),
            4 => rgba(0x1118271f),
            _ => rgba(0xffffff16),
        }
    }
    pub fn border_strong() -> Rgba {
        match t() {
            1 => rgba(0xffffff2c),
            2 => rgba(0x938f9966),
            3 => rgba(0xffffff42),
            4 => rgba(0x11182733),
            _ => rgba(0xffffff26),
        }
    }
    pub fn border_popover() -> Rgba {
        match t() {
            1 => rgba(0xffffff22),
            2 => rgba(0xd0bcff30),
            3 => rgba(0xffffff38),
            4 => rgba(0x1118271f),
            _ => rgba(0xffffff1c),
        }
    }

    // Text hierarchy
    pub fn text_primary() -> Rgba {
        match t() {
            1 => rgb(0xffffff),
            2 => rgb(0xe6e0e9),
            3 => rgb(0xf5f7ff),
            4 => rgb(0x111827),
            _ => rgb(0xf4f6fb),
        }
    }
    pub fn text_secondary() -> Rgba {
        match t() {
            1 => rgb(0xc8c8cc),
            2 => rgb(0xcac4d0),
            3 => rgb(0xc7d2ee),
            4 => rgb(0x4b5563),
            _ => rgb(0xb6bfd0),
        }
    }
    pub fn text_muted() -> Rgba {
        match t() {
            1 => rgb(0x929298),
            2 => rgb(0x938f99),
            3 => rgb(0x8e9bb8),
            4 => rgb(0x6b7280),
            _ => rgb(0x768096),
        }
    }

    // Primary accent
    pub fn accent() -> Rgba {
        match t() {
            1 => rgb(0x0078d4), // Windows Fluent blue
            2 => rgb(0x8b6fe8), // Material 3 You expressive violet
            3 => rgb(0x0a84ff), // Apple system blue
            4 => rgb(0x18181b), // Minimalist graphite
            _ => rgb(0x4f7cff), // Obsidian indigo-blue
        }
    }
    pub fn accent_bright() -> Rgba {
        match t() {
            1 => rgb(0x2899f5),
            2 => rgb(0xd0bcff),
            3 => rgb(0x409cff),
            4 => rgb(0x27272a),
            _ => rgb(0x638dff),
        }
    }
    pub fn accent_hover() -> Rgba {
        match t() {
            1 => rgb(0x1a86d9),
            2 => rgb(0x9b82f0),
            3 => rgb(0x2e96ff),
            4 => rgb(0x27272a),
            _ => rgb(0x5d87ff),
        }
    }
    pub fn accent_active() -> Rgba {
        match t() {
            1 => rgb(0x0066b4),
            2 => rgb(0x7559d4),
            3 => rgb(0x0070e0),
            4 => rgb(0x09090b),
            _ => rgb(0x3a66e8),
        }
    }
    pub fn accent_soft() -> Rgba {
        match t() {
            1 => rgba(0x0078d426),
            2 => rgba(0xd0bcff26),
            3 => rgba(0x0a84ff28),
            4 => rgba(0x18181b0f),
            _ => rgba(0x4f7cff1f),
        }
    }
    pub fn accent_soft_hover() -> Rgba {
        match t() {
            1 => rgba(0x0078d438),
            2 => rgba(0xd0bcff38),
            3 => rgba(0x0a84ff38),
            4 => rgba(0x18181b1a),
            _ => rgba(0x4f7cff2e),
        }
    }
    pub fn accent_border() -> Rgba {
        match t() {
            1 => rgba(0x0078d477),
            2 => rgba(0xd0bcff66),
            3 => rgba(0x0a84ff77),
            4 => rgba(0x18181b38),
            _ => rgba(0x4f7cff66),
        }
    }
    pub fn accent_text() -> Rgba {
        match t() {
            1 => rgb(0x60cdff),
            2 => rgb(0xd0bcff),
            3 => rgb(0x70b8ff),
            4 => rgb(0x18181b),
            _ => rgb(0x9cb8ff),
        }
    }

    // Semantic statuses (paired with icon + text label)
    pub fn success() -> Rgba {
        if t() == 4 {
            rgb(0x15803d)
        } else {
            rgb(0x22c55e)
        }
    }
    pub fn success_soft() -> Rgba {
        if t() == 4 {
            rgba(0x15803d14)
        } else {
            rgba(0x22c55e1c)
        }
    }
    pub fn success_border() -> Rgba {
        if t() == 4 {
            rgba(0x15803d38)
        } else {
            rgba(0x22c55e44)
        }
    }
    pub fn success_text() -> Rgba {
        if t() == 4 {
            rgb(0x166534)
        } else {
            rgb(0x6ee7a0)
        }
    }

    pub fn warning_soft() -> Rgba {
        if t() == 4 {
            rgba(0xb4530914)
        } else {
            rgba(0xf59e0b1c)
        }
    }
    pub fn warning_border() -> Rgba {
        if t() == 4 {
            rgba(0xb4530938)
        } else {
            rgba(0xf59e0b44)
        }
    }
    pub fn warning_text() -> Rgba {
        if t() == 4 {
            rgb(0x92400e)
        } else {
            rgb(0xfcd34d)
        }
    }

    pub fn danger() -> Rgba {
        if t() == 4 {
            rgb(0xdc2626)
        } else {
            rgb(0xef4444)
        }
    }
    pub fn danger_hover() -> Rgba {
        rgb(0xf55c5c)
    }
    pub fn danger_soft() -> Rgba {
        if t() == 4 {
            rgba(0xdc262614)
        } else {
            rgba(0xef44441f)
        }
    }
    pub fn danger_border() -> Rgba {
        if t() == 4 {
            rgba(0xdc262638)
        } else {
            rgba(0xef44444c)
        }
    }
    pub fn danger_text() -> Rgba {
        if t() == 4 {
            rgb(0x991b1b)
        } else {
            rgb(0xfca5a5)
        }
    }

    pub fn info_soft() -> Rgba {
        accent_soft()
    }
    pub fn info_border() -> Rgba {
        accent_border()
    }
    pub fn info_text() -> Rgba {
        accent_text()
    }

    // Category icon tile colors
    pub fn cat_image_bg() -> Rgba {
        rgba(0x3b82f61e)
    }
    pub fn cat_image_border() -> Rgba {
        rgba(0x3b82f638)
    }
    pub fn cat_image_fg() -> Rgba {
        if t() == 4 {
            rgb(0x1d4ed8)
        } else {
            rgb(0x7eb6ff)
        }
    }

    pub fn cat_doc_bg() -> Rgba {
        rgba(0xf973161e)
    }
    pub fn cat_doc_border() -> Rgba {
        rgba(0xf9731638)
    }
    pub fn cat_doc_fg() -> Rgba {
        if t() == 4 {
            rgb(0xc2410c)
        } else {
            rgb(0xfdba74)
        }
    }

    pub fn cat_archive_bg() -> Rgba {
        rgba(0xa855f71e)
    }
    pub fn cat_archive_border() -> Rgba {
        rgba(0xa855f738)
    }
    pub fn cat_archive_fg() -> Rgba {
        if t() == 4 {
            rgb(0x7e22ce)
        } else {
            rgb(0xd8b4fe)
        }
    }

    pub fn cat_media_bg() -> Rgba {
        rgba(0x14b8a61e)
    }
    pub fn cat_media_border() -> Rgba {
        rgba(0x14b8a638)
    }
    pub fn cat_media_fg() -> Rgba {
        if t() == 4 {
            rgb(0x0f766e)
        } else {
            rgb(0x5eead4)
        }
    }

    pub fn cat_data_bg() -> Rgba {
        rgba(0x22c55e1e)
    }
    pub fn cat_data_border() -> Rgba {
        rgba(0x22c55e38)
    }
    pub fn cat_data_fg() -> Rgba {
        if t() == 4 {
            rgb(0x15803d)
        } else {
            rgb(0x86efac)
        }
    }
}

/// Elevation shadows for floating popovers, thumbs, and primary CTAs.
pub mod shadows {
    use super::*;

    pub fn popover() -> Vec<BoxShadow> {
        let alpha = if t() == 4 { 0.16 } else { 0.55 };
        vec![
            BoxShadow {
                color: hsla(0.0, 0.0, 0.0, alpha),
                offset: point(px(0.0), px(12.0)),
                blur_radius: px(28.0),
                spread_radius: px(-4.0),
                inset: false,
            },
            BoxShadow {
                color: hsla(0.0, 0.0, 0.0, alpha * 0.55),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(8.0),
                spread_radius: px(0.0),
                inset: false,
            },
        ]
    }

    pub fn card() -> Vec<BoxShadow> {
        let alpha = match t() {
            3 => 0.34,
            4 => 0.06,
            _ => 0.22,
        };
        vec![BoxShadow {
            color: hsla(0.0, 0.0, 0.0, alpha),
            offset: point(px(0.0), px(2.0)),
            blur_radius: px(8.0),
            spread_radius: px(-2.0),
            inset: false,
        }]
    }

    pub fn accent_glow() -> Vec<BoxShadow> {
        if t() == 4 {
            return Vec::new();
        }
        vec![BoxShadow {
            color: hsla(225.0 / 360.0, 1.0, 0.62, 0.28),
            offset: point(px(0.0), px(4.0)),
            blur_radius: px(14.0),
            spread_radius: px(-2.0),
            inset: false,
        }]
    }

    pub fn thumb() -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: hsla(0.0, 0.0, 0.0, if t() == 4 { 0.22 } else { 0.45 }),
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
