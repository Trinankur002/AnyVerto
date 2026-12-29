//! Apple-inspired Liquid Glass design language.
//! Five-tier semantic glass material system (Background, Secondary, Primary, Floating, Interactive)
//! with GPU-native SDF inset specular highlights, directional edge reflections, subtle ambient
//! lighting pools, and carefully engineered Light and Dark palettes.
//!
//! Technical note: GPUI 0.3 on Windows supports `WindowBackgroundAppearance::Blurred` for desktop
//! blur behind the window, and does not expose per-element backdrop-filter sampling or refraction
//! shaders. In-window optical depth is achieved via layered translucent gradients, analytical SDF
//! ambient lighting, inset specular edge highlights, and calibrated material densities.

use super::tokens::{
    BackdropKind, ButtonStyle, CardStyle, NavStyle, Palette, ShapeSpec, SliderStyle, ThemeSpec,
    ToggleStyle, TypographySpec,
};
use gpui::{BoxShadow, Hsla, Rgba, hsla, point, px, rgb, rgba};

/// Semantic five-tier Liquid Glass material definition for a single polarity (Light or Dark).
#[derive(Debug, Clone, Copy)]
pub struct GlassMaterials {
    // Tier 1: Background environmental canvas
    pub bg_base_top: Rgba,
    pub bg_base_bottom: Rgba,
    pub ambient_light_a: Hsla,
    pub ambient_light_b: Hsla,
    pub ambient_light_c: Hsla,

    // Tier 2: Secondary glass (floating sidebar & inspector rails)
    pub secondary_top: Rgba,
    pub secondary_bottom: Rgba,
    pub secondary_border: Rgba,
    pub secondary_rim_top: Hsla,
    pub secondary_rim_bottom: Hsla,
    pub secondary_shadow: Hsla,

    // Tier 3: Primary glass (main cards, queue rows, settings sections)
    pub primary_top: Rgba,
    pub primary_bottom: Rgba,
    pub primary_hover_top: Rgba,
    pub primary_hover_bottom: Rgba,
    pub primary_selected_top: Rgba,
    pub primary_selected_bottom: Rgba,
    pub primary_border: Rgba,
    pub primary_selected_border: Rgba,
    pub primary_rim_top: Hsla,
    pub primary_rim_bottom: Hsla,
    pub primary_shadow: Hsla,

    // Tier 4: Floating glass (menus, popovers, floating dock, banners, dialogs)
    pub floating_top: Rgba,
    pub floating_bottom: Rgba,
    pub floating_border: Rgba,
    pub floating_rim_top: Hsla,
    pub floating_rim_bottom: Hsla,
    pub floating_shadow_key: Hsla,
    pub floating_shadow_ambient: Hsla,

    // Tier 5: Interactive glass (buttons, active nav capsule, segmented thumb, inputs)
    pub interactive_top: Rgba,
    pub interactive_bottom: Rgba,
    pub interactive_hover_top: Rgba,
    pub interactive_hover_bottom: Rgba,
    pub interactive_border: Rgba,
    pub interactive_rim_top: Hsla,

    pub nav_pill_top: Rgba,
    pub nav_pill_bottom: Rgba,
    pub nav_pill_border: Rgba,
    pub nav_pill_rim_top: Hsla,
    pub nav_pill_shadow: Hsla,

    pub accent_btn_top: Rgba,
    pub accent_btn_bottom: Rgba,
    pub accent_btn_hover_top: Rgba,
    pub accent_btn_hover_bottom: Rgba,
    pub accent_btn_rim_top: Hsla,
    pub accent_btn_rim_bottom: Hsla,
    pub accent_btn_shadow: Hsla,
}

