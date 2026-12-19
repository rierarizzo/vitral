# Custom components

Use this guide when Vitral has no control or pattern for a required piece of
UI, or when changing reusable UI inside `crates/ui`. Custom UI must look and
behave like part of Vitral: same tokens, layout conventions, interaction
states, accessibility and file layout. Do not bolt on a one-off styled `div()`
chain in screen code.

## Decision gate

Answer before writing UI:

1. Does an existing Vitral component, pattern, layout or primitive cover it?
   Check [components](components.md) and the live source. Reuse or compose it.
2. Is it reusable behavior (focus, keyboard, pointer, measuring, popup
   logic) rather than a styled widget? -> **Primitive**.
3. Is it a reusable styled widget with states? -> **Component**.
4. Is it a screen-level composition of controls/tokens? -> **Pattern**.
5. Is it specific to one screen? -> Keep composition in that screen, but
   extract app-local components when used more than once.

If it is a WinUI-style control, match WinUI 3 behavior and metrics rather than
inventing new visuals.

## Placement and files

In an app:

- `src/ui/primitives/<name>.rs` plus its module declaration in `primitives.rs`.
- `src/ui/components/<name>.rs` plus `components.rs`.
- `src/ui/patterns/<name>.rs` plus `patterns.rs`.

In Vitral itself: `crates/ui/src/primitives|components|patterns/<name>.rs`,
module declaration, public re-export and prelude entry when public. Library
code is documented with rustdoc and covered by tests.

Do not edit `crates/ui` from an app to add app UI. Build it in the app; moving
it into the library requires explicit user confirmation (see
[Promotion](#promotion-to-cratesui)).

## The Vitral way to build a component

Read a sibling component before writing a new one (for example
`crates/ui/src/components/button.rs`, `check_box.rs`, `settings_card.rs`).
Follow the same structure:

1. **Public builder struct** with a `new` taking an `ElementId`/id and required
   content or value, optional behavior/presentation as fluent builders
   (`.variant()`, `.disabled()`, `.checked()`, `.tooltip()`, `.on_change()`).
   Implement `Styled` for layout overrides on visual containers. Do not expose
   raw internal fields.
2. **Controlled or entity-backed**:
   - Controlled: app owns the value; the component renders from it and reports
     changes through callbacks. Use this unless the component owns runtime
     state.
   - Entity-backed: owns focus/editing/popup/scroll state; created with
     `cx.new`. Examples: `TextBox`, `AutoSuggestBox`, `ComboBox`,
     `DropDownButton`.
   Keep callback types `Rc<dyn Fn(...) + 'static>` and match sibling naming
   (`.checked()`, `.on()`, `.selected()`, `.open()`, `.on_click()`,
   `.on_select()`, `.on_change()`). Never silently coerce invalid input.
3. **Primitives first**: compose `ButtonBase`, `ToggleButton`, `RangeBase` or
   `Popup` from `vitral_ui::primitives` when behavior matches. Do not
   reimplement focus/disabled/keyboard/dismiss handling by hand.
4. **Token-only styling**: colors from `Theme::global(cx)` or semantic
   `Surface`/`TextColor`; spacing from `Space`/`spacing::*`; radii from
   `radius::*`; typography from `TypeScale`/`TextBlock`; heights from
   `metrics::CONTROL_HEIGHT` / `COMPACT_CONTROL_HEIGHT`. WinUI off-ramp
   metrics belong in `crates/ui/src/metrics.rs` with the WinUI resource name
   in a comment. Component-internal literals are only for intrinsic geometry
   such as icon alignment; apps still use the ramp around the component.
5. **Motion**: use `with_animation` with the public `motion::ease_*` curves;
   respect `cx.reduce_motion()`. Never call `Window::request_animation_frame`
   directly from app code. Manual tween transitions are internal to
   `crates/ui`; keep custom components declarative with `with_animation`.
6. **Tests**: cover the component's non-trivial logic next to the component
   (state transition helpers, index mapping, keyboard movement, etc.).

## States and interaction

Every interactive component defines, where applicable:

- rest, hover, pressed, focused, selected/checked, disabled;
- pointer cursor and press feedback;
- visible focus ring (`theme::focus_ring(&theme)`), without layout shift;
- disabled semantics: no pointer/keyboard activation, visually disabled,
  accessible disabled state;
- keyboard activation: Enter/Space for buttons, arrows within ranges/lists,
  Escape for dismissing overlays, Tab/Shift-Tab traversal;
- button tooltips after WinUI's hover delay only when helpful, never as the
  only accessible label.

Hover styles stay instant; animate state changes and surface appearances.

## Accessibility checklist

- Accessible name on every control (constructor label or
  `.accessibility_label`); visual text is not a substitute for role on
  generic surfaces.
- Correct `Role` for custom button/list/switch/dialog surfaces.
- Focusable/tab stop matches actual interactivity; disabled controls are not
  focusable unless WinUI specifies it.
- Keyboard behavior matches the nearest WinUI control.
- Do not trap focus outside modal scopes; restore focus when overlays close.
- State is never communicated by color alone.

## Visual identity

Vitral is Windows-first: rectangular Fluent surfaces, thin hairlines, subtle
washes, semantic copper accent and a teal “refraction” detail only through
`theme::refraction`. Glass-and-light identity comes from layering
(`theme.layer` on Mica, `theme.card` on the page, `theme.overlay` for floating
surfaces), not from arbitrary transparency or gradients. Keep cards and
content panels flat; only tooltips/flyouts/dialogs use `elevation_shadow`.
Do not add brand colors, stock icon fonts (use Segoe Fluent Icons glyphs via
`FontIcon`), or bespoke radii. Follow [design system](design-system.md).

## Exceptions to document

Raw GPUI/colors may remain only for:

- canvas/GPU artwork, images, media, waveforms and custom-drawn visuals;
- a layout that genuinely differs from `AppShell`/`Page`/`StackPanel`
  semantics and cannot be expressed with them without changing behavior;
- a WinUI metric/state not modeled by the library, isolated in a custom
  component with a comment explaining why.

Keep each exception in one focused component, not scattered inline across
screens. Document the reason in code next to it.

## Promotion to `crates/ui`

Promote an app-local component only if it is reused across apps or clearly
general, free of app state/palette/assets, consistent with WinUI/Fluent
behavior and Vitral naming/tokens, and worth testing and documenting as public
API. Report a recommendation with target layer/folder, API shape, tests and
docs updates; do not move code without explicit user confirmation.

## Review checklist

- [ ] Existing Vitral controls/patterns were checked first and reused.
- [ ] Custom UI is classified and placed in the correct layer/folder.
- [ ] Behavior, focus, Tab order, keyboard and labels are preserved.
- [ ] No raw palette colors, literal type sizes or unjustified pixels in
      screen code.
- [ ] Motion respects reduced motion and avoids direct frame scheduling.
- [ ] New non-trivial logic has tests.
- [ ] `cargo fmt`, clippy and tests pass.
- [ ] Public library changes update rustdoc and `docs/`.
