//! A horizontal slider composed from the RangeBase primitive.

use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, RenderOnce, SharedString, StyleRefinement, Styled, Window,
    prelude::*,
};

use crate::primitives::RangeBase;
use crate::theme::{self, Theme};

/// What a slider runs with the new position, 0 (left) to 1 (right).
pub type SlideHandler = Rc<dyn Fn(f32, &mut Window, &mut App) + 'static>;

/// A slider at `value` (0 to 1). The caller sets the width.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    label: Option<SharedString>,
    on_change: Option<SlideHandler>,
    refine: StyleRefinement,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value,
            label: None,
            on_change: None,
            refine: StyleRefinement::default(),
        }
    }

    /// The accessible name announced for the slider.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_change(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Slider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for Slider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let mut el = RangeBase::new(self.id, self.value)
            .track_color(theme.wash_strong)
            .fill_color(theme.accent)
            .thumb_color(theme.overlay)
            .thumb_border_color(theme.line_strong)
            .dot_color(theme.accent)
            .focus_ring(theme::focus_ring(&theme));
        if let Some(label) = self.label {
            el = el.accessibility_label(label);
        }
        if let Some(handler) = self.on_change {
            el = el.on_change(move |value, window, cx| handler(value, window, cx));
        }
        el.style().refine(&self.refine);
        el
    }
}
