//! Anchored popup overlay primitive.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    Anchor, AnyElement, App, ElementId, IntoElement, MouseButton, Pixels, Point, RenderOnce,
    Window, anchored, deferred, div, prelude::*, px,
};

use crate::motion;

type DismissHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

struct PopupState {
    transition: motion::Transition,
}

/// A controlled popup painted above the window, with a click-catching backdrop.
#[derive(IntoElement)]
pub struct Popup {
    id: ElementId,
    open: bool,
    at: Option<Point<Pixels>>,
    anchor: Anchor,
    offset: Point<Pixels>,
    on_dismiss: Option<DismissHandler>,
    content: Option<AnyElement>,
}

impl Popup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            at: None,
            anchor: Anchor::TopLeft,
            offset: Point::default(),
            on_dismiss: None,
            content: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn at(mut self, at: Point<Pixels>) -> Self {
        self.at = Some(at);
        self
    }

    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    pub fn offset(mut self, offset: Point<Pixels>) -> Self {
        self.offset = offset;
        self
    }

    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}

impl RenderOnce for Popup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            open,
            at,
            anchor,
            offset,
            on_dismiss,
            content,
        } = self;
        let m = motion::Motion::from_app(cx);
        let state = window.use_keyed_state((id.clone(), "popup-presence"), cx, |_, _| PopupState {
            transition: motion::Transition::new(if open { 1. } else { 0. }),
        });
        let now = Instant::now();
        let (opacity, animating) = state.update(cx, |state, _| {
            state.transition.update(
                if open { 1. } else { 0. },
                m.menu,
                motion::linear,
                now,
                m.reduced,
            )
        });
        motion::request_frame(window, animating);
        let opacity = opacity.clamp(0., 1.);
        if !open && opacity <= 0.001 {
            return div().into_any_element();
        }
        let size = window.bounds().size;
        let content = content.unwrap_or_else(|| div().into_any_element());
        let mut positioned = anchored().anchor(anchor).offset(offset);
        if let Some(at) = at {
            positioned = positioned.position(at);
        }
        deferred(
            anchored().child(
                div()
                    .id(id)
                    .w(size.width)
                    .h(size.height)
                    .occlude()
                    .opacity(opacity)
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        if let Some(handler) = &on_dismiss {
                            handler(window, cx);
                        }
                    })
                    .child(positioned.snap_to_window_with_margin(px(8.)).child(content)),
            ),
        )
        .with_priority(100)
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_popup_fades_linearly() {
        let at = Instant::now();
        let mut transition = motion::Transition::new(0.);
        assert_eq!(
            transition.update(1., motion::MENU, motion::linear, at, false),
            (0., true)
        );
        let halfway = transition.value_at(at + motion::MENU / 2, motion::MENU, motion::linear);
        assert!((halfway - 0.5).abs() < 1e-6);
        let done = transition.update(1., motion::MENU, motion::linear, at + motion::MENU, false);
        assert_eq!(done, (1., false));
    }
}
