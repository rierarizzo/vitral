# Using Vitral

Prefer Vitral APIs over hand-rolled styling. Use this reference to pick
controls, patterns and composition patterns, and to replace duplicated UI.

## Control selection map

| Need | Use |
| --- | --- |
| App shell, title bar, window base color | `AppShell` |
| Scrolling page with standard padding and transitions | `Page` |
| Page title and description | `PageHeader` |
| Titled content section with optional action | `Section` |
| Settings section with cards | `SettingsGroup`, `SettingsCard` |
| Empty content state | `EmptyState` |
| Surface panel / basic card | `Border`, `Card` |
| Single-line layout / gaps | `StackPanel` with `Space` |
| Text label | `TextBlock`, `TextVariant`, `TextColor` |
| Action buttons | `Button`, `IconButton`, `IconToggleButton`, `ToggleButton`, `HyperlinkButton` |
| Form input | `TextBox`, `AutoSuggestBox`, `ComboBox`, `CheckBox`, `RadioButton`, `ToggleSwitch`, `Slider` (`SliderAppearance::Media` for slim media bars), `SpinButton` |
| Lists and grids | `ListView`, `GridView`, `ItemsRepeater`, `ScrollViewer` |
| Navigation | `NavigationView`, `NavigationViewItem`, `SelectorBar`, `PipsPager`, `BreadcrumbBar`, `Expander` |
| Status and feedback | `InfoBadge`, `InfoBar`, `ProgressBar`, `ProgressRing` |
| Menus, flyouts, dialogs | `DropDownButton`, `MenuFlyout`, `ContextFlyout`, `Flyout`, `ContentDialog` |
| Icons and avatars | `FontIcon`, `BrandMark`, `PersonPicture` |
| Measure element bounds for overlays | `BoundsTracker` |

Check the live `crates/ui/src/components.rs`, `patterns.rs`, `layout.rs` and
`primitives.rs` for the current export list when the crate source is available.

Use `IconToggleButton::new(id, glyph, label)` for icon-only checked states
(play, mute, repeat, favorite): it requires the accessible label, takes
controlled `.checked(bool)` and reports the next state through `.on_change(bool, ...)`.
Use `.appearance(IconToggleButtonAppearance::Ghost)` to color only the checked
glyph instead of filling the button. Navigation rows can add an independent
`.trailing_action(IconButton)`; it is hidden while the pane is collapsed.
Use `Slider::appearance(SliderAppearance::Media)` for playback/volume bars; the
slim track hides its thumb at rest and reveals it on hover, focus or drag.

## Screen composition

Canonical app structure with `AppShell`:

```rust
AppShell::new("app-shell", "My App")
    .window_state(self.window_state)
    .subtitle(self.page.title())
    .icon(BrandMark::new())
    .nav(self.navigation(cx))
    .content(
        Page::new(("app-page", self.page.index()))
            .child(PageHeader::new("Home").description("Recent items."))
            .child(
                Section::new("Recent")
                    .action(Button::new("clear", "Clear"))
                    .child(Card::new().child(list)),
            ),
    )
```

- `AppShell` paints the root backdrop color (transparent over Mica, commanding
  layer over Mica Alt, opaque otherwise), title bar, optional navigation pane
  and content layer with its frame; `.title_content(...)` centers content (e.g.
  a search box) over the whole title bar and `.right_header(...)` fills the
  trailing slot. Append overlays (dialogs/flyouts) as extra children.
- `Page` provides desktop padding inside the scroll viewport, section column and
  enter transition over the shell's content layer; pass an id that changes with
  page identity if the transition should replay and a `ScrollHandle` when the
  app manages scroll reset.
- `Section` keeps header and content grouped; `SettingsGroup` groups settings
  rows; `EmptyState` centers icon/title/message/action.
- Use `StackPanel` for vertical/horizontal groups with `Space` gaps. For
  wrapping grids use `ItemsRepeater` with `UniformGridLayout` or a documented
  flex-wrap escape hatch when the item layout needs custom behavior.

## Settings screens

