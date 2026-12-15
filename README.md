# Vitral

A Windows-first UI toolkit for Rust, built directly on
[GPUI](https://github.com/zed-industries/gpui). WinUI-inspired surfaces and
interactions with Vitral's own glass-and-light identity: graphite layers, a warm
copper accent and restrained teal refraction.

Only `gpui` and `gpui_platform` are dependencies.

> Current status: alpha. The API may still change between alpha releases.

## References

Vitral is an original GPUI implementation, not a WinUI port. These sources guide
the visual and behavioral design for Windows:

- [WinUI Gallery](https://github.com/microsoft/WinUI-Gallery): WinUI 3 control examples and layouts.
- [Fluent 2 Design System](https://fluent2.microsoft.design/): visual language and component guidance.
- [Fluent 2 Design Tokens](https://fluent2.microsoft.design/design-tokens): color, type, spacing, elevation and radii.
- [WinUI 3 Controls](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/): control behavior, states and keyboard interaction.
- [microsoft-ui-xaml](https://github.com/microsoft/microsoft-ui-xaml): WinUI control templates and behavior reference.
- [Windows Accessibility](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/): keyboard, focus, screen reader and contrast guidance.

## Workspace

```text
crates/ui/primitives   # ButtonBase, ToggleButton, RangeBase, Popup
crates/ui/components   # WinUI-style controls
crates/ui              # theme, motion and scroll foundations
apps/gallery           # Component gallery: previews every control
apps/greenchat         # Reference demo: WhatsApp-style messaging app
```

## Run

```powershell
# component gallery
cargo run -p gallery

# reference messaging demo
cargo run -p greenchat

# tests
cargo test --workspace
```

`TitleBar` needs `TitlebarOptions { appears_transparent: true, .. }` and an
opaque window background (`WindowBackgroundAppearance::Opaque`) for ClearType.

Wheel scrolling is smoothed with a critically damped spring in scrollable
components. Configure it globally after `vitral_ui::init(cx)`:

```rust
vitral_ui::scroll::set_config(cx, vitral_ui::scroll::ScrollConfig {
    enabled: true,
    duration: std::time::Duration::from_millis(240),
});
```

## Installation

The version is defined once in the workspace `Cargo.toml` (`[workspace.package].version`). Replace `<version>` with that value below.

From Git, matching the tag on the Releases page:

```toml
vitral-ui = { git = "https://github.com/rierarizzo/vitral", tag = "v<version>" }
```

Once published on crates.io:

```toml
vitral-ui = "<version>"
```

## Usage

```rust
struct Settings {
    animations: bool,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let settings = cx.entity();
        ToggleSwitch::new("animations").on(self.animations)
            .label("Animations")
            .on_change(move |on, _, cx| {
                settings.update(cx, |this, cx| {
                    this.animations = on;
                    cx.notify();
                });
            })
    }
}
```

Call `vitral_ui::init(cx)` once before opening a window and import
`vitral_ui::prelude::*`.

### State and construction

Most controls are controlled elements: the app stores the value, passes it on
every render, and updates its state from change handlers with `cx.notify()`.
Constructors take the identity and required content; initial state is set with
builders. Names keep WinUI's meaning (`checked` for `IsChecked`, `on` for `IsOn`):

```rust
CheckBox::new("thumbnails", "Show thumbnails").checked(self.thumbnails)
ToggleButton::new("bold", "Bold").checked(self.bold)
ToggleSwitch::new("animations").on(self.animations).label("Animations")
```

`TextBox`, `DropDownButton` and `ComboBox` are entity-backed views
(`cx.new(|cx| TextBox::new(cx, "Search"))`) that own their runtime state. A
`ComboBox` is initialized with `.initial_selected(...)` and exposes `selected()`
and `set_selected(..., cx)`; setting the selection from app code does not run
`on_select`. The callback only reports user choices, and an out-of-range index
is treated as no selection:

```rust
let initial = self.theme_choice;
let owner = cx.entity().downgrade();
let combo = cx.new(|cx| {
    ComboBox::new(cx)
        .items(["System", "Light", "Dark"])
        .initial_selected(initial)
        .on_select(move |index, _, cx| {
            let _ = owner.update(cx, |this, cx| {
                this.theme_choice = Some(index);
                cx.notify();
            });
        })
});

combo.update(cx, |combo, cx| combo.set_selected(Some(0), cx));
```

Builder order relative to `.items(...)` does not matter. The items list is fixed
after the view is built. `IconButton` requires its accessible label in the
constructor: `IconButton::new("save", glyph, "Save")`.

### Selection

Selection callbacks report a zero-based `usize` index into the items passed on
that render. `ListView` and `GridView` also accept `Option<usize>` for no
selection; `SelectorBar` and `PipsPager` select by `usize` because they always
expect one current item/page. Disabled items still occupy their index.
`on_select` reports a selection change, while `on_item_click` reports clicking
or activating an item. `SelectorBarItem::tag` is optional metadata, not
automatic selection by identity.

For filtered or reordered collections, keep a stable item id in the app model.
Before rendering, translate it to the current index in the visible collection
and pass that index to `.selected(...)`. In `on_select`, use a snapshot of that
same visible collection to translate the received index back to the stable id;
when the selected item disappears, clear the selection where the control allows
it (`ListView` and `GridView` use `None`):

```rust
let visible_ids: Vec<_> = visible.iter().map(|item| item.id.clone()).collect();
let selected = visible.iter().position(|item| item.id == self.selected_id);
ListView::new("items")
    .items(visible.into_iter().map(row))
    .selected(selected)
    .on_select(move |index, _, cx| {
        let id = visible_ids.get(index).cloned();
        // store `id` as the app's selected id
    });
```

Internal row ids are still positional, so this preserves selection but not full
visual identity across frequent reordering.

Reusable behavior primitives live in `vitral_ui::primitives` (`ButtonBase`,
`ToggleButton`, `RangeBase`, `Popup`) and back the controls in
`vitral_ui::components`. Theme tokens live in `crates/ui/src/theme.rs`.

### Themes

Customize light and dark together from Vitral's defaults; any token you leave
untouched keeps its built-in color:

```rust
use vitral_ui::gpui::rgb;
use vitral_ui::theme::ThemeBuilder;

ThemeBuilder::new()
    .light(|theme| theme.accent = rgb(0x0c7a63))
    .dark(|theme| theme.accent = rgb(0x6ad9bf))
    .apply(cx);
```

`ThemeBuilder` installs both palettes, and `theme::set_mode` switches between
them without discarding them. `Theme` is a single global set of semantic tokens,
so every control updates from one place.

### Motion and selection indicators

`motion` defines the defaults `FAST` (120 ms), `MENU` (80 ms) and `BASE`
(180 ms) and exposes them as a global `MotionConfig`. Override the timings once
after `vitral_ui::init(cx)`:

```rust
vitral_ui::motion::set_config(cx, vitral_ui::motion::MotionConfig {
    enabled: true,
    fast: std::time::Duration::from_millis(100),
    menu: std::time::Duration::from_millis(80),
    base: std::time::Duration::from_millis(220),
});
```

`motion::set_enabled(cx, false)` disables component animations without changing
their timings. `cx.set_reduce_motion(true)` remains the highest-priority
override and disables both animations and smooth scrolling. Use `.ui_font()`
on the app root and `.display_font()` for headings; `FontIcon` uses Segoe
Fluent Icons.

`SelectorBar` and `NavigationView` share the same configurable selection
indicator motion. `Slide` follows WinUI's same-level travelling mark; `Fade`
crossfades in place:

```rust
SelectorBar::new("tabs", ["All", "Unread"])
    .appearance(SelectorBarAppearance::Tabs)
    .indicator_animation(SelectionIndicatorAnimation::Slide);

NavigationView::new("nav")
    .toggle_placement(PaneTogglePlacement::Pane)
    .indicator_animation(SelectionIndicatorAnimation::Fade);
```

## Components

| | |
| --- | --- |
| `Button` | Accent, standard, subtle, danger, danger outline; small or regular. |
| `CheckBox` | Labeled check box with disabled state. |
| `RadioButton` | Labeled radio option with animated selection dot. |
| `ToggleSwitch` | Labeled toggle with disabled state. |
| `ToggleButton` | Button that keeps a checked state. |
| `HyperlinkButton` | Inline text link with focus and press feedback. |
| `Slider` | Horizontal slider. |
| `SpinButton` | Numeric input with up/down buttons and arrow keys. |
| `TextBox` | Input with IME, selection and clipboard support; `frameless()`, `height()`, `leading_icon()`, `on_text_changed()`, `on_submit()`, and multiline mode via `accepts_return(true)` + `max_height()`. |
| `AutoSuggestBox` | Search field with query icon, text-change events and query submit. |
| `ComboBox` | Entity-backed drop-down single-choice list with keyboard navigation; `initial_selected()`, `selected()` and `set_selected()`. |
| `ListView` | Vertical list with item rows, selection modes and item click handling; selection is positional. |
| `GridView` | Wrapping grid of selectable tiles; selection is positional and shares `ListViewSelectionMode` with `ListView`. |
| `ItemsRepeater` | Repeated children with a `UniformGridLayout`. |
| `ScrollViewer` | Smooth scrolling viewport, optionally wrapping an app `ScrollHandle`.
| `SelectorBar` | Segmented selector with a sliding liquid thumb, or WinUI tabs via `appearance(SelectorBarAppearance::Tabs)`; items can be strings or `SelectorBarItem`s; selection uses `indicator_animation(SelectionIndicatorAnimation::Slide | Fade)`. |
| `PipsPager` | Compact page dots with an animated active pip. |
| `BreadcrumbBar` | Trail of links to the current location. |
| `Expander` | Collapsible section with an animated chevron. |
| `Card` | Raised surface with title, description and content. |
| `InfoBadge` | Neutral, accent, success and danger labels. |
| `InfoBar` | Informational, success, warning and error banners. |
| `ProgressBar` | Determinate or indeterminate accent progress bar. |
| `ProgressRing` | Indeterminate circular loading spinner. |
| `PersonPicture` | Circular avatar with initials and optional `badge_glyph()` / `badge_number()`. |
| `TitleBar` | Custom title bar with native caption buttons. |
| `NavigationView` | Collapsible pane with items, badges, headers and footer; the toggle can live in the pane (`PaneTogglePlacement::Pane`) or in the title bar, and selection uses `indicator_animation(SelectionIndicatorAnimation::Slide | Fade)`. |
| `NavigationViewItem` | Navigation row with icon, label, badge, and selection. |
| `DropDownButton` | Button with an anchored menu; light-dismiss and Escape close it. |
| `MenuFlyout` | Controlled menu with `MenuFlyoutItem`, `MenuFlyoutSeparator` and keyboard navigation. |
| `ContextFlyout` | Right-click context menu wrapper around any element. |
| `Flyout` | Anchored surface with arbitrary content and `FlyoutPlacementMode`. |
| `ContentDialog` | Modal dialog with primary, secondary and close buttons; `Dialog` remains an alias. |
| `FontIcon` | Segoe Fluent Icons symbol. |
| `IconButton` | 32 px icon-only button; requires an accessible label in `new`. |

Component names follow WinUI 3. Keyboard focus and activation follow Windows
conventions: Tab moves focus, Enter/Space activates, arrows navigate controls and
menus, and Escape closes overlays.

## License

Licensed under either of

- [MIT License](LICENSE-MIT)
- [Apache License, Version 2.0](LICENSE-APACHE)

at your option.