impl GlassMaterials {
    pub fn secondary_shadows(&self) -> Vec<BoxShadow> {
        vec![
            // Soft outer grounding shadow
            BoxShadow {
                color: self.secondary_shadow,
                offset: point(px(0.0), px(10.0)),
                blur_radius: px(28.0),
                spread_radius: px(-8.0),
                inset: false,
            },
            // Top liquid specular edge highlight
            BoxShadow {
                color: self.secondary_rim_top,
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(0.5),
                spread_radius: px(0.0),
                inset: true,
            },
            // Subtle bottom internal refraction shade
            BoxShadow {
                color: self.secondary_rim_bottom,
                offset: point(px(0.0), px(-1.0)),
                blur_radius: px(1.0),
                spread_radius: px(0.0),
                inset: true,
            },
        ]
    }

    pub fn primary_shadows(&self) -> Vec<BoxShadow> {
        vec![
            BoxShadow {
                color: self.primary_shadow,
                offset: point(px(0.0), px(4.0)),
                blur_radius: px(16.0),
                spread_radius: px(-4.0),
                inset: false,
            },
            BoxShadow {
                color: self.primary_rim_top,
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(0.5),
                spread_radius: px(0.0),
                inset: true,
            },
            BoxShadow {
                color: self.primary_rim_bottom,
                offset: point(px(0.0), px(-1.0)),
                blur_radius: px(1.0),
                spread_radius: px(0.0),
                inset: true,
            },
        ]
    }

    pub fn floating_shadows(&self) -> Vec<BoxShadow> {
        vec![
            // Key elevation shadow
            BoxShadow {
                color: self.floating_shadow_key,
                offset: point(px(0.0), px(14.0)),
                blur_radius: px(34.0),
                spread_radius: px(-6.0),
                inset: false,
            },
            // Close ambient contact shadow
            BoxShadow {
                color: self.floating_shadow_ambient,
                offset: point(px(0.0), px(3.0)),
                blur_radius: px(10.0),
                spread_radius: px(-1.0),
                inset: false,
            },
            // Crisp top specular reflection
            BoxShadow {
                color: self.floating_rim_top,
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(0.5),
                spread_radius: px(0.0),
                inset: true,
            },
            // Subtle inner bottom rim
            BoxShadow {
                color: self.floating_rim_bottom,
                offset: point(px(0.0), px(-1.0)),
                blur_radius: px(1.0),
                spread_radius: px(0.0),
                inset: true,
            },
        ]
    }

    pub fn nav_pill_shadows(&self) -> Vec<BoxShadow> {
        vec![
            BoxShadow {
                color: self.nav_pill_shadow,
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(8.0),
                spread_radius: px(-2.0),
                inset: false,
            },
            BoxShadow {
                color: self.nav_pill_rim_top,
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(0.5),
                spread_radius: px(0.0),
                inset: true,
            },
        ]
    }

    pub fn interactive_shadows(&self) -> Vec<BoxShadow> {
        vec![
            BoxShadow {
                color: self.primary_shadow,
                offset: point(px(0.0), px(1.5)),
                blur_radius: px(4.0),
                spread_radius: px(-1.0),
                inset: false,
            },
            BoxShadow {
                color: self.interactive_rim_top,
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(0.5),
                spread_radius: px(0.0),
                inset: true,
            },
        ]
    }

    pub fn accent_btn_shadows(&self) -> Vec<BoxShadow> {
        vec![
            BoxShadow {
                color: self.accent_btn_shadow,
                offset: point(px(0.0), px(4.0)),
                blur_radius: px(12.0),
                spread_radius: px(-3.0),
                inset: false,
            },
            BoxShadow {
                color: self.accent_btn_rim_top,
                offset: point(px(0.0), px(1.0)),
                blur_radius: px(0.5),
                spread_radius: px(0.0),
                inset: true,
            },
            BoxShadow {
                color: self.accent_btn_rim_bottom,
                offset: point(px(0.0), px(-1.0)),
                blur_radius: px(1.5),
                spread_radius: px(0.0),
                inset: true,
            },
        ]
    }
}

