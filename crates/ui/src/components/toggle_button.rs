//! A button that toggles between checked and unchecked, composed from ToggleButton.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, Window, prelude::*, px,
};

use crate::motion;
use crate::primitives::ToggleButton as ToggleButtonBase;
use crate::theme::{self, Theme};

/// What a toggle button runs when its state changes.
pub type ToggleButtonHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

struct ToggleState {
    checked: bool,
    from: f32,
    to: f32,
    at: Instant,
}

/// A toggle button: a regular button whose checked state stays on.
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
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, checked: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked,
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
        let state =
            window.use_keyed_state((id.clone(), "toggle-button-anim"), cx, |_, _| ToggleState {
                checked,
                from: if checked { 1. } else { 0. },
                to: if checked { 1. } else { 0. },
                at: Instant::now(),
            });
        let now = Instant::now();
        let reduce_motion = cx.reduce_motion();
        let (progress, animating) = state.update(cx, |state, _| {
            if state.checked != checked {
                state.from = toggle_button_progress(state.from, state.to, state.at, now);
                state.checked = checked;
                state.to = if checked { 1. } else { 0. };
                state.at = now;
            }
            if reduce_motion {
                state.from = state.to;
                return (state.to, false);
            }
            let value = toggle_button_progress(state.from, state.to, state.at, now);
            let animating =
                state.from != state.to && now.saturating_duration_since(state.at) < motion::FAST;
            (value, animating)
        });
        if animating {
            window.request_animation_frame();
        }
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
            .h(px(32.))
            .px(px(12.))
            .rounded(px(8.))
            .border_1()
            .text_size(px(13.))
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

fn toggle_button_progress(from: f32, to: f32, at: Instant, now: Instant) -> f32 {
    if from == to {
        return to;
    }
    let elapsed = now.saturating_duration_since(at).as_secs_f32();
    let t = (elapsed / motion::FAST.as_secs_f32()).clamp(0., 1.);
    from + (to - from) * motion::ease_out_soft(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_toggle_button_eases_between_states() {
        let at = Instant::now();
        assert_eq!(toggle_button_progress(0., 1., at, at), 0.);
        let halfway = toggle_button_progress(0., 1., at, at + motion::FAST / 2);
        assert!(halfway > 0.5 && halfway < 1.);
        assert!((toggle_button_progress(0., 1., at, at + motion::FAST) - 1.).abs() < 1e-6);
    }
}
