//! Range control primitive: normalized 0..1 pointer, keyboard and accessibility behavior.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, Bounds, BoxShadow, DispatchPhase, ElementId, FocusHandle, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, Rgba, Role, StyleRefinement, Styled, Window, WindowId,
    canvas, div, fill, point, prelude::*, px, size,
};

use crate::metrics;
use crate::motion;

thread_local! {
    static DRAGGING: RefCell<Option<(WindowId, ElementId)>> = const { RefCell::new(None) };
}

const KNOB: f32 = 18.;
const TRACK: f32 = 4.;
const DOT: f32 = 10.;
const DEFAULT_STEP: f32 = 0.01;

struct RangeState {
    transition: motion::Transition,
    focus: FocusHandle,
}

/// What a range control runs with the new position, 0 (left) to 1 (right).
pub type RangeBaseHandler = Rc<dyn Fn(f32, &mut Window, &mut App) + 'static>;

/// An unstyled horizontal range primitive at `value` (0 to 1).
///
/// ```no_run
/// use vitral_ui::primitives::RangeBase;
///
/// let _range = RangeBase::new("volume", 0.5)
///     .accessibility_label("Volume")
///     .on_change(|_value, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct RangeBase {
    id: ElementId,
    value: f32,
    disabled: bool,
    accessibility_label: Option<gpui::SharedString>,
    on_change: Option<RangeBaseHandler>,
    step: f32,
    track_color: Rgba,
    fill_color: Rgba,
    thumb_color: Rgba,
    thumb_border_color: Rgba,
    dot_color: Rgba,
    focus_ring: Option<BoxShadow>,
    media: bool,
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
            step: DEFAULT_STEP,
            track_color: Rgba::default(),
            fill_color: Rgba::default(),
            thumb_color: Rgba::default(),
            thumb_border_color: Rgba::default(),
            dot_color: Rgba::default(),
            focus_ring: None,
            media: false,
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

    /// Sets the keyboard increment and the pointer snapping interval. Ignored when not
    /// finite or not positive.
    pub fn step(mut self, step: f32) -> Self {
        if step.is_finite() && step > 0. {
            self.step = step;
        }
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

    /// Draws a slim media track whose thumb stays hidden until the control is
    /// hovered, focused or dragged.
    pub fn media(mut self, media: bool) -> Self {
        self.media = media;
        self
    }
}

impl Styled for RangeBase {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for RangeBase {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let value = if self.value.is_finite() {
            self.value.clamp(0., 1.)
        } else {
            0.
        };
        let id = self.id;
        let window_id = window.window_handle().window_id();
        let dragging_now = DRAGGING.with(|d| {
            d.borrow()
                .as_ref()
                .is_some_and(|(last_window, last_id)| *last_window == window_id && last_id == &id)
        });
        let m = motion::Motion::from_app(cx);
        let state = window.use_keyed_state((id.clone(), "range-value"), cx, |_, cx| RangeState {
            transition: motion::Transition::new(value),
            focus: cx.focus_handle().tab_stop(true),
        });
        let focus = state.read(cx).focus.clone();
        let now = Instant::now();
        let (shown_value, animating) = state.update(cx, |state, _| {
            if dragging_now {
                state.transition.snap(value, now);
                return (value, false);
            }
            state
                .transition
                .update(value, m.fast, motion::ease_in_out, now, m.reduced)
        });
        motion::request_frame(window, animating);
        let disabled = self.disabled;
        let on_change = self.on_change;
        let key_handler = on_change.clone();
        let step = self.step;
        let track_color = self.track_color;
        let fill_color = self.fill_color;
        let thumb_color = self.thumb_color;
        let thumb_border_color = self.thumb_border_color;
        let dot_color = self.dot_color;
        let media = self.media;
        let focus_for_paint = focus.clone();

