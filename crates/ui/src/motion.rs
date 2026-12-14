//! Transition timings for Vitral.
//!
//! Animations use GPUI's [`Animation`], which advances by elapsed time: a 120 ms animation
//! lasts 120 ms on a 60 Hz or a 240 Hz display, it just draws more frames on the faster
//! one. Frames are requested only while an animation plays, so an idle window draws
//! nothing. [`App::set_reduce_motion`](gpui::App::set_reduce_motion) makes every
//! animation render its final state at once and schedule no frames.
//!
//! Hover and press styles stay instant, as in Windows lists: GPUI has no style
//! transitions, and an animated hover reads as lag. What moves is a control changing
//! state (a switch, a segment) and a surface appearing (a menu, a page).

use std::time::{Duration, Instant};

use gpui::{Animation, ElementId, Styled, WindowId};

/// A control changing state in place: a switch thumb, a check mark.
pub const FAST: Duration = Duration::from_millis(120);
/// A menu or tooltip appearing. Short enough to read as instant, long enough not to pop.
pub const MENU: Duration = Duration::from_millis(80);
/// A surface entering or moving: a dialog, a pane, a page.
pub const BASE: Duration = Duration::from_millis(180);

/// Decelerating curve: quick start, soft landing.
pub fn ease_out(t: f32) -> f32 {
    1. - (1. - t).powi(5)
}

/// Softer deceleration for something that travels far, like a pane sliding by its width.
pub fn ease_out_soft(t: f32) -> f32 {
    1. - (1. - t).powi(3)
}

/// A control changing state ([`FAST`], eased out).
pub fn fast() -> Animation {
    Animation::new(FAST).with_easing(ease_out)
}

/// A state seen through opacity, like a check mark: linear, so it is visible from the
/// first frame instead of landing almost at once.
pub fn fade() -> Animation {
    Animation::new(FAST)
}

/// A menu appearing ([`MENU`], eased out).
pub fn menu() -> Animation {
    Animation::new(MENU).with_easing(ease_out)
}

/// A surface entering ([`BASE`], eased out).
pub fn enter() -> Animation {
    Animation::new(BASE).with_easing(ease_out)
}

/// A press: narrows to 96% and springs back over [`BASE`].
pub fn press() -> Animation {
    Animation::new(BASE).with_easing(press_ease)
}

/// The width factor of a press: 1 at rest, 0.96 halfway, 1 again.
pub fn press_ease(t: f32) -> f32 {
    1. - 0.04 * (t * std::f32::consts::PI).sin()
}

/// `el` at progress `t`: fades in place.
pub fn fade_in<E: Styled>(el: E, t: f32) -> E {
    el.opacity(t.clamp(0., 1.))
}

/// The control that changed most recently, with a serial per change.
///
/// Components keep one in a thread-local so only the control the user just
/// changed plays its transition, and only in the window where it happened.
#[derive(Default)]
pub struct Recent {
    last: Option<((WindowId, ElementId), usize, Instant)>,
}

impl Recent {
    pub const fn new() -> Self {
        Self { last: None }
    }

    /// Records a change to `id` in `window` and returns its serial.
    pub fn note(&mut self, window: WindowId, id: &ElementId) -> usize {
        let serial = self.last.as_ref().map_or(0, |(_, serial, _)| serial + 1);
        self.last = Some(((window, id.clone()), serial, Instant::now()));
        serial
    }

    /// The serial of a change to `id` in `window` younger than `ttl`.
    pub fn serial(&self, window: WindowId, id: &ElementId, ttl: Duration) -> Option<usize> {
        self.last
            .as_ref()
            .and_then(|((last_window, last_id), serial, at)| {
                (*last_window == window && last_id == id && at.elapsed() < ttl).then_some(*serial)
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_starts_fast_and_lands_softly() {
        let curves: [fn(f32) -> f32; 2] = [ease_out, ease_out_soft];
        for ease in curves {
            assert_eq!(ease(0.), 0.);
            assert!((ease(1.) - 1.).abs() < 1e-6);
            assert!(ease(0.5) > 0.5);
            assert!(ease(0.5) < 1.);
        }
        assert_eq!(press_ease(0.), 1.);
        assert!((press_ease(1.) - 1.).abs() < 1e-6);
        assert!(press_ease(0.5) < 1.);
        assert!(press_ease(0.5) > 0.95);
    }
}
