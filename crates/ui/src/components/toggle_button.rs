//! A button that toggles between checked and unchecked, composed from ToggleButton.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, Window, prelude::*,
};

use crate::metrics;
use crate::motion;
use crate::primitives::ToggleButton as ToggleButtonBase;
use crate::radius;
use crate::theme::{self, Theme, TypeScale};

/// What a toggle button runs when its state changes.
pub type ToggleButtonHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

struct ToggleState {
    transition: motion::Transition,
}

/// A toggle button: a regular button whose checked state stays on.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _button = ToggleButton::new("bold", "Bold")
///     .checked(true)
///     .on_change(|_checked, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct ToggleButton {
    id: ElementId,
    label: SharedString,
    checked: bool,
    disabled: bool,
    on_change: Option<ToggleButtonHandler>,
    refine: StyleRefinement,
}

impl ToggleButton {
    /// Creates an unchecked toggle button. Set its initial state with
    /// [`checked`](Self::checked).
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

    /// Sets the initial checked state.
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

impl Styled for ToggleButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for ToggleButton {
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
        let state =
            window.use_keyed_state((id.clone(), "toggle-button-anim"), cx, |_, _| ToggleState {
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
        let bg = theme::blend(theme.wash, theme.accent, at);
        let text = theme::blend(theme.text, theme.on_accent, at);
        let border = theme::blend(theme.line_strong, theme.accent, at);
        let disabled_bg = theme.fill_disabled;
        let (hover_bg, hover_text) = if checked {
            (theme.accent_hover, theme.on_accent)
        } else {
            (theme.wash_strong, theme.text)
        };

        let mut el = ToggleButtonBase::new(id, checked)
            .role(Role::Button)
            .accessibility_label(label.clone())
            .disabled(disabled)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(metrics::CONTROL_HEIGHT)
            .px(metrics::BUTTON_PADDING_X)
            .rounded(radius::CONTROL)
            .border_1()
            .text_body()
            .font_weight(FontWeight::MEDIUM)
            .when(!disabled, |el| {
                el.bg(bg).border_color(border).text_color(text)
            })
            .when(disabled, |el| {
                el.bg(disabled_bg)
                    .border_color(theme.line)
                    .text_color(theme.text_disabled)
            })
            .child(label);
        if !disabled {
            el = el
                .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                .cursor_pointer()
                .hover(move |style| style.bg(hover_bg).text_color(hover_text));
        }
        el = el.on_change(move |next, window, cx| {
            if let Some(handler) = &on_change {
                handler(next, window, cx);
            }
        });
        el.style().refine(&refine);
        el
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_toggle_button_is_unchecked_and_checked_sets_the_state() {
        assert!(!ToggleButton::new("toggle", "Bold").checked);
        assert!(ToggleButton::new("toggle", "Bold").checked(true).checked);
    }

    #[test]
    fn the_toggle_button_eases_between_states() {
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
