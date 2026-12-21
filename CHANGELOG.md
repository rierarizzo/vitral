# Changelog

All notable changes to Vitral UI are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Pre-release versions may still change public APIs.

## [0.1.0-alpha.22] - 2026-12-20

### Added

- Gallery's Settings page has a persistent "Gradiente ambiental" toggle that
  shows or hides the backdrop across the whole app; the choice is stored under
  the user's config directory.
- `GradientBackdrop::FADE` exposes the fade duration so callers can coordinate
  window backdrop changes with the gradient.

### Changed

- `GradientBackdrop` now snaps to the new palette and fades in from the theme
  base on a dark/light theme switch instead of blending across both palettes.
- Gradient light washes and the Gallery and Photos dark palettes are darker and
  more muted.
- Gallery waits until the gradient is fully opaque before switching the window
  from Mica to solid, restarting the wait when the theme changes or the
  gradient is toggled.
- `Slider` thumbs and `PersonPicture` badge rings use the translucent
  `segment_thumb` fill so they tint over Mica and gradients; the control-fill
  rule is documented in `docs/design-system.md`.

## [0.1.0-alpha.21] - 2026-12-20

### Added

- `GradientBackdrop` and `GradientPalette` in `crates/ui`: a full-window
  animated ambient gradient with a base fill and three drifting light washes.
  It picks the active theme's dark or light palette, crossfades slowly on
  palette or theme changes, fades in and out through `visible(bool)`, stops its
  drift under reduced motion and caps animation at 24 fps.
- `AppShell::background(...)` paints a full-window layer over the root color and
  behind the title bar, navigation pane and translucent content layer.
- Gallery's "Fondo degradado" page exercises the backdrop with sample album
  palettes and forces a solid window backdrop while the opaque gradient is
  active.
- Photos derives a dark, muted `GradientPalette` from the open photo's pixels
  and paints it across the window behind the title bar, canvas and status bar,
  fading between photos and when a photo opens or closes. Photos now uses the
  dark theme with a solid backdrop by default.

### Changed

- `theme.segment_thumb` is translucent in both themes so the selected
  `SelectorBar` segment tints over Mica and app backgrounds instead of painting
  an opaque gray.

## [0.1.0-alpha.20] - 2026-12-19

### Added

- Agent-facing guides in `docs/` (`agent-guide.md`, `app-structure.md`,
  `custom-components.md` and `design-system.md`) and a crate-level rustdoc
  contract in `crates/ui/src/lib.rs` with compile-checked examples.
- `apps/template` as a `cargo-generate` template that creates standalone apps
  with their own `Cargo.toml`, `.gitignore`, `clippy.toml`, README and
  `AGENTS.md`.

### Changed

- Rustdoc examples across the public API are compile-checked by
  `cargo test --doc`, and the docs now link agents to the template and guides.
- Missing-UI guidance treats `motion::Transition` as internal to `crates/ui`;
  app components use declarative `with_animation` with public easing curves.

### Removed

- Portable `vitral` Agent Skill in `skills/vitral/`; its durable guidance now
  lives in `docs/`, the crate rustdoc and the generated app template.

## [0.1.0-alpha.19] - 2026-12-18

### Added

- WinUI 3-style overlay scrollbars in `ScrollViewer`, `ListView`, `GridView`,
  `ComboBox`, `MenuFlyout` and the `NavigationView` pane: a 12 px lane inset
  1 px, a translucent 2 px resting thumb that expands to 6 px on hover or drag,
  a 30 px minimum thumb, pointer dragging, track paging and auto-hide after 2 s.
  Bars appear while scrolling, hovering the edge lane or dragging; the
  `NavigationView` pane hides its bar while collapsed.

### Changed

- `NavigationView` `Top` mode draws no horizontal scrollbar, matching WinUI 3's
  hidden bar (its overflow More menu is not implemented yet).

## [0.1.0-alpha.18] - 2026-12-18

### Added

- `theme::Elevation` and `theme::elevation_shadow` approximate WinUI's
  `ThemeShadow` with a two-layer `BoxShadow`; tooltips use 16, flyouts, menus
  and `ComboBox` drop-downs use 32, and `ContentDialog` uses 128. Cards and
  content panels stay flat.

