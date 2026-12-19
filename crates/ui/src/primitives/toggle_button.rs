//! Base primitive for controlled toggle controls.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, ElementId, IntoElement, MouseButton, ParentElement, Refineable as _,
    RenderOnce, Role, SharedString, StyleRefinement, Styled, Window, div, prelude::*,
};

use crate::motion::{self, Motion, PressState};

type ChangeHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// An unstyled controlled on/off control with focus, keyboard and accessibility behavior.
///
/// ```no_run
/// use vitral_ui::prelude::*;
/// use vitral_ui::primitives::ToggleButton;
///
/// let _toggle = ToggleButton::new("custom-toggle", true)
///     .accessibility_label("Favorite")
///     .on_change(|_checked, _, _| {})
///     .child(TextBlock::new("Favorite"));
/// ```
#[derive(IntoElement)]
pub struct ToggleButton {
    id: ElementId,
    role: Role,
    checked: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    focusable: bool,
    tab_stop: bool,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
    hover_style: Option<StyleRefinement>,
    focus_visible_style: Option<StyleRefinement>,
    children: Vec<AnyElement>,
}

impl ToggleButton {
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Self {
        Self {
            id: id.into(),
            role: Role::Button,
            checked,
            disabled: false,
            accessibility_label: None,
            focusable: true,
            tab_stop: true,
            on_change: None,
            style: StyleRefinement::default(),
            hover_style: None,
            focus_visible_style: None,
            children: Vec::new(),
        }
    }

    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    pub fn hover(mut self, build: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.hover_style = Some(build(StyleRefinement::default()));
        self
    }

    pub fn focus_visible(mut self, build: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.focus_visible_style = Some(build(StyleRefinement::default()));
        self
    }
}

impl Styled for ToggleButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ToggleButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ToggleButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let checked = self.checked;
        let disabled = self.disabled;
        let m = Motion::from_app(cx);
        let press_state = window.use_keyed_state((self.id.clone(), "toggle-press"), cx, |_, _| {
            PressState::new()
        });
        let now = Instant::now();
        let (press, animating) = press_state.update(cx, |state, _| {
            state.set_durations(m.fast, m.base);
            state.update(now, m.reduced)
        });
        motion::request_frame(window, animating);
        let mut el = div()
            .id(self.id)
            .role(self.role)
            .aria_toggled(checked.into());
        if let Some(label) = self.accessibility_label {
            el = el.aria_label(label);
        }
        if self.focusable && !disabled {
            el = el.focusable().tab_stop(self.tab_stop);
        }
        if !disabled {
            if let Some(style) = self.hover_style {
                el = el.hover(move |_| style);
            }
            if let Some(style) = self.focus_visible_style {
                el = el.focus_visible(move |_| style);
            }
            let down = press_state.clone();
            el = el.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                down.update(cx, |state, cx| {
                    state.start(Instant::now(), false);
                    cx.notify();
                });
            });
            let up = press_state.clone();
            el = el.on_mouse_up(MouseButton::Left, move |_, _, cx| {
                up.update(cx, |state, cx| {
                    state.release(Instant::now());
                    cx.notify();
                });
            });
            let up_out = press_state.clone();
            el = el.on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                up_out.update(cx, |state, cx| {
                    state.release(Instant::now());
                    cx.notify();
                });
            });
            if let Some(handler) = self.on_change {
                let keyboard = press_state;
                el = el.on_click(move |event, window, cx| {
                    if matches!(event, gpui::ClickEvent::Keyboard(_)) {
                        keyboard.update(cx, |state, cx| {
                            state.start(Instant::now(), true);
                            cx.notify();
                        });
                    }
                    handler(!checked, window, cx);
                });
            }
        }
        let mut el = el.children(self.children);
        el.style().refine(&self.style);
        el.opacity(1. - 0.08 * press)
    }
}
