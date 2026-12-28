# Anyvert Design System

Single source of truth for Anyvert's Fluent-inspired dark Windows 11 interface (`crates/anyvert-ui`). Every color, spacing value, radius, icon, component, and interaction rule below matches the live Rust implementation.

---

## 1. Design Principles

1. **Calm & confident:** Low-noise slate-charcoal surfaces put imported files and statuses first.
2. **Functional hierarchy:** No decorative gradients, neon accents, excessive glassmorphism, or emoji substitutes.
3. **Never color alone:** Every status, warning, and error pairs a **vector icon + readable text label + subtle tinted surface**.
4. **Honest capability UI:** Output selectors, badges, and Smart Actions reflect actual registered engine capabilities—never hardcoded lists.
5. **Responsive & resilient:** Window shrinks cleanly to `860×560` with truncated filenames (`truncate()`) and persistent execution controls.

---

## 2. Color Tokens (`src/theme.rs` → `theme::colors`)

### 2.1 Surfaces & Elevation

| Token | Hex | Role |
| :--- | :--- | :--- |
| `bg_canvas()` | `#141519` | Primary workspace canvas & unselected table rows |
| `bg_sidebar()` | `#191B20` | Left navigation rail, table header, Smart Actions bar, execution dock footer |
| `bg_surface()` | `#1F2228` | Cards, empty-state container, hovered rows, footer output chip |
| `bg_elevated()` | `#242831` | Inline format picker popovers & global format selector panel |
| `bg_surface_hover()` | `#262A32` | Subtle hover surface for ghost buttons, nav items, segmented buttons |
| `bg_surface_active()` | `#2D323C` | Pressed surface & active sidebar navigation pill |
| `bg_row_selected()` | `#1D2636` | Checked file row background |
| `bg_control()` | `#2B303A` | Secondary buttons, dropdown triggers, neutral pills, progress track |
| `bg_control_hover()` | `#343A46` | Hover state for controls & toggle-off track |

### 2.2 Borders & Hairlines

| Token | Hex | Role |
| :--- | :--- | :--- |
| `border_subtle()` | `#2A2E37` | Section dividers, table rows, cards, sidebar separator |
| `border_default()` | `#343944` | Secondary buttons, dropdown triggers, popovers, empty-state card |
| `border_strong()` | `#454C5A` | Control hover borders & unchecked checkbox outline |

### 2.3 Text Hierarchy

| Token | Hex | Role |
| :--- | :--- | :--- |
| `text_primary()` | `#F2F4F8` | Headlines, filenames, primary labels, active nav text |
| `text_secondary()` | `#B4BCC9` | Descriptions, file sizes, inactive nav labels, ghost buttons |
| `text_muted()` | `#7C8594` | Section eyebrows, metadata lines, column headers, hints |

### 2.4 Primary Accent

| Token | Hex | Role |
| :--- | :--- | :--- |
| `accent()` | `#3B82F6` | Primary CTA (`Convert`, `Add Files`), active nav bar, selected chips, checkboxes, active toggles |
| `accent_hover()` | `#4E8FF7` | Primary button & checked checkbox hover |
| `accent_active()` | `#2563EB` | Primary button pressed |
| `accent_soft()` | `#1B2B48` | Soft tinted background for Smart Actions, active dropdowns, icon wells |
| `accent_text()` | `#93C5FD` | Accent text on dark/soft surfaces |

### 2.5 Semantic Statuses

| Status | Soft BG | Solid / Border | Text | Icon |
| :--- | :--- | :--- | :--- | :--- |
| **Success** (`Done`) | `#142C1E` | `#22C55E` | `#6EE7A0` | `CHECK_CIRCLE` |
| **Warning** (`Skipped` / `Cancelled` / Mismatch / Alpha) | `#2F2814` | `#EAB308` | `#FCD34D` | `WARNING` |
| **Error** (`Failed`) | `#331B1D` | `#EF4444` *(hover `#F25B5B`)* | `#FCA5A5` | `ALERT_CIRCLE` |
| **Info** (`Running` / Notice) | `#1A2638` | `#3B82F6` | `#93C5FD` | `INFO` / `LOADER` |

### 2.6 Format Category Tints (`components::format_chip`)

