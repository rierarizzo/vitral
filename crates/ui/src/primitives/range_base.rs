//! Range control primitive: normalized 0..1 pointer, keyboard and accessibility behavior.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    App, Bounds, BoxShadow, DispatchPhase, ElementId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Rgba, Role, StyleRefinement, Styled, Window, WindowId, canvas, div, fill,
    point, prelude::*, px, size,
};

thread_local! {
    static DRAGGING: RefCell<Option<(WindowId, ElementId)>> = const { RefCell::new(None) };
}

const KNOB: f32 = 18.;
const TRACK: f32 = 4.;
const DOT: f32 = 10.;

/// What a range control runs with the new position, 0 (left) to 1 (right).
pub type RangeBaseHandler = Rc<dyn Fn(f32, &mut Window, &mut App) + 'static>;

/// An unstyled horizontal range primitive at `value` (0 to 1).
#[derive(IntoElement)]
pub struct RangeBase {
    id: ElementId,
    value: f32,
    disabled: bool,
    accessibility_label: Option<gpui::SharedString>,
    on_change: Option<RangeBaseHandler>,
    track_color: Rgba,
    fill_color: Rgba,
    thumb_color: Rgba,
    thumb_border_color: Rgba,
    dot_color: Rgba,
    focus_ring: Option<BoxShadow>,
    refine: StyleRefinement,
}

