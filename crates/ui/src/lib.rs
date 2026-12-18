//! Vitral: a small, Windows-first design system for GPUI.
//!
//! Foundations live in [`theme`], [`motion`] and [`scroll`], reusable behavior
//! primitives in [`primitives`], and WinUI-style controls in [`components`].

pub use gpui;

pub mod backdrop;
pub mod components;
pub mod layout;
pub mod metrics;
pub mod motion;
pub mod patterns;
pub mod primitives;
pub mod radius;
mod roving;
pub mod scroll;
pub mod spacing;
pub mod theme;
pub mod window;

mod windows;

struct Initialized;

impl gpui::Global for Initialized {}

/// Installs Vitral's global theme and wires Tab / Shift-Tab to focus traversal.
/// Call once, before opening a window; later calls are no-ops.
pub fn init(cx: &mut gpui::App) {
    if cx.has_global::<Initialized>() {
        return;
    }
    cx.set_global(Initialized);
    theme::init(cx);
    motion::init(cx);
    scroll::init(cx);
    cx.observe_keystrokes(|event, window, cx| {
        if event.action.is_some() {
            return;
        }
        match tab_direction(&event.keystroke) {
            Some(true) => window.focus_prev(cx),
            Some(false) => window.focus_next(cx),
            None => {}
        }
    })
    .detach();
}

/// Shift-Tab is `Some(true)`, Tab is `Some(false)`, anything else is `None`.
fn tab_direction(keystroke: &gpui::Keystroke) -> Option<bool> {
    if keystroke.key != "tab"
        || keystroke.modifiers.control
        || keystroke.modifiers.alt
        || keystroke.modifiers.platform
    {
        return None;
    }
    Some(keystroke.modifiers.shift)
}

/// The names an app needs in every file that builds UI.
pub mod prelude {
    pub use crate::backdrop::{self, BackdropChoice};
    pub use crate::components::{
        AutoSuggestBox, Border, BrandMark, BreadcrumbBar, Button, ButtonSize, ButtonVariant, Card,
        CheckBox, ComboBox, ContentDialog, ContentDialogButton, ContextFlyout, CornerRadius,
        DropDownButton, Expander, Flyout, FlyoutPlacementMode, FontIcon, GridView, GridViewItem,
        HyperlinkButton, IconButton, IconToggleButton, IconToggleButtonAppearance, InfoBadge,
        InfoBadgeVariant, InfoBar, InfoBarSeverity, ItemsRepeater, ItemsStretch, ListView,
        ListViewItem, ListViewSelectionMode, MenuFlyout, MenuFlyoutItem, MenuFlyoutSeparator,
        NavigationView, NavigationViewItem, PaneDisplayMode, PaneTogglePlacement, PersonPicture,
        PipsPager, ProgressBar, ProgressRing, RadioButton, ScrollViewer,
        SelectionIndicatorAnimation, SelectorBar, SelectorBarAppearance, SelectorBarItem,
        SettingsCard, Slider, SliderAppearance, SpinButton, Surface, TextBlock, TextBox, TextColor,
        TextVariant, TitleBar, ToggleButton, ToggleSwitch, Tooltip, UniformGridLayout,
    };
    pub use crate::layout::{self, SizeClass, StackPanel, size_class};
    pub use crate::metrics;
    pub use crate::motion::MotionConfig;
    pub use crate::patterns::{AppShell, EmptyState, Page, PageHeader, Section, SettingsGroup};
    pub use crate::primitives::{BoundsTracker, PopupMotion};
    pub use crate::radius;
    pub use crate::scroll::{ScrollConfig, SmoothScroll};
    pub use crate::spacing::{self, Space};
    pub use crate::theme::{
        DisplayFont, Theme, ThemeBuilder, ThemeMode, ThemePreference, ThemeSet, TypeScale, UiFont,
    };
    pub use crate::window::{self, WindowConfig, WindowState};
    pub use gpui::prelude::*;
    pub use gpui::{App, Entity, ScrollHandle, Subscription, Window};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_tab_moves_focus() {
        let tab = gpui::Keystroke::parse("tab").unwrap();
        let shift_tab = gpui::Keystroke::parse("shift-tab").unwrap();
        let control_tab = gpui::Keystroke::parse("ctrl-tab").unwrap();
        assert_eq!(tab_direction(&tab), Some(false));
        assert_eq!(tab_direction(&shift_tab), Some(true));
        assert_eq!(tab_direction(&control_tab), None);
    }
}
