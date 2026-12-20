# Usage

Call `vitral_ui::init(cx)` once before opening a window and import
`vitral_ui::prelude::*`. `window::open` calls `init` for you (later calls are
no-ops), so most apps only need `window::open`.

New to Vitral? Coding agents should start with the [agent guide](agent-guide.md),
[app structure](app-structure.md) and [design system](design-system.md). This
file is the recipe collection for screens, state, selection, themes, windows,
layout, typography, motion and scroll.

- [Composing a screen](#composing-a-screen)
- [State and construction](#state-and-construction)
- [Selection](#selection)
- [Settings cards](#settings-cards)
- [Themes](#themes)
- [Windows, themes and backdrop (Mica)](#windows-themes-and-backdrop-mica)
- [Layout and spacing](#layout-and-spacing)
- [Typography](#typography)
- [Motion and scroll](#motion-and-scroll)
- [Known limitations](#known-limitations)

## Composing a screen

Start from `apps/template`, which uses only Vitral patterns, layout and
controls: no `div()`, `px()`, color literals or `gpui::` imports live in app
screen code. `AppShell` owns the window surface, title bar, navigation pane and
content area (`title_content(...)` centers content such as a search box in the
title bar); `Page` adds the scrolling layered page with `XXL` content padding
that scrolls with the content and section spacing; `PageHeader`, `Section`, `SettingsGroup` and `EmptyState`
package the repeated content patterns:

```rust
impl Render for NotesApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        AppShell::new("notes-shell", "Notas")
            .window_state(self.window_state)
            .subtitle(self.page.title())
            .icon(BrandMark::new())
            .nav(self.navigation(cx))
            .content(
                Page::new(("notes-page", self.page.index()))
                    .child(PageHeader::new("Inicio").description("Tus notas recientes."))
                    .child(
                        Section::new("Recientes")
                            .action(Button::new("notes-all", "Ver todo"))
                            .child(Card::new().child(self.list.clone())),
                    ),
            )
    }
}
```

Settings pages pair `PageHeader` with `SettingsGroup` groups of `SettingsCard`s;
empty content uses `EmptyState`; custom stacks use `StackPanel` with
`Space` gaps. Arbitrary labels use `TextBlock` (type-ramp `TextVariant` + semantic
`TextColor`) and custom panels use `Border` (`Surface`, `CornerRadius`,
`Space` padding) instead of raw `div()`, pixels or colors. `SizeClass` and `size_class(width)` expose the Windows
breakpoints (`≤640`, `641–1007`, `≥1008`) for `SettingsCard::stacked(true)` or
navigation changes. Raw GPUI `div()` layout is an escape hatch for custom-drawn
surfaces, not the default way to compose a screen.

## State and construction

Most controls are controlled elements: the app stores the value, passes it on
every render, and updates its state from change handlers with `cx.notify()`.
Constructors take the identity and required content; initial state is set with
builders. Names keep WinUI's meaning (`checked` for `IsChecked`, `on` for `IsOn`):

```rust
CheckBox::new("thumbnails", "Show thumbnails").checked(self.thumbnails)
ToggleButton::new("bold", "Bold").checked(self.bold)
IconToggleButton::new("play", "\u{E768}", "Play").checked(self.playing)
IconToggleButton::new("favorite", "\u{E734}", "Favorite")
    .appearance(IconToggleButtonAppearance::Ghost)
    .checked(self.favorite)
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
constructor: `IconButton::new("save", glyph, "Save")`. It accepts the same
variants as `Button`, an explicit square `size()`, and a text `tooltip()`;
`Button` also accepts `tooltip()`:

```rust
IconButton::new("play", "\u{E768}", "Play")
    .variant(ButtonVariant::Accent)
    .size(px(40.))
    .tooltip("Play")
```

When a control has no visible label, set its accessible name separately instead
of drawing one: `ToggleSwitch::new("sound").accessibility_label("Turn sound on or off")`.
`IconToggleButton` takes its required accessible label as the third `new`
argument and reports the next checked state through `on_change(bool, ...)`.
Use `.appearance(IconToggleButtonAppearance::Ghost)` when checked should color
only the glyph with the accent instead of filling the button.
`Slider` color overrides and `step()` are optional; the Vitral theme and 0.01
step are the defaults. Use `.appearance(SliderAppearance::Media)` for a slim
playback or volume bar whose thumb appears on hover, focus or drag while the
full control height stays interactive.

## Selection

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

## Settings cards

`SettingsCard` packages Vitral's settings-row pattern: a card with a title,
description, optional leading icon and a trailing control. It keeps the text
column flexible and wrapped while the control keeps its width, matching the
Windows Community Toolkit `SettingsCard` pattern without copying it. Use
`stacked(true)` when the app's own breakpoint switches to a narrow layout:

```rust
SettingsCard::new("window-backdrop")
    .title("Window background")
    .description("Follow Windows transparency settings, or choose a material.")
    .control(self.backdrop_combo.clone())
    .stacked(compact);
```

## Themes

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
them without discarding them. Changes refresh open windows. If the app offers a
System option, observe window appearance (`cx.observe_window_appearance`) and
call `theme::set_mode` with the matching mode while System is selected.

`ThemePreference` centralizes the `System / Light / Dark` options and maps a
settings index or window appearance to a `ThemeMode`. `WindowState` combines it
with `BackdropChoice`, resolves the backdrop, and applies both the theme and the
frame on changes:

```rust
use vitral_ui::prelude::*;

// Store `window_state` in the app and call this on startup, appearance changes
// and settings changes. `theme::set_mode` keeps a custom ThemeBuilder installed.
this.window_state.apply(window, cx);
// Root color: transparent over Mica, commanding layer over Mica Alt, opaque otherwise.
let base = this.window_state.base_color(&theme);
```

Two opt-in accent helpers derive hover, pressed, on-accent contrast and the
signal line from one color. `accent_color()` uses an explicit color in both
modes (lightening it in dark mode); `system_accent()` reads the Windows accent
from `HKCU\Software\Microsoft\Windows\DWM\AccentColor` and leaves Vitral's
default copper palette when the value is unavailable or off Windows:

```rust
use vitral_ui::gpui::rgb;
use vitral_ui::theme::ThemeBuilder;

ThemeBuilder::new().system_accent().apply(cx);
ThemeBuilder::new().accent_color(rgb(0x0078d4)).apply(cx);
```

`theme::system_accent()` returns the raw `Option<Rgba>` when an app wants to
apply its own contrast or persistence rules. The accent is read when the theme
is built or reapplied; an app that follows the system accent should reapply the
theme when the setting changes or when it starts, rather than polling Windows.

## Windows, themes and backdrop (Mica)

The short path opens the window with the resolved backdrop from the start and
handles appearance changes through `WindowState`:

```rust
use vitral_ui::gpui::px;
use vitral_ui::prelude::*;

window::open(
    cx,
    WindowConfig::new("Photos")
        .size(px(1200.), px(800.))
        .min_size(px(640.), px(480.))
        .backdrop(BackdropChoice::MicaAlt),
    PhotosApp::new,
);
```

`window::open` initializes Vitral (idempotent), opens a centered window with a
transparent title bar and the backdrop resolved for the machine, and activates
the app. Inside the view, keep a `WindowState`:

```rust
let mut window_state =
    WindowState::new(ThemePreference::System, BackdropChoice::MicaAlt);
window_state.apply(window, cx);
let _sub = cx.observe_window_appearance(window, |this, window, cx| {
    this.window_state.apply(window, cx);
    cx.notify();
});
```

Paint the root with `window_state.base_color(&theme)` (transparent over Mica,
the commanding layer over Mica Alt, opaque otherwise), or let `AppShell` paint
it and own the content layer (`theme.layer`, rounded top-left and top/left
border when a navigation pane is present). `AppShell::background(...)` paints a
full-window layer (an animated gradient, image or video frame) over the root
color and behind the transparent title bar and navigation pane, showing through
the translucent content layer; keep the root color as the fallback for opaque
or slow-to-load layers. `GradientBackdrop` is the built-in palette-driven
choice (dark and light palettes, slow ambient drift, crossfade on change, static
under reduced motion); pair an opaque background with `BackdropChoice::Solid`
so Mica is not composed behind it and ClearType stays on. Call `window_state.apply(window, cx)` after
`set_preference` / `set_backdrop`. `apply` sets the palette mode with
`theme::set_mode`, keeps any custom `ThemeBuilder` installed, sets the window
background and tells DWM whether the frame and Mica tint are light or dark, so
Mica matches a forced Light or Dark theme instead of following Windows.

Mica and Mica Alt are opt-in. `BackdropChoice::resolved()` falls back to opaque
when Mica is unavailable; `backdrop::system_backdrop()` and
`backdrop::supports_mica()` expose the underlying check, and
`backdrop::base_color(theme, appearance)` resolves the root color.

For custom window setups, `backdrop::apply(window, backdrop, mode)` remains
available. `BackdropChoice` centralizes the `System / Solid / Mica / Mica Alt`
settings options and maps a ComboBox index to a `WindowBackgroundAppearance`:

```rust
use vitral_ui::gpui::WindowBackgroundAppearance;
use vitral_ui::prelude::*;

backdrop::apply(
    window,
    WindowBackgroundAppearance::MicaBackdrop,
    theme.mode,
);
```

Limitations:

- Mica needs Windows 11 22H2 (build 22621) or later. On older builds GPUI ignores
  the request and still clears the window transparent, so keep `Opaque` as the
  fallback and only opt in on supported systems.
- A non-opaque window disables ClearType; text renders with grayscale
  antialiasing.
- Bypassing `window::open` / `WindowState` by setting `window_background` in
  `WindowOptions` or calling `window.set_background_appearance` directly skips
  the frame sync: Mica then follows the Windows appearance and looks washed out
  when the app forces the other theme. Use `backdrop::apply` instead.
- NavigationView keeps its left modes in flow instead of overlaying the
  content, and GPUI exposes only window-level backdrops (no per-element in-app
  acrylic or pane shadow). Keep left pane surfaces transparent over Mica and
  let `AppShell` paint the content layer.
- Non-Windows platforms ignore the backdrop.

## Layout and spacing

Screens start from `AppShell`/`Page` and compose local groups with
`StackPanel` (`StackPanel::vertical()` or `StackPanel::horizontal()`,
`.spacing(Space::M)`, `.child(...)`). `Space` exposes only the composition
steps of the ramp (`None`, `Xs`, `S`, `M`, `L`, `Xl`, `Xxl`, `Xxxl`); Vitral does
not wrap layout in a declarative grid or visual-state system. Use the Fluent 2
spacing ramp, re-exported by the prelude, instead of literals for page, section,
stack and control-outer spacing:

| Token | Fluent ramp | Value |
| --- | --- | --- |
| `spacing::NONE` | `sizeNone` | 0 px |
| `spacing::XXS` | `spacingHorizontalXXS` | 2 px |
| `spacing::XS` | `spacingHorizontalXS` | 4 px |
| `spacing::S_NUDGE` | `spacingHorizontalSNudge` | 6 px |
| `spacing::S` | `spacingHorizontalS` | 8 px |
| `spacing::M_NUDGE` | `spacingHorizontalMNudge` | 10 px |
| `spacing::M` | `spacingHorizontalM` | 12 px |
| `spacing::L` | `spacingHorizontalL` | 16 px |
| `spacing::XL` | `spacingHorizontalXL` | 20 px |
| `spacing::XXL` | `spacingHorizontalXXL` | 24 px |
| `spacing::XXXL` | `spacingHorizontalXXXL` | 32 px |

```rust
use vitral_ui::prelude::*;

StackPanel::vertical()
    .spacing(Space::M) // inside a group
    .child(card)
```

Guidelines:

- Use `M` inside a group and between content areas, `L` between groups and
  between a surface edge and its text, and `XXL` for desktop page padding and
  section separation. Reserve `XXXL` for large layout margins. The 2, 6 and
  10 px steps are for icon alignment and optical nudges, not general gaps.
- Keep a section title closer to its content (`M`/`L`) than to the previous
  section (`XXL`), following Fluent's proximity guidance.
- Do not introduce off-ramp spacing values in app layouts. Distances above
  32 px (for example a message-column inset) are layout dimensions, not
  spacing tokens, and stay multiples of 4. Negative offsets used to overlap a
  badge or reaction are optical positioning, not spacing.
- Components own their internal geometry. A control may keep a literal where
  its icon or thumb alignment needs it, but the spacing *around* it belongs to
  the app and uses the ramp.
- Colors come from `Theme::global`; never hard-code palette colors.

Corner radii follow Windows 11's two tokens: `radius::CONTROL` (4 px) for
controls, list rows, expanders and bars, and `radius::OVERLAY` (8 px) for
flyouts, dialogs, menus and cards. `radius::PILL` rounds circles and pills.
Use them on app-drawn surfaces so custom chrome matches the controls.

The ramp and its usage follow [Fluent 2 Layout](https://fluent2.microsoft.design/layout/)
and Windows' [content layout and spacing](https://learn.microsoft.com/en-us/windows/apps/design/basics/content-basics)
guidance: 16 px from a surface edge to text, 12 px between content areas and
8 px between a control and its header.

`ItemsRepeater` wraps items with `UniformGridLayout`. For equal columns, compute
the count from the available content width and opt into the grid path; the last
row keeps the same column width:

```rust
let layout = UniformGridLayout::new()
    .min_item_width(px(260.))
    .min_row_spacing(px(16.))
    .min_column_spacing(px(16.));
let columns = layout.columns_for_width(available_width);
ItemsRepeater::new("sound-grid")
    .layout(layout)
    .columns(columns)
    .items(cards);
```

## Typography

`TypeScale`, re-exported by the prelude, applies a style from the Windows 11
type ramp: size, line height and weight together. `.ui_font()` on the app root
still sets the family.

| Method | Size / line height | Weight |
| --- | --- | --- |
| `text_caption()` | 12 / 16 | Regular |
| `text_body()` | 14 / 20 | Regular |
| `text_body_strong()` | 14 / 20 | Semibold |
| `text_body_large()` | 18 / 24 | Regular |
| `text_subtitle()` | 20 / 28 | Semibold |
| `text_title()` | 28 / 36 | Semibold |
| `text_title_large()` | 40 / 52 | Semibold |

```rust
use vitral_ui::prelude::*;

div()
    .flex()
    .flex_col()
    .gap(spacing::S)
    .child(div().text_title().child("Ajustes"))
    .child(div().text_body().text_color(theme.text_muted).child("Descripción"))
```

Use the ramp for app text instead of literal `text_size`/`line_height` pairs.
Controls keep WinUI's 32 px default height (`metrics::CONTROL_HEIGHT`);
`ButtonSize::Small` uses the 24 px compact height
(`metrics::COMPACT_CONTROL_HEIGHT`). `Button` defaults to `ButtonSize::Regular`.

## Motion and scroll

`motion` follows Fluent 2 motion tokens. It defines the defaults `FAST`
(150 ms, `durationFast`), `MENU` (250 ms, WinUI `MenuPopupThemeTransition`
`s_OpenDuration`), `MENU_FADE` (83 ms, WinUI `s_OpacityChangeDuration`) and
`BASE` (200 ms, Fluent `durationNormal`) and exposes them as a global `MotionConfig`
for timings only. Curves are fixed Fluent tokens: `ease_out` is
`curveDecelerateMid` for entering controls, `ease_out_soft` is
`curveDecelerateMax` for large surfaces and panes, `ease_in` is
`curveAccelerateMid` for exits, `ease_in_out` is `curveEasyEase` for
in-place state changes, and `ease_pane` is WinUI's SplitView/NavigationView
pane curve `cubic-bezier(0, 0.35, 0.15, 1)`. Override the timings once after `vitral_ui::init(cx)`:

```rust
vitral_ui::motion::set_config(cx, vitral_ui::motion::MotionConfig {
    fast: std::time::Duration::from_millis(150),
    menu: std::time::Duration::from_millis(250),
    menu_fade: std::time::Duration::from_millis(83),
    base: std::time::Duration::from_millis(200),
});
```

Motion is controlled by GPUI's global reduced-motion flag
(`cx.set_reduce_motion(true)` / `cx.reduce_motion()`). It disables both
animations and smooth scrolling, including Vitral's manual control transitions.
Motion configuration changes refresh open windows. Use `.ui_font()` on the app
root and `.display_font()` for headings; `FontIcon` uses Segoe Fluent Icons.

Popups fade in place by default (`PopupMotion::Fade`). Menus that sit in a title
bar can opt into `PopupMotion::SlideDown`: the popup keeps its final size and
clips its content, which slides down from the top edge over `MENU` while the
opacity fades over `MENU_FADE` (83 ms). The context menu counterpart stays on
the default fade:

```rust
MenuFlyout::new("titlebar-menu")
    .motion(PopupMotion::SlideDown)
    .offset(point(px(0.), px(8.)))
    // ...
```

Button tooltips are drawn by Vitral itself (800 ms hover delay, WinUI's 2×
`SPI_GETMOUSEHOVERTIME` default) instead of
GPUI's tooltip hook, so pressing a control hides its tooltip and popups always
paint above them.

`SelectorBar` and `NavigationView` share the same configurable selection
indicator motion. `Slide` follows WinUI's same-level travelling mark; `Fade`
crossfades in place:

```rust
SelectorBar::new("tabs", ["All", "Unread"])
    .appearance(SelectorBarAppearance::Tabs)
    .indicator_animation(SelectionIndicatorAnimation::Slide);

NavigationView::new("nav")
    .display_mode(PaneDisplayMode::LeftCompact)
    .toggle_placement(PaneTogglePlacement::Pane)
    .indicator_animation(SelectionIndicatorAnimation::Fade);
```

`PaneDisplayMode::Left` keeps the pane expanded and hides its toggle;
`LeftMinimal` takes no space while closed (the app draws the menu button in its
header or title bar and toggles `open`); `LeftCompact` collapses to the icon
rail (the pane width animates with `open`). `Top` renders a horizontal bar, so
the app stacks it above the content instead of beside it.
The pane header, custom content and footer take free-form elements
(`pane_header()`, `pane_custom_content()`, `footer()`), and `footer_item()` can
be called more than once. Footer items stay visible as compact icons in the
collapsed rail and `Top` bar; use `show_footer_when_collapsed(true)` to keep a
free-form `footer()` visible while collapsed.
In `Top` mode pane titles and section headers are omitted; footer items join the
bar and overflow scrolls horizontally.

Wheel scrolling is smoothed with a critically damped spring in scrollable
components. Configure it globally after `vitral_ui::init(cx)`; changing the
configuration refreshes open windows:

```rust
vitral_ui::scroll::set_config(cx, vitral_ui::scroll::ScrollConfig {
    enabled: true,
    duration: std::time::Duration::from_millis(240),
});
```

## Known limitations

These limits were found while replicating WinUI apps (especially Blanket) and
are intentional trade-offs of the GPUI implementation:

- **System theme**: Vitral has `ThemeMode::Light` and `ThemeMode::Dark`, not a
  `System` mode. Apps offer a System choice, observe
  `cx.observe_window_appearance`, and call `theme::set_mode`. High contrast
  themes are not implemented.
- **System accent**: `theme::system_accent()` is Windows-only and reads the
  base `HKCU\Software\Microsoft\Windows\DWM\AccentColor` value. It is read
  when a theme is built or reapplied, not watched live; an app that follows the
  system accent should reapply on its setting change or on startup. Light/dark
  and hover/pressed variants are derived by blending rather than read from
  WinUI's full `AccentPalette`. Off Windows it returns `None`, and the fallback
  is the app's choice.
- **Backdrop**: `backdrop::system_backdrop()` checks Windows 11 22H2+ and the
  `EnableTransparency` registry value at call time and falls back to opaque;
  it does not react live if transparency is toggled while the app is open.
  GPUI exposes Mica and Mica Alt but not `DesktopAcrylicBackdrop`, and Mica
  requires Windows 11 22H2+. The ClearType trade-off and painting the root with
  `window_state.base_color(&theme)` (or letting `AppShell` do it) remain.
  Non-Windows platforms ignore backdrops.
- **System integration scope**: the Windows helpers use raw FFI and do not
  listen to `WM_SETTINGCHANGE`, `WM_DWMCOLORIZATIONCOLORCHANGED` or
  `UISettings.ColorValuesChanged`. Window/taskbar icons are not exposed by
  GPUI.
- **ItemsRepeater / UniformGridLayout**: GPUI grid templates have no
  `auto-fit`/`minmax` equivalent, so `.columns(n)` needs an explicit column
  count from `UniformGridLayout::columns_for_width(available)`. The legacy flex
  path with `ItemsStretch::Fill` can widen cells in a partial last row; use
  `.columns(...)` for equal columns. `ItemsJustification`,
  `MaximumRowsOrColumns` and `Orientation` are not implemented.
- **Slider**: horizontal only; no tick marks, orientation or thumb tooltip.
  `appearance(SliderAppearance::Media)` omits the thumb at rest for slim media
  bars and shows it on hover, focus or drag. `step()` sets keyboard movement and
  pointer snapping. Color overrides cover track/fill/thumb/border/dot only.
- **ToggleSwitch**: only a visible `label()` and a separate
  `accessibility_label()`; WinUI's `Header`, `OnContent` and `OffContent` are
  not implemented.
- **Tooltip**: text-only through GPUI's tooltip hook; no custom placement or
  delay API, and buttons accept one tooltip text.
- **Buttons and cards**: `IconButton` and `IconToggleButton` keep a fixed 16 px
  glyph and require a FontIcon glyph; arbitrary content buttons use GPUI
  composition. WinUI has no
  `Card` control; Vitral's `Card` includes its own surface styling and top
  shine, while raw WinUI-style border cards are composed with `div()`.
- **Access keys**: `AccessKey`/mnemonics are not implemented; use app-level key
  handlers for shortcuts.
- **Settings**: option lists, labels, persistence and workspace defaults are
  app-owned. Vitral only supplies system helpers and controls.
- **SettingsCard**: inspired by the Windows Community Toolkit pattern, not a
  WinUI core control. It supports title, description, icon, trailing control and
  explicit `stacked()`; automatic container-width stacking needs an app
  breakpoint because GPUI does not expose container measurement here.
  `SettingsExpander` and clickable cards are not implemented.