```rust
SettingsGroup::new("Appearance")
    .child(
        SettingsCard::new("theme")
            .title("App theme")
            .description("Follow Windows or choose Light/Dark.")
            .control(self.theme_combo.clone()),
    )
    .child(
        SettingsCard::new("notifications")
            .title("Notifications")
            .description("Show alerts when a task finishes.")
            .control(self.notifications_toggle.clone()),
    )
```

- Use `SettingsGroup` for the section heading and spacing.
- `SettingsCard` owns the card, text column wrapping and trailing control.
- Use `.stacked(true)` when the app switches to a narrow layout via its own
  width breakpoint.
- Keep selector options and index mapping in application/infrastructure; map
  with `ThemePreference::from_index`, `BackdropChoice::from_index`, etc.

## State patterns

### Controlled controls

App owns the value; pass it on every render and update it in callbacks:

```rust
ToggleSwitch::new("thumbnails")
    .on(self.thumbnails)
    .label("Show thumbnails")
    .on_change({
        let entity = cx.entity();
        move |on, _, cx| {
            entity.update(cx, |this, cx| {
                this.thumbnails = on;
                cx.notify();
            });
        }
    })
```

For list/grid/selector selection, translate stable model ids to current item
indices before rendering and map callback indices back through the same visible
snapshot, especially when filtering or reordering.

### Entity-backed controls

Controls with internal runtime state (`TextBox`, `AutoSuggestBox`, `ComboBox`,
`DropDownButton`) are entities:

```rust
let combo = cx.new(|cx| {
    ComboBox::new(cx)
        .label("Framework")
        .items(["WinUI 3", "Fluent 2", "GPUI", "Rust"])
        .initial_selected(Some(0))
        .on_select(move |index, _, cx| {
            owner.update(cx, |this, cx| {
                this.selected = index;
                cx.notify();
            });
        })
});
```

Use `cx.observe(&entity, ...)` for external changes or `entity.update` when
setting text/selection programmatically. Do not duplicate control state in the
app unless needed for derived UI.

### Theme, backdrop and window

```rust
let mut window_state =
    WindowState::new(ThemePreference::System, BackdropChoice::System);
window_state.apply(window, cx);
// On preference/backdrop changes:
this.window_state.set_preference(ThemePreference::from_index(index));
this.window_state.apply(window, cx);
```

When offering System theme, observe window appearance with
`cx.observe_window_appearance` and reapply `window_state`. Use
`window_state.base_color(&theme)` for the root or let `AppShell` paint it.

## Menus, flyouts and bounds

- Use `MenuFlyout` for anchored menus, `ContextFlyout` around a region for
  right-click menus, `Flyout` for arbitrary anchored content and
  `ContentDialog` for modal dialogs.
- To anchor to an element, wrap the trigger in `BoundsTracker` and store the
  reported `Bounds<Pixels>` in app state; pass it to `.target(bounds)`.
- Compare stored bounds before updating to avoid redundant work. `BoundsTracker`
  invokes its handler after prepaint; do not call `cx.notify` from it unless the
  new bounds actually change UI behavior.
- Use `PopupMotion::SlideDown` for title-bar menus; keep the default Fade for
  context/flyout surfaces.

## Replacing hand-rolled UI

| Hand-rolled pattern | Replace with |
| --- | --- |
| `div()` with `rounded`, `border_*`, `bg(theme.card)` | `Border::new()` / `Card::new()` |
| `div().text_caption().text_color(theme.text_muted)` | `TextBlock::new(...).variant(TextVariant::Caption).color(TextColor::Muted)` |
| manual title + subtitle column | `PageHeader` or `TextBlock` variants |
| manual settings heading + cards | `SettingsGroup` + `SettingsCard` |
| manual empty centered box | `EmptyState` |
| repeated row gap `div().flex().gap(...)` | `StackPanel` + `Space` |
| `on_children_prepainted` to store trigger bounds | `BoundsTracker` |
| manually built buttons/toggles/inputs | existing Vitral control |
| custom animated state | `with_animation`/`motion::Transition` respecting reduced motion |

When a Vitral control does not fit, create an app-local component in
`src/ui/components/` (or a pattern/primitive in the matching folder) rather
than styling equivalent `div()` trees repeatedly. Document the reason when the
raw GPUI escape hatch is genuinely required (canvas/GPU painting, custom
media chrome, complex split layouts).
