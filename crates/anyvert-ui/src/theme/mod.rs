//! AnyVerto multi-theme design system.
//! Provides 5 genuinely distinct visual design languages, each with hand-tuned Light and Dark
//! palettes, independent appearance polarity (`Light`, `Dark`, `System`), typography, shape tokens,
//! interaction geometry, elevation, and native Windows backdrop material hints.

pub mod apple_glass;
pub mod material;
pub mod minimalist;
pub mod obsidian;
pub mod tokens;
pub mod windows;

pub use tokens::{
    BackdropKind, ButtonStyle, CardStyle, NavStyle, Palette, ShapeSpec, SliderStyle, ThemeSpec,
    ToggleStyle, TypographySpec,
};

use anyvert_app::{AppearanceMode, ThemePreset};
use gpui::{
    BoxShadow, Pixels, Rgba, WindowAppearance, WindowBackgroundAppearance, hsla, point, px,
};
use std::sync::atomic::{AtomicU8, Ordering};

/// Packed theme state: `preset_idx (0..=4) * 2 + is_dark (0..=1)`.
static ACTIVE_SLOT: AtomicU8 = AtomicU8::new(3); // Default: NativeWindows (1) * 2 + dark (1)

const fn preset_index(preset: ThemePreset) -> u8 {
    match preset {
        ThemePreset::Obsidian => 0,
        ThemePreset::NativeWindows => 1,
        ThemePreset::Material3You => 2,
        ThemePreset::AppleGlass => 3,
        ThemePreset::Minimalist => 4,
    }
}

/// Resolves whether the UI should render in dark polarity given user setting + OS appearance.
#[inline]
pub fn resolve_is_dark(mode: AppearanceMode, os_appearance: WindowAppearance) -> bool {
    match mode {
        AppearanceMode::Light => false,
        AppearanceMode::Dark => true,
        AppearanceMode::System => matches!(
            os_appearance,
            WindowAppearance::Dark | WindowAppearance::VibrantDark
        ),
    }
}

/// Sets the active theme preset and resolved polarity for O(1) rendering lookups.
pub fn set_active_theme(preset: ThemePreset, is_dark: bool) {
    let slot = preset_index(preset) * 2 + u8::from(is_dark);
    ACTIVE_SLOT.store(slot, Ordering::Relaxed);
}

#[inline]
pub fn active_is_dark() -> bool {
    (ACTIVE_SLOT.load(Ordering::Relaxed) & 1) == 1
}

/// Returns `true` when the Apple Liquid Glass design language is active.
#[inline]
pub fn is_glass() -> bool {
    (ACTIVE_SLOT.load(Ordering::Relaxed) >> 1) == 3
}

/// Returns the active five-tier `GlassMaterials` resolved for the current Light/Dark polarity.
#[inline]
pub fn glass() -> apple_glass::GlassMaterials {
    apple_glass::materials(active_is_dark())
}

/// Returns the complete `ThemeSpec` for any `ThemePreset` (used for live previews too).
pub fn spec_for(preset: ThemePreset) -> ThemeSpec {
    match preset {
        ThemePreset::Obsidian => obsidian::spec(),
        ThemePreset::NativeWindows => windows::spec(),
        ThemePreset::Material3You => material::spec(),
        ThemePreset::AppleGlass => apple_glass::spec(),
        ThemePreset::Minimalist => minimalist::spec(),
    }
}

/// Returns the active `ThemeSpec`.
#[inline]
pub fn spec() -> ThemeSpec {
    let idx = ACTIVE_SLOT.load(Ordering::Relaxed) >> 1;
    match idx {
        0 => obsidian::spec(),
        1 => windows::spec(),
        2 => material::spec(),
        3 => apple_glass::spec(),
        4 => minimalist::spec(),
        _ => windows::spec(),
    }
}

/// Returns the active resolved `Palette` (already adjusted for Light/Dark polarity).
#[inline]
pub fn palette() -> Palette {
    *spec().palette(active_is_dark())
}

#[inline]
pub fn typography() -> TypographySpec {
    spec().typography
}

#[inline]
pub fn shape() -> ShapeSpec {
    spec().shape
}

#[inline]
pub fn nav_style() -> NavStyle {
    spec().nav_style
}

#[inline]
pub fn button_style() -> ButtonStyle {
    spec().button_style
}

#[inline]
pub fn toggle_style() -> ToggleStyle {
    spec().toggle_style
}

#[inline]
pub fn slider_style() -> SliderStyle {
    spec().slider_style
}

#[inline]
pub fn card_style() -> CardStyle {
    spec().card_style
}

