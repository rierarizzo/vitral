# Components

Primitives live in `vitral_ui::primitives`; public controls live in
`vitral_ui::components` and are re-exported by `vitral_ui::prelude`.

For layout and screen composition use [patterns](#layout-and-patterns); for
anything missing, follow [custom components](custom-components.md). Full usage
recipes and state rules live in [usage](usage.md), and tokens in
[design system](design-system.md). The main public controls have rustdoc with
compile-checked examples; the source modules document every builder.

## Choosing UI

| Need | Use |
| --- | --- |
| App shell, title bar, window base color | `AppShell` |
| Full-window ambient gradient | `AppShell` + `GradientBackdrop` |
| Scrolling page with standard padding and transitions | `Page` |
| Page title and description | `PageHeader` |
| Titled content section with optional action | `Section` |
| Settings group and rows | `SettingsGroup`, `SettingsCard` |
| Empty/no-content state | `EmptyState` |
| Surface panel / card | `Border`, `Card` |
| Stack layout and gaps | `StackPanel` + `Space` |
| Read-only text | `TextBlock` (`TextVariant`, `TextColor`) |
| Action buttons | `Button`, `IconButton`, `IconToggleButton`, `ToggleButton`, `HyperlinkButton` |
| Form input | `TextBox`, `AutoSuggestBox`, `ComboBox`, `CheckBox`, `RadioButton`, `ToggleSwitch`, `Slider`, `SpinButton` |
| Lists, grids, repetition | `ListView`, `GridView`, `ItemsRepeater`, `ScrollViewer` |
| Navigation | `NavigationView`, `SelectorBar`, `PipsPager`, `BreadcrumbBar`, `Expander` |
| Status and feedback | `InfoBadge`, `InfoBar`, `ProgressBar`, `ProgressRing` |
| Menus, flyouts, dialogs | `DropDownButton`, `MenuFlyout`, `ContextFlyout`, `Flyout`, `ContentDialog` |
| Icons, avatars, brand | `FontIcon`, `PersonPicture`, `BrandMark` |
| Measure a trigger for overlays | `BoundsTracker` |
| Build new control behavior | `ButtonBase`, `ToggleButton`, `RangeBase`, `Popup` |

## Controls

| | |
| --- | --- |
| `Button` | Accent, standard, subtle, danger, danger outline; regular (32 px, default) or small (24 px compact); `tooltip()` shows a text tooltip. |
| `CheckBox` | Labeled check box with disabled state. |
| `RadioButton` | Labeled radio option with animated selection dot. |
| `ToggleSwitch` | Labeled toggle with disabled state; `accessibility_label()` sets a separate accessible name for an icon-only or unlabeled switch. |
| `ToggleButton` | Button that keeps a checked state. |
| `HyperlinkButton` | Inline text link with focus and press feedback. |
| `Slider` | Horizontal slider; `label()` sets its accessible name, `track_color()` / `fill_color()` / `thumb_color()` / `thumb_border_color()` / `dot_color()` override the theme, and `step()` sets the keyboard increment and pointer snapping (default 0.01). `appearance(SliderAppearance::Media)` draws a slim 4 px pill track with the thumb hidden at rest and shown on hover, focus or drag; the full 32 px height stays interactive. |
| `SpinButton` | Numeric input with up/down buttons and arrow keys. |
| `TextBox` | Input with IME, selection and clipboard support; `frameless()`, `height()`, `leading_icon()`, `on_text_changed()`, `on_submit()`, and multiline mode via `accepts_return(true)` + `max_height()`. |
| `AutoSuggestBox` | Search field with query icon, text-change events and query submit. |
| `ComboBox` | Entity-backed drop-down single-choice list with keyboard navigation and an animated chevron; opens over the control with the selected item centered like WinUI 3 and a sliding NavigationView-style selection indicator; `initial_selected()`, `selected()` and `set_selected()`. |
| `ListView` | Vertical list with item rows, animated selection, selection modes and item click handling; selection is positional. |
| `GridView` | Wrapping grid of selectable tiles with animated selection; selection is positional and shares `ListViewSelectionMode` with `ListView`. |
| `ItemsRepeater` | Repeated children with a `UniformGridLayout`; `columns()` uses equal-width columns and `columns_for_width()` / `item_width()` compute the layout from available width. |
| `ScrollViewer` | Smooth scrolling viewport, optionally wrapping an app `ScrollHandle`. |
| `SelectorBar` | Segmented selector with a sliding liquid thumb, or WinUI tabs via `appearance(SelectorBarAppearance::Tabs)`; items can be strings or `SelectorBarItem`s; selection uses `Slide` or `Fade` via `indicator_animation`. |
| `PipsPager` | Compact page dots with an animated active pip. |
| `BreadcrumbBar` | Trail of links to the current location with a short trail transition when it changes. |
| `Expander` | Collapsible section with an animated chevron and height/opacity reveal. |
| `Card` | Raised surface with title, description and content. |
| `Border` | Themed surface panel, like WinUI's `Border`: closed `Surface` fills (`Card`, `Layer`, `Subtle`, `Outline`, `Accent`), `CornerRadius` tokens and `Space` padding around children. `Styled` is for layout sizing only. |
| `TextBlock` | Read-only text, like WinUI's `TextBlock`: `TextVariant` from the Windows type ramp (`Caption` through `TitleLarge`) and semantic `TextColor` tokens, with wrapping on by default. |
| `SettingsCard` | Vitral settings row inspired by the Windows Community Toolkit pattern: title, description, optional `icon()` and trailing `control()`, with `stacked()` for narrow layouts; wraps text inside the card and keeps the control fixed. |
| `InfoBadge` | Neutral, accent, success and danger labels. |
| `InfoBar` | Informational, success, warning and error banners. |
| `ProgressBar` | Determinate or indeterminate accent progress bar. |
| `ProgressRing` | Indeterminate circular loading spinner. |
| `PersonPicture` | Circular avatar with initials and optional `badge_glyph()` / `badge_number()`. |
| `TitleBar` | Custom title bar with native caption buttons; the title uses WinUI's Caption style (12 px, normal). `content()` is centered over the whole bar in a non-interactive overlay (the caller sets its width; clicks outside it still drag the window or hit caption buttons). `centered_title(true)` centers the title between the leading and trailing controls, hides the `.icon()` mark and moves `content()` next to the right header. |
| `NavigationView` | Collapsible pane with items, badges, headers, separators and footer items; `display_mode()` picks `Left`, `LeftCompact`, `LeftMinimal` (hidden while closed; the app draws the menu button) or a `Top` bar; the toggle can live in the pane (`PaneTogglePlacement::Pane`) or in the title bar; `pane_title()`, `pane_header()` and `pane_custom_content()` fill the header and top of the pane; `footer_item()` entries stay visible as compact icons in the collapsed rail and `show_footer_when_collapsed()` opts a free-form `footer()` into it; `back_enabled()` / `on_back()` drive the back button; selection uses `Slide` or `Fade` via `indicator_animation`. |
| `NavigationViewItem` | Navigation row with icon, label, badge, selection and `disabled()`; `trailing_action(IconButton)` adds an independent trailing icon action that is hidden in the collapsed rail; `header()` groups rows and `separator()` divides them. |
| `DropDownButton` | Button with a menu anchored to the button; light-dismiss and Escape close it. |
| `MenuFlyout` | Controlled menu with `MenuFlyoutItem`, `MenuFlyoutSeparator` and keyboard navigation; `target()` anchors to an element and `at()` to a window point. `motion(PopupMotion::SlideDown)` slides the menu down out of its top edge (title-bar menus), while the default `PopupMotion::Fade` fades in place (context menus). Menus opened by pointer start with no highlighted item; keyboard-opened menus highlight the first enabled item. Items take `icon()`, `accelerator()` (shortcut text on the right; the app owns the key binding), `submenu()` (child flyout opened by hover after the WinUI 400 ms `MenuShowDelay`, or immediately by click/Enter/Right; Left/Escape close only the child, a click outside closes the whole menu), `danger()`, `disabled()` and `on_click()`. |
| `ContextFlyout` | Right-click context menu wrapper around any element, shown at the pointer; `items()` takes the same `MenuFlyoutItem` list as `MenuFlyout`, and it accepts styling (`size_full()`, etc.) to wrap a region. |
| `Flyout` | Anchored surface with arbitrary content and `FlyoutPlacementMode`; `target()` anchors to an element and `at()` to a window point. |
| `ContentDialog` | Modal dialog with primary, secondary and close buttons. |
| `FontIcon` | Segoe Fluent Icons symbol. |
| `Tooltip` | Text bubble surface; buttons use `.tooltip("...")` directly. Button tooltips show after WinUI's 800 ms mouse hover delay, hide on press and on leave, and paint below popups (`Popup` priority 100 vs tooltip 50) so an open menu never shares the screen with a stale tooltip. |
| `IconButton` | Icon-only button, 32 px by default; `variant()`, `size()` and `tooltip()` configure it; requires an accessible label in `new`. |
| `IconToggleButton` | Icon-only toggle button, 32 px by default; controlled `checked()` state with `on_change(bool, ...)`, plus `disabled()`, `size()`, `tooltip()` and `appearance(IconToggleButtonAppearance)`; `Filled` (default) fills with accent when checked and `Ghost` colors only the checked glyph; requires an accessible label in `new`. |
| `BrandMark` | Vitral's four-pane logo mark, colored by the current theme. |
| `GradientBackdrop` | Animated ambient gradient for `AppShell::background`: `GradientPalette::from_hex(base, [three lights])` and `new(id, dark, light)`. Three soft light washes drift slowly over the base; it picks the active theme's palette and crossfades slowly on palette or theme changes, and the drift stops under reduced motion. Keep it mounted and toggle `visible(bool)` to fade the gradient in and out instead of mounting or removing it abruptly. Pair an opaque backdrop with `BackdropChoice::Solid`: the layer is opaque, so Mica is hidden while a transparent window still disables ClearType. |

`TitleBar` needs `TitlebarOptions { appears_transparent: true, .. }`. It uses
ClearType over an opaque window background (`WindowBackgroundAppearance::Opaque`);
with a Mica or Mica Alt backdrop, keep the root transparent over Mica (or paint
the Mica Alt commanding layer via `AppShell`) and accept grayscale text
antialiasing.

Component names follow WinUI 3. Keyboard focus and activation follow Windows
conventions: Tab moves focus, Enter/Space activates, arrows navigate controls and
menus, and Escape closes overlays.

Scrollable controls (`ScrollViewer`, `ListView`, `GridView`, `ComboBox`,
`MenuFlyout` and the `NavigationView` pane) draw WinUI 3-style overlay
scrollbars: a 12 px lane inset 1 px, a 2 px resting thumb that expands to 6 px
on hover/drag, a 30 px minimum thumb, pointer dragging and track paging. The bar
auto-hides by default: it appears while the viewport scrolls, while the pointer
is over its edge lane, or while dragging, and fades out 2 s after. The thumb is
translucent and overlays content, so leave the viewport edge clear when controls
must stay clickable there. The `NavigationView` pane hides its scrollbar while
collapsed to the compact rail, and the `Top` bar has no scrollbar, as in WinUI 3
(WinUI moves overflowing items into a More menu).

Floating surfaces use two-layer `BoxShadow` approximations of WinUI's
`ThemeShadow` via `theme::elevation_shadow`: tooltips at 16, flyouts, menus and
`ComboBox` drop-downs at 32, and `ContentDialog` at 128. Cards and content
panels stay flat.

## Layout and patterns

`vitral_ui::layout` provides app-facing layout primitives; `vitral_ui::patterns`
provides screen-level compositions. Both are re-exported by the prelude and
take `Space` for spacing instead of raw pixels.

| | |
| --- | --- |
| `StackPanel` | Single-line stack, vertical by default; `spacing(Space)` sets the gap and children are added with `.child(...)`. Mirrors WinUI's `StackPanel`. |
| `SizeClass` / `size_class(width)` | Windows width breakpoints: `Small` ≤640 px, `Medium` 641–1007 px, `Large` ≥1008 px. |
| `AppShell` | Root surface, `TitleBar`, optional `nav` pane and content area; `.window_state(...)` resolves the Mica/opaque root color (`transparent` over Mica, `theme.mica_alt_layer` over Mica Alt) and paints the content layer (`theme.layer`, rounded top-left and top/left border when `nav` is present). `.background(...)` paints a full-window layer (an animated gradient, image or video frame) over the root color and behind the transparent title bar and navigation pane, showing through the translucent content layer. `.title_content(...)` places centered content (e.g. a search box) in the title bar. Extra children are appended after the content area for overlays. |
| `Page` | Scrolling page: full-bleed `ScrollViewer` over the shell's content layer, `XXL` content padding that scrolls with the content, an `XXL` column for children and the enter transition. `id` drives the transition; `.scroll(handle)` attaches an app scroll handle. |
| `PageHeader` | Page title (`display_font` + title ramp) with optional `.description(...)`, at the Windows page content width. |
| `Section` | Section title, optional `.description(...)`, optional `.action(...)` and children; keeps the header `S` from its content. |
| `SettingsGroup` | Body-strong heading above one or more `SettingsCard`s. |
| `EmptyState` | Centered placeholder: optional `.glyph(...)` in an accent-disc, title, optional `.message(...)` and `.action(...)`. |

`apps/template` is the canonical composition reference.

## Primitives

`vitral_ui::primitives` holds app-facing behavior primitives that are not
styled controls. They own interaction, focus and accessibility semantics;
visual style stays in the components that compose them. `BoundsTracker` and
`PopupMotion` are re-exported by the prelude; the base primitives are imported
from `vitral_ui::primitives`.

| | |
| --- | --- |
| `BoundsTracker` | Wraps a trigger element and reports its painted `Bounds<Pixels>` so apps can anchor a `Flyout` or `MenuFlyout` with `target()`. Compare stored bounds before updating state. |
| `ButtonBase` | Clickable base with focus, pointer/keyboard activation, disabled state, role, accessibility label, tooltip and hover/press/focus styles. Used by buttons, list rows, tiles and similar controls. |
| `ToggleButton` | Controlled on/off base with focus/keyboard activation, accessible toggled state and `on_change(bool, ...)`. Used by check boxes, radio buttons, switches and toggles. |
| `RangeBase` | Normalized `0..1` horizontal range behavior: pointer drag, keyboard arrows, step, disabled state, accessible label and styling hooks. Used by sliders and similar range controls. |
| `Popup` | Controlled anchored popup overlay with light dismiss, Escape handling, popup priority and enter/exit motion (`PopupMotion::Fade` or `SlideDown`). Used by menus, flyouts and combo boxes. |
| `PopupMotion` | Popup entrance style: `Fade` (default) or `SlideDown` for title-bar menus. |

Foundation helpers for smooth scrolling live in `vitral_ui::scroll`
(`ScrollConfig`, `set_config`, `set_enabled`, `SmoothScroll`); configure global
timings after `init`. Component authors should read the source under
`crates/ui/src/primitives/` for the exact builder methods.
