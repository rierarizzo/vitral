# Design system

Vitral's visual language is Windows 11: WinUI 3 component behavior and
Fluent 2 tokens, with Vitral's own copper-and-teal identity. The source of
truth is the code:

- `crates/ui/src/theme.rs`: semantic colors, type ramp, elevation, focus ring.
- `crates/ui/src/spacing.rs`, `radius.rs`, `metrics.rs`: spacing, corners,
  control heights.
- `crates/ui/src/motion.rs`: timings and easing.

Never hard-code raw colors, font sizes or WinUI metrics in app UI. Use the
semantic APIs below; components own their internal geometry.

## Color tokens

Read colors from `Theme::global(cx)` or the active `Theme`. Prefer semantic
choices (`TextColor`, `Surface`, `Border`, `Card`) over matching `theme.*`
fields directly.

| Group | Theme fields |
| --- | --- |
| Surfaces | `background`, `surface`, `layer`, `mica_alt_layer`, `card`, `scrim`, `overlay` |
| Text | `text`, `text_muted`, `text_subtle`, `text_disabled` |
| Lines and washes | `line`, `line_strong`, `wash`, `wash_strong` |
| Accent | `accent`, `accent_hover`, `accent_pressed`, `on_accent`, `signal_line` |
| Status | `success`, `warning`, `danger`, `danger_hover`, `danger_pressed`, `danger_text`, `on_danger` |
| Control fills | `fill_disabled`, `segment_track`, `segment_thumb` |

Use `TextColor` (`Primary`, `Muted`, `Subtle`, `Disabled`, `Accent`) with
`TextBlock`. Use `Surface` with `Border`:

| `Surface` | Fill and hairline |
| --- | --- |
| `Card` (default) | `theme.card` + `theme.line_strong` |
| `Layer` | `theme.layer` + `theme.line` |
| `Subtle` | `theme.wash` + `theme.line` |
| `Outline` | transparent + `theme.line_strong` |
| `Accent` | accent tint + accent border |

`Card` is a higher-level card with title/description; `Border` is the general
panel container. Theme helpers `theme::accent_soft(&theme)` and
`theme::focus_ring(&theme)` belong to components or derived styling.

Control fills inside the page layer (`wash`, `wash_strong`, `card`, `layer`,
`fill_disabled`, `segment_thumb`) are translucent so they tint over Mica and an
app gradient. `overlay` is opaque and reserved for floating surfaces (menus,
flyouts, dialogs, tooltips, ComboBox drop-downs). Opaque semantic fills
(`accent`, `danger`, `success`) are for state and actions, never for neutral
control surfaces.

## Typography

`TextBlock` applies the Windows type ramp and semantic color, with wrapping on
by default. `TypeScale` methods (`text_caption()` ... `text_title_large()`) do
the same on styled elements where needed.

| `TextVariant` | Method | Size / line height | Weight |
| --- | --- | --- | --- |
| `Caption` | `text_caption()` | 12 / 16 | Regular |
| `Body` (default) | `text_body()` | 14 / 20 | Regular |
| `BodyStrong` | `text_body_strong()` | 14 / 20 | Semibold |
| `BodyLarge` | `text_body_large()` | 18 / 24 | Regular |
| `Subtitle` | `text_subtitle()` | 20 / 28 | Semibold |
| `Title` | `text_title()` | 28 / 36 | Semibold |
| `TitleLarge` | `text_title_large()` | 40 / 52 | Semibold |

`AppShell` applies the UI font; for a custom root use `.ui_font()` and
`.display_font()` for display headings. `FontIcon` uses Segoe Fluent Icons.
Do not set literal `text_size`/`line_height` pairs for labels.

## Spacing

Two related APIs exist:

- `Space` (`None`, `Xs`, `S`, `M`, `L`, `Xl`, `Xxl`, `Xxxl`) for layout and
  pattern APIs: `StackPanel::spacing`, `Border::padding`, `Section` children.
- `spacing::*` pixel constants (`NONE` ... `XXXL`, plus optical nudges
  `XXS=2`, `S_NUDGE=6`, `M_NUDGE=10`) for direct styled properties.

| Token | Value |
| --- | --- |
| `Space::None` / `spacing::NONE` | 0 px |
| `spacing::XXS` | 2 px (optical) |
| `Space::Xs` / `spacing::XS` | 4 px |
| `spacing::S_NUDGE` | 6 px (optical) |
| `Space::S` / `spacing::S` | 8 px |
| `spacing::M_NUDGE` | 10 px (optical) |
| `Space::M` / `spacing::M` | 12 px |
| `Space::L` / `spacing::L` | 16 px |
| `Space::Xl` / `spacing::XL` | 20 px |
| `Space::Xxl` / `spacing::XXL` | 24 px |
| `Space::Xxxl` / `spacing::XXXL` | 32 px |

