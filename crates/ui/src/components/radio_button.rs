//! A radio button with a label, composed from the ToggleButton primitive.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString, StyleRefinement,
    Styled, Window, div, prelude::*, px,
};

use crate::motion;
use crate::primitives::ToggleButton;
use crate::theme::{self, Theme};

/// What a radio button runs when it becomes selected.
pub type RadioButtonHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

struct RadioState {
    checked: bool,
    from: f32,
    to: f32,
    at: Instant,
}

/// A radio button. The app keeps the group's checked state and updates it from `on_change`.
#[derive(IntoElement)]
pub struct RadioButton {
    id: ElementId,
    label: SharedString,
    checked: bool,
    disabled: bool,
    on_change: Option<RadioButtonHandler>,
    refine: StyleRefinement,
}

impl RadioButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked: false,
            disabled: false,
            on_change: None,
            refine: StyleRefinement::default(),
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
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

impl Styled for RadioButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for RadioButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            label,
            checked,
            disabled,
            on_change,
            refine,
        } = self;
        let state = window.use_keyed_state((id.clone(), "radio-anim"), cx, |_, _| RadioState {
            checked,
            from: if checked { 1. } else { 0. },
            to: if checked { 1. } else { 0. },
            at: Instant::now(),
        });
        let config = motion::MotionConfig::global(cx);
        let now = Instant::now();
        let reduce_motion = !config.active(cx);
        let (progress, animating) = state.update(cx, |state, _| {
            if state.checked != checked {
                state.from = radio_progress(state.from, state.to, state.at, now, config.fast);
                state.checked = checked;
                state.to = if checked { 1. } else { 0. };
                state.at = now;
            }
            if reduce_motion {
                state.from = state.to;
                return (state.to, false);
            }
            let value = radio_progress(state.from, state.to, state.at, now, config.fast);
            let animating =
                state.from != state.to && now.saturating_duration_since(state.at) < config.fast;
            (value, animating)
        });
        if animating {
            window.request_animation_frame();
        }
        let at = progress.clamp(0., 1.);
        let off = if disabled {
            theme.line
        } else {
            theme.line_strong
        };
        let on = if disabled { theme.line } else { theme.accent };
        let dot_color = if disabled {
            theme.text_disabled
        } else {
            theme.accent
        };
        let dot_size = 5. + 5. * at;
        let mark = div()
            .flex_none()
            .size(px(18.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(999.))
            .border_1()
            .border_color(theme::blend(off, on, at))
            .when(at > 0.001, |circle| {
                circle.child(
                    div()
                        .size(px(dot_size))
                        .rounded(px(999.))
                        .bg(dot_color)
                        .opacity(at),
                )
            });

        let mut row = ToggleButton::new(id, checked)
            .role(Role::RadioButton)
            .accessibility_label(label.clone())
            .disabled(disabled)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .h(px(28.))
            .text_size(px(14.))
            .text_color(if disabled {
                theme.text_disabled
            } else {
                theme.text
            })
            .child(mark)
            .child(label);
        if !disabled {
            row = row
                .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                .cursor_pointer();
        }
        row = row.on_change(move |next, window, cx| {
            if next && let Some(handler) = &on_change {
                handler(true, window, cx);
            }
        });
        row.style().refine(&refine);
        row
    }
}

fn radio_progress(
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dot_eases_in() {
        let at = Instant::now();
        assert_eq!(radio_progress(0., 1., at, at, motion::FAST), 0.);
        let halfway = radio_progress(0., 1., at, at + motion::FAST / 2, motion::FAST);
        assert!(halfway > 0.5 && halfway < 1.);
        assert!((radio_progress(0., 1., at, at + motion::FAST, motion::FAST) - 1.).abs() < 1e-6);
    }
}
