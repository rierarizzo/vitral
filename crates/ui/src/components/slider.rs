//! A horizontal slider composed from the RangeBase primitive.

use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, RenderOnce, Rgba, SharedString, StyleRefinement, Styled, Window,
    prelude::*,
};

use crate::primitives::RangeBase;
use crate::theme::{self, Theme};

/// What a slider runs with the new position, 0 (left) to 1 (right).
pub type SlideHandler = Rc<dyn Fn(f32, &mut Window, &mut App) + 'static>;

/// How a [`Slider`] draws its track and thumb.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SliderAppearance {
    /// WinUI slider with a visible 18 px thumb and ring.
    #[default]
    Standard,
    /// Slim 4 px pill track with the thumb hidden at rest, shown on hover,
    /// focus and drag. The full 32 px control height remains interactive.
    Media,
}

/// A slider at `value` (0 to 1). The caller sets the width.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _slider = Slider::new("volume", 0.5)
///     .appearance(SliderAppearance::Media)
///     .label("Volume")
///     .on_change(|_value, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    appearance: SliderAppearance,
    label: Option<SharedString>,
    on_change: Option<SlideHandler>,
    track_color: Option<Rgba>,
    fill_color: Option<Rgba>,
    thumb_color: Option<Rgba>,
    thumb_border_color: Option<Rgba>,
    dot_color: Option<Rgba>,
    step: Option<f32>,
    refine: StyleRefinement,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value,
            appearance: SliderAppearance::default(),
            label: None,
            on_change: None,
            track_color: None,
            fill_color: None,
            thumb_color: None,
            thumb_border_color: None,
            dot_color: None,
            step: None,
            refine: StyleRefinement::default(),
        }
    }

    /// Picks the standard WinUI look or the slim media bar.
    pub fn appearance(mut self, appearance: SliderAppearance) -> Self {
        self.appearance = appearance;
        self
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

    /// Overrides the unfilled track color.
    pub fn track_color(mut self, color: Rgba) -> Self {
        self.track_color = Some(color);
        self
    }

    /// Overrides the filled part of the track.
    pub fn fill_color(mut self, color: Rgba) -> Self {
        self.fill_color = Some(color);
        self
    }

    /// Overrides the thumb fill.
    pub fn thumb_color(mut self, color: Rgba) -> Self {
        self.thumb_color = Some(color);
        self
    }

    /// Overrides the thumb border.
    pub fn thumb_border_color(mut self, color: Rgba) -> Self {
        self.thumb_border_color = Some(color);
        self
    }

    /// Overrides the dot drawn in the middle of the thumb.
    pub fn dot_color(mut self, color: Rgba) -> Self {
        self.dot_color = Some(color);
        self
    }

    /// Sets the keyboard increment and pointer snapping interval (default 0.01).
    pub fn step(mut self, step: f32) -> Self {
        self.step = Some(step);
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
            .track_color(self.track_color.unwrap_or(theme.wash_strong))
            .fill_color(self.fill_color.unwrap_or(theme.accent))
            .thumb_color(self.thumb_color.unwrap_or(theme.segment_thumb))
            .thumb_border_color(self.thumb_border_color.unwrap_or(theme.line_strong))
            .dot_color(self.dot_color.unwrap_or(theme.accent))
            .focus_ring(theme::focus_ring(&theme))
            .media(self.appearance == SliderAppearance::Media);
        if let Some(label) = self.label {
            el = el.accessibility_label(label);
        }
        if let Some(step) = self.step {
            el = el.step(step);
        }
        if let Some(handler) = self.on_change {
            el = el.on_change(move |value, window, cx| handler(value, window, cx));
        }
        el.style().refine(&self.refine);
        el
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::rgb;

    #[test]
    fn slider_defaults_to_standard_and_accepts_media_appearance() {
        let slider = Slider::new("volume", 0.5);
        assert_eq!(slider.appearance, SliderAppearance::Standard);
        let media = Slider::new("volume", 0.5).appearance(SliderAppearance::Media);
        assert_eq!(media.appearance, SliderAppearance::Media);
    }

    #[test]
    fn slider_overrides_keep_their_values_and_default_to_the_theme() {
        let slider = Slider::new("volume", 0.5);
        assert!(slider.track_color.is_none());
        assert!(slider.step.is_none());

        let slider = Slider::new("volume", 0.5)
            .track_color(rgb(0x111111))
            .fill_color(rgb(0x222222))
            .thumb_color(rgb(0x333333))
            .thumb_border_color(rgb(0x444444))
            .dot_color(rgb(0x555555))
            .step(0.1);
        assert_eq!(slider.track_color, Some(rgb(0x111111)));
        assert_eq!(slider.fill_color, Some(rgb(0x222222)));
        assert_eq!(slider.thumb_color, Some(rgb(0x333333)));
        assert_eq!(slider.thumb_border_color, Some(rgb(0x444444)));
        assert_eq!(slider.dot_color, Some(rgb(0x555555)));
        assert_eq!(slider.step, Some(0.1));
    }
}
