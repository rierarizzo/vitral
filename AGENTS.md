# Agent guide

Vitral is a Windows-first UI toolkit for Rust built directly on GPUI. It is a
small design system—theme, motion, scroll, primitives and WinUI-style
components—not a XAML/WinUI port. Apps compose screens with GPUI's flex layout
through Vitral's patterns, layout and controls.

If the user asks you to use Vitral in an app (for example *"Use Vitral
(https://github.com/rierarizzo/vitral) for this app"*), read
[`docs/agent-guide.md`](docs/agent-guide.md) first. It is the end-to-end
workflow for building apps with Vitral and covers fetching the repository,
using the `cargo-generate` template, locating the dependency source, app
layers, component selection, custom UI and validation. The crate-level rustdoc
in `crates/ui/src/lib.rs` is the API usage contract and its examples are
compile-checked by `cargo test --doc`.

## Guides

- [Agent guide](docs/agent-guide.md): workflow for building apps with Vitral.
- [App structure](docs/app-structure.md): layers, files and entry point.
- [Components](docs/components.md): every control, pattern, layout and primitive.
- [Design system](docs/design-system.md): tokens, typography, spacing, radii,
  surfaces, motion and accessibility.
- [Custom components](docs/custom-components.md): building missing UI the
  Vitral way, and promotion rules.
- [Usage](docs/usage.md): composition, state, selection, themes, windows,
  layout, motion and known limitations.
- [Architecture](docs/architecture.md): contribution rules and boundaries.
- [References](docs/references.md): WinUI, Fluent 2 and Windows guidance.

## Hard rules

- Call `vitral_ui::init(cx)` once before opening a window (`window::open` does
  it) and import `vitral_ui::prelude::*` in UI files.
- Build screens from Vitral patterns (`AppShell`, `Page`, `PageHeader`,
  `Section`, `SettingsGroup`, `SettingsCard`, `EmptyState`), layout
  (`StackPanel`, `SizeClass`), controls and primitives before styling raw GPUI
  `div()` trees. Raw GPUI is an escape hatch for custom visuals (canvas/media),
  isolated in a focused component and documented.
- Use `Theme::global(cx)` or semantic `Surface`/`TextColor`; never hard-code
  palette colors or `rgb()`/`rgba()` in app UI.
- Use `Space`/`spacing::*` for spacing, `radius::*` for corners,
  `TextBlock`/`TypeScale` for typography, `metrics::CONTROL_HEIGHT` /
  `metrics::COMPACT_CONTROL_HEIGHT` for control heights.
- Component and primitive spacing must match WinUI 3 theme metrics (paddings,
  margins, gaps, row heights and indicator insets). Use `spacing::*` for
  on-ramp values and named constants in `metrics.rs` with the WinUI resource
  name documented for off-ramp metrics. Never approximate component spacing;
  keep related controls consistent.
- Dependencies are limited to `gpui` and `gpui_platform` (plus
  `raw-window-handle` for platform interop). Do not add another dependency for
  layout, styling or state.
- Keep keyboard focus, Tab order, Enter/Space activation, arrow/Escape
  navigation and accessible labels intact. Icon-only controls require an
  accessible label.
- Reusable behavior belongs in `crates/ui` when contributing to Vitral;
  screen-specific composition belongs in the app. In an external app, do not
  edit the `vitral-ui` dependency: create app-local primitives/components/
  patterns under `src/ui/` following
  [`docs/custom-components.md`](docs/custom-components.md). Move code into
  `crates/ui` only in the Vitral repository with explicit user confirmation.
- GPUI's `cx.set_reduce_motion` / `cx.reduce_motion()` is the only motion
  switch. `MotionConfig` only holds durations. Use `with_animation` for
  declarative motion; manual tweens in `crates/ui` go through
  `motion::Transition` and never call `Window::request_animation_frame`
  directly.
- Global setters refresh open windows; apps using System theme observe window
  appearance themselves.
- When bumping the workspace version or tagging a release, update the
  `vitral-ui` tag in `apps/template/Cargo.toml.liquid` so generated apps pin
  the matching release.
- Update rustdoc and the relevant file in `docs/` when public API or usage
  changes. Use conventional commits; never release, bump versions or push
  unless asked.

## Workspace (Vitral repository)

- `crates/ui/src/theme.rs`: light/dark semantic color tokens and fonts.
- `crates/ui/src/spacing.rs`: Fluent 2 spacing ramp.
- `crates/ui/src/motion.rs`, `scroll.rs`: animation timing and smooth scrolling.
- `crates/ui/src/primitives/`: reusable behavior.
- `crates/ui/src/components/`: public controls; re-exported by `vitral_ui::prelude`.
- `apps/template`: canonical app; reference for new apps and custom UI.
- `apps/greenchat`, `apps/gallery`, `apps/blanket`, `apps/photos`: reference apps.

## Commands (Vitral repository)

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo doc -p vitral-ui --no-deps   # with RUSTDOCFLAGS=-D warnings in CI
cargo run -p template
cargo run -p gallery
cargo run -p greenchat
```

Detailed conventions live in [docs/architecture.md](docs/architecture.md).
User-facing guides: [usage](docs/usage.md), [components](docs/components.md),
[design system](docs/design-system.md), [references](docs/references.md).
