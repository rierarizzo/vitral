//! Transition timings for Vitral.
//!
//! Animations use GPUI's [`Animation`], which advances by elapsed time: a 150 ms animation
//! lasts 150 ms on a 60 Hz or a 240 Hz display, it just draws more frames on the faster
//! one. Frames are requested only while an animation plays, so an idle window draws
//! nothing. Defaults follow Fluent 2 motion tokens: decelerate curves for entering
//! surfaces, accelerate for exits, and easy-ease for in-place state changes. [`App::set_reduce_motion`](gpui::App::set_reduce_motion) is the single switch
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

/// A control changing state in place: a switch thumb, a check mark. Fluent `durationFast`.
pub const FAST: Duration = Duration::from_millis(150);
/// A menu, flyout or tooltip appearing. WinUI's `MenuPopupThemeTransition`
/// unfolds menus over 250 ms (`s_OpenDuration`).
pub const MENU: Duration = Duration::from_millis(250);
/// WinUI menu opacity fade (`s_OpacityChangeDuration` = 83 ms).
pub const MENU_FADE: Duration = Duration::from_millis(83);
/// A surface entering or moving: a dialog, a pane, a page. Fluent `durationNormal`.
pub const BASE: Duration = Duration::from_millis(200);

/// Global animation timings for Vitral components.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MotionConfig {
    /// In-place control changes, like a check mark or switch thumb.
    pub fast: Duration,
    /// Menus, popups and tooltips appearing.
    pub menu: Duration,
    /// Menu opacity fade, including the slide-down title-bar menu.
    pub menu_fade: Duration,
    /// Surfaces entering or moving: dialogs, panes, pages.
    pub base: Duration,
}

impl Default for MotionConfig {
    fn default() -> Self {
        Self {
            fast: FAST,
            menu: MENU,
            menu_fade: MENU_FADE,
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

    pub fn enter_animation(&self) -> Animation {
        Animation::new(self.base).with_easing(ease_out_soft)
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

/// Evaluates a cubic Bezier easing curve at horizontal progress `x`.
///
/// The curves below are the exact Fluent 2 `curve*` tokens; solving `x(t) = x`
/// by bisection keeps them frame-rate independent and monotonic.
fn cubic_bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let x = x.clamp(0., 1.);
    if x <= 0. {
        return 0.;
    }
    if x >= 1. {
        return 1.;
    }
    let component = |t: f32, p1: f32, p2: f32| {
        let mt = 1. - t;
        3. * mt * mt * t * p1 + 3. * mt * t * t * p2 + t * t * t
    };
    let mut low = 0.;
    let mut high = 1.;
    for _ in 0..16 {
        let mid = (low + high) / 2.;
        if component(mid, x1, x2) < x {
            low = mid;
        } else {
            high = mid;
        }
    }
    component((low + high) / 2., y1, y2).clamp(0., 1.)
}

/// Fluent 2 `curveDecelerateMid`: fast out, slow in for controls entering or settling.
pub fn ease_out(t: f32) -> f32 {
    cubic_bezier(t, 0., 0., 0., 1.)
}

/// Fluent 2 `curveDecelerateMax`: a softer deceleration for large surfaces and panes.
pub fn ease_out_soft(t: f32) -> f32 {
    cubic_bezier(t, 0.1, 0.9, 0.2, 1.)
}

/// Fluent 2 `curveAccelerateMid`: slow out, fast in for surfaces exiting the screen.
pub fn ease_in(t: f32) -> f32 {
    cubic_bezier(t, 1., 0., 1., 1.)
}

/// Fluent 2 `curveEasyEase`: symmetric in-place state changes like checks and thumbs.
pub fn ease_in_out(t: f32) -> f32 {
    cubic_bezier(t, 0.33, 0., 0.67, 1.)
}

/// WinUI SplitView/NavigationView pane curve: `cubic-bezier(0, 0.35, 0.15, 1)`.
pub fn ease_pane(t: f32) -> f32 {
    cubic_bezier(t, 0.0, 0.35, 0.15, 1.)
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
    pub menu_fade: Duration,
    pub base: Duration,
    pub reduced: bool,
}

impl Motion {
    pub(crate) fn from_app(cx: &App) -> Self {
        let config = MotionConfig::global(cx);
        Self {
            fast: config.fast,
            menu: config.menu,
            menu_fade: config.menu_fade,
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
    duration: Duration,
    easing: fn(f32) -> f32,
}

impl Transition {
    pub(crate) fn new(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            at: Instant::now(),
            duration: Duration::ZERO,
            easing: ease_out,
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
            let previous_duration = if self.duration.is_zero() {
                duration
            } else {
                self.duration
            };
            let previous_easing = if self.duration.is_zero() {
                easing
            } else {
                self.easing
            };
            self.from = self.value_at(now, previous_duration, previous_easing);
            self.to = target;
            self.at = now;
        }
        self.duration = duration;
        self.easing = easing;
        let value = self.value_at(now, duration, easing);
        (value, self.animating(now, duration))
    }

    pub(crate) fn snap(&mut self, value: f32, now: Instant) {
        self.from = value;
        self.to = value;
        self.at = now;
        self.duration = Duration::ZERO;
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
    fn easing_follows_fluent_curves() {
        assert_eq!(ease_out(0.), 0.);
        assert_eq!(ease_out(1.), 1.);
        assert!(ease_out(0.5) > 0.5);
        assert!(ease_out(0.5) < 1.);
        assert!(ease_out_soft(0.5) > 0.5);
        assert!(ease_in(0.5) < 0.5);
        assert!((ease_in_out(0.5) - 0.5).abs() < 0.01);
        for curve in [ease_out, ease_out_soft, ease_in, ease_in_out, ease_pane] {
            let mut previous = 0.;
            for step in 0..=20 {
                let value = curve(step as f32 / 20.);
                assert!(value >= previous - 1e-4, "curve must be monotonic");
                assert!((0. ..=1.).contains(&value));
                previous = value;
            }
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
        assert_eq!(config.menu_fade, MENU_FADE);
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
    fn retargeting_uses_the_previous_curve() {
        let start = Instant::now();
        let mut transition = Transition::new(0.);
        transition.update(1., Duration::from_millis(100), ease_in_out, start, false);
        let half = start + Duration::from_millis(50);
        let (value, animating) =
            transition.update(0., Duration::from_millis(50), ease_in, half, false);
        assert!((value - 0.5).abs() < 0.02);
        assert!(animating);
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
