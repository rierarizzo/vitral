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

/// Thickness of the accent indicator bar, shared by navigation rows and ComboBox items.
pub(crate) const INDICATOR_THICKNESS: f32 = 3.;
/// Length of the indicator bar centered on its row.
pub(crate) const INDICATOR_LENGTH: f32 = 16.;
/// Corner radius of the indicator bar.
pub(crate) const INDICATOR_RADIUS: f32 = 2.;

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

/// The accent mark between two positions along one axis at linear progress `t`.
/// `axis_len` clamps the mark inside the track.
#[allow(clippy::too_many_arguments)]
pub(crate) fn slide_rect(
    from_start: f32,
    from_len: f32,
    to_start: f32,
    to_len: f32,
    axis_len: f32,
    t: f32,
) -> (f32, f32) {
    if axis_len <= 0. {
        return (0., 0.);
    }
    let eased = motion::ease_out_soft(t.clamp(0., 1.));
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

/// The single accent bar that slides between selectable items.
pub(crate) struct IndicatorState {
    selected: Option<usize>,
    from_start: f32,
    from_len: f32,
    to_start: f32,
    to_len: f32,
    transition: motion::Transition,
}

impl IndicatorState {
    pub(crate) fn new(target: Option<(usize, f32, f32)>) -> Self {
        let (selected, start, len) = target
            .map(|(ix, start, len)| (Some(ix), start, len))
            .unwrap_or((None, 0., 0.));
        Self {
            selected,
            from_start: start,
            from_len: len,
            to_start: start,
            to_len: len,
            transition: motion::Transition::new(1.),
        }
    }

    /// Advances the shared slide animation toward `target`.
    pub(crate) fn advance(
        &mut self,
        target: Option<(usize, f32, f32)>,
        axis_len: f32,
        now: Instant,
        reduce_motion: bool,
        duration: Duration,
    ) -> (Option<(f32, f32)>, bool) {
        let target_idx = target.map(|(ix, _, _)| ix);
        let selection_changed = self.selected != target_idx;
        if selection_changed {
            match target {
                Some((ix, start, len)) => {
                    if self.selected.is_some() && self.to_len > 0. {
                        let t = if self.transition.animating(now, duration) {
                            self.transition.value_at(now, duration, motion::linear)
                        } else {
                            1.
                        };
                        let (current_start, current_len) = slide_rect(
                            self.from_start,
                            self.from_len,
                            self.to_start,
                            self.to_len,
                            axis_len,
                            t,
                        );
                        self.from_start = current_start;
                        self.from_len = current_len;
                    } else {
                        self.from_start = start;
                        self.from_len = len;
                    }
                    self.selected = Some(ix);
                    self.to_start = start;
                    self.to_len = len;
                    self.transition.restart(0., 1., now);
                }
                None => {
                    self.selected = None;
                }
            }
        } else if let Some((_, start, len)) = target {
            // Same selection: layout geometry moved, so shift the whole slide
            // path with the row instead of restarting its transition.
            let delta_start = start - self.to_start;
            let delta_len = len - self.to_len;
            if delta_start.abs() > 0.01 || delta_len.abs() > 0.01 {
                self.from_start += delta_start;
                self.to_start = start;
                self.from_len += delta_len;
                self.to_len = len;
            }
        }
        if self.selected.is_none() {
            return (None, false);
        }
        let moving = (self.from_start - self.to_start).abs() > 0.01
            || (self.from_len - self.to_len).abs() > 0.01;
        if !moving {
            return (Some((self.to_start, self.to_len)), false);
        }
        let (t, animating) = self.transition.progress(now, duration, reduce_motion);
        if !animating {
            self.from_start = self.to_start;
            self.from_len = self.to_len;
            return (Some((self.to_start, self.to_len)), false);
        }
        let rect = slide_rect(
            self.from_start,
            self.from_len,
            self.to_start,
            self.to_len,
            axis_len,
            t,
        );
        (Some(rect), true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slide_works_horizontally_and_vertically() {
        let horizontal = slide_rect(0., 16., 300., 16., 400., 1.);
        assert!((horizontal.0 - 300.).abs() < 1e-4 && (horizontal.1 - 16.).abs() < 1e-4);
        let vertical = slide_rect(12., 16., 212., 16., 300., 1.);
        assert!((vertical.0 - 212.).abs() < 1e-4 && (vertical.1 - 16.).abs() < 1e-4);
        let mid = slide_rect(0., 16., 212., 16., 300., 0.5);
        assert!(mid.0 > 0. && mid.0 < 212. && mid.1 > 16.);
    }

    #[test]
    fn the_indicator_slides_and_stretches_between_items() {
        let at = Instant::now();
        let mut state = IndicatorState::new(Some((0, 12., INDICATOR_LENGTH)));
        let target = Some((2, 200., INDICATOR_LENGTH));
        assert_eq!(
            state.advance(target, 300., at, false, motion::BASE),
            (Some((12., INDICATOR_LENGTH)), true)
        );
        let (start, len) = state
            .advance(target, 300., at + motion::BASE / 2, false, motion::BASE)
            .0
            .unwrap();
        assert!(start > 12. && start < 200.);
        assert!(len > INDICATOR_LENGTH);
        assert_eq!(
            state.advance(target, 300., at + motion::BASE, false, motion::BASE),
            (Some((200., INDICATOR_LENGTH)), false)
        );
    }

    #[test]
    fn the_indicator_snaps_when_motion_is_reduced() {
        let at = Instant::now();
        let mut state = IndicatorState::new(Some((0, 12., INDICATOR_LENGTH)));
        assert_eq!(
            state.advance(
                Some((1, 100., INDICATOR_LENGTH)),
                300.,
                at,
                true,
                motion::BASE
            ),
            (Some((100., INDICATOR_LENGTH)), false)
        );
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
