//! Shared selection-indicator motion for tabs and navigation items.
//!
//! WinUI keeps two in-place indicator behaviours under internal names:
//! same-level `PlayIndicatorAnimations` (the accent mark travels and stretches
//! between items) and non-same-level `PlayIndicatorNonSameLevelAnimations`
//! (each item's mark fades/grows in place). Vitral exposes them as
//! [`SelectionIndicatorAnimation::Slide`] and
//! [`SelectionIndicatorAnimation::Fade`]; both are axis-agnostic, so a tab bar
//! can use them horizontally and a navigation pane vertically.

use std::time::{Duration, Instant};

use crate::motion;

/// How the selected indicator travels from the old item to the new one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[doc(alias = "PlayIndicatorAnimations")]
#[doc(alias = "PlayIndicatorNonSameLevelAnimations")]
pub enum SelectionIndicatorAnimation {
    /// WinUI's same-level indicator: one accent mark travels along the axis,
    /// stretching slightly mid-flight before settling on the destination.
    #[default]
    Slide,
    /// WinUI's non-same-level/in-place indicator: the old mark fades out where
    /// it is and the new mark fades in where it lands.
    Fade,
}

/// The accent mark between two positions along one axis at `now`.
/// `axis_len` clamps the mark inside the track.
#[allow(clippy::too_many_arguments)]
pub(crate) fn slide_rect(
    from_start: f32,
    from_len: f32,
    to_start: f32,
    to_len: f32,
    at: Instant,
    now: Instant,
    axis_len: f32,
    duration: Duration,
) -> (f32, f32) {
    if axis_len <= 0. {
        return (0., 0.);
    }
    let elapsed = now.saturating_duration_since(at).as_secs_f32();
    let total = duration.as_secs_f32();
    let t = if total <= 0. {
        1.
    } else {
        (elapsed / total).clamp(0., 1.)
    };
    let eased = motion::ease_out_soft(t);
    let from_center = from_start + from_len / 2.;
    let to_center = to_start + to_len / 2.;
    let center = from_center + (to_center - from_center) * eased;
    let base_len = from_len + (to_len - from_len) * eased;
    let travel = (to_center - from_center).abs();
    let bulge = (travel * 0.12).clamp(0., 6.) * (eased * std::f32::consts::PI).sin();
    let len = (base_len + bulge).min(axis_len);
    let half = len / 2.;
    let center = center.clamp(half, (axis_len - half).max(half));
    (center - half, len)
}

/// How present item `ix` is at `progress` during an in-place fade.
pub(crate) fn fade_amount(
    ix: usize,
    selected: usize,
    previous: Option<usize>,
    progress: f32,
) -> f32 {
    if ix == selected {
        progress.clamp(0., 1.)
    } else if previous == Some(ix) {
        (1. - progress).clamp(0., 1.)
    } else {
        0.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slide_works_horizontally_and_vertically() {
        let at = Instant::now();
        let horizontal = slide_rect(
            0.,
            16.,
            300.,
            16.,
            at,
            at + motion::BASE,
            400.,
            motion::BASE,
        );
        assert!((horizontal.0 - 300.).abs() < 1e-4 && (horizontal.1 - 16.).abs() < 1e-4);
        let vertical = slide_rect(
            12.,
            16.,
            212.,
            16.,
            at,
            at + motion::BASE,
            300.,
            motion::BASE,
        );
        assert!((vertical.0 - 212.).abs() < 1e-4 && (vertical.1 - 16.).abs() < 1e-4);
        let mid = slide_rect(
            0.,
            16.,
            212.,
            16.,
            at,
            at + motion::BASE / 2,
            300.,
            motion::BASE,
        );
        assert!(mid.0 > 0. && mid.0 < 212. && mid.1 > 16.);
    }

    #[test]
    fn fade_crossfades_the_old_and_new_items() {
        assert_eq!(fade_amount(0, 1, Some(0), 0.), 1.);
        assert_eq!(fade_amount(1, 1, Some(0), 0.), 0.);
        assert_eq!(fade_amount(0, 1, Some(0), 0.5), 0.5);
        assert_eq!(fade_amount(1, 1, Some(0), 0.5), 0.5);
        assert_eq!(fade_amount(1, 1, Some(0), 1.), 1.);
    }
}