| Category | Background | Foreground |
| :--- | :--- | :--- |
| `Image` (Raster + SVG) | `#1C2738` | `#93C5FD` |
| `Document` (PDF, DOCX, PPTX, ODT, EPUB) | `#2D2320` | `#FDBA74` |
| `Archive` (ZIP, TAR, 7Z, GZ, RAR, CBZ) | `#262335` | `#C4B5FD` |
| `Audio` / `Video` | `#192B28` | `#5EEAD4` |
| `Data` (XLSX, ODS, CSV, JSON, TOML, MD, SRT, VTT, Base64) | `#1D2B22` | `#86EFAC` |
| `Unknown` | `#2B303A` | `#7C8594` |

---

## 3. Typography & Hierarchy

Uses GPUI's native DirectWrite system font stack on Windows 11 (`Segoe UI` / variable system UI font).

| Level | GPUI Token | Weight | Usage |
| :--- | :--- | :--- | :--- |
| Page Title | `text_lg()` | `SEMIBOLD` | `Conversion Engines`, `Conversion History`, `Settings`, empty-state title |
| Card / File Name | `text_sm()` | `MEDIUM` | File row filenames, nav labels, setting titles, engine names |
| Body / Controls | `text_xs()` | `MEDIUM` / `NORMAL` | Buttons, chips, badges, descriptions, table columns, tooltips/hints |
| Section Eyebrow | `text_xs()` uppercase | `SEMIBOLD` | `REGISTERED ENGINES`, `OUTPUT & SAFETY`, `FILE`, `SIZE`, etc. |

- Keep button labels concise (1–3 words, `whitespace_nowrap()`).
- Always apply `.truncate()` on user filenames, paths, and toast messages to prevent clipping or overflow.

---

## 4. Spacing, Sizing & Radii (`src/theme.rs` → `theme::metrics`)

Base grid: **`4px`** (`p_1` = 4px, `p_2` = 8px, `p_3` = 12px, `p_4` = 16px, `p_5` = 20px, `p_6` = 24px).

| Token | Value | Usage |
| :--- | :--- | :--- |
| `SIDEBAR_WIDTH` | `208px` | Persistent left navigation rail |
| `BTN_HEIGHT_SM` | `28px` | Secondary & ghost buttons |
| `BTN_HEIGHT_MD` | `32px` | Primary & danger CTAs |
| `CHECKBOX_SIZE` | `16×16px` | Table header & row selection checkboxes |
| `ICON_XS` / `SM` / `MD` / `LG` | `12 / 14 / 16 / 24px` | Badges / buttons / nav / empty-state hero |
| `RADIUS_SM` | `4px` | Checkboxes, status pills, format chips, icon buttons |
| `RADIUS_MD` | `6px` | Buttons, nav items, toasts, Smart Actions, popovers |
| `RADIUS_LG` | `8px` | Settings & Engine cards |
| `RADIUS_XL` | `10px` | Empty-state dropzone & history empty card |

Window bounds: default `1120×720`, minimum `860×560`, centered, native titlebar (`"Anyvert"`).

---

## 5. Iconography (`src/icons.rs`)

- Inline Lucide-style vector SVGs rendered via `gpui::svg().data(BYTES)` (GPU alpha-masked & tinted with `.text_color(...)`).
- Raw byte literals use `br##"..."##` (because `#000` appears inside attributes).
- Consistent `24×24` `viewBox`, `1.75–2.0` stroke weight, rounded caps/joins.
- **No emoji** anywhere in application chrome.

Available icons: `BRAND_LAYERS`, `FILES`, `CPU`, `CLOCK`, `SLIDERS`, `UPLOAD`, `PLUS`, `FOLDER`, `TRASH`, `CHECK`, `CHECK_CIRCLE`, `CHEVRON_DOWN`, `PLAY`, `X_CLOSE`, `WARNING`, `ALERT_CIRCLE`, `INFO`, `EXTERNAL`, `SPARKLES`, `COPY`, `REFRESH`, `EDIT`, `UNDO`, `ARROW_RIGHT`, `LOADER`.

---

## 6. Component Conventions (`src/components.rs`)