### Changed

- Mica and Mica Alt layering follows WinUI 3: the root stays transparent over
  Mica, `AppShell` owns the content layer (`theme.layer`, rounded top-left and
  top/left border with navigation), and `theme.mica_alt_layer` paints the Mica
  Alt commanding layer.
- Aligned `theme.layer` and `theme.card` with WinUI's `LayerFillColorDefault`
  and `CardBackgroundFillColorDefault`, and replaced `Theme::backdrop_base` with
  `Theme::mica_alt_layer` (pre-release API change).

## [0.1.0-alpha.17] - 2026-12-18

### Added

- `IconToggleButtonAppearance` and `IconToggleButton::appearance(...)`:
  `Ghost` keeps the background transparent and colors only the checked glyph
  with the accent; `Filled` remains the default.
- `NavigationViewItem::trailing_action(IconButton)` adds an independent icon
  action to expanded rows and `Top` mode, hidden while the pane is collapsed.

## [0.1.0-alpha.16] - 2026-12-18

### Added

- `IconToggleButton`: an icon-only toggle button with controlled `checked()`
  state, `on_change(bool, ...)`, tooltip, disabled state and the toggle accent
  palette when checked.
- `SliderAppearance` and `Slider::appearance(...)`: `Media` draws a slim 4 px
  pill track with the thumb hidden at rest and revealed on hover, focus or
  drag, keeping the full control height interactive; `Standard` is the default.

## [0.1.0-alpha.15] - 2026-12-18

### Added

- `AppShell::title_content(...)` places centered content such as a search box
  over the whole title bar.

### Changed

- `TitleBar::content(...)` is centered horizontally over the full title bar in
  a non-interactive overlay, so empty bar space still drags the window and
  caption buttons keep working.
- `Page` moves its `XXL` padding inside the scroll viewport, so scrolled
  content clips at the page edges with no fixed empty frame.
- `NavigationView` keeps `footer_item()` entries visible as compact icons in the
  collapsed `LeftCompact` rail and `Top` bar, matching WinUI 3;
  `show_footer_when_collapsed()` now only opts a free-form `footer()` into the
  collapsed pane.

## [0.1.0-alpha.14] - 2026-12-18

### Added

- `BoundsTracker` primitive, re-exported from the prelude, reports a trigger's
  painted bounds for anchoring `Flyout` and `MenuFlyout` targets.
- Portable `vitral` Agent Skill in `skills/vitral/` with references, a
  standalone app template and trigger/task evals.

### Changed

- Example apps (`template`, `gallery`, `greenchat`, `blanket`, `photos`) are
  organized into `domain/`, `application/`, `infrastructure/` and `ui/` layers;
  app-local custom components, patterns and primitive helpers live under
  `src/ui/`.
- Example apps replace hand-rolled surfaces, labels, settings rows and trigger
  bounds tracking with Vitral components, patterns and `BoundsTracker`, and use
  `BoundsTracker` for overlay anchoring.

### Fixed

- `ContentDialog` matches current WinUI 3 spacing: uniform 24 px content and
  command padding, title margin, separator, 8 px button spacing and flexible
  equal-width buttons that no longer overflow narrow dialogs.

## [0.1.0-alpha.13] - 2026-12-18

### Added

- `ListViewItem::accessibility_label()` and `GridViewItem::accessibility_label()`
  for rows and tiles whose visible content has no text.
- Unicode grapheme-aware caret movement, selection and deletion in `TextBox`,
  using `unicode-segmentation` (already present transitively through GPUI).
- Roving keyboard focus, arrow/Home/End navigation and disabled-item skipping
  in `ListView`, `GridView` and `NavigationView`, with one tab stop per
  collection.

### Changed

- `DropDownButton` reuses the `MenuFlyout` renderer, so submenus, keyboard
  navigation and scrolling behave like other menus.
- `ListView` and `GridView` render only the visible range (plus overscan when
  their items have uniform dimensions) and animate only the affected selection
  rows.
- `TextBlock`, `PageHeader`, `Section` and `InfoBar` expose their text to
  accessibility clients; `SelectorBar` segments have accessible names and an
  active descendant.
