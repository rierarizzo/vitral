//! A horizontal slider: a thin track filled with the accent, and a round knob.
//!
//! The drag state lives in a thread-local because a render-once element is rebuilt
//! every frame; one pointer can drag one slider at a time.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    App, Bounds, DispatchPhase, ElementId, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Pixels, Role, StyleRefinement, Styled, Window, WindowId, canvas, div, fill,
    point, prelude::*, px, size,
};

use crate::theme::{self, Theme};

thread_local! {
    static DRAGGING: RefCell<Option<(WindowId, ElementId)>> = const { RefCell::new(None) };
}

const KNOB: f32 = 18.;
const TRACK: f32 = 4.;

/// What a slider runs with the new position, 0 (left) to 1 (right).
pub type SlideHandler = Rc<dyn Fn(f32, &mut Window, &mut App) + 'static>;

/// A slider at `value` (0 to 1). The caller sets the width.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    on_change: Option<SlideHandler>,
    refine: StyleRefinement,
}

impl Slider {
    pub fn new(id: impl Into<ElementId>, value: f32) -> Self {
        Self {
            id: id.into(),
            value,
            on_change: None,
            refine: StyleRefinement::default(),
        }
    }

    pub fn on_change(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Slider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for Slider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let value = if self.value.is_finite() {
            self.value.clamp(0., 1.)
        } else {
            0.
        };
        let id = self.id;
        let on_change = self.on_change;
        let key_handler = on_change.clone();

        let mut el = div()
            .id(id.clone())
            .role(Role::Slider)
            .aria_numeric_value(value as f64)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(1.)
            .aria_numeric_value_step(0.01)
            .w_full()
            .h(px(24.))
            .focusable()
            .tab_stop(true)
            .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
            .on_key_down(move |event, window, cx| {
                let Some(next) = slide_value(&event.keystroke.key, value) else {
                    return;
                };
                cx.stop_propagation();
                if let Some(handler) = &key_handler {
                    handler(next, window, cx);
                }
            })
            .cursor_pointer()
            .child(
                canvas(
                    |bounds, _, _| bounds,
                    move |_, bounds: Bounds<Pixels>, window, _cx| {
                        let mid = bounds.origin.y + bounds.size.height / 2.;
                        let left = bounds.origin.x + px(KNOB / 2.);
                        let width = (bounds.size.width - px(KNOB)).max(px(1.));
                        let track =
                            Bounds::new(point(left, mid - px(TRACK / 2.)), size(width, px(TRACK)));
                        window.paint_quad(
                            fill(track, theme.wash_strong).corner_radii(px(TRACK / 2.)),
                        );

                        let filled = Bounds::new(track.origin, size(width * value, px(TRACK)));
                        window.paint_quad(fill(filled, theme.accent).corner_radii(px(TRACK / 2.)));

                        let x = left + width * value;
                        let knob = Bounds::new(
                            point(x - px(KNOB / 2.), mid - px(KNOB / 2.)),
                            size(px(KNOB), px(KNOB)),
                        );
                        window.paint_quad(
                            fill(knob, theme.overlay)
                                .corner_radii(px(KNOB / 2.))
                                .border_widths(px(1.))
                                .border_color(theme.line_strong),
                        );

                        let dot = 10.;
                        let center = Bounds::new(
                            point(x - px(dot / 2.), mid - px(dot / 2.)),
                            size(px(dot), px(dot)),
                        );
                        window.paint_quad(fill(center, theme.accent).corner_radii(px(dot / 2.)));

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

/// The value a slider key moves to, or None for other keys.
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
    fn keys_move_the_slider_and_stop_at_the_ends() {
        assert!((slide_value("right", 0.5).unwrap() - 0.51).abs() < 1e-5);
        assert_eq!(slide_value("left", 0.0), Some(0.0));
        assert_eq!(slide_value("right", 0.995), Some(1.0));
        assert_eq!(slide_value("home", 0.7), Some(0.0));
        assert_eq!(slide_value("end", 0.2), Some(1.0));
        assert_eq!(slide_value("a", 0.5), None);
    }
}
