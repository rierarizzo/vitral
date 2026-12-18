<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="branding/logo-dark.svg">
  <img src="branding/logo.svg" alt="Vitral logo" width="120">
</picture>

# Vitral

A Windows-first UI toolkit for Rust, built directly on
[GPUI](https://github.com/zed-industries/gpui).

WinUI-inspired surfaces and interactions with Vitral's own glass-and-light identity.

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

## Documentation

- [Usage](docs/usage.md): composing screens, state, selection, themes, spacing, motion and scroll.
- [Components](docs/components.md): control list, patterns and keyboard conventions.
- [Architecture](docs/architecture.md): contribution rules and design boundaries.
- [References](docs/references.md): WinUI, Fluent 2 and Windows guidance.

## Agent skills

Vitral ships a portable [Agent Skill](https://agentskills.io/specification) in
[`skills/vitral/`](skills/vitral/SKILL.md) that teaches coding agents to
build consistent Vitral apps and custom components, reuse Vitral when possible
and follow WinUI 3 + Fluent 2 design rules even when the app lives outside this
repository.

Install it into any app project with the
[`skills`](https://github.com/vercel-labs/skills) CLI; cloning this repository is
not required:

```bash
npx skills add rierarizzo/vitral --skill vitral
```

Project-local installation is the default (`.agents/skills/vitral` with
links for supported agents). Useful options:

```bash
# Target a specific supported agent
npx skills add rierarizzo/vitral --skill vitral -a opencode

# Install globally instead of per project
npx skills add rierarizzo/vitral --skill vitral -g

# Copy files when symlinks are unavailable
npx skills add rierarizzo/vitral --skill vitral --copy

# Pin the skill to the same release tag used by vitral-ui
npx skills add rierarizzo/vitral@v<version> --skill vitral

# Update installed skills later
npx skills update
```

The skill is plain `SKILL.md` + references/assets and does not depend on
OpenCode. `npx skills` supports OpenCode, Claude Code, Codex, Cursor and other
Agent Skills clients; for clients without the CLI, copy
`skills/vitral/` into that client's project or global skills directory.
Requires Node.js 22.20 or later.

## License

Licensed under either of [MIT License](LICENSE-MIT) or
[Apache License, Version 2.0](LICENSE-APACHE).
