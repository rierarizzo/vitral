//! Transition timings for Vitral.
//!
//! Animations use GPUI's [`Animation`], which advances by elapsed time: a 120 ms animation
//! lasts 120 ms on a 60 Hz or a 240 Hz display, it just draws more frames on the faster
//! one. Frames are requested only while an animation plays, so an idle window draws
//! nothing. [`App::set_reduce_motion`](gpui::App::set_reduce_motion) makes every
//! animation render its final state at once and schedule no frames.
//!
//! Hover styles stay instant, as in Windows lists: GPUI has no style
//! transitions, and an animated hover reads as lag. What moves is a control
//! changing state or being pressed (a switch, a check, a button, a segment, a
//! progress value) and a surface appearing or closing (a menu, a popup, a page).

use std::collections::HashMap;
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

/// A menu appearing ([`MENU`], linear opacity so it is visible from the first frame).
pub fn menu() -> Animation {
    Animation::new(MENU)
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

/// How far a control is pressed, 0 at rest to 1 fully pressed.
///
/// Presses shrink over [`FAST`] and release softly over [`BASE`]. Keyboard
/// activation has no release event, so it releases after the press-in finishes.
#[derive(Clone, Copy)]
pub(crate) struct PressState {
    down: bool,
    from: f32,
    to: f32,
    at: Instant,
    auto_release: bool,
}

impl PressState {
    pub(crate) fn new() -> Self {
        Self {
            down: false,
            from: 0.,
            to: 0.,
            at: Instant::now(),
            auto_release: false,
        }
    }

    pub(crate) fn rest(&mut self, now: Instant) {
        *self = Self {
            at: now,
            ..Self::new()
        };
    }

    fn duration(&self) -> Duration {
        if self.down { FAST } else { BASE }
    }

    pub(crate) fn amount(&self, now: Instant) -> f32 {
        if self.from == self.to {
            return self.to;
        }
        let elapsed = now.saturating_duration_since(self.at).as_secs_f32();
        let t = (elapsed / self.duration().as_secs_f32()).clamp(0., 1.);
        let eased = if self.down {
            ease_out(t)
        } else {
            ease_out_soft(t)
        };
        self.from + (self.to - self.from) * eased
    }

    pub(crate) fn animating(&self, now: Instant) -> bool {
        self.from != self.to && now.saturating_duration_since(self.at) < self.duration()
    }

    pub(crate) fn start(&mut self, now: Instant, keyboard: bool) {
        if self.down && !self.auto_release {
            return;
        }
        let current = self.amount(now);
        self.down = true;
        self.from = current;
        self.to = 1.;
        self.at = now;
        self.auto_release = keyboard;
    }

    pub(crate) fn release(&mut self, now: Instant) {
        if !self.down {
            return;
        }
        let current = self.amount(now);
        self.down = false;
        self.from = current;
        self.to = 0.;
        self.at = now;
        self.auto_release = false;
    }

    pub(crate) fn advance(&mut self, now: Instant) {
        if self.down && self.auto_release && now.saturating_duration_since(self.at) >= FAST {
            let current = self.amount(now);
            self.down = false;
            self.from = current;
            self.to = 0.;
            self.at = now;
            self.auto_release = false;
        }
    }
}

/// `el` at progress `t`: fades in place.
pub fn fade_in<E: Styled>(el: E, t: f32) -> E {
    el.opacity(t.clamp(0., 1.))
}

/// The controls that changed recently, with a serial per change.
///
/// Components keep one in a thread-local so each control plays its transition
/// independently and only in the window where it changed. Entries are small
/// and pruned as they expire.
#[derive(Default)]
pub struct Recent {
    entries: HashMap<(WindowId, ElementId), (usize, Instant)>,
    next_serial: usize,
}

impl Recent {
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a change to `id` in `window` and returns its serial.
    pub fn note(&mut self, window: WindowId, id: &ElementId) -> usize {
        let serial = self.next_serial;
        self.next_serial = self.next_serial.wrapping_add(1);
        let now = Instant::now();
        self.entries
            .retain(|_, (_, at)| now.saturating_duration_since(*at) < Duration::from_secs(5));
        self.entries.insert((window, id.clone()), (serial, now));
        serial
    }

    /// The serial of a change to `id` in `window` younger than `ttl`.
    pub fn serial(&mut self, window: WindowId, id: &ElementId, ttl: Duration) -> Option<usize> {
        let now = Instant::now();
        let max_age = ttl.max(Duration::from_secs(5));
        self.entries
            .retain(|_, (_, at)| now.saturating_duration_since(*at) < max_age);
        self.entries
            .get(&(window, id.clone()))
            .and_then(|(serial, at)| (now.saturating_duration_since(*at) < ttl).then_some(*serial))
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

    #[test]
    fn recent_tracks_controls_independently() {
        let mut recent = Recent::new();
        let window = WindowId::from(1);
        let a = ElementId::Name("a".into());
        let b = ElementId::Name("b".into());
        let a_serial = recent.note(window, &a);
        let b_serial = recent.note(window, &b);
        let ttl = Duration::from_millis(200);
        assert_eq!(recent.serial(window, &a, ttl), Some(a_serial));
        assert_eq!(recent.serial(window, &b, ttl), Some(b_serial));
        assert_ne!(a_serial, b_serial);
        assert_eq!(recent.serial(WindowId::from(2), &a, ttl), None);
    }
}