- Photos loads images off the UI thread and ignores stale results; GreenChat
  no longer clones complete chats while typing or rendering lists.
- Custom theme accents choose light or dark text by WCAG relative luminance and
  contrast ratio.

### Fixed

- Windows IME composition replaces the active composition range instead of
  appending to it.
- `TextBox` no longer intercepts Tab, so `ContentDialog` focus trapping and
  global traversal work inside dialogs.
- Closing dialogs and popups block content input during their fade-out.
- GreenChat keeps drafts when reopening the current chat, counts replies
  received on another page as unread, keeps message receipt status monotonic,
  and does not pull the reading position to the bottom for incoming replies.
- Photos rejects unsupported extensions before reading files and fits large
  images below the manual zoom minimum without clipping.
- `SpinButton` displays the exact value for fractional steps; `Slider` pointer
  snapping can reach both endpoints; `ScrollViewer` wheel input uses the
  current `ScrollHandle`.

## [0.1.0-alpha.12] - 2026-12-18

### Added

- `layout` module with `StackPanel`, `SizeClass` and `size_class` based on
  WinUI 3's layout panels and Windows breakpoints.
- `spacing::Space` enum for app-facing spacing on the Fluent composition ramp.
- `patterns` module with `AppShell`, `Page`, `PageHeader`, `Section`,
  `SettingsGroup` and `EmptyState`.
- `apps/template`, the canonical app composition reference.
- `TextBlock` with `TextVariant` (Windows type ramp) and semantic `TextColor`,
  and `Border` with closed `Surface` fills, `CornerRadius` and `Space` padding.
- Prelude re-exports `App`, `Window`, `Entity`, `ScrollHandle` and `Subscription`
  for GPUI-free app screen code.

### Changed

- Gallery uses `AppShell`, `Page`, `PageHeader`, `Section`, `SettingsGroup` and
  the pattern spacing; GreenChat uses `EmptyState` and `TextBlock` for section
  titles.

## [0.1.0-alpha.11] - 2026-12-17

### Added

- `window::open`, `WindowConfig`, `WindowState`, `ThemePreference`,
  `BackdropChoice::resolved` and `backdrop::base_color` for shared window,
  theme and backdrop setup with Mica and Mica Alt fallback.
- `PopupMotion` (`Fade` and `SlideDown`) and `MenuFlyout::motion`; title-bar
  menus can slide down from their anchor edge while other popups fade in place.
- `MenuFlyoutItem::accelerator` and `submenu`; submenus open after WinUI's
  400 ms `MenuShowDelay` or immediately on click, Enter or Right, and close on
  Left/Escape or a click outside the whole menu chain.
- `ContextFlyout::items` and `Styled` layout support.
- `MotionConfig::menu_fade` (83 ms) and `motion::MENU_FADE`.
- `windows::mouse_hover_time_ms`, reading Windows' `SPI_GETMOUSEHOVERTIME`.
- `TitleBar::centered_title`.
- Photos viewer demo in `apps/photos` with Mica Alt, zoom/pan, title-bar
  slide-down menu, context menu, file dialog and drag and drop.

### Changed

- Menus opened by pointer start with no highlighted row; keyboard-opened menus
  highlight the first enabled row.
- Button tooltips are drawn by Vitral with WinUI's 800 ms mouse delay (2× the
  Windows hover time), hide on press and hover leave, and paint below popups.
- `TitleBar` titles use WinUI's Caption style (12 px, normal); centered titles
  hide the app icon and keep caption buttons balanced on the trailing half.
- Gallery, GreenChat, Blanket and Photos use the window, theme and backdrop
  helpers and open with the resolved backdrop from the first frame.
- `motion::MENU` defaults to 250 ms, matching WinUI's menu unfold duration.

### Fixed

- `vitral_ui::init` is idempotent and preserves a custom `ThemeSet` applied
  before `window::open`.
- Popup fades and slides respect configured `MotionConfig` timings and reduced
  motion.
- Photos fit mode follows window resizes without a frame lag, and failed opens
  show an `InfoBar` instead of keeping the previous image.

## [0.1.0-alpha.10] - 2026-12-17

### Added