impl RangeBase {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value,
            disabled: false,
            accessibility_label: None,
            on_change: None,
            track_color: Rgba::default(),
            fill_color: Rgba::default(),
            thumb_color: Rgba::default(),
            thumb_border_color: Rgba::default(),
            dot_color: Rgba::default(),
            focus_ring: None,
            refine: StyleRefinement::default(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<gpui::SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn on_change(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    pub fn track_color(mut self, color: Rgba) -> Self {
        self.track_color = color;
        self
    }

    pub fn fill_color(mut self, color: Rgba) -> Self {
        self.fill_color = color;
        self
    }

    pub fn thumb_color(mut self, color: Rgba) -> Self {
        self.thumb_color = color;
        self
    }

    pub fn thumb_border_color(mut self, color: Rgba) -> Self {
        self.thumb_border_color = color;
        self
    }

    pub fn dot_color(mut self, color: Rgba) -> Self {
        self.dot_color = color;
        self
    }

    pub fn focus_ring(mut self, ring: BoxShadow) -> Self {
        self.focus_ring = Some(ring);
        self
    }
}

impl Styled for RangeBase {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for RangeBase {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let value = if self.value.is_finite() {
            self.value.clamp(0., 1.)
        } else {
            0.
        };
        let id = self.id;
        let disabled = self.disabled;
        let on_change = self.on_change;
        let key_handler = on_change.clone();
        let track_color = self.track_color;
        let fill_color = self.fill_color;
        let thumb_color = self.thumb_color;
        let thumb_border_color = self.thumb_border_color;
        let dot_color = self.dot_color;

        let mut el = div()
            .id(id.clone())
            .role(Role::Slider)
            .aria_numeric_value(value as f64)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(1.)
            .aria_numeric_value_step(0.01)
            .w_full()
            .h(px(24.));
        if let Some(label) = self.accessibility_label {
            el = el.aria_label(label);
        }
        if !disabled {
            if let Some(ring) = self.focus_ring {
                el = el.focus_visible(move |style| style.shadow(vec![ring]));
            }
            el = el
                .focusable()
                .tab_stop(true)
                .on_key_down(move |event, window, cx| {
                    let Some(next) = slide_value(&event.keystroke.key, value) else {
                        return;
                    };
                    cx.stop_propagation();
                    if let Some(handler) = &key_handler {
                        handler(next, window, cx);
                    }
                })
                .cursor_pointer();
        }
        el = el.child(
            canvas(
                |bounds, _, _| bounds,
                move |_, bounds: Bounds<Pixels>, window, _cx| {
                    let mid = bounds.origin.y + bounds.size.height / 2.;
                    let left = bounds.origin.x + px(KNOB / 2.);
                    let width = (bounds.size.width - px(KNOB)).max(px(1.));
                    let track =
                        Bounds::new(point(left, mid - px(TRACK / 2.)), size(width, px(TRACK)));
                    window.paint_quad(fill(track, track_color).corner_radii(px(TRACK / 2.)));

                    let filled = Bounds::new(track.origin, size(width * value, px(TRACK)));
                    window.paint_quad(fill(filled, fill_color).corner_radii(px(TRACK / 2.)));

                    let x = left + width * value;
                    let knob = Bounds::new(
                        point(x - px(KNOB / 2.), mid - px(KNOB / 2.)),
                        size(px(KNOB), px(KNOB)),
                    );
                    window.paint_quad(
                        fill(knob, thumb_color)
                            .corner_radii(px(KNOB / 2.))
                            .border_widths(px(1.))
                            .border_color(thumb_border_color),
                    );

                    let center = Bounds::new(
                        point(x - px(DOT / 2.), mid - px(DOT / 2.)),
                        size(px(DOT), px(DOT)),
                    );
                    window.paint_quad(fill(center, dot_color).corner_radii(px(DOT / 2.)));

                    if disabled {
                        return;
                    }

                    let at = move |x: Pixels| ((x - left) / width).clamp(0., 1.);

                    let drag_id = id.clone();
                    let down = on_change.clone();
                    window.on_mouse_event(move |e: &MouseDownEvent, phase, window, cx| {
                        if phase != DispatchPhase::Bubble
                            || e.button != MouseButton::Left
                            || !bounds.contains(&e.position)
                        {
                            return;
                        }
                        cx.stop_propagation();
                        DRAGGING.with(|d| {
                            *d.borrow_mut() =
                                Some((window.window_handle().window_id(), drag_id.clone()))
                        });
                        if let Some(handler) = &down {
                            handler(at(e.position.x), window, cx);
                        }
                        window.refresh();
                    });

                    let drag_id = id.clone();
                    let moved = on_change.clone();
                    window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                        let dragging = DRAGGING.with(|d| {
                            d.borrow().as_ref().is_some_and(|(last_window, last_id)| {
                                *last_window == window.window_handle().window_id()
                                    && last_id == &drag_id
                            })
                        });
                        if phase != DispatchPhase::Bubble || !dragging {
                            return;
                        }
                        if e.pressed_button == Some(MouseButton::Left) {
                            cx.stop_propagation();
                            if let Some(handler) = &moved {
                                handler(at(e.position.x), window, cx);
                            }
                        } else {
                            DRAGGING.with(|d| *d.borrow_mut() = None);
                        }
                        window.refresh();
                    });

                    let drag_id = id;
                    window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
                        let dragging = DRAGGING.with(|d| {
                            d.borrow().as_ref().is_some_and(|(last_window, last_id)| {
                                *last_window == window.window_handle().window_id()
                                    && last_id == &drag_id
                            })
                        });
                        if phase == DispatchPhase::Bubble && dragging {
                            DRAGGING.with(|d| *d.borrow_mut() = None);
                            cx.stop_propagation();
                            window.refresh();
                        }
                    });
                },
            )
            .w_full()
            .h_full(),
        );

        el.style().refine(&self.refine);
        el
    }
}

/// The value a range key moves to, or None for other keys.
fn slide_value(key: &str, value: f32) -> Option<f32> {
    Some(match key {
        "left" | "down" => (value - 0.01).clamp(0., 1.),
        "right" | "up" => (value + 0.01).clamp(0., 1.),
        "home" => 0.,
        "end" => 1.,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_move_the_range_and_stop_at_the_ends() {
        assert!((slide_value("right", 0.5).unwrap() - 0.51).abs() < 1e-5);
        assert_eq!(slide_value("left", 0.0), Some(0.0));
        assert_eq!(slide_value("right", 0.995), Some(1.0));
        assert_eq!(slide_value("home", 0.7), Some(0.0));
        assert_eq!(slide_value("end", 0.2), Some(1.0));
        assert_eq!(slide_value("a", 0.5), None);
    }
}