pub fn materials(is_dark: bool) -> GlassMaterials {
    if is_dark {
        GlassMaterials {
            // Deep obsidian-sapphire studio backdrop (restrained, non-neon)
            bg_base_top: rgba(0x101829e6),
            bg_base_bottom: rgba(0x0b101ce8),
            ambient_light_a: hsla(214.0 / 360.0, 0.56, 0.46, 0.16), // Soft steel-blue top-left wash
            ambient_light_b: hsla(246.0 / 360.0, 0.42, 0.44, 0.13), // Quiet twilight-indigo right pool
            ambient_light_c: hsla(196.0 / 360.0, 0.44, 0.40, 0.09), // Faint arctic-slate bottom lift

            // Secondary glass (floating sidebar & inspector panes)
            secondary_top: rgba(0x1d273cb8),
            secondary_bottom: rgba(0x141b2cc4),
            secondary_border: rgba(0xffffff22),
            secondary_rim_top: hsla(0.0, 0.0, 1.0, 0.24),
            secondary_rim_bottom: hsla(220.0 / 360.0, 0.30, 0.05, 0.28),
            secondary_shadow: hsla(222.0 / 360.0, 0.45, 0.02, 0.44),

            // Primary glass (content cards & queue rows)
            primary_top: rgba(0xffffff14),
            primary_bottom: rgba(0xffffff09),
            primary_hover_top: rgba(0xffffff1e),
            primary_hover_bottom: rgba(0xffffff10),
            primary_selected_top: rgba(0x3a9bff24),
            primary_selected_bottom: rgba(0x0a84ff12),
            primary_border: rgba(0xffffff1c),
            primary_selected_border: rgba(0x64b5ff72),
            primary_rim_top: hsla(0.0, 0.0, 1.0, 0.22),
            primary_rim_bottom: hsla(220.0 / 360.0, 0.35, 0.04, 0.22),
            primary_shadow: hsla(222.0 / 360.0, 0.50, 0.02, 0.30),

            // Floating glass (menus, popovers, floating bottom dock, banners)
            floating_top: rgba(0x232f48e2),
            floating_bottom: rgba(0x161f32e8),
            floating_border: rgba(0xffffff2c),
            floating_rim_top: hsla(0.0, 0.0, 1.0, 0.30),
            floating_rim_bottom: hsla(220.0 / 360.0, 0.30, 0.04, 0.30),
            floating_shadow_key: hsla(222.0 / 360.0, 0.55, 0.02, 0.56),
            floating_shadow_ambient: hsla(222.0 / 360.0, 0.50, 0.02, 0.32),

            // Interactive glass
            interactive_top: rgba(0xffffff1b),
            interactive_bottom: rgba(0xffffff0f),
            interactive_hover_top: rgba(0xffffff26),
            interactive_hover_bottom: rgba(0xffffff18),
            interactive_border: rgba(0xffffff22),
            interactive_rim_top: hsla(0.0, 0.0, 1.0, 0.28),

            nav_pill_top: rgba(0xffffff26),
            nav_pill_bottom: rgba(0xffffff14),
            nav_pill_border: rgba(0xffffff2e),
            nav_pill_rim_top: hsla(0.0, 0.0, 1.0, 0.36),
            nav_pill_shadow: hsla(222.0 / 360.0, 0.45, 0.02, 0.30),

            accent_btn_top: rgb(0x2d96ff),
            accent_btn_bottom: rgb(0x006fe6),
            accent_btn_hover_top: rgb(0x45a3ff),
            accent_btn_hover_bottom: rgb(0x0a7eff),
            accent_btn_rim_top: hsla(0.0, 0.0, 1.0, 0.42),
            accent_btn_rim_bottom: hsla(212.0 / 360.0, 1.0, 0.25, 0.35),
            accent_btn_shadow: hsla(211.0 / 360.0, 0.90, 0.45, 0.34),
        }
    } else {
        GlassMaterials {
            // Luminous porcelain-sky daylight backdrop
            bg_base_top: rgba(0xe8eef8e6),
            bg_base_bottom: rgba(0xdbe3f0e8),
            ambient_light_a: hsla(210.0 / 360.0, 0.68, 0.72, 0.30), // Soft sky daylight wash
            ambient_light_b: hsla(236.0 / 360.0, 0.48, 0.78, 0.24), // Quiet cool-lavender tint
            ambient_light_c: hsla(194.0 / 360.0, 0.45, 0.80, 0.20), // Delicate pearl-cyan lower glow

            // Secondary glass (floating translucent white rails)
            secondary_top: rgba(0xffffffb8),
            secondary_bottom: rgba(0xf3f6fca4),
            secondary_border: rgba(0x0f172a14),
            secondary_rim_top: hsla(0.0, 0.0, 1.0, 0.92),
            secondary_rim_bottom: hsla(216.0 / 360.0, 0.22, 0.55, 0.14),
            secondary_shadow: hsla(216.0 / 360.0, 0.28, 0.25, 0.10),

            // Primary glass (clean white-frosted cards with soft depth + delicate edge definition)
            primary_top: rgba(0xffffffd4),
            primary_bottom: rgba(0xf7f9fdb2),
            primary_hover_top: rgba(0xffffffec),
            primary_hover_bottom: rgba(0xfafcffd6),
            primary_selected_top: rgba(0xe8f2fff0),
            primary_selected_bottom: rgba(0xdcebffd8),
            primary_border: rgba(0x0f172a14),
            primary_selected_border: rgba(0x007aff68),
            primary_rim_top: hsla(0.0, 0.0, 1.0, 0.96),
            primary_rim_bottom: hsla(216.0 / 360.0, 0.22, 0.52, 0.10),
            primary_shadow: hsla(216.0 / 360.0, 0.26, 0.28, 0.09),

            // Floating glass (higher opacity for razor-sharp foreground legibility)
            floating_top: rgba(0xfffffff2),
            floating_bottom: rgba(0xf4f7fce6),
            floating_border: rgba(0x0f172a16),
            floating_rim_top: hsla(0.0, 0.0, 1.0, 0.98),
            floating_rim_bottom: hsla(216.0 / 360.0, 0.22, 0.50, 0.12),
            floating_shadow_key: hsla(216.0 / 360.0, 0.30, 0.20, 0.18),
            floating_shadow_ambient: hsla(216.0 / 360.0, 0.24, 0.22, 0.09),

            // Interactive glass
            interactive_top: rgba(0xffffffe6),
            interactive_bottom: rgba(0xf1f4fa9e),
            interactive_hover_top: rgba(0xffffffff),
            interactive_hover_bottom: rgba(0xf7f9fdd8),
            interactive_border: rgba(0x0f172a18),
            interactive_rim_top: hsla(0.0, 0.0, 1.0, 0.96),

            nav_pill_top: rgba(0xffffffff),
            nav_pill_bottom: rgba(0xf5f8fed9),
            nav_pill_border: rgba(0x0f172a12),
            nav_pill_rim_top: hsla(0.0, 0.0, 1.0, 1.0),
            nav_pill_shadow: hsla(216.0 / 360.0, 0.28, 0.22, 0.12),

            accent_btn_top: rgb(0x2e93ff),
            accent_btn_bottom: rgb(0x006ce6),
            accent_btn_hover_top: rgb(0x45a0ff),
            accent_btn_hover_bottom: rgb(0x0078fa),
            accent_btn_rim_top: hsla(0.0, 0.0, 1.0, 0.52),
            accent_btn_rim_bottom: hsla(214.0 / 360.0, 1.0, 0.32, 0.26),
            accent_btn_shadow: hsla(212.0 / 360.0, 0.85, 0.45, 0.26),
        }
    }
}