/// Maps the active design language's backdrop preference to GPUI's native window backdrop API.
pub fn window_background_appearance() -> WindowBackgroundAppearance {
    match spec().backdrop {
        BackdropKind::Opaque => WindowBackgroundAppearance::Opaque,
        BackdropKind::Mica => WindowBackgroundAppearance::MicaBackdrop,
        BackdropKind::Blurred => WindowBackgroundAppearance::Blurred,
    }
}

/// Semantic color accessors resolved from the active `(ThemePreset, is_dark)`.
pub mod colors {
    use super::*;

    #[inline]
    pub fn bg_window() -> Rgba {
        palette().bg_window
    }
    #[inline]
    pub fn bg_canvas() -> Rgba {
        palette().bg_canvas
    }
    #[inline]
    pub fn bg_sidebar() -> Rgba {
        palette().bg_sidebar
    }
    #[inline]
    pub fn bg_inspector() -> Rgba {
        palette().bg_inspector
    }
    #[inline]
    pub fn bg_surface() -> Rgba {
        palette().bg_surface
    }
    #[inline]
    pub fn bg_surface_hover() -> Rgba {
        palette().bg_surface_hover
    }
    #[inline]
    pub fn bg_surface_active() -> Rgba {
        palette().bg_surface_active
    }
    #[inline]
    pub fn bg_row_selected() -> Rgba {
        palette().bg_row_selected
    }
    #[inline]
    pub fn bg_elevated() -> Rgba {
        palette().bg_elevated
    }
    #[inline]
    pub fn bg_control() -> Rgba {
        palette().bg_control
    }
    #[inline]
    pub fn bg_control_hover() -> Rgba {
        palette().bg_control_hover
    }
    #[inline]
    pub fn bg_input() -> Rgba {
        palette().bg_input
    }

    #[inline]
    pub fn border_subtle() -> Rgba {
        palette().border_subtle
    }
    #[inline]
    pub fn border_default() -> Rgba {
        palette().border_default
    }
    #[inline]
    pub fn border_strong() -> Rgba {
        palette().border_strong
    }
    #[inline]
    pub fn border_popover() -> Rgba {
        palette().border_popover
    }
    #[inline]
    pub fn border_specular() -> Rgba {
        palette().border_specular
    }

    #[inline]
    pub fn text_primary() -> Rgba {
        palette().text_primary
    }
    #[inline]
    pub fn text_secondary() -> Rgba {
        palette().text_secondary
    }
    #[inline]
    pub fn text_muted() -> Rgba {
        palette().text_muted
    }
    #[inline]
    pub fn text_disabled() -> Rgba {
        palette().text_disabled
    }

    #[inline]
    pub fn accent() -> Rgba {
        palette().accent
    }
    #[inline]
    pub fn accent_bright() -> Rgba {
        palette().accent_bright
    }
    #[inline]
    pub fn accent_hover() -> Rgba {
        palette().accent_hover
    }
    #[inline]
    pub fn accent_active() -> Rgba {
        palette().accent_active
    }
    #[inline]
    pub fn on_accent() -> Rgba {
        palette().on_accent
    }
    #[inline]
    pub fn accent_soft() -> Rgba {
        palette().accent_soft
    }
    #[inline]
    pub fn accent_soft_hover() -> Rgba {
        palette().accent_soft_hover
    }
    #[inline]
    pub fn accent_border() -> Rgba {
        palette().accent_border
    }
    #[inline]
    pub fn accent_text() -> Rgba {
        palette().accent_text
    }
    #[inline]
    pub fn focus_ring() -> Rgba {
        palette().focus_ring
    }

    #[inline]
    pub fn nav_active_bg() -> Rgba {
        palette().nav_active_bg
    }
    #[inline]
    pub fn nav_active_fg() -> Rgba {
        palette().nav_active_fg
    }
    #[inline]
    pub fn nav_badge_bg() -> Rgba {
        palette().nav_badge_bg
    }
    #[inline]
    pub fn nav_badge_fg() -> Rgba {
        palette().nav_badge_fg
    }

    #[inline]
    pub fn knob_on() -> Rgba {
        palette().knob_on
    }
    #[inline]
    pub fn knob_off() -> Rgba {
        palette().knob_off
    }

    #[inline]
    pub fn success() -> Rgba {
        palette().success
    }
    #[inline]
    pub fn success_soft() -> Rgba {
        palette().success_soft
    }
    #[inline]
    pub fn success_border() -> Rgba {
        palette().success_border
    }
    #[inline]
    pub fn success_text() -> Rgba {
        palette().success_text
    }

    #[inline]
    pub fn warning_soft() -> Rgba {
        palette().warning_soft
    }
    #[inline]
    pub fn warning_border() -> Rgba {
        palette().warning_border
    }
    #[inline]
    pub fn warning_text() -> Rgba {
        palette().warning_text
    }

