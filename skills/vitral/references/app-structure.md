# App structure

Use this reference for new Vitral apps, architecture changes and module layout.
Apps normally live outside the Vitral repository; the only required package is
the `vitral-ui` dependency.

## Locate Vitral and its version

1. Read the app's `Cargo.toml` and `Cargo.lock`.
2. Find the resolved dependency manifest:

   ```sh
   cargo metadata --format-version 1
   ```

   Look for the package named `vitral-ui` and its `manifest_path`.
3. Read the source under `crates/ui/src/` when present:
   `theme.rs`, `spacing.rs`, `radius.rs`, `metrics.rs`, `motion.rs`,
   `layout.rs`, `primitives/`, `components/` and `patterns/`.
4. For a new app, pin `vitral-ui` to the tag/version the user requests. Do not
   guess a tag.

Minimal standalone `Cargo.toml` dependency block:

```toml
[dependencies]
gpui = "=0.3.0"
gpui_platform = "=0.3.0"
vitral-ui = { git = "https://github.com/rierarizzo/vitral", tag = "v<version>" }
```

`apps/template` in the Vitral repository is the canonical composition example.
For an external app, copy and edit `assets/app-template/` from this skill.

## Entry point

Call `vitral_ui::init(cx)` once before opening a window, or use
`window::open`, which initializes Vitral for you. Import
`vitral_ui::prelude::*`.

```rust
use gpui_platform::application;
use vitral_ui::prelude::*;

fn main() {
    application().run(|cx| {
        window::open(cx, infrastructure::window_config(), ui::AppView::new);
    });
}
```

For custom window configuration use `WindowConfig` and keep size/backdrop
choices in `infrastructure/`.

## Layers

```text
src/
├── main.rs            # composition root: modules and application launch
├── domain/            # pure models, enums, rules; no GPUI or UI imports
├── application/       # app state, state transitions, use cases
├── infrastructure/    # assets, files, clock, theme/palette, window config
└── ui/
    ├── mod.rs         # Render impl and screen routing
    ├── components.rs  # module file; components/ only if custom controls exist
    ├── components/
    ├── patterns.rs    # module file; patterns/ only if screen compositions exist
    ├── patterns/
    ├── primitives.rs  # module file; primitives/ only if app behavior primitives exist
    └── primitives/
```

Rules:

- `domain/` has no dependency on GPUI, Vitral UI or infrastructure.
- `application/` depends on domain and may receive externally fetched data;
  keep platform integration in infrastructure.
- `infrastructure/` adapts Cargo dependencies and platform/OS behavior
  (files, clipboard, assets, local time, theme setup, window config).
- `ui/` renders with Vitral/GPUI and depends on application/domain state.
- Keep module files (`components.rs`, `patterns.rs`, `primitives.rs`) next to
  their folders, mirroring `apps/greenchat/src/ui/` and `apps/gallery/src/ui/`.
- Create only the subfolders that are actually needed.

## Custom UI placement

| Kind | Location | Examples |
| --- | --- | --- |
| Reusable behavior (focus, keyboard, measuring, anchoring) | `src/ui/primitives/` | bounds tracking adapted to app state |
| Reusable styled widget | `src/ui/components/` | chat avatar, message bubble, status card |
| Screen-level composition | `src/ui/patterns/` | chat list + conversation layout, settings page shell |
| One-off screen rendering | `src/ui/mod.rs` or a screen module | page render methods |

Keep app-specific components local until reuse in more than one app and
generality justify promoting them to `crates/ui`.

## State and wiring

- Keep controlled values in application state and pass them to Vitral controls
  through builders; update state in callbacks and call `cx.notify()`.
- Keep entity-owned controls (`TextBox`, `ComboBox`, `DropDownButton`,
  `AutoSuggestBox`) as `Entity<T>` fields when their runtime state is owned by
  the control. Observe entities with `cx.observe` or update them through
  `Entity::update`.
- Keep `WindowState` in the app view and call `window_state.apply(window, cx)`
  when preferences change. Observe window appearance when the app offers a
  System theme option.
- Use `ScrollHandle`s for programmatic scrolling (`scroll_to_bottom`, reset to
  top on page change) and attach them to `ScrollViewer`/`Page`. Scrollable
  controls draw their overlay scrollbar; no app setup is needed.
- Spawn async work with `cx.spawn`; update the owning entity through its weak
  handle and guard stale async results with a token when needed.

## Theme and window setup

- Apply custom palettes with `ThemeBuilder` once during app startup.
- Use `ThemePreference::from_index` and `BackdropChoice::from_index` for settings
  combo boxes instead of duplicating index mapping.
- Paint the root with `window_state.base_color(&theme)` or let `AppShell` do it;
  over Mica the root stays transparent and the shell paints the content layer
  (`theme.layer`, `theme.mica_alt_layer` for Mica Alt).
- `Mica`/`Mica Alt` are opt-in on supported Windows 11 builds; the library
  already falls back to opaque when unavailable.

## Assets and icons

- Use embedded assets through `AssetSource` / `with_assets` for files not
  provided by Vitral's `FontIcon` glyphs.
- Prefer `FontIcon` for Segoe Fluent Icons symbols.
- Keep asset path constants in infrastructure or assets module.

## Validation

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build
```

If the app is a standalone package instead of a workspace, substitute the
appropriate package commands; keep clippy denied warnings.
