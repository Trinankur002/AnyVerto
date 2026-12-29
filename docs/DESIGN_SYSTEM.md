# AnyVerto Design System

Single source of truth for AnyVerto's **Obsidian Dark** desktop UI (`crates/anyvert-ui/src/theme.rs`, `components.rs`, `icons.rs`).

## 1. Design Principles
- **Modern depth, zero clutter:** Deep obsidian canvas (`#0c0e13`), layered elevated surfaces (`#10131a` / `#151922` / `#181c26`), translucent white hairline borders (`rgba(0xffffff0d)`–`0x26`), and purposeful `BoxShadow` elevation on cards, thumbs, and floating menus.
- **Right tool for every interaction:** Never disguise dropdowns or sliders as click-to-cycle buttons or segmented strips.
  - Output formats, max image width, and conflict policy use **floating anchored dropdown menus** (`deferred(anchored())`) with checkmarks, descriptions, shadows, and click-outside dismiss.
  - JPEG/PDF quality (`1–100%`) and parallel worker threads (`1–8`) use **continuous/stepped draggable sliders** with live bounds capture (`canvas`), filled gradient tracks, shadowed thumbs, and numeric readouts.
  - Binary preferences use **toggle switches**.
- **Accessible by default:** Status pills, warnings, and errors always pair a vector icon with a text label — never color alone. Zero emoji in UI chrome.
- **Strict layer separation:** UI renders strictly from `EngineRegistry` and `AnyvertService`; zero format compatibility rules are hardcoded in UI code.

## 2. Color & Border Tokens (`theme.rs`)

| Role | Value | Usage |
| :--- | :--- | :--- |
| `bg_canvas` | `#0c0e13` | Main window background |
| `bg_sidebar` / `bg_inspector` | `#10131a` | Left navigation rail & right contextual inspector |
| `bg_surface` | `#151922` | Queue cards, setting groups, KPI tiles, empty drop zone |
| `bg_surface_hover` | `#1b202b` | Hover surface state |
| `bg_elevated` | `#181c26` | Floating anchored dropdown menus |
| `bg_input` | `#11141c` | Dropdown trigger boxes, path cards, value pills |
| `bg_control` | `#1f2431` | Secondary buttons, neutral chips |
| `border_subtle` | `rgba(0xffffff0d)` | Hairline dividers & resting card borders |
| `border_default` | `rgba(0xffffff16)` | Controls, hover cards, triggers |
| `border_strong` | `rgba(0xffffff26)` | Dashed drop zone, switch tracks, hover triggers |
| `accent` / `accent_bright` | `#4f7cff` / `#638dff` | Primary CTA gradient, brand mark, slider fill, focus ring |
| `success` / `warning` / `danger` | `#22c55e` / `#f59e0b` / `#ef4444` | Paired with translucent soft tint + border + icon + label |

## 3. Elevation Shadows (`theme::shadows`)
- **`popover()`**: Deep dual shadow on floating dropdown menus.
- **`card()`**: Subtle lift on engine/history cards, toast banners, and drop zone.
- **`accent_glow()`**: Soft indigo glow beneath primary CTAs and the brand mark.
- **`thumb()`**: Crisp drop shadow beneath slider and toggle thumbs.

## 4. Layout Architecture
- **Window:** Default `1220×760`, minimum `940×580`.
- **Left Navigation Rail (`214px`):** Gradient brand mark, `WORKSPACE` (`Queue`, `History`) and `SYSTEM` (`Engines`, `Settings`) groups, active pill with accent border & count badge, bottom `100% Offline` card.
- **Center Canvas:**
  - *Empty state:* Dashed drop zone (`border_dashed()`), gradient icon well, dual import buttons, capability pills, and keyboard shortcut keycaps (`Ctrl+O`, `Ctrl+Shift+O`, `Ctrl+Enter`).
  - *Loaded Queue:* Header + compact selection sub-bar (`Duplicates`, `Rename`, `Undo`, `Clear`) + scrollable rounded queue cards with **34×34 category icon tiles**, metadata line, `[SRC] → [TARGET dropdown]` flow, status pill, and Reveal/Remove icons.
- **Right Contextual Inspector (`276px`, shown when files are queued):** Batch Output Format dropdown, continuous Image Quality slider (`1–100%`), Max Image Width dropdown, Parallel Workers slider (`1–8`), Destination folder card + auto-rename toggle, and Smart Actions pills.
- **Execution Dock Footer:** Gradient progress rail, clickable output folder chip, live status message, and primary **Convert (N)** / **Cancel** button.

## 5. Icons (`icons.rs`)
Consistent `24×24` Lucide-style inline SVGs (`stroke-width="1.8"`, GPU alpha-masked via `gpui::svg().data()`). Category tiles map `Image`, `Document`, `Archive`, `Audio`, `Video`, and `Data` to distinct tinted icon tiles for instant scanning.

## 6. Component Conventions (`components.rs`)
- `primary_btn` / `secondary_btn` / `ghost_btn` / `danger_btn` / `icon_btn`
- `select_trigger` + `floating_menu` + `dropdown_option` (anchored floating dropdowns with `on_mouse_down_out`)
- `slider_track` (continuous/stepped draggable slider with `canvas` bounds capture)
- `category_tile` / `format_chip` / `status_badge` / `toggle_switch` / `checkbox` / `kbd_chip` / `toast_banner`
