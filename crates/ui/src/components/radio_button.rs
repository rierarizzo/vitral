//! A radio button with a label, composed from the ToggleButton primitive.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString, StyleRefinement,
    Styled, Window, div, prelude::*, px,
};

use crate::metrics;
use crate::motion;
use crate::primitives::ToggleButton;
use crate::radius;
use crate::spacing;
use crate::theme::{self, Theme, TypeScale};

/// What a radio button runs when it becomes selected.
pub type RadioButtonHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

struct RadioState {
    transition: motion::Transition,
}

/// A radio button. The app keeps the group's checked state and updates it from `on_change`.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _radio = RadioButton::new("compact", "Compact")
///     .checked(true)
///     .on_change(|_checked, _, _| {});
/// ```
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
        let m = motion::Motion::from_app(cx);
        let state = window.use_keyed_state((id.clone(), "radio-anim"), cx, |_, _| RadioState {
            transition: motion::Transition::new(if checked { 1. } else { 0. }),
        });
        let now = Instant::now();
        let (progress, animating) = state.update(cx, |state, _| {
            state.transition.update(
                if checked { 1. } else { 0. },
                m.fast,
                motion::ease_in_out,
                now,
                m.reduced,
            )
        });
        motion::request_frame(window, animating);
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
            .rounded(radius::PILL)
            .border_1()
            .border_color(theme::blend(off, on, at))
            .when(at > 0.001, |circle| {
                circle.child(
                    div()
                        .size(px(dot_size))
                        .rounded(radius::PILL)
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
            .gap(spacing::S)
            .h(metrics::CONTROL_HEIGHT)
            .text_body()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dot_eases_in() {
        let at = Instant::now();
        let mut transition = motion::Transition::new(0.);
        assert_eq!(
            transition.update(1., motion::FAST, motion::ease_in_out, at, false),
            (0., true)
        );
        let halfway = transition.value_at(at + motion::FAST / 2, motion::FAST, motion::ease_in_out);
        assert!(halfway > 0.1 && halfway < 1.);
        let done = transition.update(
            1.,
            motion::FAST,
            motion::ease_in_out,
            at + motion::FAST,
            false,
        );
        assert_eq!(done, (1., false));
    }
}
