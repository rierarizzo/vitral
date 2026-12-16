//! Transition timings for Vitral.
//!
//! Animations use GPUI's [`Animation`], which advances by elapsed time: a 120 ms animation
//! lasts 120 ms on a 60 Hz or a 240 Hz display, it just draws more frames on the faster
//! one. Frames are requested only while an animation plays, so an idle window draws
//! nothing. [`App::set_reduce_motion`](gpui::App::set_reduce_motion) is the single switch
//! for motion: it makes GPUI animations render their final state at once, and internal
//! manual transitions skip to the target and schedule no frames.
//!
//! The timings are global defaults in [`MotionConfig`]. Apps can override them
//! once with [`set_config`]. They are passed to [`Animation`] and to the manual
//! transition helpers; no component owns a second motion flag.
//!
//! Hover styles stay instant, as in Windows lists: GPUI has no style
//! transitions, and an animated hover reads as lag. What moves is a control
//! changing state or being pressed (a switch, a check, a button, a segment, a
//! progress value) and a surface appearing or closing (a menu, a popup, a page).

use std::time::{Duration, Instant};

use gpui::{Animation, App, Global, Window};

/// A control changing state in place: a switch thumb, a check mark.
pub const FAST: Duration = Duration::from_millis(120);
/// A menu or tooltip appearing. Short enough to read as instant, long enough not to pop.
pub const MENU: Duration = Duration::from_millis(80);
/// A surface entering or moving: a dialog, a pane, a page.
pub const BASE: Duration = Duration::from_millis(180);

/// Global animation timings for Vitral components.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionConfig {
    /// In-place control changes, like a check mark or switch thumb.
    pub fast: Duration,
    /// Menus, popups and tooltips appearing.
    pub menu: Duration,
    /// Surfaces entering or moving: dialogs, panes, pages.
    pub base: Duration,
}

impl Default for MotionConfig {
    fn default() -> Self {
        Self {
            fast: FAST,
            menu: MENU,
            base: BASE,
        }
    }
}

impl Global for MotionConfig {}

impl MotionConfig {
    /// The active configuration, or the default when the app never set one.
    pub fn global(cx: &App) -> Self {
        cx.try_global::<Self>().cloned().unwrap_or_default()
    }

    pub fn fast_animation(&self) -> Animation {
        Animation::new(self.fast).with_easing(ease_out)
    }

    pub fn menu_animation(&self) -> Animation {
        Animation::new(self.menu)
    }

    pub fn enter_animation(&self) -> Animation {
        Animation::new(self.base).with_easing(ease_out)
    }

    pub fn press_animation(&self) -> Animation {
        Animation::new(self.base).with_easing(press_ease)
    }
}

/// Installs the default motion configuration.
pub fn init(cx: &mut App) {
    cx.set_global(MotionConfig::default());
}

/// Replaces the global motion configuration and refreshes open windows.
pub fn set_config(cx: &mut App, config: MotionConfig) {
    cx.set_global(config);
    cx.refresh_windows();
}

/// Decelerating curve: quick start, soft landing.
pub fn ease_out(t: f32) -> f32 {
    1. - (1. - t).powi(5)
}

/// Softer deceleration for something that travels far, like a pane sliding by its width.
pub fn ease_out_soft(t: f32) -> f32 {
    1. - (1. - t).powi(3)
}

/// Linear progress from 0 to 1.
pub(crate) fn linear(t: f32) -> f32 {
    t
}

/// The width factor of a press: 1 at rest, 0.96 halfway, 1 again.
pub fn press_ease(t: f32) -> f32 {
    1. - 0.04 * (t * std::f32::consts::PI).sin()
}

/// The active motion policy and timings for one render pass.
#[derive(Clone, Copy)]
pub(crate) struct Motion {
    pub fast: Duration,
    pub menu: Duration,
    pub base: Duration,
    pub reduced: bool,
}

impl Motion {
    pub(crate) fn from_app(cx: &App) -> Self {
        let config = MotionConfig::global(cx);
        Self {
            fast: config.fast,
            menu: config.menu,
            base: config.base,
            reduced: cx.reduce_motion(),
        }
    }
}

/// Schedules the next frame while a transition is still moving.
#[allow(clippy::disallowed_methods)]
pub(crate) fn request_frame(window: &mut Window, animating: bool) {
    if animating {
        window.request_animation_frame();
    }
}

/// A finite value transition shared by manual component animations.
///
/// Components keep only their own visual values (a check progress, a pane width, a
/// rect); the transition owns retargeting, reduced motion, zero durations and frame
/// scheduling. It does not impose an easing: callers pass the curve that fits the
/// value they animate.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Transition {
    from: f32,
    to: f32,
    at: Instant,
}