pub fn spec() -> ThemeSpec {
    ThemeSpec {
        nav_style: NavStyle::GlassCapsule,
        button_style: ButtonStyle::GlassTint,
        toggle_style: ToggleStyle::Apple,
        slider_style: SliderStyle::Apple,
        card_style: CardStyle::Glass,
        backdrop: BackdropKind::Blurred,
        typography: TypographySpec {
            font_family: "Segoe UI Variable Text",
            display_family: "Segoe UI Variable Display",
            mono_family: "Cascadia Mono",
            title_size: 21.0,
            heading_size: 13.5,
            body_size: 12.5,
            caption_size: 11.2,
            section_tracking_wide: false,
        },
        shape: ShapeSpec {
            radius_xs: 7.0,
            radius_sm: 9.0,
            radius_md: 12.0,
            radius_lg: 16.0,
            radius_xl: 20.0,
            radius_btn: 999.0, // Signature macOS Tahoe / visionOS capsule controls
            radius_pill: 999.0,
            radius_checkbox: 6.0,
            btn_height_sm: 30.0,
            btn_height_md: 34.0,
            control_height: 32.0,
            nav_item_height: 36.0,
            sidebar_width: 220.0,
            inspector_width: 280.0,
            section_gap: 18.0,
            card_padding: 14.0,
        },
        light: Palette {
            is_dark: false,
            bg_window: rgba(0xe4ecf7d9),
            bg_canvas: rgba(0x00000000),
            bg_sidebar: rgba(0xffffff9e),
            bg_inspector: rgba(0xffffffa8),
            bg_surface: rgba(0xffffffc4),
            bg_surface_hover: rgba(0xffffffe2),
            bg_surface_active: rgba(0xfffffff2),
            bg_row_selected: rgba(0x007aff16),
            bg_elevated: rgba(0xffffffec),
            bg_control: rgba(0xffffffba),
            bg_control_hover: rgba(0xffffffe6),
            bg_input: rgba(0x0f172a0a),

            border_subtle: rgba(0x0f172a12),
            border_default: rgba(0x0f172a1c),
            border_strong: rgba(0x0f172a2e),
            border_popover: rgba(0x0f172a18),
            border_specular: rgba(0xffffffdb),

            text_primary: rgb(0x13161f),
            text_secondary: rgb(0x3f4759),
            text_muted: rgb(0x5f687c),
            text_disabled: rgb(0x8e96a8),

            accent: rgb(0x007aff),
            accent_bright: rgb(0x3596ff),
            accent_hover: rgb(0x006ce6),
            accent_active: rgb(0x005ec9),
            on_accent: rgb(0xffffff),
            accent_soft: rgba(0x007aff18),
            accent_soft_hover: rgba(0x007aff26),
            accent_border: rgba(0x007aff50),
            accent_text: rgb(0x005fcc),
            focus_ring: rgba(0x007aff99),

            nav_active_bg: rgba(0xfffffff0),
            nav_active_fg: rgb(0x005fcc),
            nav_badge_bg: rgba(0x007aff1a),
            nav_badge_fg: rgb(0x0058c2),

            knob_on: rgb(0xffffff),
            knob_off: rgb(0xffffff),

            success: rgb(0x218a3d),
            success_soft: rgba(0x218a3d1a),
            success_border: rgba(0x218a3d38),
            success_text: rgb(0x17682c),

            warning_soft: rgba(0xc271001a),
            warning_border: rgba(0xc2710038),
            warning_text: rgb(0x8c5000),

            danger: rgb(0xd70015),
            danger_hover: rgb(0xc20013),
            danger_active: rgb(0xa80010),
            on_danger: rgb(0xffffff),
            danger_soft: rgba(0xd7001516),
            danger_border: rgba(0xd7001538),
            danger_text: rgb(0xa60010),

            cat_image_bg: rgba(0x007aff1a),
            cat_image_border: rgba(0xffffffcc),
            cat_image_fg: rgb(0x005fcc),

            cat_doc_bg: rgba(0xff95001a),
            cat_doc_border: rgba(0xffffffcc),
            cat_doc_fg: rgb(0xb35b00),

            cat_archive_bg: rgba(0xaf52de1a),
            cat_archive_border: rgba(0xffffffcc),
            cat_archive_fg: rgb(0x7c2bab),

            cat_media_bg: rgba(0x30b0c71a),
            cat_media_border: rgba(0xffffffcc),
            cat_media_fg: rgb(0x087085),

            cat_data_bg: rgba(0x34c7591a),
            cat_data_border: rgba(0xffffffcc),
            cat_data_fg: rgb(0x1a7e34),

            shadow_card_alpha: 0.08,
            shadow_popover_alpha: 0.18,
            shadow_thumb_alpha: 0.22,
            has_accent_glow: false,
            has_card_border: true,
        },
        dark: Palette {
            is_dark: true,
            bg_window: rgba(0x0d1322e0),
            bg_canvas: rgba(0x00000000),
            bg_sidebar: rgba(0x192338ba),
            bg_inspector: rgba(0x192338ba),
            bg_surface: rgba(0xffffff12),
            bg_surface_hover: rgba(0xffffff1c),
            bg_surface_active: rgba(0xffffff26),
            bg_row_selected: rgba(0x3a9bff20),
            bg_elevated: rgba(0x1f2b44ea),
            bg_control: rgba(0xffffff16),
            bg_control_hover: rgba(0xffffff22),
            bg_input: rgba(0x070b1448),

            border_subtle: rgba(0xffffff16),
            border_default: rgba(0xffffff22),
            border_strong: rgba(0xffffff36),
            border_popover: rgba(0xffffff2e),
            border_specular: rgba(0xffffff2e),

            text_primary: rgb(0xf5f8ff),
            text_secondary: rgb(0xcbd5ec),
            text_muted: rgb(0x909ebb),
            text_disabled: rgb(0x64718d),

            accent: rgb(0x0a84ff),
            accent_bright: rgb(0x45a3ff),
            accent_hover: rgb(0x2894ff),
            accent_active: rgb(0x0070e0),
            on_accent: rgb(0xffffff),
            accent_soft: rgba(0x0a84ff28),
            accent_soft_hover: rgba(0x0a84ff38),
            accent_border: rgba(0x64b5ff6e),
            accent_text: rgb(0x7cc2ff),
            focus_ring: rgba(0x64b5ffaa),

            nav_active_bg: rgba(0xffffff20),
            nav_active_fg: rgb(0xffffff),
            nav_badge_bg: rgba(0x0a84ff36),
            nav_badge_fg: rgb(0xb0d9ff),

            knob_on: rgb(0xffffff),
            knob_off: rgb(0xf2f4f8),

            success: rgb(0x30d158),
            success_soft: rgba(0x30d1581e),
            success_border: rgba(0x30d15844),
            success_text: rgb(0x7de997),

            warning_soft: rgba(0xffd60a1e),
            warning_border: rgba(0xffd60a44),
            warning_text: rgb(0xffe76b),

            danger: rgb(0xff453a),
            danger_hover: rgb(0xff5e54),
            danger_active: rgb(0xd9352b),
            on_danger: rgb(0xffffff),
            danger_soft: rgba(0xff453a22),
            danger_border: rgba(0xff453a4a),
            danger_text: rgb(0xffa9a3),

            cat_image_bg: rgba(0x0a84ff22),
            cat_image_border: rgba(0xffffff28),
            cat_image_fg: rgb(0x88c5ff),

            cat_doc_bg: rgba(0xff9f0a22),
            cat_doc_border: rgba(0xffffff28),
            cat_doc_fg: rgb(0xffcc78),

            cat_archive_bg: rgba(0xbf5af222),
            cat_archive_border: rgba(0xffffff28),
            cat_archive_fg: rgb(0xdfadfa),

            cat_media_bg: rgba(0x64d2ff22),
            cat_media_border: rgba(0xffffff28),
            cat_media_fg: rgb(0xa8e7ff),

            cat_data_bg: rgba(0x30d15822),
            cat_data_border: rgba(0xffffff28),
            cat_data_fg: rgb(0x84e89e),

            shadow_card_alpha: 0.28,
            shadow_popover_alpha: 0.50,
            shadow_thumb_alpha: 0.35,
            has_accent_glow: false,
            has_card_border: true,
        },
    }
}
