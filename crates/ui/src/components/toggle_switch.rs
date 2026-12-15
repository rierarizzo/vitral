//! An on/off switch, composed from the ToggleButton primitive.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, Rgba, Role, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::motion;
use crate::primitives::ToggleButton;
use crate::theme::{self, Theme};

/// How far the thumb moves between off and on: track width less border, padding and thumb.
const TRAVEL: f32 = 18.;

struct ToggleState {
    on: bool,
    from: f32,
    to: f32,
    at: Instant,
}

/// What a switch runs when its state changes.
pub type ToggleSwitchHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// A switch with an optional label.
///
/// ```ignore
/// ToggleSwitch::new("animations")
///     .on(true)
///     .label("Animations")
///     .on_change(cx.listener(|this, on, _, cx| { ... }));
/// ```
#[derive(IntoElement)]
pub struct ToggleSwitch {
    id: ElementId,
    on: bool,
    label: Option<SharedString>,
    disabled: bool,
    on_change: Option<ToggleSwitchHandler>,
    refine: StyleRefinement,
}

impl ToggleSwitch {
    /// Creates a switch that starts off. Set its initial state with [`on`](Self::on).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            on: false,
            label: None,
            disabled: false,
            on_change: None,
            refine: StyleRefinement::default(),
        }
    }

    /// Sets the initial on/off state.
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for ToggleSwitch {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for ToggleSwitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            on,
            label,
            disabled,
            on_change,
            refine,
        } = self;
        let state = window.use_keyed_state((id.clone(), "switch-anim"), cx, |_, _| ToggleState {
            on,
            from: if on { 1. } else { 0. },
            to: if on { 1. } else { 0. },
            at: Instant::now(),
        });
        let config = motion::MotionConfig::global(cx);
        let now = Instant::now();
        let reduce_motion = !config.active(cx);
        let (progress, animating) = state.update(cx, |state, _| {
            if state.on != on {
                state.from = toggle_progress(state.from, state.to, state.at, now, config.base);
                state.on = on;
                state.to = if on { 1. } else { 0. };
                state.at = now;
            }
            if reduce_motion {
                state.from = state.to;
                return (state.to, false);
            }
            let value = toggle_progress(state.from, state.to, state.at, now, config.base);
            let animating =
                state.from != state.to && now.saturating_duration_since(state.at) < config.base;
            (value, animating)
        });
        if animating {
            window.request_animation_frame();
        }
        let amount = progress.clamp(0., 1.);

        let track = div()
            .flex_none()
            .w(px(40.))
            .h(px(20.))
            .flex()
            .items_center()
            .px(px(3.))
            .rounded(px(999.))
            .border_1()
            .bg(theme::blend(
                track_color(false, disabled, &theme),
                track_color(true, disabled, &theme),
                amount,
            ))
            .border_color(theme::blend(
                track_border(false, disabled, &theme),
                track_border(true, disabled, &theme),
                amount,
            ))
            .child(
                div()
                    .flex_none()
                    .size(px(14.))
                    .rounded(px(999.))
                    .ml(px(TRAVEL * amount))
                    .bg(theme::blend(
                        thumb_color(false, disabled, &theme),
                        thumb_color(true, disabled, &theme),
                        amount,
                    )),
            );

        let mut row = ToggleButton::new(id, on)
            .role(Role::Switch)
            .disabled(disabled)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .text_size(px(14.))
            .text_color(if disabled {
                theme.text_disabled
            } else {
                theme.text
            });
        if let Some(label) = label.clone() {
            row = row.accessibility_label(label);
        }
        row = row.children(label).child(track);

        if !disabled {
            row = row
                .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                .cursor_pointer();
        }
        row = row.on_change(move |next, window, cx| {
            if let Some(handler) = &on_change {
                handler(next, window, cx);
            }
        });

        row.style().refine(&refine);
        row
    }
}

/// The switch progress between `from` and `to` at `now`, eased out.
fn toggle_progress(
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
    from + (to - from) * motion::ease_out_soft(t)
}

/// The track's fill for a state.
fn track_color(on: bool, disabled: bool, theme: &Theme) -> Rgba {
    match (on, disabled) {
        (true, false) => theme.accent,
        (false, false) => theme.wash_strong,
        (true, true) => theme.fill_disabled,
        (false, true) => theme.wash,
    }
}

/// The track's edge for a state.
fn track_border(on: bool, disabled: bool, theme: &Theme) -> Rgba {
    match (on, disabled) {
        (true, false) => theme.accent,
        (false, false) => theme.line_strong,
        _ => theme.line,
    }
}

/// The thumb's fill for a state.
fn thumb_color(on: bool, disabled: bool, theme: &Theme) -> Rgba {
    match (on, disabled) {
        (true, false) => theme.on_accent,
        (false, false) => theme.text_muted,
        (_, true) => theme.text_disabled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_switch_is_off_and_on_sets_the_state() {
        assert!(!ToggleSwitch::new("switch").on);
        assert!(ToggleSwitch::new("switch").on(true).on);
    }

    #[test]
    fn the_switch_eases_between_states() {
        let at = Instant::now();
        assert_eq!(toggle_progress(0., 1., at, at, motion::BASE), 0.);
        let half = toggle_progress(0., 1., at, at + motion::BASE / 2, motion::BASE);
        assert!(half > 0.5 && half < 1.);
        assert!((toggle_progress(0., 1., at, at + motion::BASE, motion::BASE) - 1.).abs() < 1e-6);
    }
}