impl Transition {
    pub(crate) fn new(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            at: Instant::now(),
        }
    }

    pub(crate) fn value_at(&self, now: Instant, duration: Duration, easing: fn(f32) -> f32) -> f32 {
        if self.from == self.to {
            return self.to;
        }
        let total = duration.as_secs_f32();
        if total <= 0. {
            return self.to;
        }
        let t = (now.saturating_duration_since(self.at).as_secs_f32() / total).clamp(0., 1.);
        self.from + (self.to - self.from) * easing(t)
    }

    pub(crate) fn animating(&self, now: Instant, duration: Duration) -> bool {
        self.from != self.to && now.saturating_duration_since(self.at) < duration
    }

    /// Advances toward `target`, preserving the current value when the target changes.
    pub(crate) fn update(
        &mut self,
        target: f32,
        duration: Duration,
        easing: fn(f32) -> f32,
        now: Instant,
        reduced: bool,
    ) -> (f32, bool) {
        if reduced || duration.is_zero() {
            self.snap(target, now);
            return (target, false);
        }
        if self.to != target {
            self.from = self.value_at(now, duration, easing);
            self.to = target;
            self.at = now;
        }
        let value = self.value_at(now, duration, easing);
        (value, self.animating(now, duration))
    }

    pub(crate) fn snap(&mut self, value: f32, now: Instant) {
        self.from = value;
        self.to = value;
        self.at = now;
    }

    /// Starts a fresh linear progress transition from `from` to `to`.
    pub(crate) fn restart(&mut self, from: f32, to: f32, now: Instant) {
        self.from = from;
        self.to = to;
        self.at = now;
    }

    /// Samples a restarted progress transition as a linear value.
    pub(crate) fn progress(
        &mut self,
        now: Instant,
        duration: Duration,
        reduced: bool,
    ) -> (f32, bool) {
        if reduced || duration.is_zero() {
            self.from = self.to;
            self.at = now;
            return (self.to, false);
        }
        (
            self.value_at(now, duration, linear),
            self.animating(now, duration),
        )
    }
}

/// How far a control is pressed, 0 at rest to 1 fully pressed.
///
/// Presses shrink over `fast` and release softly over `base`. Keyboard
/// activation has no release event, so it releases after the press-in finishes.
#[derive(Clone, Copy)]
pub(crate) struct PressState {
    down: bool,
    from: f32,
    to: f32,
    at: Instant,
    auto_release: bool,
    fast: Duration,
    base: Duration,
}

impl PressState {
    pub(crate) fn new() -> Self {
        Self::from_config(MotionConfig::default())
    }

    pub(crate) fn from_config(config: MotionConfig) -> Self {
        Self {
            down: false,
            from: 0.,
            to: 0.,
            at: Instant::now(),
            auto_release: false,
            fast: config.fast,
            base: config.base,
        }
    }

    pub(crate) fn set_durations(&mut self, fast: Duration, base: Duration) {
        self.fast = fast;
        self.base = base;
    }

    pub(crate) fn rest(&mut self, now: Instant) {
        self.down = false;
        self.from = 0.;
        self.to = 0.;
        self.at = now;
        self.auto_release = false;
    }

    fn duration(&self) -> Duration {
        if self.down { self.fast } else { self.base }
    }

    pub(crate) fn amount(&self, now: Instant) -> f32 {
        if self.from == self.to {
            return self.to;
        }
        let elapsed = now.saturating_duration_since(self.at).as_secs_f32();
        let duration = self.duration().as_secs_f32();
        if duration <= 0. {
            return self.to;
        }
        let t = (elapsed / duration).clamp(0., 1.);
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

    /// Advances the press for this frame. Reduced motion rests immediately.
    pub(crate) fn update(&mut self, now: Instant, reduced: bool) -> (f32, bool) {
        if reduced {
            self.rest(now);
            return (0., false);
        }
        self.advance(now);
        (self.amount(now), self.animating(now))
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
        if self.down && self.auto_release && now.saturating_duration_since(self.at) >= self.fast {
            let current = self.amount(now);
            self.down = false;
            self.from = current;
            self.to = 0.;
            self.at = now;
            self.auto_release = false;
        }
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
    fn motion_config_defaults_match_the_timing_tokens() {
        let config = MotionConfig::default();
        assert_eq!(config.fast, FAST);
        assert_eq!(config.menu, MENU);
        assert_eq!(config.base, BASE);
    }

    #[test]
    fn transition_retargets_from_the_current_value() {
        let start = Instant::now();
        let mut transition = Transition::new(0.);
        let (value, animating) = transition.update(1., FAST, linear, start, false);
        assert_eq!(value, 0.);
        assert!(animating);

        let mid = start + FAST / 2;
        let (value, animating) = transition.update(0., FAST, linear, mid, false);
        assert!((value - 0.5).abs() < 1e-4);
        assert!(animating);
        assert!((transition.value_at(mid, FAST, linear) - 0.5).abs() < 1e-4);

        let done = mid + FAST;
        let (value, animating) = transition.update(0., FAST, linear, done, false);
        assert_eq!(value, 0.);
        assert!(!animating);
    }

    #[test]
    fn reduced_motion_snaps_without_animating() {
        let start = Instant::now();
        let mut transition = Transition::new(0.);
        let (value, animating) = transition.update(1., FAST, ease_out, start, true);
        assert_eq!(value, 1.);
        assert!(!animating);
        assert!(!transition.animating(start, FAST));
    }

    #[test]
    fn press_state_uses_custom_durations() {
        let start = Instant::now();
        let config = MotionConfig {
            fast: Duration::from_millis(20),
            base: Duration::from_millis(40),
            ..MotionConfig::default()
        };
        let mut state = PressState::from_config(config);
        state.start(start, false);
        let (_, animating) = state.update(start + config.fast, false);
        assert!(!animating);
        state.release(start + config.fast);
        let (_, animating) = state.update(start + config.fast + Duration::from_millis(10), false);
        assert!(animating);
        let (_, animating) = state.update(start + config.fast + config.base, false);
        assert!(!animating);
    }

    #[test]
    fn press_state_rests_under_reduced_motion() {
        let start = Instant::now();
        let mut state = PressState::new();
        state.start(start, false);
        let (amount, animating) = state.update(start, true);
        assert_eq!(amount, 0.);
        assert!(!animating);
    }
}
