//! A check box with a label, composed from the ToggleButton primitive.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Rgba, Role, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::motion;
use crate::primitives::ToggleButton;
use crate::theme::{self, Theme};

/// What a check box runs when its state changes.
pub type CheckBoxHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

struct CheckState {
    checked: bool,
    from: f32,
    to: f32,
    at: Instant,
}

/// A check box.
#[derive(IntoElement)]
pub struct CheckBox {
    id: ElementId,
    label: SharedString,
    checked: bool,
    disabled: bool,
    on_change: Option<CheckBoxHandler>,
    refine: StyleRefinement,
}

impl CheckBox {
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

impl Styled for CheckBox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for CheckBox {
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
        let state = window.use_keyed_state((id.clone(), "check-anim"), cx, |_, _| CheckState {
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
                state.from = check_progress(state.from, state.to, state.at, now, config.fast);
                state.checked = checked;
                state.to = if checked { 1. } else { 0. };
                state.at = now;
            }
            if reduce_motion {
                state.from = state.to;
                return (state.to, false);
            }
            let value = check_progress(state.from, state.to, state.at, now, config.fast);
            let animating =
                state.from != state.to && now.saturating_duration_since(state.at) < config.fast;
            (value, animating)
        });
        if animating {
            window.request_animation_frame();
        }
        let at = progress.clamp(0., 1.);

        let mark = div()
            .flex_none()
            .size(px(18.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.))
            .border_1()
            .bg(fill_at(at, disabled, &theme))
            .border_color(border_at(at, disabled, &theme))
            .child(check_mark(at, disabled, &theme));

        let mut row = ToggleButton::new(id, checked)
            .role(Role::CheckBox)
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
            if let Some(handler) = &on_change {
                handler(next, window, cx);
            }
        });

        row.style().refine(&refine);
        row
    }
}

/// The check box progress between `from` and `to` at `now`.
fn check_progress(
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
    from + (to - from) * t
}

/// The check box fill at progress `at` (0 unchecked, 1 checked).
fn fill_at(at: f32, disabled: bool, theme: &Theme) -> Rgba {
    let color = if disabled {
        theme.fill_disabled
    } else {
        theme.accent
    };
    Rgba {
        a: color.a * at.clamp(0., 1.),
        ..color
    }
}

/// The check box border at progress `at`.
fn border_at(at: f32, disabled: bool, theme: &Theme) -> Rgba {
    let off = if disabled {
        theme.line
    } else {
        theme.line_strong
    };
    let on = if disabled { theme.line } else { theme.accent };
    theme::blend(off, on, at)
}

/// The check mark at progress `at`.
fn check_mark(at: f32, disabled: bool, theme: &Theme) -> impl IntoElement {
    div()
        .text_size(px(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(if disabled {
            theme.text_disabled
        } else {
            theme.on_accent
        })
        .opacity(at.clamp(0., 1.))
        .child("✓")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fill_and_border_follow_the_check() {
        let theme = Theme::dark();
        assert_eq!(fill_at(0., false, &theme).a, 0.);
        assert_eq!(fill_at(1., false, &theme).a, theme.accent.a);
        assert_eq!(border_at(0., false, &theme), theme.line_strong);
        assert_eq!(border_at(1., false, &theme), theme.accent);
    }

    #[test]
    fn the_mark_eases_between_states() {
        let at = Instant::now();
        assert_eq!(check_progress(0., 1., at, at, motion::FAST), 0.);
        assert!(
            (check_progress(0., 1., at, at + motion::FAST / 2, motion::FAST) - 0.5).abs() < 1e-6
        );
        assert!((check_progress(0., 1., at, at + motion::FAST, motion::FAST) - 1.).abs() < 1e-6);
    }
}
