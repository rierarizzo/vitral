# WinUI metrics

Use WinUI 3 theme resources as the source of truth for control/component
metrics. Do not approximate values or copy them from stale themes.

## Where to look

1. Local crate source (preferred when available):
   `crates/ui/src/metrics.rs` contains shared WinUI component metrics with the
   resource name in the doc comment.
2. WinUI 3 XAML resources:
   `microsoft-ui-xaml` files such as
   `controls/dev/CommonStyles/ContentDialog_themeresources.xaml`,
   `Button_themeresources.xaml`, etc. Search the resource name and check all
   theme dictionaries (Default/Dark, Light, HighContrast).
3. Public WinUI/Windows design token references when the XAML resource is not
   accessible.

If a resource value is needed by a component and does not belong to the
Fluent spacing ramp, add a named constant in `crates/ui/src/metrics.rs` with
the WinUI resource name in the doc comment:

```rust
/// WinUI `SomeResourceName`.
pub(crate) const SOME_METRIC: Pixels = px(24.);
```

On-ramp values (multiples of the Fluent ramp such as 12/16/20/24/32) should
use `spacing::*`/`Space`, not new metric constants. Off-ramp/component-specific
values (18, 130, 202, etc.) belong in `metrics.rs` when they are needed.

## Current shared metrics

From `crates/ui/src/metrics.rs` (verify local source if newer):

| Constant | Value | Meaning / WinUI resource |
| --- | --- | --- |
| `CONTROL_HEIGHT` | 32 px | Default control height |
| `COMPACT_CONTROL_HEIGHT` | 24 px | Compact density height (`Compact.xaml`) |
| `BUTTON_PADDING_X` | 11 px | `ButtonPadding` horizontal inset (`11,5,11,6`) |
| `MENU_ITEM_PADDING_X` | 11 px | `MenuFlyoutItemThemePaddingNarrow` horizontal |
| `TOOLTIP_PADDING_X` | 9 px | `ToolTipBorderPadding` horizontal |
| `EXPANDER_HEADER_HEIGHT` | 48 px | `ExpanderMinHeight` |
| `EXPANDER_CHEVRON_GLYPH` | 12 px | `ExpanderChevronGlyphSize` |
| `INFO_BAR_MIN_HEIGHT` | 48 px | `InfoBarMinHeight` |
| `INFO_BAR_ICON_GAP` | 14 px | InfoBar icon-to-content inset |
| `INFO_BAR_PADDING_TOP` | 14 px | InfoBar vertical top padding |
| `INFO_BAR_PADDING_BOTTOM` | 18 px | InfoBar vertical bottom padding |
| `LIST_VIEW_ITEM_MIN_HEIGHT` | 40 px | `ListViewItemMinHeight` |
| `CONTENT_DIALOG_BUTTON_MAX_WIDTH` | 202 px | `ContentDialogButtonMaxWidth` |
| `SETTINGS_CARD_MIN_HEIGHT` | 68 px | Windows Community Toolkit `SettingsCardMinHeight` |

WinUI `ContentDialog` metrics checked against current WinUI 3 resources:

- `ContentDialogPadding = 24` (all sides) in content and command areas.
- `ContentDialogTitleMargin = 0,0,0,12`.
- `ContentDialogButtonSpacing = 8`.
- `ContentDialogSeparatorThickness = 0,0,0,1`.
- `ContentDialogMinWidth = 320`, `MaxWidth = 548`, `MinHeight = 184`,
  `MaxHeight = 756`.
- `ContentDialogButtonMinWidth = 130`, `MaxWidth = 202`, height 32, but the
  current WinUI template lays buttons out in stretch/equal columns; allow
  buttons to shrink in narrow dialogs so they never overflow the padding.
- `ContentDialogCommandSpaceMargin = 0,24,0,0` exists in WinUI theme values;
  the current template uses padding 24 on the command area plus 24 on content.

Do not assume old `24,18,24,24` padding or fixed 130 px minimum widths without
checking the current WinUI template.

## Applying metrics to a component

1. Determine the closest WinUI 3 control and template.
2. List its margins, paddings, min heights/widths, gaps, separators, row/thumb
   sizes and focus/disabled state geometry.
3. Map on-ramp values to `spacing::*`/`Space`, colors to `Theme` tokens, radii
   to `radius::*`.
4. Add off-ramp values to `metrics.rs` with the WinUI resource name.
5. Keep sibling controls consistent if the metric is shared (for example,
   buttons/toggles/inputs share `CONTROL_HEIGHT`).
6. Add/update a test asserting constants in `metrics.rs` if you add or change
   one.

## Common pitfalls

- `ContentDialog` buttons overflow when `min_w(130)` is combined with three
  buttons in a 420 px dialog; use flex columns and let narrow layouts shrink,
  preserving the 24 px content padding and 8 px button gap.
- `Border` defaults to `M` gap/`L` padding; set `padding(Space::None)` or a
  `Space` value intentionally when matching an outer WinUI surface.
- `SettingsCard` has `min_h(SETTINGS_CARD_MIN_HEIGHT)` and owns title/control
  layout; do not add extra wrapper padding unless the WinUI pattern calls for
  it.
- `MenuFlyout` item spacing uses WinUI `MenuFlyoutItemThemePaddingNarrow`
  (11 px horizontal) and 4/2 margins; keep menus consistent with sibling
  menus rather than eyeballing gaps.
- WinUI uses `TextBlock`/control templates with specific font sizes; use
  `TypeScale`/`TextBlock` variants instead of raw sizes unless replicating an
  observed design token.