- `Popup::attach`, `Flyout::target` and `MenuFlyout::target` for anchoring
  overlays to element bounds instead of window points, with automatic side
  flipping when the preferred side overflows.

### Changed

- `DropDownButton` menus anchor to the button bounds, like WinUI 3.
- GreenChat and Gallery anchor info, emoji, menu and flyout triggers to their
  trigger buttons; right-click context menus keep opening at the pointer.
- GreenChat keeps dialogs, overlays and notices mounted so enter and exit
  transitions animate; closed `InfoBar` instances no longer occupy layout.
- `ContentDialog` matches WinUI 3 padding, title spacing and button width
  metrics; `ListView` rows include vertical padding.
- README documents the Blanket app and its run command.

## [0.1.0-alpha.9] - 2026-12-17

### Added

- Shared sliding selection indicator for `NavigationView`, `ComboBox` and
  `SelectorBar`, with reduced-motion support.
- WinUI 3 component metric constants in `metrics` and a shared menu renderer
  used by `MenuFlyout` and `DropDownButton`.

### Changed

- `ComboBox` opens over the control centered on the selected item with rows
  above and below, freezes its position while closing, and keeps the selected
  row aligned when the list scrolls.
- Component and primitive spacing now matches WinUI 3 theme metrics across
  buttons, menus, lists, `Tooltip`, `InfoBar`, `Expander`, `TextBox`,
  `SettingsCard`, `SelectorBar`, `NavigationView` and `Popup`.
- `Button`, `HyperlinkButton`, `ToggleButton` and `DropDownButton` share the
  WinUI `ButtonPadding` horizontal inset; `HyperlinkButton` uses the 32 px
  control height.
- Added the WinUI 3 spacing rule to `AGENTS.md` and `docs/architecture.md`.

### Removed

- `ComboBox::anchor`; the popup always aligns with the control like WinUI 3.

## [0.1.0-alpha.8] - 2026-12-17

### Added

- `SettingsCard`, a Vitral settings-row component inspired by the Windows
  Community Toolkit pattern, with title, description, icon, trailing control
  and explicit `stacked()` layout.
- `Tooltip` and `.tooltip()` on `ButtonBase`, `Button` and `IconButton`.
- `Slider` color overrides and `step()` / `RangeBase::step()` keyboard and
  pointer snapping; `ToggleSwitch::accessibility_label()`.
- `IconButton` variants (`ButtonVariant`) and `Length`-based sizing.
- `ItemsRepeater::columns()` with equal-width GPUI grid columns, plus
  `UniformGridLayout::columns_for_width()` and `item_width()`.
- `theme::system_accent()`, `ThemeBuilder::accent_color()` and
  `ThemeBuilder::system_accent()` for opt-in Windows accent colors.
- `backdrop::supports_mica()`, `backdrop::system_backdrop()` and
  `backdrop::BackdropChoice` for system-aware Mica settings.
- Blanket UI replica in `apps/blanket` with sounds grid, system theme, Mica and
  accent settings.
- `docs/usage.md` known limitations and Windows FFI helpers in `windows.rs`.

### Changed

- `Button` and `IconButton` share one `ButtonVariant` palette.
- Gallery and GreenChat use `SettingsCard`, tooltips, system backdrop options
  and the new Slider/IconButton APIs; Blanket uses `SettingsCard` throughout.

## [0.1.0-alpha.7] - 2026-12-17

### Added

- `radius` tokens (`CONTROL` 4 px, `OVERLAY` 8 px, `PILL`) aligned with
  Windows 11, and `metrics` control heights (`CONTROL_HEIGHT` 32 px,
  `COMPACT_CONTROL_HEIGHT` 24 px).
- `TypeScale` trait with the Windows 11 type ramp (`text_caption()` through
  `text_title_large()`), setting size, line height and weight together.

### Changed

- Components use the WinUI 3 corner radii, control heights and type ramp.
  `Button` defaults to `Regular` (32 px); `Small` is the 24 px compact height
  with 14/20 text.
- `gallery` and `greenchat` use the radius and type tokens instead of literal
  sizes.

## [0.1.0-alpha.6] - 2026-12-16

### Added

- GreenChat settings now offer a solid, Mica or Mica Alt window backdrop.

### Changed

