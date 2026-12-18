# Audit and promotion

Use this reference when reviewing an existing app for Vitral consistency or
deciding whether an app-local component belongs in the library.

## Audit workflow

1. **Inventory UI**
   - List screens, controls, custom components and styling helpers.
   - Note architecture layers and where raw `div()`/`px()`/color literals live.
   - Read the nearest Vitral source and docs if available.

2. **Find hand-rolled equivalents**
   Search the app for common duplicates:

   - `div()` with `rounded`, `bg`, `border_1` -> `Border`/`Card`/`Surface`.
   - `div().text_caption()/text_body()/... .text_color(theme.*)` -> `TextBlock`
     with `TextVariant` + `TextColor` (keep explicit color only when needed).
   - manual `flex().gap()` rows/columns -> `StackPanel` + `Space` where it
     matches layout semantics.
   - manual setting heading/cards -> `SettingsGroup`/`SettingsCard`.
   - manual centered empty/error blocks -> `EmptyState` where content fits,
     otherwise keep `InfoBar`/custom state and explain why.
   - `on_children_prepainted` storing trigger bounds -> `BoundsTracker`.
   - recreated buttons/inputs/toggle/lists -> existing Vitral controls.
   - custom slide/selection/caret animation -> `with_animation` or
     `motion::Transition` respecting reduced motion.

3. **Replace incrementally**
   - Preserve visible behavior and keyboard/pointer semantics.
   - Replace high-impact/shared patterns first (surfaces, labels, settings
     rows, triggers).
   - Do not rewrite intentional showcase/demo code or custom GPU/canvas
     artwork just to remove `div()`.
   - If behavior would change, leave the manual implementation and document
     the exception (for example: custom breakpoints, gradient artwork,
     app-specific split layouts, WinUI color overrides not modeled by tokens).

4. **Report**
   - Summarize replaced UI per app.
   - List remaining exceptions with concrete reasons.
   - Run validation and report results.

## Exceptions to document

App UI may keep raw GPUI/colors when:

- It paints custom artwork/canvas/media (images, waveforms, status artwork).
- A layout genuinely differs from `AppShell`/`Page`/`StackPanel` semantics and
  expressing it with patterns would alter visible layout.
- A WinUI visual state or metric is not modeled by the library and changing
  it would alter behavior; add a local component or documented override.
- The app intentionally demonstrates raw design tokens (design-system gallery
  swatches/type samples).

When keeping an exception, make it a focused custom component or a commented
escape hatch, not scattered inline styling across screens.

## Promotion review to `crates/ui`

Evaluate each app-local custom component/primitive/pattern:

| Criterion | Promote if | Keep local if |
| --- | --- | --- |
| Reuse | Used by more than one app, or clearly library-general | Specific to one app's domain |
| Generality | No app model/file/state assumptions; API is reusable | Coupled to app state, palette or assets |
| Design coherence | Matches WinUI/Fluent behavior and Vitral naming/tokens | One-off visual experiment |
| Maintenance | Worth testing/documenting as public API | Prototype/unstable behavior |
| Scope | Fits an existing primitive/component/pattern layer | Needs a new layer or broad framework |

Output a decision table with component, decision (`promote` or `keep local`)
and justification. For a promotion candidate, specify:

- target layer/folder and public API shape;
- required generic callback/state changes;
- tests and docs updates;
- migration of app call sites.

**Do not move code into `crates/ui` unless the user explicitly confirms
promotion.**

## Refactor checklist

- [ ] Hand-rolled patterns identified and mapped to Vitral APIs.
- [ ] Behavior and accessibility preserved (focus, Tab, Enter/Space, arrows,
      Escape, labels).
- [ ] No raw palette colors or unjustified pixel values added to screens.
- [ ] Exceptions are documented and scoped.
- [ ] Custom UI classified in the correct layer/folder.
- [ ] Tests/build/fmt/clippy pass.
- [ ] Docs updated for public API changes.
- [ ] Promotion decisions reported; nothing moved without confirmation.
