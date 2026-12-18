//! WinUI 3 control and component metrics shared by the components.
//!
//! Layout spacing uses the Fluent 2 ramp in [`crate::spacing`]. Values here are
//! WinUI 3 theme-resource metrics that do not belong to that ramp; keep the
//! WinUI resource name next to each constant.

use gpui::{Pixels, px};

/// Default control height (`Button`, `TextBox`, `ComboBox`, `Slider`...).
pub const CONTROL_HEIGHT: Pixels = px(32.);
/// Compact density control height, from WinUI's `Compact.xaml`.
pub const COMPACT_CONTROL_HEIGHT: Pixels = px(24.);

// Shared WinUI 3 component metrics from `*_themeresources.xaml`.

/// WinUI `ButtonPadding` horizontal inset (`11,5,11,6`).
pub(crate) const BUTTON_PADDING_X: Pixels = px(11.);
/// WinUI `MenuFlyoutItemThemePaddingNarrow` horizontal inset.
pub(crate) const MENU_ITEM_PADDING_X: Pixels = px(11.);
/// WinUI `ToolTipBorderPadding` horizontal inset (vertical uses spacing tokens).
pub(crate) const TOOLTIP_PADDING_X: Pixels = px(9.);
/// WinUI `ExpanderMinHeight`.
pub(crate) const EXPANDER_HEADER_HEIGHT: Pixels = px(48.);
/// WinUI `ExpanderChevronGlyphSize`.
pub(crate) const EXPANDER_CHEVRON_GLYPH: Pixels = px(12.);
/// WinUI `InfoBarMinHeight`, icon-to-content inset and vertical padding.
pub(crate) const INFO_BAR_MIN_HEIGHT: Pixels = px(48.);
pub(crate) const INFO_BAR_ICON_GAP: Pixels = px(14.);
pub(crate) const INFO_BAR_PADDING_TOP: Pixels = px(14.);
pub(crate) const INFO_BAR_PADDING_BOTTOM: Pixels = px(18.);
/// WinUI `ListViewItemMinHeight`.
pub(crate) const LIST_VIEW_ITEM_MIN_HEIGHT: Pixels = px(40.);
/// WinUI `ContentDialogPadding` top inset (`24,18,24,24`; sides and bottom use spacing tokens).
pub(crate) const CONTENT_DIALOG_PADDING_TOP: Pixels = px(18.);
/// WinUI `ContentDialogButtonMinWidth` / `ContentDialogButtonMaxWidth`.
pub(crate) const CONTENT_DIALOG_BUTTON_MIN_WIDTH: Pixels = px(130.);
pub(crate) const CONTENT_DIALOG_BUTTON_MAX_WIDTH: Pixels = px(202.);
/// Windows Community Toolkit `SettingsCardMinHeight`.
pub(crate) const SETTINGS_CARD_MIN_HEIGHT: Pixels = px(68.);

// Vitral pattern geometry (not WinUI resources).

/// Maximum width of a `PageHeader` text block.
pub(crate) const PAGE_HEADER_MAX_WIDTH: Pixels = px(820.);
/// Diameter of the `EmptyState` icon disc.
pub(crate) const EMPTY_STATE_ICON_SIZE: Pixels = px(64.);
/// Glyph size inside the `EmptyState` icon disc.
pub(crate) const EMPTY_STATE_GLYPH_SIZE: Pixels = px(24.);
/// Maximum width of the `EmptyState` text column.
pub(crate) const EMPTY_STATE_MAX_WIDTH: Pixels = px(320.);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn winui_component_metrics_match_the_theme_resources() {
        assert_eq!(CONTROL_HEIGHT, px(32.));
        assert_eq!(COMPACT_CONTROL_HEIGHT, px(24.));
        assert_eq!(BUTTON_PADDING_X, px(11.));
        assert_eq!(MENU_ITEM_PADDING_X, px(11.));
        assert_eq!(TOOLTIP_PADDING_X, px(9.));
        assert_eq!(EXPANDER_HEADER_HEIGHT, px(48.));
        assert_eq!(EXPANDER_CHEVRON_GLYPH, px(12.));
        assert_eq!(INFO_BAR_MIN_HEIGHT, px(48.));
        assert_eq!(INFO_BAR_ICON_GAP, px(14.));
        assert_eq!(INFO_BAR_PADDING_TOP, px(14.));
        assert_eq!(INFO_BAR_PADDING_BOTTOM, px(18.));
        assert_eq!(LIST_VIEW_ITEM_MIN_HEIGHT, px(40.));
        assert_eq!(CONTENT_DIALOG_PADDING_TOP, px(18.));
        assert_eq!(CONTENT_DIALOG_BUTTON_MIN_WIDTH, px(130.));
        assert_eq!(CONTENT_DIALOG_BUTTON_MAX_WIDTH, px(202.));
        assert_eq!(SETTINGS_CARD_MIN_HEIGHT, px(68.));
        assert_eq!(PAGE_HEADER_MAX_WIDTH, px(820.));
        assert_eq!(EMPTY_STATE_ICON_SIZE, px(64.));
        assert_eq!(EMPTY_STATE_GLYPH_SIZE, px(24.));
        assert_eq!(EMPTY_STATE_MAX_WIDTH, px(320.));
    }
}
