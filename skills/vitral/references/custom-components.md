# Custom components

Use this reference when an existing Vitral control or pattern does not fit, or
when changing reusable UI in `crates/ui`. A custom component must look and
behave like it belongs to Vitral, not like an isolated widget.

## Decision gate

Before writing UI, answer:

1. Does an existing Vitral component, layout or pattern already cover it?
   Reuse or compose those first.
2. Is this a reusable behavior (focus, keyboard, pointer, measuring) rather
   than a styled control? -> **Primitive**.
3. Is this a reusable styled widget with its own states? -> **Component**.
4. Is this a screen-level composition of controls/tokens? -> **Pattern**.
5. Is it specific to one app? -> keep it in that app's `src/ui/`.

Location:

- App-local primitive: `src/ui/primitives/<name>.rs` plus `primitives.rs`.
- App-local component: `src/ui/components/<name>.rs` plus `components.rs`.
- App-local pattern: `src/ui/patterns/<name>.rs` plus `patterns.rs`.
- Library: `crates/ui/src/primitives|components|patterns/<name>.rs`, module
  declaration, public export and prelude as appropriate. Do not edit
  `crates/ui` unless the task asks for a library change or the user confirms
  promotion.

## API contract

Follow the existing builder style:

```rust
pub struct Example {
    id: ElementId,
    value: f32,
    on_change: Option<Rc<dyn Fn(f32, &mut Window, &mut App) + 'static>>,
    // style/presentation fields
}

impl Example {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self { /* ... */ }
    pub fn on_change(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Self { /* ... */ }
}
```

Conventions:

- Constructors take an `ElementId`/id and the required content or value.
- Optional behavior and presentation use fluent builders.
- Implement `Styled` for layout overrides when the component is a visual
  container; do not expose raw internal fields.
- Implement `RenderOnce` for stateless builder elements or use an entity when
  the control owns runtime state (text editing, popup state, etc.).
- Use `IntoElement` for composite helpers only when a `RenderOnce` component
  would add no value; prefer the public struct pattern for reusable widgets.
- Use type aliases like `Rc<dyn Fn(...)>` for callback fields and keep
  callbacks `'static`.
- Keep public API small and predictable; match sibling Vitral components
  (`.label()`, `.disabled()`, `.tooltip()`, `.variant()`, `.size()`, etc.).

## Controlled vs entity-backed

- **Controlled**: app stores the value; the component renders from that value
  and reports changes through callbacks. The callback updates app state and
  calls `cx.notify()`. Examples: `Button`, `CheckBox`, `ToggleSwitch`,
  `Slider`, `ListView`, `GridView`, `SelectorBar`.
- **Entity-backed**: the control owns focused/editing/scroll/selection state;
  the app creates it with `cx.new`. Examples: `TextBox`,
  `AutoSuggestBox`, `ComboBox`, `DropDownButton`.
- If a custom component is mostly app state, keep it controlled. If it owns
  focus/IME/scroll runtime state, use an entity and observe/update it from the
  app.
- Preserve the distinction in builders (`.checked()`, `.on()`, `.selected()`,
  `.open()`) and do not silently coerce invalid indices.

## States and interaction

Every interactive component should define:

- rest, hover, pressed, focused, selected, disabled;
- pointer cursor and press feedback where interactive;
- visible focus ring using `theme::focus_ring(&theme)`;
- disabled semantics: no pointer/keyboard activation, visually disabled,
  accessible disabled state;
- keyboard activation: Enter/Space for buttons, arrows within ranges/lists,
  Escape for dismissing overlays, Tab/Shift-Tab traversal.

Use `ButtonBase`/`ToggleButton`/`RangeBase`/`Popup` primitives when the
behavior matches an existing primitive. Do not recreate focus/disabled
handling by hand if a primitive already provides it.

## Styling rules

- Colors: `Theme` semantic tokens only; no `rgb`/`rgba` literals in app code.
  If a WinUI component metric has no token, document the exception.
- Spacing: `spacing::*`/`Space`; control-internal geometry may use a literal
  only when icon/thumb alignment demands it.
- Typography: `TypeScale` methods or `TextBlock` variants; no raw size/line
  height pairs for generic labels.
- Radii: `radius::CONTROL`, `radius::OVERLAY`, `radius::PILL`.
- Surfaces: `Surface`/`Border`/`Card`; focus on semantic state, not palette.
- Motion: `with_animation`/`motion::Transition`; no direct
  `request_animation_frame`; respect `cx.reduce_motion()`.
- Keep spacing geometry consistent with sibling controls and WinUI resources
  (`references/winui-metrics.md`).

## Accessibility checklist

- Accessible name on every control (`accessibility_label` or constructor
  label); visual text alone is not a substitute for a role when generic.
- Correct `Role` for custom button/list/switch/dialog surfaces.
- Focusable/tab stop matches actual interactivity; disabled controls are not
  focusable unless WinUI specifies otherwise.
- Keyboard behavior matches the nearest WinUI control.
- Tooltips are optional hints, never the only accessible label.
- Do not trap focus except modal scopes; restore focus when overlays close.

## Layout and composition

- Prefer `StackPanel` + `Space` and `Border` + `Surface` over custom `div`
  trees.
- Use `Border`/`Card` for surfaces, `TextBlock` for labels, and existing
  layout/pattern APIs for screen structure.
- If a custom component needs to anchor to another element, accept/emit
  `Bounds<Pixels>` or use `BoundsTracker` rather than duplicating prepaint
  listeners.
- Respect parent flex/min-width/truncation behavior; long text must truncate
  or wrap deliberately.

## Tests and docs

Add tests next to the component or helper for non-trivial logic:

- builder defaults and option storage;
- pure formatting/geometry/state helpers;
- keyboard/index/token mapping behavior;
- accessibility labels and disabled/action gating.

When changing the library:

- Keep module layout: `<name>.rs` in the matching folder, `mod <name>;` and
  `pub use <name>::...;` in `components.rs`/`primitives.rs`/`patterns.rs`, and
  update `lib.rs` prelude if public app-facing.
- Add rustdoc on public items with a short usage example when helpful.
- Update `docs/components.md` or `docs/usage.md` when public API or usage
  changes.
- Run `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace` and `cargo doc -p vitral-ui --no-deps` (with
  `RUSTDOCFLAGS=-D warnings` if configured).

## Minimal component skeleton

```rust
use gpui::{App, ElementId, IntoElement, RenderOnce, Window, div, prelude::*};
use vitral_ui::prelude::*;

#[derive(IntoElement)]
pub struct StatusPill {
    id: ElementId,
    label: SharedString,
    tone: StatusTone,
}

impl StatusPill {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            tone: StatusTone::Neutral,
        }
    }

    pub fn tone(mut self, tone: StatusTone) -> Self {
        self.tone = tone;
        self
    }
}

impl RenderOnce for StatusPill {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let _ = (self.id, theme);
        // Compose TextBlock / Border / InfoBadge / existing Vitral controls.
        div().child(self.label)
    }
}
```
