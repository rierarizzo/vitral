//! An inline text link button.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StyleRefinement, Styled, Window, prelude::*,
};

use crate::metrics;
use crate::motion::{self, Motion, PressState};
use crate::primitives::ButtonBase;
use crate::radius;
use crate::theme::{self, Theme, TypeScale};

/// What a hyperlink button runs when pressed.
pub type LinkHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A text link with button focus and keyboard behavior.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _link = HyperlinkButton::new("docs", "Documentation")
///     .on_click(|_, _, _| {});
/// ```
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
        let m = Motion::from_app(cx);
        let press_state =
            window.use_keyed_state((id.clone(), "link-press"), cx, |_, _| PressState::new());
        let now = Instant::now();
        let (press, animating) = press_state.update(cx, |state, _| {
            state.set_durations(m.fast, m.base);
            state.update(now, m.reduced)
        });
        motion::request_frame(window, animating);
        let press_events = press_state.clone();
        let press_keyboard = press_state;
        let mut el = ButtonBase::new(id)
            .role(Role::Link)
            .disabled(disabled)
            .accessibility_label(label.clone())
            .flex()
            .flex_none()
            .items_center()
            .h(metrics::CONTROL_HEIGHT)
            .px(metrics::BUTTON_PADDING_X)
            .rounded(radius::CONTROL)
            .text_body()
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