    #[inline]
    pub fn danger() -> Rgba {
        palette().danger
    }
    #[inline]
    pub fn danger_hover() -> Rgba {
        palette().danger_hover
    }
    #[inline]
    pub fn danger_active() -> Rgba {
        palette().danger_active
    }
    #[inline]
    pub fn on_danger() -> Rgba {
        palette().on_danger
    }
    #[inline]
    pub fn danger_soft() -> Rgba {
        palette().danger_soft
    }
    #[inline]
    pub fn danger_border() -> Rgba {
        palette().danger_border
    }
    #[inline]
    pub fn danger_text() -> Rgba {
        palette().danger_text
    }

    #[inline]
    pub fn info_soft() -> Rgba {
        palette().accent_soft
    }
    #[inline]
    pub fn info_border() -> Rgba {
        palette().accent_border
    }
    #[inline]
    pub fn info_text() -> Rgba {
        palette().accent_text
    }

    #[inline]
    pub fn cat_image_bg() -> Rgba {
        palette().cat_image_bg
    }
    #[inline]
    pub fn cat_image_border() -> Rgba {
        palette().cat_image_border
    }
    #[inline]
    pub fn cat_image_fg() -> Rgba {
        palette().cat_image_fg
    }

    #[inline]
    pub fn cat_doc_bg() -> Rgba {
        palette().cat_doc_bg
    }
    #[inline]
    pub fn cat_doc_border() -> Rgba {
        palette().cat_doc_border
    }
    #[inline]
    pub fn cat_doc_fg() -> Rgba {
        palette().cat_doc_fg
    }

    #[inline]
    pub fn cat_archive_bg() -> Rgba {
        palette().cat_archive_bg
    }
    #[inline]
    pub fn cat_archive_border() -> Rgba {
        palette().cat_archive_border
    }
    #[inline]
    pub fn cat_archive_fg() -> Rgba {
        palette().cat_archive_fg
    }

    #[inline]
    pub fn cat_media_bg() -> Rgba {
        palette().cat_media_bg
    }
    #[inline]
    pub fn cat_media_border() -> Rgba {
        palette().cat_media_border
    }
    #[inline]
    pub fn cat_media_fg() -> Rgba {
        palette().cat_media_fg
    }

    #[inline]
    pub fn cat_data_bg() -> Rgba {
        palette().cat_data_bg
    }
    #[inline]
    pub fn cat_data_border() -> Rgba {
        palette().cat_data_border
    }
    #[inline]
    pub fn cat_data_fg() -> Rgba {
        palette().cat_data_fg
    }
}

/// Elevation shadows dynamically calibrated per design language and polarity.
pub mod shadows {
    use super::*;

    pub fn popover() -> Vec<BoxShadow> {
        let alpha = palette().shadow_popover_alpha;
        if alpha <= 0.001 {
            return Vec::new();
        }
        vec![
            BoxShadow {
                color: hsla(0.0, 0.0, 0.0, alpha),
                offset: point(px(0.0), px(10.0)),
                blur_radius: px(24.0),
                spread_radius: px(-4.0),
                inset: false,
            },
            BoxShadow {
                color: hsla(0.0, 0.0, 0.0, alpha * 0.45),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(6.0),
                spread_radius: px(0.0),
                inset: false,
            },
        ]
    }

    pub fn card() -> Vec<BoxShadow> {
        let alpha = palette().shadow_card_alpha;
        if alpha <= 0.001 {
            return Vec::new();
        }
        vec![BoxShadow {
            color: hsla(0.0, 0.0, 0.0, alpha),
            offset: point(px(0.0), px(1.5)),
            blur_radius: px(6.0),
            spread_radius: px(-1.0),
            inset: false,
        }]
    }

    pub fn accent_glow() -> Vec<BoxShadow> {
        let p = palette();
        if !p.has_accent_glow {
            return Vec::new();
        }
        vec![BoxShadow {
            color: hsla(
                225.0 / 360.0,
                0.7,
                0.58,
                if p.is_dark { 0.24 } else { 0.14 },
            ),
            offset: point(px(0.0), px(3.0)),
            blur_radius: px(10.0),
            spread_radius: px(-2.0),
            inset: false,
        }]
    }

    pub fn thumb() -> Vec<BoxShadow> {
        let alpha = palette().shadow_thumb_alpha;
        if alpha <= 0.001 {
            return Vec::new();
        }
        vec![BoxShadow {
            color: hsla(0.0, 0.0, 0.0, alpha),
            offset: point(px(0.0), px(1.0)),
            blur_radius: px(3.0),
            spread_radius: px(0.0),
            inset: false,
        }]
    }
}

