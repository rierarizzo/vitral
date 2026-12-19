//! A horizontal progress bar, determinate or indeterminate.

use std::time::{Duration, Instant};

use gpui::{
    ElementId, IntoElement, ParentElement, Pixels, RenderOnce, Role, Size, StyleRefinement, Styled,
    TimedTransformation, Transformation, Window, canvas, div, point, prelude::*, px, relative, svg,
};

use crate::motion;
use crate::radius;
use crate::theme::Theme;

const INDETERMINATE_DURATION: Duration = Duration::from_millis(1200);
const INDETERMINATE_SHARE: f32 = 0.35;

struct ProgressState {
    transition: motion::Transition,
    /// Track size measured on the last paint; `None` until the first measurement.
    track: Option<Size<Pixels>>,
}

/// A horizontal progress bar; `value` runs from 0 to 1, or indeterminate.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _bar = ProgressBar::new("upload", 0.4);
/// let _busy = ProgressBar::indeterminate("loading");
/// ```
#[derive(IntoElement)]
pub struct ProgressBar {
    id: ElementId,
    value: Option<f32>,
    refine: StyleRefinement,
}

impl ProgressBar {
    /// A determinate bar with the element id screen readers use to announce its value.
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value: Some(value),
            refine: StyleRefinement::default(),
        }
    }

    /// An indeterminate bar whose accent segment sweeps across the track.
    pub fn indeterminate(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: None,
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
    fn render(self, window: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self { id, value, refine } = self;
        let value = value.map(|value| {
            if value.is_finite() {
                value.clamp(0., 1.)
            } else {
                0.
            }
        });
        let target = value.unwrap_or(0.);
        let m = motion::Motion::from_app(cx);
        let state =
            window.use_keyed_state((id.clone(), "progress-value"), cx, |_, _| ProgressState {
                transition: motion::Transition::new(target),
                track: None,
            });
        let now = Instant::now();
        let (shown, animating, track) = state.update(cx, |state, _| {
            let (shown, animating) =
                state
                    .transition
                    .update(target, m.fast, motion::ease_out, now, m.reduced);
            (shown, animating, state.track)
        });
        motion::request_frame(window, animating);

        let mut bar = div()
            .id(id.clone())
            .relative()
            .role(Role::ProgressIndicator)
            .w_full()
            .h(px(4.))
            .rounded(radius::PILL)
            .bg(theme.wash_strong)
            .overflow_hidden();
        if value.is_some() {
            bar = bar
                .aria_numeric_value(target as f64)
                .aria_min_numeric_value(0.)
                .aria_max_numeric_value(1.)
                .child(
                    div()
                        .h_full()
                        .w(relative(shown))
                        .rounded(radius::PILL)
                        .bg(theme.accent),
                );
        } else if m.reduced {
            bar = bar.child(static_segment(theme.accent));
        } else {
            let measure_state = state.clone();
            let measure = canvas(
                move |bounds, window, cx| {
                    let measured = bounds.size;
                    let changed = measure_state.update(cx, |state, _| {
                        let changed = state.track != Some(measured);
                        if changed {
                            state.track = Some(measured);
                        }
                        changed
                    });
                    // Re-render once so the SVG can be generated at the measured
                    // aspect ratio; afterwards the retained scene animates alone.
                    motion::request_frame(window, changed);
                },
                |_, _, _, _| {},
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full();

            bar = match track.filter(|size| size.width > px(0.) && size.height > px(0.)) {
                Some(track) => {
                    let markup = indeterminate_svg(track);
                    bar.child(
                        svg()
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .data(markup.as_bytes())
                            .text_color(theme.accent)
                            .with_timed_transformation(indeterminate_sweep(track)),
                    )
                }
                None => bar.child(static_segment(theme.accent)),
            }
            .child(measure);
        }

        bar.style().refine(&refine);
        bar
    }
}

fn static_segment(color: gpui::Rgba) -> impl IntoElement {
    div()
        .absolute()
        .left_0()
        .top_0()
        .h_full()
        .w(relative(INDETERMINATE_SHARE))
        .rounded(radius::PILL)
        .bg(color)
}

/// GPUI rasterizes an SVG keeping its intrinsic aspect ratio, so the sprite is
/// generated at the measured track size instead of a fixed viewBox.
fn indeterminate_svg(track: Size<Pixels>) -> String {
    let width = track.width.as_f32();
    let height = track.height.as_f32();
    let segment = width * INDETERMINATE_SHARE;
    let radius = height / 2.;
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><rect x="0" y="0" width="{segment}" height="{height}" rx="{radius}" fill="black"/></svg>"#
    )
}

fn indeterminate_sweep(track: Size<Pixels>) -> TimedTransformation {
    let (from, to) = indeterminate_endpoints(track.width);
    TimedTransformation::new(INDETERMINATE_DURATION)
        .from(Transformation::translate(point(from, px(0.))))
        .to(Transformation::translate(point(to, px(0.))))
}

fn indeterminate_endpoints(width: Pixels) -> (Pixels, Pixels) {
    (px(-INDETERMINATE_SHARE * width.as_f32()), width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_value_eases_to_its_target() {
        let at = Instant::now();
        let mut transition = motion::Transition::new(0.2);
        assert_eq!(
            transition.update(0.8, motion::FAST, motion::ease_out, at, false),
            (0.2, true)
        );
        let half = transition.value_at(at + motion::FAST / 2, motion::FAST, motion::ease_out);
        assert!(half > 0.2 && half < 0.8);
        let done = transition.update(
            0.8,
            motion::FAST,
            motion::ease_out,
            at + motion::FAST,
            false,
        );
        assert_eq!(done, (0.8, false));
    }

    #[test]
    fn the_indeterminate_svg_matches_the_track_and_sweeps_off_both_ends() {
        let track = gpui::size(px(320.), px(4.));
        let markup = indeterminate_svg(track);
        assert!(
            markup.contains(r#"width="320" height="4" viewBox="0 0 320 4""#),
            "{markup}"
        );
        assert!(markup.contains(r#"width="112""#), "{markup}");
        assert_eq!(indeterminate_endpoints(track.width), (px(-112.), px(320.)));
    }
}
