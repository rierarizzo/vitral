//! Layout spacing tokens aligned with Fluent 2's global spacing ramp.
//!
//! Fluent's ramp is built on a 4 px base. The 2, 6 and 10 px steps exist to align
//! icons and optical nudges with that grid; they are not general-purpose spacing.
//! Use these tokens for page, section and stack spacing in apps and for the outer
//! spacing of controls. A control's own internal geometry can keep a literal
//! where the design calls for an optical adjustment.
//!
//! App-facing layout APIs ([`crate::layout`] and [`crate::patterns`]) take
//! [`Space`] instead of raw pixels, so callers can only use the composition
//! steps of the ramp and never the optical nudges.
//!
//! ```no_run
//! use vitral_ui::prelude::*;
//!
//! let _stack = StackPanel::vertical()
//!     .spacing(Space::M)
//!     .child(TextBlock::new("Item"));
//! ```

use gpui::{Pixels, px};

/// The Fluent 2 spacing ramp, matching `spacingHorizontal*` / `spacingVertical*`.
pub const NONE: Pixels = px(0.);
/// `XXS`: 2 px. Icon alignment and hairline gaps.
pub const XXS: Pixels = px(2.);
/// `XS`: 4 px.
pub const XS: Pixels = px(4.);
/// `SNudge`: 6 px. Optical nudge for icons or compact controls.
pub const S_NUDGE: Pixels = px(6.);
/// `S`: 8 px.
pub const S: Pixels = px(8.);
/// `MNudge`: 10 px. Optical nudge between compact elements.
pub const M_NUDGE: Pixels = px(10.);
/// `M`: 12 px. The default gap inside a group and between content areas.
pub const M: Pixels = px(12.);
/// `L`: 16 px. The default gap between groups and from a surface edge to text.
pub const L: Pixels = px(16.);
/// `XL`: 20 px.
pub const XL: Pixels = px(20.);
/// `XXL`: 24 px. Desktop page padding and section separation.
pub const XXL: Pixels = px(24.);
/// `XXXL`: 32 px. Large layout margins.
pub const XXXL: Pixels = px(32.);

/// Composition steps of the spacing ramp for [`crate::layout`] and
/// [`crate::patterns`]. Optical nudges (`XXS`, `S_NUDGE`, `M_NUDGE`) are
/// intentionally absent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Space {
    #[default]
    None,
    Xs,
    S,
    M,
    L,
    Xl,
    Xxl,
    Xxxl,
}

impl From<Space> for Pixels {
    fn from(space: Space) -> Self {
        match space {
            Space::None => NONE,
            Space::Xs => XS,
            Space::S => S,
            Space::M => M,
            Space::L => L,
            Space::Xl => XL,
            Space::Xxl => XXL,
            Space::Xxxl => XXXL,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spacing_follows_the_fluent_two_ramp() {
        let ramp = [NONE, XXS, XS, S_NUDGE, S, M_NUDGE, M, L, XL, XXL, XXXL];
        let expected = [0., 2., 4., 6., 8., 10., 12., 16., 20., 24., 32.];
        for (token, value) in ramp.into_iter().zip(expected) {
            assert_eq!(token, px(value));
        }
    }

    #[test]
    fn space_exposes_only_composition_steps() {
        let steps = [
            (Space::None, NONE),
            (Space::Xs, XS),
            (Space::S, S),
            (Space::M, M),
            (Space::L, L),
            (Space::Xl, XL),
            (Space::Xxl, XXL),
            (Space::Xxxl, XXXL),
        ];
        for (space, token) in steps {
            assert_eq!(Pixels::from(space), token);
        }
        assert_eq!(Space::default(), Space::None);
    }
}
