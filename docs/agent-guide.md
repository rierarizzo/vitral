# Agent guide: building an app with Vitral

This is the playbook for coding agents. Follow it whenever the user asks to
build or change an app using Vitral (for example: *"Use Vitral
(https://github.com/rierarizzo/vitral) for this app"*).

Goal: produce clean, consistent Vitral UI without the user hand-writing UI/UX.
Use existing Vitral APIs first; when something is missing, build it as a
proper app-local primitive, component or pattern that follows Vitral's code
organization, design tokens and behavior.

## Start here

1. **Read Vitral's API contract (rustdoc).** Start with the crate-level docs
   in `crates/ui/src/lib.rs` (or `cargo doc -p vitral-ui --no-deps --open`).
   They cover the usage contract, quick start and module map; the examples
   across the public API are compile-checked with `cargo test --doc`.
2. **Read the rules and guides.** From the Vitral repository at the requested
   URL/tag, read:
   - [`AGENTS.md`](../AGENTS.md): hard rules and commands.
   - [App structure](app-structure.md): layers, files and where UI goes.
   - [Components](components.md): controls, patterns, layout and primitives.
   - [Design system](design-system.md): tokens, surfaces, typography, radii,
     spacing, motion, accessibility.
   - [Custom components](custom-components.md): how to build what Vitral does
     not provide.
   - [Usage](usage.md): recipes for screens, state, selection, themes,
     windows, layout, motion and scrolling.
3. **Fetch the repository if you only have the URL.** Use `git clone` or add
   the dependency and read the Cargo checkout (`cargo metadata --format-version 1`
   gives the `vitral-ui` manifest path; the full repo is under
   `$CARGO_HOME/git/checkouts/`). Read `crates/ui/src/` there: the docs
   summarize APIs, the source and rustdoc are the source of truth. Do not
   invent tokens, metrics or component APIs.
4. **Create the app skeleton.**
   - With [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/):
     ```bash
     cargo generate --git https://github.com/rierarizzo/vitral.git apps/template --name my-app
     ```
   - Without it, copy `apps/template/src/`, `.gitignore` and `clippy.toml`,
     copy `AGENTS.md.liquid` and `README.md.liquid` as `AGENTS.md` and
     `README.md`, and adapt `Cargo.toml.liquid` as the app's `Cargo.toml`
     (replace `{{project-name}}` in all three).
   - The generated/copied app carries Vitral's layer layout, `window::open`
     entry point, a short bullet-style `AGENTS.md` linking to these guides, and
     a README pointing back to them.
5. **Pin the version.** If the user named a tag/version, use it. If only the
   URL was given, use the latest release tag (`git ls-remote --tags <url>`) or
   the repository version in `Cargo.toml`; do not guess. Inside the Vitral
   workspace, use `workspace = true` dependencies instead.
6. **Study the canonical app.** `apps/template` shows the expected layer
   layout and `AppShell`/`Page` composition. `apps/greenchat` and
   `apps/gallery` show larger examples.

## Non-negotiable rules

- Call `vitral_ui::init(cx)` once before opening a window; `window::open`
  already does it. Import `vitral_ui::prelude::*` in UI files.
- Build screens from Vitral patterns (`AppShell`, `Page`, `PageHeader`,
  `Section`, `SettingsGroup`, `SettingsCard`, `EmptyState`), layout
  (`StackPanel`, `SizeClass`) and controls. Raw GPUI `div()` styling is an
  escape hatch for custom visuals, not the default.
- Colors come from `Theme::global(cx)` or semantic choices (`Surface`,
  `TextColor`); spacing from `Space`/`spacing::*`; corners from `radius::*`;
  type from `TextBlock`/`TypeScale`; heights from `metrics::*`. Never add
  palette literals, raw `rgb()/rgba()`, literal type sizes, or off-ramp pixel
  gaps in app UI.
- Dependencies stay limited to `gpui`, `gpui_platform` (plus
  `raw-window-handle` only for platform interop) and `vitral-ui`. Do not add
  crates for layout, styling or state.
- Keep keyboard focus, Tab order, Enter/Space activation, arrow/Escape
  navigation and accessible labels intact. Icon-only controls require an
  accessible label.
- Follow [app structure](app-structure.md): `domain/` pure, `application/`
  state and transitions, `infrastructure/` platform adapters, `ui/` rendering.
  Do not mix rendering into domain/application or business rules into UI.
- Do not edit the `vitral-ui` dependency from an app. If Vitral lacks a
  needed primitive/component/pattern, build it in the app's `src/ui/` using
  [custom components](custom-components.md). Only change `crates/ui` in the
  Vitral repository when the user explicitly asks for a library change or
  confirms promotion.
- Motion uses `with_animation` with the public `motion::ease_*` curves; never
  call `Window::request_animation_frame` directly; respect `cx.reduce_motion()`.

## Implementation workflow

1. **Model first.** Put pages, item models, filters and stable IDs in
   `domain/`/`application/`. Screens receive state and emit actions; callbacks
   update state and call `cx.notify()`. Keep module structure flat and
   intentional; create folders only when needed.
2. **Inventory UI.** For each screen decide: shell/page pattern, sections,
   cards/settings rows, controls, overlays. Use the selection map below and
   check [components](components.md) before writing any custom visual.
3. **Compose the shell.** `AppShell::new(...)` owns window base color, title
   bar, optional `NavigationView` and the content layer; `Page::new(...)`
   owns scroll, padding, column and transitions. Keep `WindowState` for
   theme/backdrop; observe window appearance when offering System theme.
4. **Use semantics before styling.** Labels -> `TextBlock`; panels ->
   `Border`/`Card`; settings -> `SettingsGroup` + `SettingsCard`; stacks ->
   `StackPanel` + `Space`; overlay anchors -> `BoundsTracker`; empty states ->
   `EmptyState`. Read [usage](usage.md) for controlled vs entity-backed state
   and selection index mapping.
5. **Build missing UI locally.** Follow the decision gate and contract in
   [custom components](custom-components.md). Match Vitral's sibling file
   structure, builder style, tokens, states, accessibility, motion and tests.
   One component per file, with its module declaration beside the folder.
6. **Self-review for spaghetti.** Look for repeated `div()` styling, screen
   files doing model logic, raw colors or pixels, duplicated widgets, inline
   closures doing heavy work, and callbacks that forget `cx.notify()`. Replace
   hand-rolled surfaces/labels/gaps/buttons with Vitral APIs; isolate any
   justified raw GPUI exception in one component with a comment.
7. **Validate.** Run in the app (and workspace if applicable):

   ```powershell
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   cargo build
   ```

   Report what was verified. If a command cannot run in the environment, say
   so explicitly rather than claiming success.

## Selection map

| Need | Use |
| --- | --- |
| App shell, title bar, window base | `AppShell` |
| Scrolling page with standard padding | `Page` |
| Page title and description | `PageHeader` |
| Titled content section with action | `Section` |
| Settings section + rows | `SettingsGroup`, `SettingsCard` |
| Empty state | `EmptyState` |
| Surface panel / card | `Border`, `Card` |
| Stack layout and gaps | `StackPanel` + `Space` |
| Read-only text | `TextBlock` (`TextVariant`, `TextColor`) |
| Actions | `Button`, `IconButton`, `IconToggleButton`, `ToggleButton`, `HyperlinkButton` |
| Inputs | `TextBox`, `AutoSuggestBox`, `ComboBox`, `CheckBox`, `RadioButton`, `ToggleSwitch`, `Slider`, `SpinButton` |
| Lists, grids, repetition | `ListView`, `GridView`, `ItemsRepeater`, `ScrollViewer` |
| Navigation | `NavigationView`, `NavigationViewItem`, `SelectorBar`, `PipsPager`, `BreadcrumbBar`, `Expander` |
| Status/feedback | `InfoBadge`, `InfoBar`, `ProgressBar`, `ProgressRing`, `PersonPicture` |
| Menus/flyouts/dialogs | `DropDownButton`, `MenuFlyout`, `ContextFlyout`, `Flyout`, `ContentDialog` |
| Icons/avatars/brand | `FontIcon`, `PersonPicture`, `BrandMark` |
| Measure trigger for overlay | `BoundsTracker` |
| Base behavior for new controls | `ButtonBase`, `ToggleButton`, `RangeBase`, `Popup` |

The complete public inventory is in [components](components.md).

## Definition of done

- Screens are composed from Vitral patterns/layout/controls; raw GPUI or
  theme fields appear only in documented custom-visual exceptions.
- Logic lives in the right layer; repeated UI is extracted into app-local
  primitives/components/patterns following Vitral's file organization and
  API conventions.
- Colors, spacing, radii, typography, metrics, states, motion and
  accessibility follow [design system](design-system.md).
- Selection uses stable IDs translated to/from visible indices.
- Non-trivial custom behavior has tests; formatting, clippy and tests pass.
- Any public library change updates rustdoc and `docs/`.
