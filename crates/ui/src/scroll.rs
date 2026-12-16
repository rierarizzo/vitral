//! Shared smooth scrolling helpers for Vitral's GPUI components.
//!
//! GPUI scrolls natively on wheel events. Vitral adds a critically damped
//! spring on top of `ScrollHandle`, shared by the gallery, navigation pane,
//! lists and menus. The behaviour is global: apps configure it once with
//! [`scroll::set_config`](crate::scroll::set_config).

use std::time::{Duration, Instant};

use gpui::{App, Global, Pixels, ScrollEvent, ScrollHandle, Window, point, px};

/// How strongly the spring pulls toward the target, relative to `duration`.
///
/// With the default duration (200 ms), `omega * duration = 8` settles the
/// spring to 99.7% of the wheel delta by the end of the configured duration.
const SPRING_SPEED: f32 = 8.;
/// Avoid a huge catch-up jump after a stalled frame or a suspended window.
const MAX_FRAME_TIME: f32 = 0.05;
/// Snap the final sub-pixel movement so the window can go idle.
const SETTLE_DISTANCE: f32 = 0.25;
const SETTLE_VELOCITY: f32 = 4.;

/// Global smooth-scrolling behavior for Vitral components.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrollConfig {
    /// Whether wheel scrolling is smoothed. When false, GPUI scrolls natively.
    pub enabled: bool,
    /// Approximate time for a wheel step to settle.
    pub duration: Duration,
}

impl Default for ScrollConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            duration: Duration::from_millis(200),
        }
    }
}

impl Global for ScrollConfig {}

impl ScrollConfig {
    /// The active configuration, or the default when the app never set one.
    pub fn global(cx: &App) -> Self {
        cx.try_global::<Self>().cloned().unwrap_or_default()
    }
}

/// Installs the default smooth-scrolling configuration.
pub fn init(cx: &mut App) {
    cx.set_global(ScrollConfig::default());
}

/// Replaces the global smooth-scrolling configuration and refreshes open windows.
pub fn set_config(cx: &mut App, config: ScrollConfig) {
    cx.set_global(config);
    cx.refresh_windows();
}

/// Enables or disables smooth wheel scrolling without changing its duration.
pub fn set_enabled(cx: &mut App, enabled: bool) {
    let mut config = ScrollConfig::global(cx);
    config.enabled = enabled;
    cx.set_global(config);
    cx.refresh_windows();
}

/// Per-viewport spring state. Keep one alongside the viewport's
/// [`ScrollHandle`].
#[derive(Default)]
pub struct SmoothScroll {
    /// Where wheel input says the viewport should rest.
    target: Pixels,
    /// Where the viewport is drawn right now.
    visual: Pixels,
    /// Current velocity in pixels per second, in scroll-offset space.
    velocity: f32,
    /// Whether a spring is still trying to reach `target`.
    active: bool,
    /// Timestamp of the previous rendered frame, for frame-rate independence.
    last_frame: Option<Instant>,
}

impl SmoothScroll {
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears the motion and returns to rest at `offset`, for a new page or document.
    pub fn reset(&mut self) {
        self.settle(px(0.));
    }

    fn settle(&mut self, offset: Pixels) {
        self.target = offset;
        self.visual = offset;
        self.velocity = 0.;
        self.active = false;
        self.last_frame = None;
    }

    /// Feeds a wheel event into the spring. Returns true when the target moved,
    /// in which case the caller should redraw the owning view.
    pub fn on_wheel(
        &mut self,
        handle: &ScrollHandle,
        event: &ScrollEvent,
        window: &Window,
        cx: &mut App,
    ) -> bool {
        let config = ScrollConfig::global(cx);
        if !config.enabled || config.duration.is_zero() || cx.reduce_motion() {
            return false;
        }
        let delta = event.delta.pixel_delta(window.line_height());
        if delta.y == px(0.) {
            return false;
        }
        let max = handle.max_offset().y.max(px(0.));
        let target = (self.target + delta.y).clamp(-max, px(0.));
        // Undo GPUI's instant wheel step; the spring owns the movement from here.
        handle.set_offset(point(px(0.), self.visual));
        if target == self.target {
            return false;
        }
        self.target = target;
        self.active = true;
        if self.last_frame.is_none() {
            self.last_frame = Some(Instant::now());
        }
        true
    }

