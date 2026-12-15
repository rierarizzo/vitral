# Changelog

All notable changes to Vitral UI are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Pre-release versions may still change public APIs.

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
