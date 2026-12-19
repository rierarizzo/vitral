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
/// WinUI `ContentDialogButtonMaxWidth`.
pub(crate) const CONTENT_DIALOG_BUTTON_MAX_WIDTH: Pixels = px(202.);
/// Windows Community Toolkit `SettingsCardMinHeight`.
pub(crate) const SETTINGS_CARD_MIN_HEIGHT: Pixels = px(68.);
/// WinUI `ScrollBarSize`: overlay lane and hit target width.
pub(crate) const SCROLLBAR_LANE: Pixels = px(12.);
/// WinUI `ScrollViewerScrollBarMargin`: inset between viewport edge and lane.
pub(crate) const SCROLLBAR_MARGIN: Pixels = px(1.);
/// WinUI `ScrollBarVerticalThumbMinWidth` / `HorizontalThumbMinHeight` (visible part).
pub(crate) const SCROLLBAR_THUMB_REST: Pixels = px(2.);
/// Visible thumb width once `ScrollBar` is expanded (12 px rect minus 6 px stroke).
pub(crate) const SCROLLBAR_THUMB_EXPANDED: Pixels = px(6.);
/// WinUI `ScrollBarVerticalThumbMinHeight` / `HorizontalThumbMinWidth`.
pub(crate) const SCROLLBAR_THUMB_MIN: Pixels = px(30.);
/// WinUI `ScrollBarCornerRadius`.
pub(crate) const SCROLLBAR_RADIUS: Pixels = px(3.);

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
        assert_eq!(CONTENT_DIALOG_BUTTON_MAX_WIDTH, px(202.));
        assert_eq!(SETTINGS_CARD_MIN_HEIGHT, px(68.));
        assert_eq!(SCROLLBAR_LANE, px(12.));
        assert_eq!(SCROLLBAR_MARGIN, px(1.));
        assert_eq!(SCROLLBAR_THUMB_REST, px(2.));
        assert_eq!(SCROLLBAR_THUMB_EXPANDED, px(6.));
        assert_eq!(SCROLLBAR_THUMB_MIN, px(30.));
        assert_eq!(SCROLLBAR_RADIUS, px(3.));
        assert_eq!(PAGE_HEADER_MAX_WIDTH, px(820.));
        assert_eq!(EMPTY_STATE_ICON_SIZE, px(64.));
        assert_eq!(EMPTY_STATE_GLYPH_SIZE, px(24.));
        assert_eq!(EMPTY_STATE_MAX_WIDTH, px(320.));
    }
}
