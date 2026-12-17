//! A small text tooltip surface for GPUI's tooltip hook.

use gpui::{Context, IntoElement, ParentElement, Render, SharedString, Window, div, prelude::*};

use crate::metrics;
use crate::radius;
use crate::spacing;
use crate::theme::{self, Theme, TypeScale};

/// A text tooltip bubble. Vitral buttons accept text directly with `.tooltip()`;
/// use this view when an element needs a custom GPUI tooltip builder.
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
        div()
            .px(metrics::TOOLTIP_PADDING_X)
            .pt(spacing::S_NUDGE)
            .pb(spacing::S)
            .rounded(radius::CONTROL)
            .bg(theme.overlay)
            .border_1()
            .border_color(theme.line_strong)
            .shadow(vec![theme::overlay_shadow(&theme)])
            .text_caption()
            .text_color(theme.text)
            .child(self.text.clone())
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
