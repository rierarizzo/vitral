# Architecture and contribution rules

Vitral is a small Windows-first design system for GPUI, not a runtime or a
WinUI port. Apps compose screens with Vitral's patterns and layout primitives;
raw GPUI layout is an escape hatch inside `crates/ui` or an app-local
component. Only `gpui` and `gpui_platform` (plus `raw-window-handle` for
platform interop) are dependencies; do not add another dependency for layout,
styling or state.

App-building workflow for coding agents: [agent guide](agent-guide.md), [app
structure](app-structure.md), [custom components](custom-components.md),
[components](components.md) and [design system](design-system.md).

## Boundaries

- `crates/ui/src/theme.rs`: semantic colors, fonts, the type scale and `ThemePreference`.
- `crates/ui/src/window.rs`: `WindowConfig`, `window::open` and `WindowState` for window creation, theme preference and backdrop.
- `crates/ui/src/spacing.rs`: Fluent 2 spacing ramp and the `Space` enum used by app-facing layout APIs.
- `crates/ui/src/layout.rs`: `StackPanel`, `SizeClass` and `size_class` for app composition.
- `crates/ui/src/patterns/`: screen-level compositions (`AppShell`, `Page`, `PageHeader`, `Section`, `SettingsGroup`, `EmptyState`).
- `crates/ui/src/radius.rs`: Windows 11 corner radii.
- `crates/ui/src/metrics.rs`: WinUI 3 control and component metrics.
- `crates/ui/src/motion.rs`: timings, easing and internal transition helper.
- `crates/ui/src/scroll.rs`: smooth scrolling configuration and spring.
- `crates/ui/src/primitives/`: reusable behavior (focus, keyboard, accessibility), including the shared overlay scrollbar.
- `crates/ui/src/components/`: public styled controls.
- `apps/template`: canonical Vitral app; the reference for agents and new apps.
- `apps/`: screen-specific composition and sample data only; `gallery`,
  `greenchat` and `photos` are control showcases, not templates.

## Building UI

Call `vitral_ui::init(cx)` once before opening a window and import
`vitral_ui::prelude::*`. Start from `apps/template`. Compose screens with
Vitral's `patterns` (`AppShell`, `Page`, `PageHeader`, `Section`,
`SettingsGroup`, `EmptyState`) and `layout` (`StackPanel`, `SizeClass`), using
`Space` for stack gaps. Raw GPUI (`div()`, `px()`, colors) belongs in
`crates/ui` or a focused app-local component under `src/ui/`, not in screen
code; `gallery`, `greenchat` and `photos` show controls with custom code and
are not templates. When Vitral lacks a primitive, component or pattern, build
it under the app's `src/ui/` following
[custom components](custom-components.md) instead of hand-styling screens.
Do not build a declarative grid, attached-property system or
VisualStateManager equivalent.

- **Colors**: read semantic colors from `Theme::global(cx)` (or the `theme`
  copied during render). Never hard-code palette colors in apps.
- **Spacing**: use `Space` (or `spacing::*` tokens inside `crates/ui`) for page,
  section, stack and outer control spacing. Use `M` inside groups and between content areas, `L` between
  groups and between a surface edge and its text, and `XXL` for desktop page
  padding and section separation. Reserve `XXXL` for large layout margins and
  2/6/10 px for icon alignment and optical nudges. Keep a section title closer to
  its content than to the previous section.
- **Exceptions**: distances above 32 px are layout dimensions (multiples of 4,
  not spacing tokens); negative offsets for overlapping badges are optical
  positioning. Component internals may keep a literal where geometry requires
  it, but new layout spacing goes through the ramp.
- **WinUI 3 metrics**: component and primitive paddings, margins, gaps, row
  heights and indicator insets must use WinUI 3's theme resource values as the
  source of truth (for example `ButtonPadding` `11,5,11,6`,
  `MenuFlyoutItemMargin` `4,2,4,2` and `MenuFlyoutItemThemePaddingNarrow`). Use
  `spacing::*` for on-ramp values and named constants in `metrics.rs` for
  off-ramp WinUI metrics, with the WinUI resource name documented next to each
  constant. Translate values consistently across sibling controls; keep
  literals only for one-off intrinsic geometry and never approximate a
  control's spacing or let it drift from its WinUI metric.
- **Components**: use an existing control instead of restyling a `div()`.
  Controlled controls take state from the app and report changes through
  callbacks with `cx.notify()`; entity-backed fields (`TextBox`, `ComboBox`,
  `DropDownButton`) are created with `cx.new`. Keep keyboard focus, Tab order,
  Enter/Space activation and accessible labels intact.
- **Where to change**: reusable behavior, tokens and styles belong in
  `crates/ui`; screen-specific composition belongs in the app. If an app needs
  to duplicate a control pattern, fix or extend the UI library instead.
- **Radii, typography and metrics**: use `radius::*` for corners and the
  `TypeScale` methods (`text_caption()` through `text_title_large()`) for text
  instead of literal `text_size`/`line_height` pairs. Control heights come from
  `metrics::CONTROL_HEIGHT` / `metrics::COMPACT_CONTROL_HEIGHT`. Reuse
  components rather than inventing new literal radii or type sizes.
- **Motion**: GPUI's `cx.set_reduce_motion` / `cx.reduce_motion()` is the only
  motion switch. `MotionConfig` only holds durations. Continuous looping
  decorations (the indeterminate `ProgressBar`, `ProgressRing`) are painted once
  and moved in the GPU scene with `Svg::with_timed_transformation`, so they do
  not re-render the owning view each frame. Use `with_animation` for one-shot
  transitions and `motion::Transition` for manual tweens; manual tweens in
  `crates/ui` never call `Window::request_animation_frame` directly (Clippy
  enforces this outside `motion.rs` and `scroll.rs`). Avoid
  `Animation::with_max_fps` for continuous motion: its timer misses vsync and
  drops fast displays to roughly 30 fps.
- **Global state**: `theme::set_mode`, `theme::apply_mode`, `motion::set_config`
  and `scroll::set_config` refresh open windows. Apps using the System theme
  observe window appearance themselves.

## Change checklist

- Update rustdoc on any public item and the relevant file in `docs/` when public
  API or usage changes.
  During a version bump/release, update the `vitral-ui` tag in
  `apps/template/Cargo.toml.liquid` to the release tag so generated apps pin a
  matching version.
- When public tokens, metrics, components or patterns change, update `docs/`
  (including `design-system.md` and `components.md` when applicable) and
  `apps/template` to match the source.
- Keep doc examples compile-checked: `cargo test --doc -p vitral-ui`.
- When adding or changing custom-UI guidance, keep `custom-components.md`,
  `app-structure.md` and `agent-guide.md` aligned.
- Test observable behavior next to the helper or component that owns it.
- Keep changes consistent with the surrounding code.
- Use conventional commits when committing (`feat(ui): ...`, `fix(ui): ...`).
- Never run a release, bump versions or push unless asked.
