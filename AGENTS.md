# Agent guide

Vitral is a Windows-first UI toolkit for Rust built directly on GPUI. It is a
small design system—theme, motion, scroll, primitives and WinUI-style
components—not a XAML/WinUI port. Apps compose screens with GPUI's flex layout.

## Workspace

- `crates/ui/src/theme.rs`: light/dark semantic color tokens and fonts.
- `crates/ui/src/spacing.rs`: Fluent 2 spacing ramp.
- `crates/ui/src/motion.rs`, `scroll.rs`: animation timing and smooth scrolling.
- `crates/ui/src/primitives/`: reusable behavior.
- `crates/ui/src/components/`: public controls; re-exported by `vitral_ui::prelude`.
- `apps/greenchat`, `apps/gallery`: reference apps.

Only `gpui` and `gpui_platform` (plus `raw-window-handle` for platform interop)
are dependencies. Do not add another dependency for layout, styling or state.

## Commands

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo doc -p vitral-ui --no-deps   # with RUSTDOCFLAGS=-D warnings in CI
cargo run -p gallery
cargo run -p greenchat
```

## Key rules

- Call `vitral_ui::init(cx)` once before opening a window and import
  `vitral_ui::prelude::*`; build layout with GPUI flex primitives.
- Read colors from `Theme::global(cx)`; use `spacing::*` tokens for layout
  spacing; never hard-code palette colors in apps.
- Component and primitive spacing must match WinUI 3's theme metrics (paddings,
  margins, gaps, row heights and indicator insets). Use the WinUI 3 XAML resource
  values as the source of truth: `spacing::*` for values on the Fluent 2 ramp
  (`NONE` through `XXXL`), and shared named constants in `metrics.rs` for
  off-ramp WinUI component metrics (citing the WinUI resource name). Translate
  values consistently across sibling controls
  (Button/ToggleButton/HyperlinkButton/DropDownButton, ComboBox/MenuFlyout,
  NavigationView indicators, etc.). Never approximate component spacing or leave
  one control inconsistent with its shared metric; keep literals only for
  one-off intrinsic geometry and check related controls when changing spacing.
- Reuse existing components and primitives. Reusable behavior belongs in
  `crates/ui`; screen-specific composition belongs in the app.
- Keep keyboard focus, Tab order, Enter/Space activation and accessible labels
  intact.
- GPUI's `cx.set_reduce_motion` / `cx.reduce_motion()` is the only motion
  switch. `MotionConfig` only holds durations. Use `with_animation` for
  declarative motion; manual tweens in `crates/ui` go through
  `motion::Transition` and never call `Window::request_animation_frame` directly.
- Global setters refresh open windows; apps using System theme observe window
  appearance themselves.
- Update rustdoc and the relevant file in `docs/` when public API or usage
  changes; keep `skills/vitral/` references/assets aligned with public
  tokens, metrics and patterns. The skill lives in the repository root and must
  remain client-agnostic (plain `SKILL.md`, English). Use conventional commits;
  never release, bump versions or push unless asked.

Detailed conventions live in [docs/architecture.md](docs/architecture.md).
User-facing guides: [usage](docs/usage.md), [components](docs/components.md),
[references](docs/references.md).