- Indeterminate `ProgressBar` and `ProgressRing` animate through GPUI's retained
  scene (`Svg::with_timed_transformation`) instead of re-rendering the owning
  view every frame. The indeterminate bar now follows display refresh instead of
  a timer-driven 60 fps cap that dropped to roughly 30 fps on fast displays.

## [0.1.0-alpha.5] - 2026-12-16

### Added

- `BrandMark` component and the project logo in `branding/logo.svg` and
  `branding/logo-dark.svg`.
- `Theme::backdrop_base`, a translucent window base for opt-in Mica and Mica Alt
  backdrops, and `backdrop::apply`, which applies the window backdrop and syncs
  the DWM frame with the active theme. Usage notes and limitations in
  `docs/usage.md`.
- `raw-window-handle` as a workspace dependency for the Windows backdrop sync.

## [0.1.0-alpha.4] - 2026-12-16

### Added

- `NavigationView` display modes (`PaneDisplayMode::Left`, `LeftCompact`,
  `LeftMinimal`, `Top`), pane header and custom content slots, repeatable footer
  items, back button support and disabled items/separators.

### Changed

- `MotionConfig` now only stores timings (`fast`, `menu`, `base`). Motion is
  controlled solely by GPUI's `cx.set_reduce_motion` / `cx.reduce_motion()`, and
  Vitral's manual transitions share an internal transition helper that respects
  reduced motion, zero durations, retargeting and frame scheduling.
- Motion defaults and easing curves follow Fluent 2 tokens (`FAST` 150 ms,
  `MENU` 150 ms, `BASE` 200 ms), and Gallery animations use the same timing.
- `ProgressRing` and the indeterminate `ProgressBar` use GPUI animations directly;
  `NavigationView` keeps its pane animation in window keyed state.
- `theme::set_mode`, `ThemeSet::apply_mode`, `motion::set_config` and
  `scroll::set_config` refresh open windows. Gallery and GreenChat follow Windows
  appearance changes while their theme choice is System.
- Direct `Window::request_animation_frame` calls are rejected by Clippy outside
  the motion and scroll modules.
- `PipsPager` uses a single Tab stop with arrow/Home/End navigation, and
  `SelectorBar` clamps out-of-range selections and ignores clicks on the current
  item.
- `TextBox` exposes its text-input role, label/placeholder and value to
  accessibility clients, and consumes handled clipboard and select-all keys.

### Removed

- `MotionConfig::enabled`, `MotionConfig::active` and `motion::set_enabled`.
  Use `cx.set_reduce_motion` and `cx.reduce_motion()` instead.
- `motion::fast`, `motion::fade`, `motion::menu`, `motion::enter`, `motion::press`,
  `motion::fade_in` and `motion::Recent`. Use the `MotionConfig` animation factories.
- The `Dialog` alias (`ContentDialog` is the name), `MenuFlyoutItem::separator`
  (use `MenuFlyoutSeparator` or `MenuFlyout::separator`) and
  `NavigationView::pane_toggle` (use `toggle_placement`).
- Inert notification and message-sound switches from GreenChat's demo settings.

### Fixed

- `Flyout` content keeps pointer input instead of dismissing on mouse-down.
- `ContentDialog` traps focus, handles Escape and its default button with Enter,
  and restores focus when dismissed.
- Collapsed `Expander` content leaves the Tab order and cannot be activated.
- `MenuFlyout` and `ContextFlyout` restore focus to their opener on close.
- GreenChat marks a newly selected chat read after archiving, updates all pending
  outgoing messages on fast consecutive sends, avoids stale timer mutations and
  honours the read-receipts setting. Settings switches now have accessible names.
- `SpinButton` ignores non-finite steps, `hex` rejects non-ASCII input without
  panicking, and Gallery no longer keeps a duplicate navigation animation state.

## [0.1.0-alpha.3] - 2026-12-15

### Added

- Global `MotionConfig` with `motion::set_config` and `motion::set_enabled`
  (also exported in the prelude), allowing apps to configure component motion
  timings and disable animations without changing the timings.

### Changed

- Smooth wheel scrolling now uses a critically damped spring that stays
  frame-rate independent and keeps velocity continuous when wheel steps overlap.
