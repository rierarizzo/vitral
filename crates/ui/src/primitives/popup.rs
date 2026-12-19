//! Anchored popup overlay primitive.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    Anchor, AnyElement, App, Bounds, ElementId, IntoElement, MouseButton, Pixels, Point,
    RenderOnce, Window, anchored, deferred, div, prelude::*, px,
};

use crate::motion;
use crate::spacing;

/// How a popup enters the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PopupMotion {
    /// Fades the surface in place (default).
    #[default]
    Fade,
    /// Slides down from behind the popup's top edge, clipped there, like the
    /// title-bar menus in Windows Photos.
    SlideDown,
}

/// A fading-out popup must not keep catching clicks after it closes.
fn captures_pointer(open: bool) -> bool {
    open
}

fn should_show(presence: f32, open: bool) -> bool {
    open || presence > 0.008
}

/// Content stays visible while fading out but must stop accepting input.
fn blocks_content_input(open: bool) -> bool {
    !open
}

type DismissHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

struct PopupState {
    presence: motion::Transition,
    slide: motion::Transition,
    content_height: Pixels,
}

/// A controlled popup painted above the window, with a click-catching backdrop.
///
/// ```no_run
/// use vitral_ui::prelude::*;
/// use vitral_ui::primitives::Popup;
///
/// let _popup = Popup::new("filters")
///     .open(false)
///     .content(TextBlock::new("Filters"))
///     .on_dismiss(|_, _| {});
/// ```
#[derive(IntoElement)]
pub struct Popup {
    id: ElementId,
    open: bool,
    at: Option<Point<Pixels>>,
    attached: Option<(Bounds<Pixels>, Anchor)>,
    anchor: Anchor,
    offset: Point<Pixels>,
    motion: PopupMotion,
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
            motion: PopupMotion::Fade,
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

    /// Chooses how the popup enters; fades in place by default.
    pub fn motion(mut self, motion: PopupMotion) -> Self {
        self.motion = motion;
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
            motion: popup_motion,
            on_dismiss,
            passthrough,
            content,
        } = self;
        let m = motion::Motion::from_app(cx);
        let state = window.use_keyed_state((id.clone(), "popup-presence"), cx, |_, _| PopupState {
            presence: motion::Transition::new(if open { 1. } else { 0. }),
            slide: motion::Transition::new(if open { 1. } else { 0. }),
            content_height: px(0.),
        });
        let now = Instant::now();
        let opacity_easing: fn(f32) -> f32 = if open {
            motion::ease_out
        } else {
            motion::ease_in
        };
        let (presence, slide, presence_animating, slide_animating) =
            state.update(cx, |state, _| {
                let (presence, presence_animating) = state.presence.update(
                    if open { 1. } else { 0. },
                    m.menu_fade,
                    opacity_easing,
                    now,
                    m.reduced,
                );
                let (slide, slide_animating) = if popup_motion == PopupMotion::SlideDown && open {
                    state
                        .slide
                        .update(1., m.menu, motion::ease_out, now, m.reduced)
                } else if popup_motion == PopupMotion::SlideDown {
                    (state.slide.value_at(now, m.menu, motion::ease_out), false)
                } else {
                    (1., false)
                };
                (presence, slide, presence_animating, slide_animating)
            });
        motion::request_frame(window, presence_animating || slide_animating);
        let presence = presence.clamp(0., 1.);
        if !should_show(presence, open) {
            state.update(cx, |state, _| {
                state.slide = motion::Transition::new(0.);
            });
            return div().into_any_element();
        }
        let size = window.bounds().size;
        let content = content.unwrap_or_else(|| div().into_any_element());
        let mut positioned = anchored().anchor(anchor).offset(offset);
        if let Some((target, corner)) = attached {
            positioned = positioned.attach(target, corner);
        } else if let Some(at) = at {
            positioned = positioned.position(at);
        }
        let mut overlay = div().id(id).w(size.width).h(size.height).opacity(presence);
        if captures_pointer(open) && !passthrough {
            overlay = overlay
                .occlude()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if let Some(handler) = &on_dismiss {
                        handler(window, cx);
                    }
                });
        }

        let body = match popup_motion {
            PopupMotion::Fade => content,
            PopupMotion::SlideDown => {
                let view_id = window.current_view();
                let measure_state = state.clone();
                let measured = div()
                    .on_children_prepainted(move |bounds: Vec<Bounds<Pixels>>, _, cx| {
                        if let Some(bounds) = bounds.first().copied() {
                            let height = measure_state.read(cx).content_height;
                            if bounds.size.height != height {
                                measure_state.update(cx, |state, _| {
                                    state.content_height = bounds.size.height;
                                });
                                cx.notify(view_id);
                            }
                        }
                    })
                    .child(content);
                let content_height = state.read(cx).content_height;
                // One invisible frame lays the content out so the slide knows its height;
                // the outer size stays fixed and only the inner offset moves.
                let inner = if content_height <= px(0.) {
                    measured.opacity(0.).into_any_element()
                } else {
                    let offset = -(content_height * (1. - slide.clamp(0., 1.)));
                    measured.relative().top(offset).into_any_element()
                };
                div().overflow_hidden().child(inner).into_any_element()
            }
        };
        let body = if blocks_content_input(open) {
            div()
                .relative()
                .child(body)
                .child(div().absolute().inset_0().occlude())
                .into_any_element()
        } else {
            body
        };

        deferred(
            anchored().child(
                overlay.child(
                    positioned
                        .snap_to_window_with_margin(spacing::S)
                        .child(body),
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
    fn a_closing_popup_blocks_its_content_but_keeps_it_mounted() {
        assert!(blocks_content_input(false));
        assert!(!blocks_content_input(true));
        assert!(should_show(0.5, false));
    }

    #[test]
    fn a_passthrough_popup_leaves_the_pointer_to_the_elements_below() {
        let popup = Popup::new("p").passthrough(true);
        assert!(popup.passthrough);
        assert!(!Popup::new("p").passthrough);
    }

    #[test]
    fn popup_motion_defaults_to_fade() {
        assert_eq!(PopupMotion::default(), PopupMotion::Fade);
        assert_eq!(Popup::new("p").motion, PopupMotion::Fade);
        assert_eq!(
            Popup::new("p").motion(PopupMotion::SlideDown).motion,
            PopupMotion::SlideDown
        );
    }

    #[test]
    fn the_popup_fades_with_ease_out() {
        let at = Instant::now();
        let mut transition = motion::Transition::new(0.);
        assert_eq!(
            transition.update(1., motion::MENU_FADE, motion::ease_out, at, false),
            (0., true)
        );
        let halfway = transition.value_at(
            at + motion::MENU_FADE / 2,
            motion::MENU_FADE,
            motion::ease_out,
        );
        assert!(halfway > 0.5 && halfway < 1.);
        let done = transition.update(
            1.,
            motion::MENU_FADE,
            motion::ease_out,
            at + motion::MENU_FADE,
            false,
        );
        assert_eq!(done, (1., false));
    }

    #[test]
    fn a_closed_popup_stays_mounted_while_it_fades() {
        assert!(should_show(0.5, false));
        assert!(!should_show(0.0, false));
        assert!(should_show(0.0, true));
        assert_eq!(motion::MENU.as_millis(), 250);
        assert_eq!(motion::MENU_FADE.as_millis(), 83);
    }
}