| Component | When to Use | Rules |
| :--- | :--- | :--- |
| `primary_btn` | Single main action per region (`Add Files`, `Convert (N)`) | Max one primary CTA per surface |
| `secondary_btn` | Supporting actions (`Add Folder`, `Browse…`, `Rescan System`) | Default bordered control |
| `ghost_btn` | Toolbar quick toggles, row secondary text actions (`Show`, `Undo`) | Low visual weight |
| `danger_btn` | Active cancellation or confirmed destructive action (`Cancel`, `Confirm Clear`) | Never trigger destructive wipe in 1 click |
| `icon_btn` | Compact repeatable row actions (`Reveal`, `Remove`, toast dismiss) | Fixed `26×26px` hit target |
| `checkbox` | Independent multi-file selection | Drawn vector box + `CHECK` glyph |
| `toggle_switch` | Persistent boolean preferences | Pill track (`36×20px`) |
| `segmented_row` | Small mutually exclusive groups (Quality, Max Width, Workers) | Located inside `Settings` |
| `status_badge` | Every job & history status | **Icon + text + tinted pill** |
| `format_chip` | Detected input format | Category-tinted compact label |
| `nav_item` | Left sidebar top-level pages | Active left `2px` accent bar + count badge |
| `toast_banner` | Transient feedback (import counts, completion, errors, warnings) | Auto-dismiss `4.5s` + manual close |

---

## 7. Layout Guidelines

```text
┌──────────────┬─────────────────────────────────────────────────────────┐
│ Sidebar 208  │ Toast strip (transient, when active)                    │
│              ├─────────────────────────────────────────────────────────┤
│  Anyvert     │ Page Header / Workspace Action Bar                      │
│  [Workspace] │ (Global format popover when open)                       │
│  [Engines]   ├─────────────────────────────────────────────────────────┤
│  [History]   │ Scrollable Content Area                                 │
│  [Settings]  │ (Empty state dropzone / File rows / Cards / List)       │
│              ├─────────────────────────────────────────────────────────┤
│  Offline     │ Smart Actions bar (contextual, when rules match)        │
│  badge       ├─────────────────────────────────────────────────────────┤
│              │ 3px Progress hairline                                   │
│              │ [Output Folder chip]  status text     [Convert / Cancel]│
└──────────────┴─────────────────────────────────────────────────────────┘
```

- **Workspace column allocation:** Checkbox (`16px`) · File (`flex_1`, truncated) · Size (`110px`, right-aligned) · Format (`74px`) · Output (`112px`) · Status (`108px`) · Actions (`58px`, right-aligned).
- **Empty states:** Always explain what Anyvert does, show clear primary CTAs (`Add Files`, `Add Folder`), list supported categories, and display shortcut hints.
- **Popovers:** Opening a row's format dropdown closes the global popover (and vice versa); pressing `Escape` closes any open popover.

---

## 8. Interaction & Keyboard Rules

| Shortcut | Scope | Action |
| :--- | :--- | :--- |
| `Ctrl+O` | Global | Open native **Add Files** picker |
| `Ctrl+Shift+O` | Global | Open native **Add Folder** picker |
| `Ctrl+A` | Workspace | Toggle Select All / Deselect All |
| `Ctrl+Enter` | Workspace | Start conversion batch |
| `Escape` | Global | Close open popover; otherwise cancel active batch |
| `Delete` | Workspace (idle) | Remove selected rows from queue |

- **Hover & pressed states:** Every clickable element defines explicit `.hover(...)` (and `.active(...)` for buttons) using token colors.
- **Non-blocking execution:** File conversions run on worker threads (`execute_batch_parallel`); UI updates poll via `mpsc` on a `40ms` timer.
- **Safety UX:** Clear History uses two-step confirmation (`Clear History` → `Cancel | Confirm Clear`). Global format application always displays exact `compatible/total` counts and warns when incompatible items are untouched.
- **Verification rule:** Building cleanly is not visual verification. Inspect rendered windows, spacing, truncation, and `860×560` resizing before signing off on UI milestones.

---

## 9. Maintenance Checklist for Future UI Changes

Before adding or editing any UI view:
1. Reuse tokens from `theme.rs` and primitives from `components.rs` — do not hardcode arbitrary hex colors or pixel heights.
2. Add new icons to `icons.rs` matching the `24×24` stroke convention.
3. Update this document in the same commit whenever tokens, shortcuts, components, or layout rules change.