    /// Advances an active spring and writes the offset to the scroll handle.
    /// Call during render; it requests the next animation frame while running.
    #[allow(clippy::disallowed_methods)]
    pub fn advance(&mut self, handle: &ScrollHandle, window: &mut Window, cx: &mut App) {
        let config = ScrollConfig::global(cx);
        let max = handle.max_offset().y.max(px(0.));
        if !config.enabled || cx.reduce_motion() || config.duration.is_zero() {
            self.settle(handle.offset().y);
            return;
        }
        if !self.active {
            // Follow native scrolling or programmatic scroll_to_item calls.
            self.settle(handle.offset().y);
            return;
        }
        if was_scrolled_externally(handle, self.visual) {
            // Keyboard, scrollbar or programmatic scrolling took over mid-motion.
            self.settle(handle.offset().y);
            return;
        }

        self.target = self.target.clamp(-max, px(0.));
        let now = Instant::now();
        let dt = self
            .last_frame
            .map(|last| {
                now.saturating_duration_since(last)
                    .as_secs_f32()
                    .min(MAX_FRAME_TIME)
            })
            .unwrap_or(0.);
        self.last_frame = Some(now);

        let omega = SPRING_SPEED / config.duration.as_secs_f32();
        let (next_visual, next_velocity) =
            spring_step(self.visual, self.target, self.velocity, omega, dt);
        let settled = (next_visual - self.target).as_f32().abs() < SETTLE_DISTANCE
            && next_velocity.abs() < SETTLE_VELOCITY;
        if settled {
            let target = self.target.clamp(-max, px(0.));
            self.settle(target);
            handle.set_offset(point(px(0.), target));
        } else {
            self.visual = next_visual.clamp(-max, px(0.));
            self.velocity = next_velocity;
            handle.set_offset(point(px(0.), self.visual));
            window.request_animation_frame();
        }
    }
}

/// Whether the handle moved somewhere the spring did not write.
fn was_scrolled_externally(handle: &ScrollHandle, visual: Pixels) -> bool {
    handle.offset().y != visual
}

/// One analytic step of a critically damped spring.
///
/// With zero initial velocity this starts gently and lands without overshoot;
/// unlike a fixed-duration tween, adding another wheel delta while moving keeps
/// the current position and velocity continuous.
fn spring_step(
    visual: Pixels,
    target: Pixels,
    velocity: f32,
    omega: f32,
    dt: f32,
) -> (Pixels, f32) {
    if dt <= 0. || omega <= 0. {
        return (visual, velocity);
    }
    let displacement = (visual - target).as_f32();
    let slope = velocity + omega * displacement;
    let decay = (-omega * dt).exp();
    let next_visual = target.as_f32() + (displacement + slope * dt) * decay;
    let next_velocity = (velocity - omega * slope * dt) * decay;
    (px(next_visual), next_velocity)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrolling_is_smooth_by_default() {
        let config = ScrollConfig::default();
        assert!(config.enabled);
        assert_eq!(config.duration, Duration::from_millis(200));
    }

    #[test]
    fn spring_reaches_the_target_without_overshoot() {
        let target = px(-120.);
        let mut visual = px(0.);
        let mut velocity = 0.;
        let omega = SPRING_SPEED / ScrollConfig::default().duration.as_secs_f32();
        let mut previous = visual;
        for _ in 0..60 {
            let (next, next_velocity) = spring_step(visual, target, velocity, omega, 1. / 120.);
            visual = next;
            velocity = next_velocity;
            assert!(visual <= previous);
            assert!(visual >= target);
            previous = visual;
        }
        assert!((visual - target).as_f32().abs() < 0.25);
        assert!(velocity.abs() < SETTLE_VELOCITY);
    }

    #[test]
    fn spring_is_frame_rate_independent() {
        let omega = SPRING_SPEED / ScrollConfig::default().duration.as_secs_f32();
        let mut slow = (px(0.), 0.);
        let mut fast = (px(0.), 0.);
        for _ in 0..60 {
            slow = spring_step(slow.0, px(-100.), slow.1, omega, 1. / 120.);
        }
        for _ in 0..30 {
            fast = spring_step(fast.0, px(-100.), fast.1, omega, 1. / 60.);
        }
        assert!((slow.0 - fast.0).as_f32().abs() < 0.5);
        assert!((slow.1 - fast.1).abs() < 5.);
    }

    #[test]
    fn adding_wheel_input_keeps_velocity_continuous() {
        let omega = SPRING_SPEED / ScrollConfig::default().duration.as_secs_f32();
        let (first_x, first_v) = spring_step(px(0.), px(-60.), 0., omega, 1. / 120.);
        let (second_x, second_v) = spring_step(first_x, px(-120.), first_v, omega, 1. / 120.);
        assert!(first_x < px(0.));
        assert!(second_x < first_x);
        assert!(first_v < 0.);
        assert!(second_v < first_v);
        assert!(second_x - first_x < first_x);
    }

    #[test]
    fn an_external_scroll_cancels_the_spring() {
        let handle = ScrollHandle::new();
        handle.set_offset(point(px(0.), px(-40.)));
        let mut scroll = SmoothScroll::new();
        scroll.visual = px(-10.);
        assert!(was_scrolled_externally(&handle, scroll.visual));
        scroll.visual = handle.offset().y;
        assert!(!was_scrolled_externally(&handle, scroll.visual));
    }
}
