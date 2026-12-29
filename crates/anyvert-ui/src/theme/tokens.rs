//! Semantic design tokens and style enumerations shared across all five AnyVerto design languages.
//! Every visual language defines its own Light and Dark `Palette` plus distinct `DesignSpec`
//! (typography, shape, chrome, interaction styles, elevation, and window backdrop material).

use gpui::Rgba;

/// Navigation active indicator style — gives each design language an unmistakable shell identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavStyle {
    /// Windows 11 Fluent: subtle neutral fill with a 3px vertical rounded accent bar on the left edge.
    LeftBar,
    /// Obsidian Dark: quiet elevated slate highlight with subtle hairline border.
    SubtleHighlight,
    /// Material 3 You: borderless wide full-pill tonal secondary-container indicator.
    PillIndicator,
    /// Apple Glass: translucent frosted capsule with specular hairline border.
    GlassCapsule,
    /// Minimalist: sharp 2px vertical ink rule + strong weight, zero background fill.
    InkRule,
}

/// Primary button visual treatment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonStyle {
    /// Win11 Fluent solid fill with crisp bevel edge.
    FluentBevel,
    /// Obsidian crisp flat developer button with subtle inner top edge.
    CrispFlat,
    /// Material 3 full-pill tonal/filled button.
    PillTonal,
    /// Apple Glass softly tinted frosted capsule with specular highlight.
    GlassTint,
    /// Minimalist architectural sharp flat ink button.
    InkFlat,
}

/// Toggle switch geometry & visual language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToggleStyle {
    /// Win11 wide outlined capsule with small inner dot thumb.
    Fluent,
    /// Obsidian compact rounded switch.
    Compact,
    /// Material 3 chunky switch with expanding circular thumb.
    Material3,
    /// Apple Glass smooth rounded capsule with luminous knob.
    Apple,
    /// Minimalist sharp rectangular track with crisp square thumb.
    Architectural,
}

/// Slider rail & thumb geometry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliderStyle {
    Fluent,
    Compact,
    Material3,
    Apple,
    Minimal,
}

/// Container / card surface treatment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardStyle {
    /// Layered Fluent card with hairline border & subtle drop shadow.
    Layered,
    /// Obsidian dark slate surface with crisp 1px border.
    Hairline,
    /// Material 3 borderless tonal surface shift.
    Tonal,
    /// Apple Glass translucent surface with bright specular rim.
    Glass,
    /// Minimalist open flat paper surface with whisper-thin rule & zero shadow.
    OpenRule,
}

/// Requested native OS window backdrop material.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackdropKind {
    Opaque,
    Mica,
    Blurred,
}

/// Complete semantic color palette resolved for a `(ThemePreset, is_dark)` pair.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub is_dark: bool,

    // Window & layered surfaces (deep -> elevated)
    pub bg_window: Rgba,
    pub bg_canvas: Rgba,
    pub bg_sidebar: Rgba,
    pub bg_inspector: Rgba,
    pub bg_surface: Rgba,
    pub bg_surface_hover: Rgba,
    pub bg_surface_active: Rgba,
    pub bg_row_selected: Rgba,
    pub bg_elevated: Rgba,
    pub bg_control: Rgba,
    pub bg_control_hover: Rgba,
    pub bg_input: Rgba,

    // Borders & hairline dividers
    pub border_subtle: Rgba,
    pub border_default: Rgba,
    pub border_strong: Rgba,
    pub border_popover: Rgba,
    pub border_specular: Rgba,

    // Typography ink hierarchy
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_muted: Rgba,
    pub text_disabled: Rgba,

    // Accent roles
    pub accent: Rgba,
    pub accent_bright: Rgba,
    pub accent_hover: Rgba,
    pub accent_active: Rgba,
    pub on_accent: Rgba,
    pub accent_soft: Rgba,
    pub accent_soft_hover: Rgba,
    pub accent_border: Rgba,
    pub accent_text: Rgba,
    pub focus_ring: Rgba,

    // Tonal secondary container (key role for Material 3 & soft nav indicators)
    pub nav_active_bg: Rgba,
    pub nav_active_fg: Rgba,
    pub nav_badge_bg: Rgba,
    pub nav_badge_fg: Rgba,

    // Thumb / knob / checkmark fills
    pub knob_on: Rgba,
    pub knob_off: Rgba,

    // Semantic statuses (paired with icon + text label)
    pub success: Rgba,
    pub success_soft: Rgba,
    pub success_border: Rgba,
    pub success_text: Rgba,

    pub warning_soft: Rgba,
    pub warning_border: Rgba,
    pub warning_text: Rgba,

    pub danger: Rgba,
    pub danger_hover: Rgba,
    pub danger_active: Rgba,
    pub on_danger: Rgba,
    pub danger_soft: Rgba,
    pub danger_border: Rgba,
    pub danger_text: Rgba,

    // Category icon tile colors
    pub cat_image_bg: Rgba,
    pub cat_image_border: Rgba,
    pub cat_image_fg: Rgba,

    pub cat_doc_bg: Rgba,
    pub cat_doc_border: Rgba,
    pub cat_doc_fg: Rgba,

    pub cat_archive_bg: Rgba,
    pub cat_archive_border: Rgba,
    pub cat_archive_fg: Rgba,

    pub cat_media_bg: Rgba,
    pub cat_media_border: Rgba,
    pub cat_media_fg: Rgba,

    pub cat_data_bg: Rgba,
    pub cat_data_border: Rgba,
    pub cat_data_fg: Rgba,

    // Shadow tint controls
    pub shadow_card_alpha: f32,
    pub shadow_popover_alpha: f32,
    pub shadow_thumb_alpha: f32,
    pub has_accent_glow: bool,
    pub has_card_border: bool,
}

/// Complete typographic specification for a design language.
#[derive(Debug, Clone, Copy)]
pub struct TypographySpec {
    pub font_family: &'static str,
    pub display_family: &'static str,
    pub mono_family: &'static str,
    pub title_size: f32,
    pub heading_size: f32,
    pub body_size: f32,
    pub caption_size: f32,
    pub section_tracking_wide: bool,
}

/// Complete corner radius & dimensional token specification for a design language.
#[derive(Debug, Clone, Copy)]
pub struct ShapeSpec {
    pub radius_xs: f32,
    pub radius_sm: f32,
    pub radius_md: f32,
    pub radius_lg: f32,
    pub radius_xl: f32,
    pub radius_btn: f32,
    pub radius_pill: f32,
    pub radius_checkbox: f32,
    pub btn_height_sm: f32,
    pub btn_height_md: f32,
    pub control_height: f32,
    pub nav_item_height: f32,
    pub sidebar_width: f32,
    pub inspector_width: f32,
    pub section_gap: f32,
    pub card_padding: f32,
}

/// Complete visual language specification pairing geometry, typography, interaction styles, and palettes.
#[derive(Debug, Clone, Copy)]
pub struct ThemeSpec {
    pub nav_style: NavStyle,
    pub button_style: ButtonStyle,
    pub toggle_style: ToggleStyle,
    pub slider_style: SliderStyle,
    pub card_style: CardStyle,
    pub backdrop: BackdropKind,
    pub typography: TypographySpec,
    pub shape: ShapeSpec,
    pub light: Palette,
    pub dark: Palette,
}

impl ThemeSpec {
    #[inline]
    pub const fn palette(&self, is_dark: bool) -> &Palette {
        if is_dark { &self.dark } else { &self.light }
    }
}
