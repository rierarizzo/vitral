//! A square button with only an icon, like WinUI's icon buttons.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnimationExt as _, App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::components::FontIcon;
use crate::motion;
use crate::theme::{self, Theme};

thread_local! {
    /// The icon button pressed moments ago, with a serial per press.
    static LAST_PRESS: RefCell<Option<(ElementId, usize, Instant)>> = const { RefCell::new(None) };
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
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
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
        let pressing = LAST_PRESS.with_borrow(|last| {
            last.as_ref()
                .filter(|(last_id, _, at)| {
                    last_id == &id
                        && !cx.reduce_motion()
                        && at.elapsed() < motion::BASE + Duration::from_millis(50)
                })
                .map(|(_, serial, _)| *serial)
        });
        let press_id = id.clone();
        let hover = theme.wash;
        let pressed = theme.wash_strong;

        let mut button = div()
            .id(id)
            .role(Role::Button)
            .size(px(32.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(6.))
            .text_color(if disabled {
                theme.text_disabled
            } else {
                theme.text_muted
            });
        if let Some(label) = label {
            button = button.aria_label(label);
        }
        button = button.child(FontIcon::new(glyph).size(px(16.)));

        if clickable {
            button = button
                .focusable()
                .tab_stop(true)
                .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                .cursor_pointer()
                .hover(move |button| button.bg(hover).text_color(theme.text))
                .active(move |button| button.bg(pressed))
                .on_click(move |event, window, cx| {
                    let serial = LAST_PRESS
                        .with_borrow(|last| last.as_ref().map_or(0, |(_, serial, _)| serial + 1));
                    LAST_PRESS.set(Some((press_id.clone(), serial, Instant::now())));
                    window.refresh();
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                });
        }

        button.style().refine(&refine);
        match pressing {
            Some(serial) => button
                .with_animation(("icon-button-press", serial), motion::press(), |el, t| {
                    el.w(px(32. * t))
                })
                .into_any_element(),
            None => button.into_any_element(),
        }
    }
}
