//! A horizontal progress bar, determinate or indeterminate.

use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt as _, ElementId, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StyleRefinement, Styled, Window, div, prelude::*, px, relative,
};

use crate::motion;
use crate::theme::Theme;

const INDETERMINATE_DURATION: Duration = Duration::from_millis(1200);

struct ProgressState {
    transition: motion::Transition,
}

/// A horizontal progress bar; `value` runs from 0 to 1, or indeterminate.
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
            });
        let now = Instant::now();
        let (shown, animating) = state.update(cx, |state, _| {
            state
                .transition
                .update(target, m.fast, motion::ease_out, now, m.reduced)
        });
        motion::request_frame(window, animating);

        let mut bar = div()
            .id(id.clone())
            .relative()
            .role(Role::ProgressIndicator)
            .w_full()
            .h(px(4.))
            .rounded(px(999.))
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
                        .rounded(px(999.))
                        .bg(theme.accent),
                );
        } else if m.reduced {
            bar = bar.child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .h_full()
                    .w(relative(0.35))
                    .rounded(px(999.))
                    .bg(theme.accent),
            );
        } else {
            bar = bar.child(
                div()
                    .absolute()
                    .top_0()
                    .h_full()
                    .w(relative(0.35))
                    .rounded(px(999.))
                    .bg(theme.accent)
                    .with_animation(
                        (id, SharedString::from("progress-indeterminate")),
                        Animation::new(INDETERMINATE_DURATION)
                            .repeat()
                            .with_max_fps(60.),
                        |el, t| el.left(relative(-0.35 + 1.35 * t)),
                    ),
            );
        }

        bar.style().refine(&refine);
        bar
    }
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
}
