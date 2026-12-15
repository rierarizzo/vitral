//! A square button with only an icon, like WinUI's icon buttons.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, prelude::*, px,
};

use crate::components::FontIcon;
use crate::motion::{MotionConfig, PressState};
use crate::primitives::ButtonBase;
use crate::theme::{self, Theme};

const PRESSED_SCALE: f32 = 0.96;

/// What an icon button runs when pressed.
pub type IconHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A 32 px square icon button.
///
/// ```ignore
/// IconButton::new("save", "\u{E74E}", "Save")
///     .on_click(cx.listener(|this, _, _, cx| { ... }));
/// ```
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    glyph: SharedString,
    label: SharedString,
    disabled: bool,
    on_click: Option<IconHandler>,
    refine: StyleRefinement,
}

impl IconButton {
    /// Creates a 32 px icon button. `label` is the accessible name read by
    /// screen readers.
    pub fn new(
        id: impl Into<ElementId>,
        glyph: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            glyph: glyph.into(),
            label: label.into(),
            disabled: false,
            on_click: None,
            refine: StyleRefinement::default(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for IconButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            glyph,
            label,
            disabled,
            on_click,
            refine,
        } = self;
        let clickable = on_click.is_some() && !disabled;
        let config = MotionConfig::global(cx);
        let press_state =
            window.use_keyed_state((id.clone(), "icon-press"), cx, |_, _| PressState::new());
        let now = Instant::now();
        let reduce_motion = !config.active(cx);
        let (amount, animating) = press_state.update(cx, |state, _| {
            state.set_durations(config.fast, config.base);
            if reduce_motion {
                state.rest(now);
                return (0., false);
            }
            state.advance(now);
            (state.amount(now), state.animating(now))
        });
        if animating {
            window.request_animation_frame();
        }
        let scale = 1. - (1. - PRESSED_SCALE) * amount;
        let press_events = press_state.clone();
        let press_keyboard = press_state;
        let hover = theme.wash;
        let pressed = theme.wash_strong;
        // Squeeze the glyph, not the button: the button keeps its 32 px so
        // the title beside it never moves and the focus handle stays put.
        let icon = FontIcon::new(glyph)
            .size(px(16. * scale))
            .into_any_element();

        let mut button = ButtonBase::new(id)
            .accessibility_label(label)
            .disabled(disabled)
            .focusable(clickable)
            .tab_stop(clickable)
            .size(px(32.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(8.))
            .text_color(if disabled {
                theme.text_disabled
            } else {
                theme.text_muted
            });
        button = button.child(icon);

        if clickable {
            button = button
                .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                .cursor_pointer()
                .hover(move |button| button.bg(hover).text_color(theme.text))
                .active(move |button| button.bg(pressed))
                .on_press_change(move |down, _window, cx| {
                    press_events.update(cx, |state, cx| {
                        let now = Instant::now();
                        if down {
                            state.start(now, false);
                        } else {
                            state.release(now);
                        }
                        cx.notify();
                    });
                })
                .on_click(move |event, window, cx| {
                    if matches!(event, ClickEvent::Keyboard(_)) {
                        press_keyboard.update(cx, |state, cx| {
                            state.start(Instant::now(), true);
                            cx.notify();
                        });
                    }
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                });
        }

        button.style().refine(&refine);
        button
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::motion;

    fn scale_for(amount: f32) -> f32 {
        1. - (1. - PRESSED_SCALE) * amount
    }

    #[test]
    fn icon_button_keeps_its_accessible_label() {
        let button = IconButton::new("save", "\u{E74E}", "Guardar");
        assert_eq!(button.label, SharedString::new_static("Guardar"));
    }

    #[test]
    fn a_press_holds_at_96_percent_and_releases_softly() {
        let start = Instant::now();
        let mut state = PressState::new();
        assert_eq!(scale_for(state.amount(start)), 1.);
        state.start(start, false);
        let halfway = scale_for(state.amount(start + motion::FAST / 2));
        assert!(halfway < 1. && halfway > PRESSED_SCALE);
        let held = start + motion::FAST * 2;
        assert!((scale_for(state.amount(held)) - PRESSED_SCALE).abs() < 1e-5);
        assert!(!state.animating(held));

        state.release(held);
        let returning = scale_for(state.amount(held + motion::BASE / 2));
        assert!(returning > PRESSED_SCALE && returning < 1.);
        let done = held + motion::BASE * 2;
        assert!((scale_for(state.amount(done)) - 1.).abs() < 1e-5);
        assert!(!state.animating(done));
    }

    #[test]
    fn a_keyboard_press_releases_itself() {
        let start = Instant::now();
        let mut state = PressState::new();
        state.start(start, true);
        let after_hold = start + motion::FAST;
        state.advance(after_hold);
        assert!((scale_for(state.amount(after_hold)) - PRESSED_SCALE).abs() < 1e-4);
        assert!((scale_for(state.amount(after_hold + motion::BASE)) - 1.).abs() < 1e-4);
    }
}
