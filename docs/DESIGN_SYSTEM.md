# AnyVerto Design System

Single source of truth for AnyVerto's modular multi-theme desktop UI (`crates/anyvert-ui/src/theme/`, `components.rs`, `icons.rs`).

## 1. Architecture & Design Languages
All theme tokens live under `crates/anyvert-ui/src/theme/` with zero hardcoded theme colors in views:
- `tokens.rs` — `ThemeSpec`, `Palette`, `TypographySpec`, `ShapeSpec`, `BackdropKind`, `NavStyle`, `ButtonStyle`, `ToggleStyle`, `SliderStyle`, `CardStyle`.
- `windows.rs` — **Native Windows (Fluent & Mica)** (default): `Segoe UI Variable Text`, `WindowBackgroundAppearance::MicaBackdrop`, crisp `4px/8px` radii, left-edge accent nav bar, outlined Fluent toggles, ringed slider thumb.
- `obsidian.rs` — **Obsidian Dark**: Developer slate hierarchy, restrained indigo accent, `Cascadia Code` monospace chips, hairline borders without loud glows.
- `material.rs` — **Material 3 You**: Borderless tonal surface ramp, pill indicators/buttons/segmented controls, chunky M3 toggle switches.
- `apple_glass.rs` — **Apple Liquid Glass**: Five-tier translucent material system (*Background*, *Secondary*, *Primary*, *Floating*, *Interactive*) with `WindowBackgroundAppearance::Blurred`, GPU-native analytical Gaussian ambient light pools, directional gradients, and inset top/bottom specular rim highlights.
- `minimalist.rs` — **Minimalist**: Warm paper / carbon chalk palettes, `Georgia` serif display titles, sharp `2px/4px` geometry, 2px left ink-rule indicator, zero shadows.
- `mod.rs` — Atomic active slot, `resolve_is_dark`, semantic `colors::*`, `shadows::*`, `metrics::*`, and automated WCAG AA (`>= 4.5:1`) contrast tests across all 5 themes × Light/Dark.

Color polarity (**Light / Dark / System**) is independent from the selected design language and tracks Windows appearance live via `window.observe_window_appearance(...)`.

## 2. Interaction Principles
- **Right control for every interaction:**
  - Output formats, max image width, output destination mode, and conflict policy use **floating anchored dropdown menus** (`deferred(anchored())`) with checkmarks, descriptions, elevation shadows, and click-outside dismiss.
  - JPEG/PDF quality (`1–100%`) and parallel worker threads (`1–8`) use **continuous/stepped draggable sliders** with live bounds capture (`canvas`).
  - Binary preferences use **theme-native toggle switches**.
- **Accessible by default:** Status pills (`Ready`, `Needs format`, `Queued`, `Running`, `Done`, `Failed`, `Skipped`, `Cancelled`) always pair a vector icon with a readable text label. All 5 themes × Light/Dark maintain `>= 4.5:1` primary text contrast.
- **Strict layer separation:** UI renders strictly from `EngineRegistry` and `AnyvertService`; zero conversion compatibility rules are hardcoded in UI views.

## 3. Application Layout
- **Window:** Default `1220×760`, minimum `940×580`.
- **Left Navigation Rail:** Brand mark, **Workspace** (`Home`, `Queue`, `Toolbox`, `History`), **System** (`Settings`, `About`), `Commands · Ctrl+K` button, and anchored theme/polarity switcher pill.
- **Six Views:**
  - **Home** — Welcome hero, Quick Actions / Toolbox / Add Files, Featured Toolbox cards, saved presets, recent history.
  - **Queue & Inspector** — Empty drop zone or scrollable queue cards with category icon tiles, `[SRC] → [TARGET]` dropdowns, `Custom` badges, `Needs format` pills, and right contextual Inspector Panel (per-file transforms, crop, audio bit depth/sample rate/channels, spreadsheet worksheet, subtitle shift, compression level, PDF orientation, metadata strip, presets, deep metadata + audio waveform strip).
  - **Toolbox** — Searchable catalog of **31 built-in utilities & deep inspectors** across 10 categories with detail runner panel.
  - **History** — KPI tiles and local conversion records with Reveal in Explorer (`Show`).
  - **Settings** — Color Mode segmented control, 5-card visual Theme Gallery, Output & Safety, Image Defaults, Performance, Windows Explorer & Optional CLI (`Install CLI` / `PATH` / `Remove CLI`), Diagnostics (`Open Logs Folder`), and version-aware Remove / Uninstall.
  - **About** — Identity, version, install edition (`Portable` / `Installed`), engine inventory, and license info.
- **Ctrl+K Command Palette** — Root-focused modal overlay with `.occlude()` and scroll isolation to jump across pages, tools, queue actions, themes, and diagnostics.
- **Execution Dock Footer** — Shown on `Queue` (or while a batch is running) with progress rail, clickable output folder chip, status line, and **Convert (N)** / **Cancel** button.

## 4. Technical Glassmorphism Note (Windows / GPUI 0.3.0)
GPUI `0.3.0` on Windows exposes whole-window blur-behind (`WindowBackgroundAppearance::Blurred`) rather than per-element optical backdrop refraction shaders. In-window material depth is achieved through layered translucent directional gradients, analytical SDF Gaussian ambient pools, inset specular edge highlights, and calibrated opacity tiers.

## 5. Icons (`icons.rs`) & Components (`components.rs`)
Consistent `24×24` Lucide-style inline SVGs (`stroke-width="1.8"`, GPU alpha-masked via `gpui::svg().data()`). Core primitives: `page_title`, `section_label`, `surface_card`, `glass_ambient_backdrop`, `primary_btn`, `secondary_btn`, `ghost_btn`, `danger_btn`, `icon_btn`, `chip_option`, `segmented_group`, `segmented_item`, `select_trigger`, `dropdown_option`, `floating_menu`, `slider_track`, `checkbox`, `category_tile`, `format_chip`, `row_status_badge`, `status_badge`, `toggle_switch`, `nav_item`, `theme_preview_card`, `waveform_strip`, `kbd_chip`, `toast_banner`.
