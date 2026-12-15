//! Anchored popup overlay primitive.

use std::rc::Rc;
use std::time::Instant;

use std::time::Duration;

use gpui::{
    Anchor, AnyElement, App, ElementId, IntoElement, MouseButton, Pixels, Point, RenderOnce,
    Window, anchored, deferred, div, prelude::*, px,
};

use crate::motion;

type DismissHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

struct PopupState {
    open: bool,
    from: f32,
    to: f32,
    at: Instant,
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
        let state = window.use_keyed_state((id.clone(), "popup-presence"), cx, |_, _| PopupState {
            open,
            from: 0.,
            to: if open { 1. } else { 0. },
            at: Instant::now(),
        });
        let config = motion::MotionConfig::global(cx);
        let now = Instant::now();
        let reduce_motion = !config.active(cx);
        let (opacity, animating) = state.update(cx, |state, _| {
            if state.open != open {
                state.from = popup_opacity(state.from, state.to, state.at, now, config.menu);
                state.open = open;
                state.to = if open { 1. } else { 0. };
                state.at = now;
            }
            if reduce_motion {
                state.from = state.to;
                return (state.to, false);
            }
            let value = popup_opacity(state.from, state.to, state.at, now, config.menu);
            let animating =
                state.from != state.to && now.saturating_duration_since(state.at) < config.menu;
            (value, animating)
        });
        if animating {
            window.request_animation_frame();
        }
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

fn popup_opacity(from: f32, to: f32, at: Instant, now: Instant, duration: Duration) -> f32 {
    if from == to {
        return to;
    }
    let elapsed = now.saturating_duration_since(at).as_secs_f32();
    let total = duration.as_secs_f32();
    if total <= 0. {
        return to;
    }
    let t = (elapsed / total).clamp(0., 1.);
    from + (to - from) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_popup_fades_linearly() {
        let at = Instant::now();
        assert_eq!(popup_opacity(0., 1., at, at, motion::MENU), 0.);
        assert!(
            (popup_opacity(0., 1., at, at + motion::MENU / 2, motion::MENU) - 0.5).abs() < 1e-6
        );
        assert!((popup_opacity(0., 1., at, at + motion::MENU, motion::MENU) - 1.).abs() < 1e-6);
    }
}
