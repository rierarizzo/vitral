<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="branding/logo-dark.svg">
  <img src="branding/logo.svg" alt="Vitral logo" width="120">
</picture>

# Vitral

A Windows-first UI toolkit for Rust, built directly on
[GPUI](https://github.com/zed-industries/gpui).

WinUI-inspired surfaces and interactions with Vitral's own glass-and-light identity.

Vitral is a personal toolkit for my own Rust apps. I maintain the core while
coding agents compose the interfaces on top of it using this repository's
components, patterns and documentation. It is public in case it is useful to
others, but its scope follows my needs.

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE-MIT)
[![License: Apache 2.0](https://img.shields.io/badge/license-Apache%202.0-blue.svg)](LICENSE-APACHE)

</div>

Only `gpui` and `gpui_platform` (plus `raw-window-handle` for platform interop)
are dependencies.

> Current status: alpha. The API may still change between alpha releases.

## Workspace

```text
crates/ui/primitives   # ButtonBase, ToggleButton, RangeBase, Popup
crates/ui/components   # WinUI-style controls
crates/ui/layout       # StackPanel, SizeClass
crates/ui/patterns     # AppShell, Page, PageHeader, Section, SettingsGroup, EmptyState
crates/ui              # theme, motion, spacing and scroll foundations
apps/template          # Canonical app: start here
apps/gallery           # Component gallery: previews every control
apps/greenchat         # Reference demo: WhatsApp-style messaging app
apps/blanket           # Windows-style ambient sound app replica
apps/photos            # Windows Photos-style viewer
```

## Quick start

Add Vitral to `Cargo.toml` (match `<version>` to the workspace version):

```toml
vitral-ui = { git = "https://github.com/rierarizzo/vitral", tag = "v<version>" }
# or, once published: vitral-ui = "<version>"
```

Call `vitral_ui::init(cx)` once before opening a window and import
`vitral_ui::prelude::*`.

```powershell
cargo run -p template
cargo run -p gallery
cargo run -p greenchat
cargo run -p blanket
cargo run -p photos -- path\to\image.png
cargo test --workspace
```

Create a separate app from the template with
[`cargo-generate`](https://cargo-generate.github.io/cargo-generate/):

```bash
cargo generate --git https://github.com/rierarizzo/vitral.git apps/template --name my-app
```

## Documentation

- [Usage](docs/usage.md): composing screens, state, selection, themes, spacing, motion and scroll.
- [Components](docs/components.md): control list, patterns, primitives and keyboard conventions.
- [Design system](docs/design-system.md): tokens, typography, spacing, surfaces, motion and accessibility.
- [App structure](docs/app-structure.md): layers, files and entry point.
- [Custom components](docs/custom-components.md): building missing UI the Vitral way.
- [Architecture](docs/architecture.md): contribution rules and design boundaries.
- [References](docs/references.md): WinUI, Fluent 2 and Windows guidance.

## License

Licensed under either of [MIT License](LICENSE-MIT) or
[Apache License, Version 2.0](LICENSE-APACHE).
