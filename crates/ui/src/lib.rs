//! Vitral: a small, Windows-first design system for GPUI.
//!
//! The theme lives in [`theme`]; the widgets in [`components`]. An app calls
//! [`init`] once, then imports [`prelude`].

pub use gpui;

pub mod components;
pub mod motion;
pub mod scroll;
pub mod theme;

/// Installs Vitral's global theme and wires Tab / Shift-Tab to focus traversal.
/// Call once, before opening a window.
pub fn init(cx: &mut gpui::App) {
    theme::init(cx);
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
    pub use crate::components::{
        Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, Checkbox, DropDownButton,
        FontIcon, IconButton, MenuFlyoutItem, NavigationView, NavigationViewItem, ProgressBar,
        Segmented, Slider, Switch, TextField, TitleBar,
    };
    pub use crate::scroll::{ScrollConfig, SmoothScroll};
    pub use crate::theme::{DisplayFont, Theme, ThemeMode, UiFont};
    pub use gpui::prelude::*;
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
