//! A check box with a label, composed from the ToggleButton primitive.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnimationExt as _, App, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Rgba,
    Role, SharedString, StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::motion::{self, Recent};
use crate::primitives::ToggleButton;
use crate::theme::{self, Theme};

thread_local! {
    /// The check box toggled moments ago, with a serial per toggle.
    static LAST_TOGGLE: RefCell<Recent> = const { RefCell::new(Recent::new()) };
}

/// What a check box runs when its state changes.
pub type CheckBoxHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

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
        let id = self.id;
        let checked = self.checked;
        let disabled = self.disabled;
        let on_change = self.on_change;
        let window_id = window.window_handle().window_id();

        let playing = if cx.reduce_motion() {
            None
        } else {
            LAST_TOGGLE.with_borrow(|last| {
                last.serial(window_id, &id, motion::FAST + Duration::from_millis(50))
            })
        };
        let toggle_id = id.clone();

        let mark = div()
            .flex_none()
            .size(px(18.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.))
            .border_1();

        let mark = match playing {
            Some(serial) => mark
                .with_animation(("checkbox-mark", serial), motion::fade(), move |el, t| {
                    let at = if checked { t } else { 1. - t };
                    el.bg(fill_at(at, disabled, &theme))
                        .border_color(border_at(at, disabled, &theme))
                        .child(check_mark(at, disabled, &theme))
                })
                .into_any_element(),
            None => mark
                .border_color(if disabled {
                    theme.line
                } else if checked {
                    theme.accent
                } else {
                    theme.line_strong
                })
                .when(checked, |box_el| {
                    box_el.bg(if disabled {
                        theme.fill_disabled
                    } else {
                        theme.accent
                    })
                })
                .when(checked, |box_el| {
                    box_el.child(check_mark(1., disabled, &theme))
                })
                .into_any_element(),
        };

        let label = self.label;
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
            LAST_TOGGLE.with_borrow_mut(|last| {
                last.note(window.window_handle().window_id(), &toggle_id);
            });
            if let Some(handler) = &on_change {
                handler(next, window, cx);
            }
        });

        row.style().refine(&self.refine);
        row
    }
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
}
