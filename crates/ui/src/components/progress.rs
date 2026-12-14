//! A determinate progress bar.

use gpui::{
    ElementId, IntoElement, ParentElement, RenderOnce, Role, StyleRefinement, Styled, Window, div,
    prelude::*, px, relative,
};

use crate::theme::Theme;

/// A horizontal progress bar; `value` runs from 0 to 1.
#[derive(IntoElement)]
pub struct ProgressBar {
    id: ElementId,
    value: f32,
    refine: StyleRefinement,
}

impl ProgressBar {
    /// A bar with the element id screen readers use to announce its value.
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value,
            refine: StyleRefinement::default(),
        }
    }
}

impl Styled for ProgressBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for ProgressBar {
    fn render(self, _window: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
        let theme = Theme::global(cx);
        let value = if self.value.is_finite() {
            self.value.clamp(0., 1.)
        } else {
            0.
        };

        let mut bar = div()
            .id(self.id)
            .role(Role::ProgressIndicator)
            .aria_numeric_value(value as f64)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(1.)
            .w_full()
            .h(px(4.))
            .rounded(px(999.))
            .bg(theme.wash_strong)
            .overflow_hidden()
            .child(
                div()
                    .h_full()
                    .w(relative(value))
                    .rounded(px(999.))
                    .bg(theme.accent),
            );

        bar.style().refine(&self.refine);
        bar
    }
}
