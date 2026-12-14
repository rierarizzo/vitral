# Vitral

A Windows-first UI toolkit for Rust, built directly on
[GPUI](https://github.com/zed-industries/gpui). Clean surfaces, quiet
interaction, and a WinUI-inspired foundation with a glass-and-light identity of
its own.

No `gpui-kit`, no `gpui-base`, no web view: only `gpui` and its platform crate.
The palette keeps Fluent's clear layering on an opaque window and adds Vitral
Prism's own identity: neutral graphite surfaces, a warm copper accent and a
restrained teal refraction for brand moments.

## Workspace

```text
vitral/
├── crates/ui       # vitral-ui: tokens + components
└── apps/gallery    # Gallery: a preview of every component
```

## Run

```powershell
cargo run -p gallery    # the component gallery
```

`TitleBar` needs a window with `TitlebarOptions { appears_transparent: true, .. }`.
The window background is `WindowBackgroundAppearance::Opaque`, so GPUI can use
ClearType; the palette and its layers composite over the opaque base.

Wheel scrolling is eased globally in the gallery, navigation pane and menus.
Apps configure it once after `init`:

```rust
vitral_ui::scroll::set_config(cx, vitral_ui::scroll::ScrollConfig {
    enabled: false,
    ..Default::default()
});
```

## Components

| | |
| --- | --- |
| `Button` | Accent, standard, subtle, danger and outlined danger; small or regular. |
| `Checkbox` | Labeled check box with a disabled state; its check fades in. |
| `Switch` | Labeled on/off switch with a disabled state; the thumb animates. |
| `Slider` | Draggable track filled with the accent. |
| `TextField` | A real text field: typing, IME, paste, selection, arrows, Backspace, Delete and the clipboard. |
| `Segmented` | A recessed track with the chosen segment raised. |
| `Card` | Title, description and content on a raised surface. |
| `Badge` | Neutral, accent, success and danger labels. |
| `ProgressBar` | Determinate progress in the accent color. |
| `TitleBar` | Minimal client-side title bar: leading, app icon, inline title/subtitle, content and right-header slots, drag areas and native caption buttons. |
| `NavigationView` | WinUI-style pane: pane title, hamburger toggle, scrolling items with icons, section headers and selection, footer; slides down to a 48 px rail. |
| `NavigationViewItem` | One navigation row: icon, label, selected state and click handler. |
| `DropDownButton` | Button that opens an anchored `MenuFlyoutItem` menu, fading in; light-dismiss and Escape close it. |
| `FontIcon` | A Segoe Fluent Icons symbol, like WinUI 3's `FontIcon`. |
| `IconButton` | A 32 px icon-only button with an accessible label, hover, focus ring and a press squish. |

`TextField` and `DropDownButton` are views: `let field = cx.new(|cx| TextField::new(cx, "Search"));`.
The component names follow WinUI 3 (`TitleBar`, `NavigationView`, `DropDownButton`, `FontIcon`).

## State

Components take their state from the app and report changes. Store the new value and
call `cx.notify()`; a component does not update itself:

```rust
struct Settings {
    animations: bool,
}

impl Render for Settings {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let settings = cx.entity();
        Switch::new("animations", self.animations)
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

Every control works from the keyboard: Tab moves focus, Enter or Space activates
buttons, check boxes and switches, Enter picks a menu item, arrows adjust sliders
and segments or move through an open menu, and Escape closes a menu.

## Motion

`vitral_ui::motion` holds the timings: `FAST` (120 ms) for a control changing state,
`MENU` (80 ms) for a surface appearing, `BASE` (180 ms) for a pane, dialog or page. The
`Switch` animates its thumb and colors, the `Checkbox` fades its check and fill, the
`NavigationView` slides between its width and the 48 px rail, the `Segmented` control
fades the chosen segment in, the `IconButton` squeezes on press and springs back, the
`DropDownButton` menu fades in, and the gallery fades each page in. Animations use
GPUI's time-based `Animation`: they keep their duration on a 60, 144 or 240 Hz display
and request frames only while they play. Hover and press styles stay instant, as in
Windows lists. Wheel scrolling in the gallery eases over `BASE` and snaps when
reduced motion is on.
`cx.set_reduce_motion(true)` (Windows "Animation effects") makes every animation draw
its final state immediately; read that setting when the app starts.

The UI follows Windows: **Segoe UI Variable Text** on Windows 11, with tabular
figures (`tnum`) so numbers keep one width. Where that family is absent, the text
system falls back to its UI font. Call `.ui_font()` on the app's root element;
children inherit the family and features. Page titles call `.display_font()` for
Segoe UI Variable Display, the optical size Windows 11 uses for large type.
`FontIcon` uses Segoe Fluent Icons, the WinUI 3 symbol font that ships with
Windows 11, so glyphs match the rest of the shell.

## Design

- Tokens live in `crates/ui/src/theme.rs`: one `Theme` struct with light and
  dark color palettes. `background` is the opaque base, `surface` is the
  transparent frame, `layer` is the page and `card` is one step above it.
  Components use the size that suits each control.
- Components read the theme from GPUI's global state. `vitral_ui::init` installs
  the palette for the current Windows appearance; `theme::set_mode` switches
  palettes. The app root picks the system font with `.ui_font()`; headings add
  `.display_font()`.
- The app imports `vitral_ui::prelude::*` and builds with the same fluent API as GPUI.
- The gallery follows the WinUI Gallery layout: a navigation pane, page headers,
  and one example card per sample. The samples are gallery content, not a component
  contract.
- Windows-first, designed for Windows 11, with an opaque window base and no
  system-backdrop dependency.

## Next steps

1. Combo box and dialog.
2. NavigationView item headers/separators and compact-mode tooltips.
3. A virtualized list for the photo library, and a table only when an app needs one.
