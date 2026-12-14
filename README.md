# Vitral

A Windows-first UI toolkit for Rust, built directly on
[GPUI](https://github.com/zed-industries/gpui). WinUI-inspired surfaces and
interactions with Vitral's own glass-and-light identity: graphite layers, a warm
copper accent and restrained teal refraction.

Only `gpui` and `gpui_platform` are dependencies.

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
apps/gallery           # Gallery: a preview of every component
```

## Run

```powershell
cargo run -p gallery
```

`TitleBar` needs `TitlebarOptions { appears_transparent: true, .. }` and an
opaque window background (`WindowBackgroundAppearance::Opaque`) for ClearType.

Wheel scrolling is eased globally in scrollable components. Configure it after
`vitral_ui::init(cx)`:

```rust
vitral_ui::scroll::set_config(cx, vitral_ui::scroll::ScrollConfig {
    enabled: false,
    ..Default::default()
});
```

## Usage

```rust
struct Settings {
    animations: bool,
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let settings = cx.entity();
        ToggleSwitch::new("animations", self.animations)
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
`vitral_ui::prelude::*`. Components are controlled: the app stores state, renders
the value and calls `cx.notify()` from change handlers. `TextBox` and
`DropDownButton` are views (`cx.new(|cx| TextBox::new(cx, "Search"))`).

Reusable behavior primitives live in `vitral_ui::primitives` (`ButtonBase`,
`ToggleButton`, `RangeBase`, `Popup`) and back the controls in
`vitral_ui::components`. Theme tokens live in `crates/ui/src/theme.rs`;
`theme::set_mode` switches light and dark palettes. `motion` defines `FAST` (120 ms), `MENU` (80 ms) and `BASE`
(180 ms), and `cx.set_reduce_motion(true)` disables animations. Use `.ui_font()`
on the app root and `.display_font()` for headings; `FontIcon` uses Segoe
Fluent Icons.

## Components

| | |
| --- | --- |
| `Button` | Accent, standard, subtle, danger, danger outline; small or regular. |
| `CheckBox` | Labeled check box with disabled state. |
| `ToggleSwitch` | Labeled toggle with disabled state. |
| `Slider` | Horizontal slider. |
| `TextBox` | Single-line input with IME, selection and clipboard support. |
| `SelectorBar` | Selector bar with WinUI-style tabs. |
| `Card` | Raised surface with title, description and content. |
| `InfoBadge` | Neutral, accent, success and danger labels. |
| `ProgressBar` | Determinate or indeterminate accent progress bar. |
| `TitleBar` | Custom title bar with native caption buttons. |
| `NavigationView` | Collapsible pane with items, headers and footer. |
| `NavigationViewItem` | Navigation row with icon, label and selection. |
| `DropDownButton` | Button with an anchored menu; light-dismiss and Escape close it. |
| `FontIcon` | Segoe Fluent Icons symbol. |
| `IconButton` | 32 px icon-only button. |

Component names follow WinUI 3. Keyboard focus and activation follow Windows
conventions: Tab moves focus, Enter/Space activates, arrows navigate controls and
menus, and Escape closes overlays.
