//! A small text tooltip surface for GPUI's tooltip hook.

use gpui::{
    Context, Div, IntoElement, ParentElement, Render, SharedString, Window, div, prelude::*,
};

use crate::metrics;
use crate::radius;
use crate::spacing;
use crate::theme::{self, Elevation, Theme, TypeScale};

/// The shared tooltip surface, used by [`Tooltip`] and button tooltips.
pub(crate) fn tooltip_bubble(text: SharedString, theme: &Theme) -> Div {
    div()
        .px(metrics::TOOLTIP_PADDING_X)
        .pt(spacing::S_NUDGE)
        .pb(spacing::S)
        .rounded(radius::CONTROL)
        .bg(theme.overlay)
        .border_1()
        .border_color(theme.line_strong)
        .shadow(theme::elevation_shadow(theme, Elevation::Tooltip))
        .text_caption()
        .text_color(theme.text)
        .child(text)
}

/// A text tooltip bubble. Vitral buttons accept text directly with `.tooltip()`;
/// use this view when an element needs a custom GPUI tooltip builder.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _tooltip = Tooltip::new("Save changes");
/// ```
pub struct Tooltip {
    text: SharedString,
}

impl Tooltip {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self { text: text.into() }
    }
}

impl Render for Tooltip {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *Theme::global(cx);
        tooltip_bubble(self.text.clone(), &theme)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_keeps_its_text() {
        assert_eq!(
            Tooltip::new("Pause").text,
            SharedString::new_static("Pause")
        );
    }
}
