# Vitral app template

Copy this directory into the new app project, remove the `.template` suffix
from source/config files, and replace the placeholders:

- `{{crate_name}}`: lowercase crate name (for example `notes-app`)
- `{{app_title}}`: window/title-bar title
- `{{vitral_tag}}`: Vitral release tag, for example `v0.1.0-alpha.13`

Files:

```text
Cargo.toml.template      -> Cargo.toml
clippy.toml              -> clippy.toml
src/main.rs.template     -> src/main.rs
src/domain/mod.rs.template          -> src/domain/mod.rs
src/application/mod.rs.template     -> src/application/mod.rs
src/infrastructure/mod.rs.template  -> src/infrastructure/mod.rs
src/ui/mod.rs.template              -> src/ui/mod.rs
```

Then run:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build
```

Add `src/ui/components.rs`, `src/ui/patterns.rs` or `src/ui/primitives.rs`
plus matching folders only when the app needs custom UI. Keep screen-specific
composition in the app and promote reusable controls to Vitral only with
approval.
