//! An indeterminate progress ring.

use std::time::Duration;

use gpui::{
    App, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, Role, StyleRefinement, Styled,
    TimedTransformation, Transformation, Window, div, prelude::*, px, radians, svg,
};

use crate::theme::Theme;

const DOTS: usize = 12;
const PERIOD: Duration = Duration::from_millis(1000);

/// A circular loading spinner made of fading dots.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _spinner = ProgressRing::new("loading");
/// ```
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
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            diameter,
            refine,
        } = self;
        let mut ring = div()
            .id(id)
            .role(Role::ProgressIndicator)
            .aria_label("Loading")
            .w(diameter)
            .h(diameter)
            .flex_none();
        ring.style().refine(&refine);
        let markup = ring_svg(diameter);
        ring.child(
            svg()
                .size_full()
                .data(markup.as_bytes())
                .text_color(theme.accent)
                .with_timed_transformation(
                    TimedTransformation::new(PERIOD)
                        .from(Transformation::default())
                        .to(Transformation::rotate(radians(-std::f32::consts::TAU))),
                ),
        )
    }
}

fn ring_svg(diameter: Pixels) -> String {
    const TAU: f32 = std::f32::consts::TAU;
    let size = diameter.as_f32();
    let dot_diameter = (size / 11.).clamp(2.5, 4.5);
    let orbit = (size - dot_diameter) / 2.;
    let center = size / 2.;
    let dot_radius = dot_diameter / 2.;
    let mut markup = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 {size} {size}">"#
    );
    for index in 0..DOTS {
        let angle = index as f32 / DOTS as f32 * TAU - std::f32::consts::FRAC_PI_2;
        let cx = center + orbit * angle.cos();
        let cy = center + orbit * angle.sin();
        let alpha = ring_alpha(index, DOTS, 0.);
        markup.push_str(&format!(
            r#"<circle cx="{cx}" cy="{cy}" r="{dot_radius}" fill="black" fill-opacity="{alpha}"/>"#
        ));
    }
    markup.push_str("</svg>");
    markup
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

    #[test]
    fn the_ring_sprite_has_every_dot() {
        let markup = ring_svg(px(32.));
        assert_eq!(markup.matches("<circle").count(), DOTS);
        let first = ring_alpha(0, DOTS, 0.);
        assert!(
            markup.contains(&format!("fill-opacity=\"{first}\"")),
            "{markup}"
        );
    }
}
