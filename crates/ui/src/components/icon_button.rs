//! A square button with only an icon, like WinUI's icon buttons.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnimationExt as _, App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, prelude::*, px,
};

use crate::components::FontIcon;
use crate::motion::{self, Recent};
use crate::primitives::ButtonBase;
use crate::theme::{self, Theme};

thread_local! {
    /// The icon button pressed moments ago, with a serial per press.
    static LAST_PRESS: RefCell<Recent> = const { RefCell::new(Recent::new()) };
}

/// What an icon button runs when pressed.
pub type IconHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A 32 px square icon button.
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    glyph: SharedString,
    label: Option<SharedString>,
    disabled: bool,
    on_click: Option<IconHandler>,
    refine: StyleRefinement,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, glyph: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            glyph: glyph.into(),
            label: None,
            disabled: false,
            on_click: None,
            refine: StyleRefinement::default(),
        }
    }

    /// The accessible name, read by screen readers. Give one to every icon-only button.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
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
        let window_id = window.window_handle().window_id();
        let pressing = if cx.reduce_motion() {
            None
        } else {
            LAST_PRESS.with_borrow(|last| {
                last.serial(window_id, &id, motion::BASE + Duration::from_millis(50))
            })
        };
        let press_id = id.clone();
        let hover = theme.wash;
        let pressed = theme.wash_strong;
        let icon = match pressing {
            // Squeeze the glyph, not the button: the button keeps its 32 px so
            // the title beside it never moves and the focus handle stays put.
            Some(serial) => FontIcon::new(glyph)
                .size(px(16.))
                .with_animation(("icon-button-press", serial), motion::press(), |icon, t| {
                    icon.size(px(16. * t))
                })
                .into_any_element(),
            None => FontIcon::new(glyph).size(px(16.)).into_any_element(),
        };

        let mut button = ButtonBase::new(id)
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
        if let Some(label) = label {
            button = button.accessibility_label(label);
        }
        button = button.child(icon);

        if clickable {
            button = button
                .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                .cursor_pointer()
                .hover(move |button| button.bg(hover).text_color(theme.text))
                .active(move |button| button.bg(pressed))
                .on_click(move |event, window, cx| {
                    LAST_PRESS.with_borrow_mut(|last| {
                        last.note(window.window_handle().window_id(), &press_id)
                    });
                    window.refresh();
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                });
        }

        button.style().refine(&refine);
        button
    }
}