/// Dynamic layout & dimension tokens resolved from the active design language.
pub mod metrics {
    use super::*;

    #[inline]
    pub fn sidebar_width() -> Pixels {
        px(shape().sidebar_width)
    }
    #[inline]
    pub fn inspector_width() -> Pixels {
        px(shape().inspector_width)
    }
    #[inline]
    pub fn btn_height_sm() -> Pixels {
        px(shape().btn_height_sm)
    }
    #[inline]
    pub fn btn_height_md() -> Pixels {
        px(shape().btn_height_md)
    }
    #[inline]
    pub fn control_height() -> Pixels {
        px(shape().control_height)
    }
    #[inline]
    pub fn nav_item_height() -> Pixels {
        px(shape().nav_item_height)
    }
    #[inline]
    pub fn radius_xs() -> Pixels {
        px(shape().radius_xs)
    }
    #[inline]
    pub fn radius_sm() -> Pixels {
        px(shape().radius_sm)
    }
    #[inline]
    pub fn radius_md() -> Pixels {
        px(shape().radius_md)
    }
    #[inline]
    pub fn radius_lg() -> Pixels {
        px(shape().radius_lg)
    }
    #[inline]
    pub fn radius_xl() -> Pixels {
        px(shape().radius_xl)
    }
    #[inline]
    pub fn radius_btn() -> Pixels {
        px(shape().radius_btn)
    }
    #[inline]
    pub fn radius_pill() -> Pixels {
        px(shape().radius_pill)
    }
    #[inline]
    pub fn radius_checkbox() -> Pixels {
        px(shape().radius_checkbox)
    }
    #[inline]
    pub fn section_gap() -> Pixels {
        px(shape().section_gap)
    }
    #[inline]
    pub fn card_padding() -> Pixels {
        px(shape().card_padding)
    }

    pub const CHECKBOX_SIZE: Pixels = px(16.0);
    pub const ICON_XS: Pixels = px(12.0);
    pub const ICON_SM: Pixels = px(14.0);
    pub const ICON_MD: Pixels = px(16.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    static TEST_THEME_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn all_five_themes_resolve_cleanly_in_light_and_dark_modes() {
        let _guard = TEST_THEME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        for preset in ThemePreset::ALL {
            for is_dark in [false, true] {
                set_active_theme(*preset, is_dark);
                assert_eq!(active_is_dark(), is_dark);
                let pal = palette();
                assert_ne!(pal.bg_canvas, pal.text_primary);
                assert_ne!(pal.accent, pal.bg_canvas);
                let _ = window_background_appearance();
            }
        }
        assert!(resolve_is_dark(
            AppearanceMode::Dark,
            WindowAppearance::Light
        ));
        assert!(!resolve_is_dark(
            AppearanceMode::Light,
            WindowAppearance::Dark
        ));
        assert!(resolve_is_dark(
            AppearanceMode::System,
            WindowAppearance::Dark
        ));
        // Reset default slot
        set_active_theme(ThemePreset::default(), true);
    }

    fn rel_luminance(c: Rgba) -> f32 {
        let lin = |ch: f32| {
            if ch <= 0.03928 {
                ch / 12.92
            } else {
                ((ch + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
    }

    fn wcag_contrast(fg: Rgba, bg: Rgba) -> f32 {
        let l1 = rel_luminance(fg);
        let l2 = rel_luminance(bg);
        let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }

    fn blend_over(fg: Rgba, bg: Rgba) -> Rgba {
        let a = fg.a;
        Rgba {
            r: fg.r * a + bg.r * (1.0 - a),
            g: fg.g * a + bg.g * (1.0 - a),
            b: fg.b * a + bg.b * (1.0 - a),
            a: 1.0,
        }
    }

    #[test]
    fn q5_all_themes_maintain_accessible_text_contrast_and_polarity_separation() {
        let _guard = TEST_THEME_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        for preset in ThemePreset::ALL {
            set_active_theme(*preset, false);
            let light = palette();
            set_active_theme(*preset, true);
            let dark = palette();

            let light_bg = blend_over(light.bg_canvas, light.bg_window);
            let dark_bg = blend_over(dark.bg_canvas, dark.bg_window);
            assert!(
                rel_luminance(light_bg) > rel_luminance(dark_bg),
                "{preset:?}: Light background must be brighter than Dark background"
            );
            for (mode, pal, eff_bg) in [("Light", light, light_bg), ("Dark", dark, dark_bg)] {
                let ratio = wcag_contrast(pal.text_primary, eff_bg);
                assert!(
                    ratio >= 4.5,
                    "{preset:?} {mode} primary text contrast too low: {ratio:.2}"
                );
            }
        }
        set_active_theme(ThemePreset::default(), true);
    }
}
