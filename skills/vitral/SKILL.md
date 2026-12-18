---
name: vitral
description: >
  Build, refactor, and review Rust desktop apps and UI with Vitral UI
  (WinUI 3 + Fluent 2). Use when creating or changing a Vitral app or screen,
  composing UI with Vitral controls, patterns or layout, wiring themes,
  navigation, settings or windows, replacing hand-rolled styling, or
  implementing app-local or library custom components, primitives and patterns
  with consistent tokens, WinUI metrics, accessibility and tests.
license: MIT OR Apache-2.0
---

# Vitral UI

Build apps and custom UI that match Vitral's WinUI 3 + Fluent 2 design system
and reuse Vitral whenever an existing API fits.

## Principles

- Use existing Vitral controls, primitives, layout and patterns before styling
  raw GPUI elements.
- Keep app-specific UI in the app; reusable UI behavior belongs in `crates/ui`.
- Read semantic colors from `Theme`, spacing from the Fluent ramp, radii from
  `radius`, typography from `TypeScale` or `TextBlock`, and WinUI component
  metrics from `metrics.rs`.
- Preserve keyboard focus, Tab order, Enter/Space activation, arrow/Escape
  behavior and accessible labels.
- Do not add dependencies beyond `gpui`, `gpui_platform`, `raw-window-handle`
  (platform interop only) and `vitral-ui`.
- Do not move components from an app into the library without explicit approval.

## Workflow

1. **Locate Vitral.**
   - For an existing project, inspect `Cargo.toml`, `Cargo.lock` and
     `cargo metadata --format-version 1` to find the `vitral-ui` manifest path.
   - Read the real source when available: `crates/ui/src/theme.rs`,
     `spacing.rs`, `radius.rs`, `metrics.rs`, `motion.rs`, `layout.rs`,
     `primitives/`, `components/` and `patterns/`.
   - If the source is unavailable, use the references in this skill as the
     fallback and do not invent tokens or metrics.
   - For a new app, ask the user which `vitral-ui` tag/version to pin unless it
     is already specified. Do not guess a version.

2. **Choose the right path.**
   - New app or architecture work: read
     [app structure](references/app-structure.md).
   - Any visual or layout work: read
     [design system](references/design-system.md).
   - Screen, control or state composition: read
     [using Vitral](references/using-vitral.md).
   - Custom component, primitive or pattern: read
     [custom components](references/custom-components.md).
   - Metrics for a new/changed control: read
     [WinUI metrics](references/winui-metrics.md).
   - Audit, refactor or promotion review: read
     [audit and promotion](references/audit-and-promotion.md).

3. **Implement within the app's layers.**
   - `domain/`: pure models and rules; no GPUI or UI imports.
   - `application/`: state, orchestration and use cases.
   - `infrastructure/`: assets, files, clock, platform adapters, theme setup
     and window setup.
   - `ui/`: rendering plus app-local `components/`, `patterns/` and
     `primitives/` only when needed.

4. **Use Vitral first.**
   - Search existing controls, patterns and layout before writing a `div()`
     tree with visual styling.
   - Compose screens from `AppShell`, `Page`, `PageHeader`, `Section`,
     `SettingsGroup`, `SettingsCard`, `EmptyState`, `Border`, `Card` and
     `StackPanel` where they fit.
   - Replace hand-rolled labels, surfaces, setting rows and anchors with
     `TextBlock`, `Border`/`Card`, `SettingsCard` and `BoundsTracker`.

5. **When custom UI is required.**
   - Build it as an app-local component/pattern/primitive first.
   - Follow the component contract, tokens and WinUI metrics in the references.
   - Keep it accessible and cover its non-trivial logic with tests.
   - Only change `crates/ui` when the task explicitly asks for a library change
     or the user confirms promotion.

6. **Validate.**
   - Run `cargo fmt --all -- --check`.
   - Run `cargo clippy --workspace --all-targets -- -D warnings`.
   - Run `cargo test --workspace`.
   - Run `cargo build` (or `cargo check` while iterating).
   - Check the diff for raw palette colors, unjustified pixel literals, lost
     accessibility and behavior changes.

