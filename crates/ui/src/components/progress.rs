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
    from: f32,
    to: f32,
    at: Instant,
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
        let state =
            window.use_keyed_state((id.clone(), "progress-value"), cx, |_, _| ProgressState {
                from: target,
                to: target,
                at: Instant::now(),
            });
        let config = motion::MotionConfig::global(cx);
        let now = Instant::now();
        let reduce_motion = !config.active(cx);
        let (shown, animating) = state.update(cx, |state, _| {
            if reduce_motion {
                state.from = target;
                state.to = target;
                state.at = now;
                return (target, false);
            }
            if state.to != target {
                state.from = progress_value(state.from, state.to, state.at, now, config.fast);
                state.to = target;
                state.at = now;
            }
            let shown = progress_value(state.from, state.to, state.at, now, config.fast);
            let animating =
                state.from != state.to && now.saturating_duration_since(state.at) < config.fast;
            (shown, animating)
        });
        if animating {
            window.request_animation_frame();
        }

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
        } else if reduce_motion {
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
                        Animation::new(INDETERMINATE_DURATION).repeat(),
                        |el, t| el.left(relative(-0.35 + 1.35 * t)),
                    ),
            );
        }

        bar.style().refine(&refine);
        bar
    }
}

/// The eased progress value between `from` and `to` at `now`.
fn progress_value(
    from: f32,
    to: f32,
    at: Instant,
    now: Instant,
    duration: std::time::Duration,
) -> f32 {
    if from == to {
        return to;
    }
    let elapsed = now.saturating_duration_since(at).as_secs_f32();
    let total = duration.as_secs_f32();
    if total <= 0. {
        return to;
    }
    let t = (elapsed / total).clamp(0., 1.);
    from + (to - from) * motion::ease_out(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_value_eases_to_its_target() {
        let at = Instant::now();
        assert_eq!(progress_value(0.2, 0.8, at, at, motion::FAST), 0.2);
        let half = progress_value(0.2, 0.8, at, at + motion::FAST / 2, motion::FAST);
        assert!(half > 0.2 && half < 0.8);
        assert!((progress_value(0.2, 0.8, at, at + motion::FAST, motion::FAST) - 0.8).abs() < 1e-6);
    }
}
