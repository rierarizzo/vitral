//! Anchored popup overlay primitive.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    Anchor, AnyElement, App, Bounds, ElementId, IntoElement, MouseButton, Pixels, Point,
    RenderOnce, Window, anchored, deferred, div, point, prelude::*,
};

use crate::motion;
use crate::spacing;

/// A fading-out popup must not keep catching clicks after it closes.
fn captures_pointer(open: bool) -> bool {
    open
}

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
    attached: Option<(Bounds<Pixels>, Anchor)>,
    anchor: Anchor,
    offset: Point<Pixels>,
    on_dismiss: Option<DismissHandler>,
    passthrough: bool,
    content: Option<AnyElement>,
}

impl Popup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            at: None,
            attached: None,
            anchor: Anchor::TopLeft,
            offset: Point::default(),
            on_dismiss: None,
            passthrough: false,
            content: None,
        }
    }

    /// Draws without a click-catching backdrop, so elements below stay hoverable and
    /// clickable (a submenu leaves its parent menu interactive).
    pub fn passthrough(mut self, passthrough: bool) -> Self {
        self.passthrough = passthrough;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn at(mut self, at: Point<Pixels>) -> Self {
        self.at = Some(at);
        self
    }

    /// Anchors the popup to an element's bounds and corner instead of a window point.
    pub fn attach(mut self, target: Bounds<Pixels>, corner: Anchor) -> Self {
        self.attached = Some((target, corner));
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
            attached,
            anchor,
            offset,
            on_dismiss,
            passthrough,
            content,
        } = self;
        let m = motion::Motion::from_app(cx);
        let state = window.use_keyed_state((id.clone(), "popup-presence"), cx, |_, _| PopupState {
            transition: motion::Transition::new(if open { 1. } else { 0. }),
        });
        let now = Instant::now();
        let easing: fn(f32) -> f32 = if open {
            motion::ease_out
        } else {
            motion::ease_in
        };
        let duration = if open { m.menu } else { m.fast };
        let (opacity, animating) = state.update(cx, |state, _| {
            state
                .transition
                .update(if open { 1. } else { 0. }, duration, easing, now, m.reduced)
        });
        motion::request_frame(window, animating);
        let opacity = opacity.clamp(0., 1.);
        if !open && opacity <= 0.001 {
            return div().into_any_element();
        }
        let size = window.bounds().size;
        let content = content.unwrap_or_else(|| div().into_any_element());
        let mut positioned = anchored()
            .anchor(anchor)
            .offset(point(offset.x, offset.y + spacing::XS * (1. - opacity)));
        if let Some((target, corner)) = attached {
            positioned = positioned.attach(target, corner);
        } else if let Some(at) = at {
            positioned = positioned.position(at);
        }
        let mut overlay = div().id(id).w(size.width).h(size.height).opacity(opacity);
        if captures_pointer(open) && !passthrough {
            overlay = overlay
                .occlude()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if let Some(handler) = &on_dismiss {
                        handler(window, cx);
                    }
                });
        }
        deferred(
            anchored().child(
                overlay.child(
                    positioned
                        .snap_to_window_with_margin(spacing::S)
                        .child(content),
                ),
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
    fn a_closed_popup_does_not_capture_pointer_input() {
        assert!(!captures_pointer(false));
        assert!(captures_pointer(true));
    }

    #[test]
    fn a_passthrough_popup_leaves_the_pointer_to_the_elements_below() {
        let popup = Popup::new("p").passthrough(true);
        assert!(popup.passthrough);
        assert!(!Popup::new("p").passthrough);
    }

    #[test]
    fn the_popup_fades_with_ease_out() {
        let at = Instant::now();
        let mut transition = motion::Transition::new(0.);
        assert_eq!(
            transition.update(1., motion::MENU, motion::ease_out, at, false),
            (0., true)
        );
        let halfway = transition.value_at(at + motion::MENU / 2, motion::MENU, motion::ease_out);
        assert!(halfway > 0.5 && halfway < 1.);
        let done = transition.update(1., motion::MENU, motion::ease_out, at + motion::MENU, false);
        assert_eq!(done, (1., false));
    }
}
