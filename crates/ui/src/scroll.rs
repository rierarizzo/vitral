//! Shared smooth scrolling helpers for Vitral's GPUI components.
//!
//! GPUI scrolls natively on wheel events. Vitral adds a small wheel tween on
//! top of `ScrollHandle`, shared by the gallery, navigation pane and menus.
//! The behaviour is global: apps configure it once with
//! [`scroll::set_config`](crate::scroll::set_config).

use std::time::{Duration, Instant};

use gpui::{App, Global, Pixels, ScrollEvent, ScrollHandle, Window, point, px};

use crate::motion;

/// Global smooth-scrolling behavior for Vitral components.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrollConfig {
    /// Whether wheel scrolling is eased. When false, GPUI scrolls natively.
    pub enabled: bool,
    /// Duration of the wheel tween.
    pub duration: Duration,
}

impl Default for ScrollConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            duration: motion::BASE,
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

/// Replaces the global smooth-scrolling configuration.
pub fn set_config(cx: &mut App, config: ScrollConfig) {
    cx.set_global(config);
}

/// Enables or disables smooth wheel scrolling without changing its duration.
pub fn set_enabled(cx: &mut App, enabled: bool) {
    let mut config = ScrollConfig::global(cx);
    config.enabled = enabled;
    cx.set_global(config);
}

struct ScrollTween {
    from: Pixels,
    to: Pixels,
    at: Instant,
}

/// Per-viewport wheel tween state. Keep one alongside the viewport's
/// [`ScrollHandle`].
#[derive(Default)]
pub struct SmoothScroll {
    target: Pixels,
    visual: Pixels,
    tween: Option<ScrollTween>,
}

impl SmoothScroll {
    pub fn new() -> Self {
        Self::default()
    }

    /// Clears the tween and returns to the top, for a new page or document.
    pub fn reset(&mut self) {
        self.target = px(0.);
        self.visual = px(0.);
        self.tween = None;
    }

    /// Feeds a wheel event into the tween. Returns true when the tween started
    /// or moved, in which case the caller should request an animation frame.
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
        // Undo GPUI's instant wheel step; the tween applies the movement.
        handle.set_offset(point(px(0.), self.visual));
        if target == self.target {
            return false;
        }
        self.target = target;
        self.tween = Some(ScrollTween {
            from: self.visual,
            to: target,
            at: Instant::now(),
        });
        true
    }

    /// Advances an active tween and writes the offset to the scroll handle.
    /// Call during render; it requests the next animation frame while running.
    pub fn advance(&mut self, handle: &ScrollHandle, window: &mut Window, cx: &mut App) {
        let config = ScrollConfig::global(cx);
        let max = handle.max_offset().y.max(px(0.));
        if !config.enabled || cx.reduce_motion() || config.duration.is_zero() {
            self.tween = None;
            self.visual = handle.offset().y;
            self.target = self.visual;
            return;
        }
        if self.tween.is_none() {
            // Follow native scrolling or programmatic scroll_to_item calls.
            self.visual = handle.offset().y;
            self.target = self.visual;
            return;
        }
        if was_scrolled_externally(handle, self.visual) {
            // Keyboard, scrollbar or programmatic scrolling took over mid-tween.
            self.tween = None;
            self.visual = handle.offset().y;
            self.target = self.visual;
            return;
        }
        let tween = self.tween.as_ref().expect("tween checked above");
        let t = tween.at.elapsed().as_secs_f32() / config.duration.as_secs_f32();
        let visual = scroll_step(tween.from, tween.to, t, max);
        let finished = t >= 1.;
        let to = tween.to;
        self.visual = visual;
        handle.set_offset(point(px(0.), visual));
        if finished {
            self.tween = None;
            self.target = visual;
        } else {
            self.target = to;
            window.request_animation_frame();
        }
    }
}

/// Whether the handle moved somewhere the tween did not write.
fn was_scrolled_externally(handle: &ScrollHandle, visual: Pixels) -> bool {
    handle.offset().y != visual
}

/// The eased scroll offset between `from` and `to`, clamped to the content.
fn scroll_step(from: Pixels, to: Pixels, t: f32, max: Pixels) -> Pixels {
    let t = t.clamp(0., 1.);
    (from + (to - from) * motion::ease_out_soft(t)).clamp(-max, px(0.))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrolling_is_smooth_by_default() {
        let config = ScrollConfig::default();
        assert!(config.enabled);
        assert_eq!(config.duration, motion::BASE);
    }

    #[test]
    fn scroll_step_lands_at_the_clamped_target() {
        let max = px(80.);
        assert_eq!(scroll_step(px(0.), px(-100.), 0., max), px(0.));
        assert_eq!(scroll_step(px(0.), px(-100.), 1., max), px(-80.));
        assert_eq!(scroll_step(px(-70.), px(-100.), 1., max), px(-80.));
        assert!(scroll_step(px(0.), px(-100.), 0.5, px(200.)) < px(0.));
        assert!(scroll_step(px(0.), px(-100.), 0.5, px(200.)) > px(-100.));
    }

    #[test]
    fn an_external_scroll_cancels_the_tween() {
        let handle = ScrollHandle::new();
        handle.set_offset(point(px(0.), px(-40.)));
        let mut scroll = SmoothScroll::new();
        scroll.visual = px(-10.);
        assert!(was_scrolled_externally(&handle, scroll.visual));
        scroll.tween = Some(ScrollTween {
            from: px(0.),
            to: px(-80.),
            at: Instant::now(),
        });
        scroll.visual = handle.offset().y;
        assert!(!was_scrolled_externally(&handle, scroll.visual));
    }
}
