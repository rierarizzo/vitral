//! An indeterminate progress ring.

use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, Rgba, Role,
    StyleRefinement, Styled, Window, canvas, div, fill, point, prelude::*, px, size,
};

use crate::motion;
use crate::theme::Theme;

const DOTS: usize = 12;
const PERIOD: Duration = Duration::from_millis(1000);

struct RingState {
    start: Instant,
}

/// A circular loading spinner made of fading dots.
#[derive(IntoElement)]
pub struct ProgressRing {
    id: ElementId,
    diameter: Pixels,
    refine: StyleRefinement,
}

impl ProgressRing {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            diameter: px(32.),
            refine: StyleRefinement::default(),
        }
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.diameter = size;
        self
    }
}

impl Styled for ProgressRing {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for ProgressRing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            diameter,
            refine,
        } = self;
        let state = window.use_keyed_state((id.clone(), "progress-ring"), cx, |_, _| RingState {
            start: Instant::now(),
        });
        let reduce_motion = !motion::MotionConfig::global(cx).active(cx);
        let phase = if reduce_motion {
            0.
        } else {
            window.request_animation_frame();
            state.read(cx).start.elapsed().as_secs_f32() / PERIOD.as_secs_f32()
        };
        let accent = theme.accent;
        let mut ring = div()
            .id(id)
            .role(Role::ProgressIndicator)
            .aria_label("Loading")
            .w(diameter)
            .h(diameter)
            .flex_none()
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |_, bounds: Bounds<Pixels>, window, _cx| {
                        let dot = px((bounds.size.width.as_f32() / 11.).clamp(2.5, 4.5));
                        let radius = (bounds.size.width.min(bounds.size.height) - dot) / 2.;
                        let center = point(
                            bounds.origin.x + bounds.size.width / 2.,
                            bounds.origin.y + bounds.size.height / 2.,
                        );
                        for index in 0..DOTS {
                            let angle = index as f32 / DOTS as f32 * std::f32::consts::TAU
                                - std::f32::consts::FRAC_PI_2;
                            let dot_center = point(
                                center.x + px(radius.as_f32() * angle.cos()),
                                center.y + px(radius.as_f32() * angle.sin()),
                            );
                            let bounds = Bounds::new(
                                point(dot_center.x - dot / 2., dot_center.y - dot / 2.),
                                size(dot, dot),
                            );
                            let alpha = ring_alpha(index, DOTS, phase);
                            window.paint_quad(
                                fill(
                                    bounds,
                                    Rgba {
                                        a: accent.a * alpha,
                                        ..accent
                                    },
                                )
                                .corner_radii(dot / 2.),
                            );
                        }
                    },
                )
                .size_full(),
            );
        ring.style().refine(&refine);
        ring
    }
}

fn ring_alpha(index: usize, count: usize, phase: f32) -> f32 {
    let phase = (phase + index as f32 / count as f32).rem_euclid(1.);
    0.12 + 0.88 * phase.powi(2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ring_tail_spans_the_full_alpha_range() {
        for index in 0..DOTS {
            let alpha = ring_alpha(index, DOTS, 0.25);
            assert!((0.12..=1.).contains(&alpha));
        }
        assert!(ring_alpha(0, DOTS, 0.) < ring_alpha(DOTS - 1, DOTS, 0.));
    }
}