## Gotchas

- Import `vitral_ui::prelude::*`; concrete GPUI items such as `px`, `Pixels`,
  `point` or `size` may need an explicit `vitral_ui::gpui`/`gpui` import.
  `vitral_ui::gpui` re-exports GPUI.
- `Space` is for layout/pattern APIs such as `StackPanel::spacing` and
  `Border::padding`. `spacing::*` constants are `Pixels` for direct styled
  properties. Do not pass `Space` to a `Pixels` parameter or vice versa.
- `Border` is a column with `M` gap and `L` padding by default. Override only
  when the design requires it; choose closed `Surface` and `CornerRadius`
  values instead of recreating borders/backgrounds.
- `TextBlock` defaults to primary text color and wrapping. Set `.variant()` and
  `.color(TextColor::...)` explicitly when the surrounding context should not
  decide the color. Do not set raw `text_size`/`line_height` pairs for labels.
- `IconButton` and `IconToggleButton` require an accessible label; their glyph
  size is fixed by the component. Use `IconToggleButton` for icon-only on/off
  states with controlled `.checked(bool)` and `.on_change(bool, ...)`, `Button`
  variants for text actions and `Tooltip`/`.tooltip` for extra hints.
  `IconToggleButton::appearance(IconToggleButtonAppearance::Ghost)` keeps the
  background transparent and colors only the checked glyph accent.
- `NavigationViewItem::trailing_action(IconButton)` adds an independent action
  in the expanded row; it is hidden in the collapsed rail, keeps its own label
  and focus stop, and does not select the row.
- Controlled controls take state through builders and report changes through
  callbacks; call `cx.notify()` after updating app state. Entity-backed controls
  (`TextBox`, `ComboBox`, `DropDownButton`, `AutoSuggestBox`) are created with
  `cx.new` and queried/updated through their entity API.
- `SettingsCard` already owns title/description/control layout. Do not wrap it
  in another hand-styled card; use `SettingsGroup` for groups.
- `Page` owns its scroll page surface, `XXL` content padding inside the
  viewport, column gap and enter transition. Use a custom shell/page only when
  a layout genuinely needs it (for example, a split chat view).
- `AppShell::title_content(...)` centers content such as a search box over the
  whole title bar; the caller sets its width and empty bar space still drags
  the window.
- Use `BoundsTracker` to measure a trigger for `Flyout::target` or
  `MenuFlyout::target`; compare bounds before triggering redundant state work.
- Use `Theme` tokens for colors and states. WinUI slider/thumb overrides or
  bespoke surfaces are exceptions and should be documented. For slim playback
  or volume bars use `Slider::appearance(SliderAppearance::Media)`: the thumb
  stays hidden at rest and appears on hover, focus or drag, and the full
  control height remains interactive.
- Put off-ramp WinUI metrics in `metrics.rs` with the WinUI resource name in a
  doc comment; keep on-ramp values on `spacing::*`/`Space`.
- Use `with_animation` or `motion::Transition` for motion and respect GPUI's
  reduced-motion flag through `cx.reduce_motion()`. Do not call
  `request_animation_frame` directly.
- Use `WindowState` with `ThemePreference` and `BackdropChoice` for theme,
  backdrop and base-color handling; observe window appearance when following
  the system theme.
- `cargo clippy --workspace --all-targets -- -D warnings` is mandatory; keep
  unused imports and dead helpers out.

## Definition of done

- UI reuses existing Vitral APIs wherever possible, or explains why not.
- Custom UI is classified and placed in the correct layer/folder.
- Colors, spacing, radii, typography, metrics, states and motion follow the
  design system.
- Keyboard, focus and accessibility behavior are preserved.
- Tests cover new non-trivial behavior or helpers.
- Formatting, clippy, tests and build pass.
- Public library/API changes update rustdoc and `docs/components.md` or
  `docs/usage.md` as appropriate.