Guidelines:

- `M` inside a group and between content areas.
- `L` between groups and between a surface edge and its text.
- `XXL` desktop page padding and section separation (`Page` applies it).
- `XXXL` large layout margins. Values above 32 px are layout dimensions,
  multiples of 4; negative offsets for badge overlaps are optical positioning.
- `2`, `6` and `10` are icon/optical nudges, not general gaps.
- Keep a section title closer to its content than to the previous section.
- `Space` is not `Pixels`: do not pass one where the other is expected.

## Radii and metrics

- `radius::CONTROL` = 4 px: controls, list rows, bars, expanders.
- `radius::OVERLAY` = 8 px: cards, panels, flyouts, dialogs, menus.
- `radius::PILL`: circles and pills.
- `Border` exposes these as `CornerRadius::{Control, Overlay, Pill}`.
- `metrics::CONTROL_HEIGHT` = 32 px; `metrics::COMPACT_CONTROL_HEIGHT` = 24 px
  (`ButtonSize::Small`). Other WinUI metrics are crate-private in `metrics.rs`;
  use the component APIs instead of copying numbers into app code.

## Surfaces and elevation

`Border` defaults to a flex column with `M` gap, `L` padding, `Surface::Card`
and `CornerRadius::Overlay`. Override `surface()`, `corner()` and `padding()`
only when the layout requires it.

Cards, borders and content panels stay flat. Only floating surfaces cast
WinUI-style two-layer shadows through `theme::elevation_shadow`:
`Elevation::Tooltip` (tooltips), `Elevation::Overlay` (flyouts, menus,
ComboBox drop-downs) and `Elevation::Dialog` (content dialogs).

Scrolling surfaces draw WinUI's overlay scrollbar automatically: a 12 px lane
inset 1 px, a 2 px thumb expanding to 6 px on hover/drag, minimum 30 px. The
bar overlays content; keep interactive targets out of the viewport edge.

## Motion

- Timings come from `MotionConfig`: `FAST` 150 ms, `MENU` 250 ms,
  `MENU_FADE` 83 ms, `BASE` 200 ms. Curves are fixed Fluent 2 tokens.
- Controls animate only state changes (check, switch, selection, press) and
  surfaces appearing/closing (menu, popup, page). Hover styles stay instant.
- Use `with_animation` for declarative transitions; custom components stay
  declarative. Manual tween helpers are internal to `crates/ui`. Never call
  `Window::request_animation_frame` directly from app code.
- Respect GPUI's reduced-motion flag (`cx.reduce_motion()`). It disables both
  animations and smooth scrolling; do not add a second motion switch.
- For title-bar menus use `PopupMotion::SlideDown`; context menus and flyouts
  keep the default `PopupMotion::Fade`. Use `indicator_animation` on
  `SelectorBar` and `NavigationView` for `Slide` or `Fade`.

## Accessibility and keyboard

- Every interactive control needs an accessible name. `IconButton` and
  `IconToggleButton` require it in `new`; otherwise use `.accessibility_label`
  when there is no visible label or it needs a clearer name.
- Keyboard: Tab/Shift-Tab traverse, Enter/Space activates, arrows navigate
  controls/lists/menus, Escape closes overlays, focus is always visible via
  `theme::focus_ring`.
- Do not trap focus outside modal scopes; restore focus when overlays close.
- Never rely on color alone for state; pair it with text, icon, border or shape.
- Keep `disabled()`/`disabled(true)` on the control itself, not just a dimmed
  wrapper.

## Anti-patterns

```rust
// Bad: raw palette color and hand-drawn surface in app code
div().bg(rgb(0x1b201e)).border_1().rounded(px(8.));

// Good: semantic surface
Border::new().surface(Surface::Card).child(content);

// Bad: raw text styles for a simple label
div().text_caption().text_color(theme.text_muted).child("Status");

// Good: Vitral text block
TextBlock::new("Status")
    .variant(TextVariant::Caption)
    .color(TextColor::Muted);
```

Avoid in app screens unless a visual is genuinely custom (canvas artwork,
media rendering, custom-drawn chrome): `div()` trees with palette colors,
border/background styling, manual gaps, literal radii or type sizes. When an
exception is justified, isolate it in a focused app-local component and
document why.
