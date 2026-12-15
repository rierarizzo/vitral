//! An inline text link button.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StyleRefinement, Styled, Window, prelude::*, px,
};

use crate::motion::{MotionConfig, PressState};
use crate::primitives::ButtonBase;
use crate::theme::{self, Theme};

/// What a hyperlink button runs when pressed.
pub type LinkHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A text link with button focus and keyboard behavior.
#[derive(IntoElement)]
pub struct HyperlinkButton {
    id: ElementId,
    label: SharedString,
    disabled: bool,
    on_click: Option<LinkHandler>,
    refine: StyleRefinement,
}

impl HyperlinkButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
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

impl Styled for HyperlinkButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for HyperlinkButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            label,
            disabled,
            on_click,
            refine,
        } = self;
        let config = MotionConfig::global(cx);
        let press_state =
            window.use_keyed_state((id.clone(), "link-press"), cx, |_, _| PressState::new());
        let now = Instant::now();
        let reduce_motion = !config.active(cx);
        let (press, animating) = press_state.update(cx, |state, _| {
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
        let press_events = press_state.clone();
        let press_keyboard = press_state;
        let mut el = ButtonBase::new(id)
            .role(Role::Link)
            .disabled(disabled)
            .accessibility_label(label.clone())
            .flex()
            .flex_none()
            .items_center()
            .h(px(24.))
            .px(px(4.))
            .rounded(px(6.))
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(if disabled {
                theme.text_disabled
            } else {
                theme.accent
            })
            .child(label);
        if !disabled {
            el = el
                .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                .cursor_pointer()
                .hover(move |style| style.bg(theme.wash).text_color(theme.accent_hover))
                .active(move |style| style.bg(theme.wash_strong))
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
                });
            if let Some(handler) = on_click {
                el = el.on_click(move |event, window, cx| {
                    if matches!(event, ClickEvent::Keyboard(_)) {
                        press_keyboard.update(cx, |state, cx| {
                            state.start(Instant::now(), true);
                            cx.notify();
                        });
                    }
                    handler(event, window, cx);
                });
            }
        }
        el.style().refine(&refine);
        el.opacity(1. - 0.1 * press)
    }
}
