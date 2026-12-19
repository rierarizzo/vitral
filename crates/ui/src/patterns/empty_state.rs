//! The empty-state placeholder: icon disc, title, message and optional action.

use gpui::{
    AnyElement, App, FontWeight, IntoElement, RenderOnce, SharedString, TextAlign, Window, div,
    prelude::*,
};

use crate::components::FontIcon;
use crate::metrics;
use crate::radius;
use crate::spacing::{self, Space};
use crate::theme::{Theme, TypeScale as _, accent_soft};

/// A centered empty state for a screen, panel or list with no content.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _empty = EmptyState::new("No archived items")
///     .glyph("\u{E7B8}")
///     .message("Items you archive will appear here.")
///     .action(Button::new("restore", "View recent"));
/// ```
#[derive(IntoElement)]
pub struct EmptyState {
    title: SharedString,
    glyph: Option<SharedString>,
    message: Option<SharedString>,
    action: Option<AnyElement>,
}

impl EmptyState {
    /// Creates an empty state with its title.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            glyph: None,
            message: None,
            action: None,
        }
    }

    /// A Segoe Fluent Icons glyph shown inside the accent-tinted disc.
    pub fn glyph(mut self, glyph: impl Into<SharedString>) -> Self {
        self.glyph = Some(glyph.into());
        self
    }

    /// A muted explanation under the title.
    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }

    /// A trailing action, usually an accent button.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let disc = self.glyph.map(|glyph| {
            div()
                .size(metrics::EMPTY_STATE_ICON_SIZE)
                .rounded(radius::PILL)
                .bg(accent_soft(&theme))
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme.accent)
                .child(FontIcon::new(glyph).size(metrics::EMPTY_STATE_GLYPH_SIZE))
        });

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(gpui::Pixels::from(Space::M))
            .max_w(metrics::EMPTY_STATE_MAX_WIDTH)
            .children(disc)
            .child(
                div()
                    .text_body()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text)
                    .child(self.title),
            )
            .children(self.message.map(|message| {
                div()
                    .text_body()
                    .text_align(TextAlign::Center)
                    .text_color(theme.text_muted)
                    .whitespace_normal()
                    .child(message)
            }))
            .children(
                self.action
                    .map(|action| div().pt(spacing::XS).child(action)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_state_stores_its_builders() {
        let state = EmptyState::new("No photos");
        assert_eq!(state.title.as_ref(), "No photos");
        assert!(state.glyph.is_none());
        assert!(state.message.is_none());
        assert!(state.action.is_none());

        let state = state.glyph("\u{E91B}").message("Add some.");
        assert_eq!(state.glyph.as_deref(), Some("\u{E91B}"));
        assert_eq!(state.message.as_deref(), Some("Add some."));
    }
}