        let mut el = div()
            .id(id.clone())
            .role(Role::Slider)
            .aria_numeric_value(value as f64)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(1.)
            .aria_numeric_value_step(step as f64)
            .w_full()
            .h(metrics::CONTROL_HEIGHT);
        if let Some(label) = self.accessibility_label {
            el = el.aria_label(label);
        }
        if !disabled {
            if let Some(ring) = self.focus_ring {
                el = el.focus_visible(move |style| style.shadow(vec![ring]));
            }
            el = el
                .track_focus(&focus)
                .focusable()
                .tab_stop(true)
                .on_key_down(move |event, window, cx| {
                    let Some(next) = slide_value(&event.keystroke.key, value, step) else {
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
                    let dragging = DRAGGING.with(|d| {
                        d.borrow().as_ref().is_some_and(|(last_window, last_id)| {
                            *last_window == window.window_handle().window_id() && last_id == &id
                        })
                    });
                    let hovered = bounds.contains(&window.mouse_position());
                    let active = !disabled && (hovered || dragging);
                    let knob_size = if active { KNOB + 2. } else { KNOB };
                    let dot_size = if active { DOT + 2. } else { DOT };
                    let left = bounds.origin.x + px(KNOB / 2.);
                    let width = (bounds.size.width - px(KNOB)).max(px(1.));
                    // A 4 px track's pill radius is half its height; paint_quad does
                    // not clamp the larger radius::PILL token.
                    let track_corner = px(TRACK / 2.);
                    let track =
                        Bounds::new(point(left, mid - px(TRACK / 2.)), size(width, px(TRACK)));
                    window.paint_quad(fill(track, track_color).corner_radii(track_corner));

                    let filled = Bounds::new(track.origin, size(width * shown_value, px(TRACK)));
                    window.paint_quad(fill(filled, fill_color).corner_radii(track_corner));

                    let show_thumb =
                        thumb_visible(media, hovered, focus_for_paint.is_focused(window), dragging);
                    if show_thumb {
                        let x = left + width * shown_value;
                        let knob = Bounds::new(
                            point(x - px(knob_size / 2.), mid - px(knob_size / 2.)),
                            size(px(knob_size), px(knob_size)),
                        );
                        window.paint_quad(
                            fill(knob, thumb_color)
                                .corner_radii(px(knob_size / 2.))
                                .border_widths(px(1.))
                                .border_color(thumb_border_color),
                        );

                        let center = Bounds::new(
                            point(x - px(dot_size / 2.), mid - px(dot_size / 2.)),
                            size(px(dot_size), px(dot_size)),
                        );
                        window.paint_quad(fill(center, dot_color).corner_radii(px(dot_size / 2.)));
                    }

                    if disabled {
                        return;
                    }

                    let at = move |x: Pixels| snap(((x - left) / width).clamp(0., 1.), step);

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

/// Whether the thumb shows for the current state: always in the standard
/// appearance, and only on hover, focus or drag in the media appearance.
fn thumb_visible(media: bool, hovered: bool, focused: bool, dragging: bool) -> bool {
    !media || hovered || focused || dragging
}

/// The value a range key moves to, or None for other keys.
fn slide_value(key: &str, value: f32, step: f32) -> Option<f32> {
    Some(match key {
        "left" | "down" => (value - step).clamp(0., 1.),
        "right" | "up" => (value + step).clamp(0., 1.),
        "home" => 0.,
        "end" => 1.,
        _ => return None,
    })
}

/// Snaps a normalized value to the nearest step, including both endpoints.
fn snap(value: f32, step: f32) -> f32 {
    let value = value.clamp(0., 1.);
    let stepped = ((value / step).round() * step).clamp(0., 1.);
    [0., 1., stepped]
        .into_iter()
        .min_by(|a, b| (a - value).abs().total_cmp(&(b - value).abs()))
        .unwrap_or(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_hides_the_thumb_only_at_rest() {
        assert!(thumb_visible(false, false, false, false));
        assert!(!thumb_visible(true, false, false, false));
        assert!(thumb_visible(true, true, false, false));
        assert!(thumb_visible(true, false, true, false));
        assert!(thumb_visible(true, false, false, true));
    }

    #[test]
    fn keys_move_the_range_and_stop_at_the_ends() {
        assert!((slide_value("right", 0.5, 0.01).unwrap() - 0.51).abs() < 1e-5);
        assert_eq!(slide_value("left", 0.0, 0.01), Some(0.0));
        assert_eq!(slide_value("right", 0.995, 0.01), Some(1.0));
        assert_eq!(slide_value("home", 0.7, 0.01), Some(0.0));
        assert_eq!(slide_value("end", 0.2, 0.01), Some(1.0));
        assert_eq!(slide_value("a", 0.5, 0.01), None);
        assert!((slide_value("right", 0.5, 0.1).unwrap() - 0.6).abs() < 1e-5);
        assert!((slide_value("right", 0.35, 0.1).unwrap() - 0.45).abs() < 1e-5);
        assert!((slide_value("left", 0.35, 0.1).unwrap() - 0.25).abs() < 1e-5);
    }

    #[test]
    fn values_snap_to_the_step_and_invalid_steps_are_ignored() {
        assert!((snap(0.54, 0.1) - 0.5).abs() < 1e-5);
        assert!((snap(0.56, 0.1) - 0.6).abs() < 1e-5);
        assert_eq!(snap(0., 0.3), 0.);
        assert_eq!(snap(1., 0.3), 1.);
        assert!((snap(0.91, 0.3) - 0.9).abs() < 1e-5);
        assert_eq!(RangeBase::new("step", 0.5).step(0.25).step, 0.25);
        assert_eq!(RangeBase::new("step", 0.5).step(0.).step, DEFAULT_STEP);
        assert_eq!(
            RangeBase::new("step", 0.5).step(f32::NAN).step,
            DEFAULT_STEP
        );
    }

    #[test]
    fn keyboard_steps_ease_between_values() {
        let at = Instant::now();
        let mut transition = motion::Transition::new(0.5);
        assert_eq!(
            transition.update(0.51, motion::FAST, motion::ease_in_out, at, false),
            (0.5, true)
        );
        let half = transition.value_at(at + motion::FAST / 2, motion::FAST, motion::ease_in_out);
        assert!(half > 0.5 && half < 0.51);
        let done = transition.update(
            0.51,
            motion::FAST,
            motion::ease_in_out,
            at + motion::FAST,
            false,
        );
        assert_eq!(done, (0.51, false));
    }
}
