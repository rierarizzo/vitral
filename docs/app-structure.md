# App structure

Vitral apps keep pure logic separate from rendering so agents and humans can
change UI without touching the core. `apps/template` is the canonical example;
`apps/greenchat` and `apps/gallery` show the same layout with more screens.

## Dependencies

A Vitral app depends only on GPUI, GPUI's platform crate and `vitral-ui`.

Generate a standalone app from the canonical template (this copies the source
tree and expands `Cargo.toml.liquid` into a valid app manifest):

```bash
cargo install cargo-generate --locked   # once per machine
cargo generate --git https://github.com/rierarizzo/vitral.git apps/template --name my-app
```

Without `cargo-generate`, copy `apps/template/src/`, `.gitignore` and
`clippy.toml` into a new project, copy `AGENTS.md.liquid` and
`README.md.liquid` as `AGENTS.md` and `README.md`, and use
`Cargo.toml.liquid` as the manifest. Replace `{{project-name}}` in those three
files with the app name and keep the `vitral-ui` tag aligned with the
repository version.

The generated manifest has this shape:

```toml
[package]
name = "my-app"
version = "0.1.0"
edition = "2024"
rust-version = "1.100"
publish = false

[dependencies]
gpui_platform = "=0.3.0"
vitral-ui = { git = "https://github.com/rierarizzo/vitral", tag = "v<workspace-version>" }
```

Use the tag or version the user asked for; if only the repository URL was
given, use the latest release tag (`git ls-remote --tags`) or the workspace
version in the repository's `Cargo.toml`. Do not guess. Inside the Vitral
workspace, apps use `workspace = true` dependencies instead.

The template includes its own `.gitignore` (`/target`), `clippy.toml` (the
`request_animation_frame` guard used by Vitral components) and a short
`AGENTS.md.liquid` that generates the app's `AGENTS.md` as a flat bullet list
in the same style as a global rules file, ready for app-specific bullets.

## Layers

```text
src/
├── main.rs            # composition root: modules and window launch
├── domain/            # pure models, enums, rules; no GPUI or UI imports
├── application/       # app state, state transitions, use cases
├── infrastructure/    # files, assets, clock, theme/window setup, adapters
└── ui/
    ├── mod.rs         # Render impl and screen routing
    ├── components.rs  # module file; components/ only if custom controls exist
    ├── components/
    ├── patterns.rs    # module file; patterns/ only if screen compositions exist
    ├── patterns/
    ├── primitives.rs  # module file; primitives/ only if behavior primitives exist
    └── primitives/
```

Rules:

- `domain/` has no dependency on GPUI, Vitral UI or infrastructure.
- `application/` owns app state and transitions. It may depend on domain; keep
  platform and file access in infrastructure, and UI types out of state where
  practical.
- `infrastructure/` adapts external systems: window config, theme setup,
  persistence, clock, sample assets.
- `ui/` renders with Vitral/GPUI and reads application state. Screen
  composition goes in `ui/mod.rs` or `ui/patterns/`; reusable widgets go in
  `ui/components/`.
- Keep module declarations in `components.rs`, `patterns.rs`,
  `primitives.rs` next to their folders. Create subfolders only when needed.
- Never edit the `vitral-ui` dependency for app-specific UI. Build it in the
  app first; promotion to `crates/ui` only happens in the Vitral repository
  when the user explicitly asks.

## Entry point and window

Use `window::open`; it initializes Vitral once (so most apps do not call
`vitral_ui::init` themselves), opens the window with the resolved backdrop and
activates the app:

```rust
use gpui_platform::application;
use vitral_ui::prelude::*;

fn main() {
    application().run(|cx| {
        window::open(
            cx,
            infrastructure::window_config(),
            application::AppView::new,
        );
    });
}
```

`infrastructure::window_config()` returns a `WindowConfig` (title, size,
minimum size, backdrop). Keep theme preference and backdrop state in a
`WindowState` in the app; apply it on startup and on settings changes, and
observe window appearance when following the System theme. See
[usage](usage.md#windows-themes-and-backdrop-mica).

## Rendering

Implement `Render` on the app view in `ui/mod.rs`. Build screens from
`AppShell` and `Page`, and route pages by updating state in `application/`
through callbacks with `cx.notify()`. `apps/template/src/ui/mod.rs` is the
reference to copy and adapt.

## Where UI goes

| Kind | Location | Examples |
| --- | --- | --- |
| App state, rules, navigation | `domain/` and `application/` | page enum, filters, selection ids |
| Reusable interaction behavior | `ui/primitives/` | custom focus/keyboard/measure behavior |
| Reusable styled widget | `ui/components/` | status card, chat bubble, custom tile |
| Screen-level composition | `ui/patterns/` | settings screen, editor pane |
| One-off screen layout | `ui/mod.rs` | screen routing |

If an app needs the same composition or control in two places, promote it
inside the app's `ui/` folders instead of copying it. See
[custom components](custom-components.md) for the full contract.
