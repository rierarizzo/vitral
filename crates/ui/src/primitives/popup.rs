//! Anchored popup overlay primitive.

use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, ElementId, IntoElement, MouseButton, Pixels, Point, RenderOnce,
    Window, anchored, deferred, div, prelude::*, px,
};

type DismissHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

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
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        if !self.open {
            return div().into_any_element();
        }
        let size = window.bounds().size;
        let content = self.content.unwrap_or_else(|| div().into_any_element());
        let dismiss = self.on_dismiss;
        let mut positioned = anchored().anchor(self.anchor).offset(self.offset);
        if let Some(at) = self.at {
            positioned = positioned.position(at);
        }
        deferred(
            anchored().child(
                div()
                    .id(self.id)
                    .w(size.width)
                    .h(size.height)
                    .occlude()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        if let Some(handler) = &dismiss {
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
