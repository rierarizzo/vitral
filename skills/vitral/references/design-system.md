# Design system

Use this reference for every visual decision. If the `vitral-ui` source is
available, verify these values against `crates/ui/src/theme.rs`,
`spacing.rs`, `radius.rs`, `metrics.rs` and `motion.rs`; this file is the
offline fallback.

## Color tokens

Read colors from `Theme::global(cx)` or the active `Theme`; never use hardcoded
palette colors in app UI.

Primary semantic tokens:

- Surfaces and background: `background`, `surface`, `layer`, `mica_alt_layer`,
  `card`, `overlay`, `scrim`.
- Text: `text`, `text_muted`, `text_subtle`, `text_disabled`.
- Lines and washes: `line`, `line_strong`, `wash`, `wash_strong`.
- Accent: `accent`, `accent_hover`, `accent_pressed`, `on_accent`,
  `signal_line`.
- Status: `success`, `danger`, `danger_hover`, `danger_pressed`, `danger_text`,
  `on_danger`, `warning`.
- Disabled/controls: `fill_disabled`, `segment_track`, `segment_thumb`.

Use semantic `TextColor` with `TextBlock` and semantic `Surface` with `Border`
instead of matching raw `theme.*` colors in app code when an API already offers
the choice. Theme helpers such as `theme::accent_soft(&theme)` and
`theme::focus_ring(&theme)` belong to components or derived styling.

## Spacing

`Space` (for `StackPanel`, `Border::padding`, patterns):
`None=0`, `Xs=4`, `S=8`, `M=12`, `L=16`, `Xl=20`, `Xxl=24`, `Xxxl=32`.

`spacing::*` constants (pixels for direct styled properties):
`NONE=0`, `XXS=2`, `XS=4`, `S_NUDGE=6`, `S=8`, `M_NUDGE=10`, `M=12`,
`L=16`, `XL=20`, `XXL=24`, `XXXL=32`.

Guidelines:

- `M` inside a group and between content areas.
- `L` between groups and between a surface edge and its text.
- `XXL` desktop page padding (inside `Page`'s scroll viewport) and section
  separation.
- `XXXL` large layout margins.
- `2`, `6`, `10` are optical/icon nudges, not general gaps.
- Keep titles closer to their content than to the previous section.
- Distances over 32 px that are layout dimensions are multiples of 4; negative
  offsets for overlapping badges are optical positioning.

## Typography

Use `TextBlock` with `TextVariant` and `TextColor`, or the `TypeScale` methods on
styled elements:

| Variant / method | Size / line height | Weight |
| --- | --- | --- |
| `Caption` / `text_caption()` | 12 / 16 | Regular |
| `Body` / `text_body()` | 14 / 20 | Regular |
| `BodyStrong` / `text_body_strong()` | 14 / 20 | Semibold |
| `BodyLarge` / `text_body_large()` | 18 / 24 | Regular |
| `Subtitle` / `text_subtitle()` | 20 / 28 | Semibold |
| `Title` / `text_title()` | 28 / 36 | Semibold |
| `TitleLarge` / `text_title_large()` | 40 / 52 | Semibold |

- Call `.ui_font()` on the app root (or use `AppShell`) and `.display_font()`
  for display headings.
- Use `.whitespace_normal()` only where wrapping is intended; `TextBlock`
  wraps by default.
- `FontIcon` uses Segoe Fluent Icons; buttons and controls already size icons.

## Radii and control metrics

- `radius::CONTROL = 4 px`: controls, rows, expanders, bars.
- `radius::OVERLAY = 8 px`: cards, flyouts, dialogs, menus, panels.
- `radius::PILL`: circles and pills; use `Border` with `CornerRadius::Pill`.
- Control height: `metrics::CONTROL_HEIGHT = 32 px`;
  `metrics::COMPACT_CONTROL_HEIGHT = 24 px` (`ButtonSize::Small`).
- Other WinUI metrics live in `metrics.rs` and are crate-private; follow the
  component's public sizing API rather than copying values into app code.
- Scrollable components draw WinUI-style overlay scrollbars automatically:
  12 px lane inset 1 px from the viewport edge, 2 px resting thumb expanding to
  6 px on hover/drag, 30 px minimum thumb length. The bar is hidden by default
  and appears while scrolling, while the pointer is over its origin edge lane,
  or while dragging; it fades out 2 s after. The translucent bar overlays
  content, so keep interactive content out of the lane's 12 px edge. The
  `NavigationView` pane hides the scrollbar while collapsed and its `Top` bar
  has none.
- Use `Border` (`Surface` + `CornerRadius` + `Space` padding) and `Card` before
  hand-drawing panels.

## Surfaces

`Surface` choices for `Border`:

- `Card`: `theme.card` + `theme.line_strong` (default).
- `Layer`: `theme.layer` + `theme.line`.
- `Subtle`: `theme.wash` + `theme.line`.
- `Outline`: `theme.surface` + `theme.line_strong`.
- `Accent`: accent-tinted wash + accent border.

`Card` adds a title/description area and top shine. `Border` is the general
surface panel; its default is flex column, `M` gap, `L` padding.

Elevation follows WinUI's floating depths with a two-layer shadow:
`Elevation::Tooltip` (16) for tooltips, `Elevation::Overlay` (32) for flyouts,
menus and ComboBox drop-downs, and `Elevation::Dialog` (128) for `ContentDialog`.
Cards, borders and content panels stay flat with fill and stroke only.

## Motion

- Motion timings live in `MotionConfig`; curves are fixed Fluent tokens.
- Use `with_animation` for one-shot declarative animation and
  `motion::Transition` for manual tweens.
- Never call `Window::request_animation_frame` directly from app code.
- Check GPUI's reduced-motion flag (`cx.reduce_motion()`) and respect it.
- Controls handle their own hover/press/selection motion; avoid adding extra
  decorative motion unless it communicates state.

## Accessibility and keyboard

- Every interactive control needs an accessible label; `IconButton::new`
  requires one. Use `.accessibility_label(...)` when a control has no visible
  label or needs a clearer name.
- Keep focus visible (`theme::focus_ring`), logical Tab order and no focus
  traps outside modal overlays.
- Enter/Space activates; Escape closes menus, flyouts and dialogs; arrows move
  within lists, menus, sliders, selectors and grids.
- Do not rely on color alone for state; pair color with text, icon, border or
  shape.
- Keep disabled state exposed through the control's `disabled()`/
  `disabled(true)` builder rather than only dimming a wrapper.

## Surface and text anti-patterns

Avoid in app screens/components unless implementing a documented custom visual:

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