- `ComboBox` now uses `initial_selected(Option<usize>)` for its initial builder
  state and exposes `selected()`; `set_selected` and initial selection do not
  invoke `on_select`. Out-of-range indices are treated as no selection.
- `ToggleSwitch::new(id)` now takes only the id; use `.on(bool)` to set the
  initial state.
- `ToggleButton::new(id, label)` now takes identity and label only; use
  `.checked(bool)` to set the initial state.
- `IconButton::new(id, glyph, label)` now requires the accessible label as its
  third argument; the `.label(...)` builder was removed.
- Documented positional selection, stable-id mapping in app models, and the
  shared WinUI `ListViewSelectionMode` used by `ListView` and `GridView`.

## [0.1.0-alpha.2] - 2026-12-15

### Added

- `ListView`, `ListViewItem` and `ListViewSelectionMode`, plus `GridView` and
  `GridViewItem`, for selectable lists and wrapping tile grids.
- `ItemsRepeater` with `UniformGridLayout` and `ItemsStretch`.
- `MenuFlyout` with `MenuFlyoutItem` / `MenuFlyoutSeparator`, `ContextFlyout`,
  and `Flyout` with `FlyoutPlacementMode`.
- `ScrollViewer`, wrapping Vitral's smooth scrolling and an optional app
  `ScrollHandle`.
- `AutoSuggestBox` with query icon, text-change notifications and query submit.
- `ContentDialog` with primary, secondary and close buttons, default-button
  selection and action callbacks; `Dialog` remains as a compatibility alias.
- `SelectorBarItem` with optional tags; `SelectorBar::new` accepts strings or
  `SelectorBarItem`s.
- `TextBox` multiline mode (`accepts_return`, `max_height`), `leading_icon`,
  `on_text_changed` and `on_submit`.
- `PersonPicture` badges (`badge_glyph`, `badge_number`) and `Button::icon`.
- Gallery pages and samples for the new controls; GreenChat now uses
  `AutoSuggestBox`, `ScrollViewer`, `MenuFlyout`, `Flyout`, `GridView`,
  `ListView` and `ContentDialog`.

### Changed

- `DropDownButton` and `MenuFlyout` share `MenuFlyoutItem`; `DropDownButton::item`
  accepts separators and items with icons.
- `Dialog` is now `ContentDialog` (the old name still works).

### Fixed

- GreenChat composer icons align vertically with the message field.

## [0.1.0-alpha.1] - 2026-12-14

First public alpha of `vitral-ui`.

### Added

- Theme foundation with light and dark palettes, semantic color tokens and
  `ThemeBuilder` / `ThemeSet` for centralized custom themes.
- Motion timings and helpers (`FAST`, `MENU`, `BASE`) with reduced-motion
  support and global smooth scrolling.
- Behavior primitives: `ButtonBase`, `ToggleButton`, `RangeBase` and `Popup`.
- WinUI-inspired components: `Button`, `IconButton`, `CheckBox`, `RadioButton`,
  `ToggleSwitch`, `ToggleButton`, `HyperlinkButton`, `Slider`, `SpinButton`,
  `TextBox`, `ComboBox`, `SelectorBar`, `PipsPager`, `BreadcrumbBar`,
  `Expander`, `Card`, `InfoBadge`, `InfoBar`, `ProgressBar`, `ProgressRing`,
  `PersonPicture`, `TitleBar`, `NavigationView`, `DropDownButton`, `Dialog`
  and `FontIcon`.
- `SelectorBarAppearance` with segmented and WinUI tab appearances, plus
  configurable `SelectionIndicatorAnimation` (`Slide` and `Fade`) shared with
  `NavigationView`.
- `NavigationView` toggle placement (`PaneTogglePlacement::Pane` or
  `TitleBar`), item badges, compact width, footer item support and
  collapsed-footer visibility.
- `TextBox` framing controls (`frameless()`, `height()`) and centered caret
  positioning.
- Reference apps: `apps/gallery` component gallery and `apps/greenchat`
  WhatsApp-style messaging demo.

### Notes

- Windows-first: `TitleBar` window caption buttons rely on Windows controls.
- Licensed under MIT OR Apache-2.0.
