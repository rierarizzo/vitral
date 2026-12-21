//! An animated ambient gradient: soft lights drifting over a base color.
//!
//! GPUI only paints solid fills and two-stop linear gradients, so the soft
//! "mesh" look is composed from a base fill plus three angled light washes with
//! transparent far ends. Each wash drifts slowly on its own period and they
//! overlap into a calm, colored atmosphere. Pass a dark and a light palette;
//! the component picks the one matching the active [`ThemeMode`] and crossfades
//! when either the palette or the theme changes.

use std::f32::consts::TAU;
use std::time::{Duration, Instant};

use gpui::{
    Animation, AnimationExt as _, App, ElementId, IntoElement, ParentElement, RenderOnce, Rgba,
    StyleRefinement, Styled, Window, div, linear_color_stop, linear_gradient, prelude::*,
};

use crate::motion;
use crate::theme::{self, Theme, ThemeMode};

/// How long palette changes and appear/disappear fades last.
const FADE_DURATION: Duration = Duration::from_millis(1200);

/// A color set for [`GradientBackdrop`]: one base fill and three light colors.
///
/// Keep the lights on neighboring hues and leave some base showing; saturating
/// every corner turns the backdrop into noise and hurts text contrast. For the
/// light palette use pastel lights over a near-white base so `theme.text` stays
/// readable.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradientPalette {
    /// The opaque fill behind the lights.
    pub base: Rgba,
    /// Three light colors; each paints one drifting wash.
    pub lights: [Rgba; 3],
}

impl GradientPalette {
    /// Builds a palette from `0xRRGGBB` colors: a base and three lights.
    pub const fn from_hex(base: u32, lights: [u32; 3]) -> Self {
        Self {
            base: hex(base),
            lights: [hex(lights[0]), hex(lights[1]), hex(lights[2])],
        }
    }
}

const fn hex(value: u32) -> Rgba {
    let [_, r, g, b] = value.to_be_bytes();
    Rgba {
        r: r as f32 / 255.,
        g: g as f32 / 255.,
        b: b as f32 / 255.,
        a: 1.,
    }
}

fn lerp_palette(a: GradientPalette, b: GradientPalette, t: f32) -> GradientPalette {
    GradientPalette {
        base: theme::blend(a.base, b.base, t),
        lights: [
            theme::blend(a.lights[0], b.lights[0], t),
            theme::blend(a.lights[1], b.lights[1], t),
            theme::blend(a.lights[2], b.lights[2], t),
        ],
    }
}

/// One drifting wash: angle and opacity swing slowly around their resting values.
struct LightLayer {
    base_angle: f32,
    angle_drift: f32,
    phase: f32,
    duration: Duration,
    alpha_base: f32,
    alpha_amp: f32,
}

// Angles spread ~120° apart so the three lights reach different parts of the
// window; periods are long and unequal so the motion never visibly repeats in
// step. Reduced motion renders the start state (t = 0) as a static backdrop.
const LIGHT_LAYERS: [LightLayer; 3] = [
    LightLayer {
        base_angle: 0.,
        angle_drift: 14.,
        phase: 0.,
        duration: Duration::from_secs(19),
        alpha_base: 0.30,
        alpha_amp: 0.08,
    },
    LightLayer {
        base_angle: 125.,
        angle_drift: 18.,
        phase: TAU / 3.,
        duration: Duration::from_secs(23),
        alpha_base: 0.28,
        alpha_amp: 0.10,
    },
    LightLayer {
        base_angle: 245.,
        angle_drift: 16.,
        phase: 2. * TAU / 3.,
        duration: Duration::from_secs(29),
        alpha_base: 0.26,
        alpha_amp: 0.08,
    },
];

struct BackdropState {
    mode: ThemeMode,
    from: GradientPalette,
    to: GradientPalette,
    fade: motion::Transition,
    presence: motion::Transition,
}

impl BackdropState {
    fn new(mode: ThemeMode, target: GradientPalette) -> Self {
        Self {
            mode,
            from: target,
            to: target,
            fade: motion::Transition::new(1.),
            presence: motion::Transition::new(0.),
        }
    }

    fn step(
        &mut self,
        now: Instant,
        target: GradientPalette,
        mode: ThemeMode,
        visible: bool,
        reduced: bool,
    ) -> (GradientPalette, f32, bool) {
        if mode != self.mode {
            // Dark and light palettes sit on opposite ends of the lightness
            // range; blending them across a live theme switch looks muddy
            // behind the new content. Snap to the new palette and fade it back
            // in from the theme base instead.
            self.mode = mode;
            self.from = target;
            self.to = target;
            self.fade.snap(1., now);
            self.presence.snap(0., now);
        }
        if self.to != target {
            let shown = self.fade.value_at(now, FADE_DURATION, motion::ease_in_out);
            self.from = lerp_palette(self.from, self.to, shown);
            self.to = target;
            self.fade.restart(0., 1., now);
        }
        let (presence, presence_animating) = self.presence.update(
            if visible { 1. } else { 0. },
            FADE_DURATION,
            motion::ease_in_out,
            now,
            reduced,
        );
        if reduced {
            self.fade.snap(1., now);
        }
        let t = self.fade.value_at(now, FADE_DURATION, motion::ease_in_out);
        (
            lerp_palette(self.from, self.to, t),
            presence,
            self.fade.animating(now, FADE_DURATION) || presence_animating,
        )
    }
}

/// A full-window animated ambient gradient for [`crate::patterns::AppShell::background`].
///
/// Keep it mounted and toggle [`Self::visible`] so it fades in and out slowly;
/// palette and theme changes crossfade with the same timing. Pair an opaque
/// backdrop with `BackdropChoice::Solid`: Mica behind it is invisible while a
/// transparent window still disables ClearType.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let dark = GradientPalette::from_hex(0x061821, [0x1FA8C9, 0x2F6BE0, 0x2BBF9A]);
/// let light = GradientPalette::from_hex(0xF2F7F8, [0x9ADCE6, 0xB9C8F2, 0xA9E5CF]);
/// let _shell = AppShell::new("notes-shell", "Notes")
///     .background(GradientBackdrop::new("notes-gradient", dark, light));
/// ```
#[derive(IntoElement)]
pub struct GradientBackdrop {
    id: ElementId,
    dark: GradientPalette,
    light: GradientPalette,
    visible: bool,
    refine: StyleRefinement,
}

impl GradientBackdrop {
    /// How long palette, theme and visibility fades last. Callers that coordinate
    /// the window backdrop can wait for this long before switching it.
    pub const FADE: Duration = FADE_DURATION;

    /// Creates the backdrop with one palette for the dark theme and one for the light.
    pub fn new(id: impl Into<ElementId>, dark: GradientPalette, light: GradientPalette) -> Self {
        Self {
            id: id.into(),
            dark,
            light,
            visible: true,
            refine: StyleRefinement::default(),
        }
    }

    /// Fades the whole backdrop in or out instead of mounting or removing it
    /// abruptly. Keep the component in place and toggle this to crossfade the
    /// gradient with the window behind it.
    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
}

impl Styled for GradientBackdrop {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for GradientBackdrop {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            dark,
            light,
            visible,
            refine,
        } = self;
        let mode = Theme::global(cx).mode;
        let target = match mode {
            ThemeMode::Light => light,
            ThemeMode::Dark => dark,
        };
        let m = motion::Motion::from_app(cx);
        let state = window.use_keyed_state((id.clone(), "gradient-backdrop"), cx, |_, _| {
            BackdropState::new(mode, target)
        });
        let now = Instant::now();
        let (palette, presence, animating) = state.update(cx, |state, _| {
            state.step(now, target, mode, visible, m.reduced)
        });
        motion::request_frame(window, animating);

        if !visible && presence <= 0.001 {
            let mut empty = div().size_full().opacity(0.);
            empty.style().refine(&refine);
            return empty;
        }

        let mut root = div()
            .relative()
            .size_full()
            .overflow_hidden()
            .opacity(presence)
            .bg(palette.base);
        for (index, layer) in LIGHT_LAYERS.into_iter().enumerate() {
            let color = palette.lights[index];
            let anim_id: ElementId = format!("{id}-light-{index}").into();
            root = root.child(
                div().absolute().inset_0().with_animation(
                    anim_id,
                    Animation::new(layer.duration)
                        .repeat_synced()
                        .with_max_fps(24.),
                    move |el, t| {
                        let phase = t * TAU + layer.phase;
                        let angle = layer.base_angle + layer.angle_drift * phase.sin();
                        let alpha =
                            (layer.alpha_base + layer.alpha_amp * phase.cos()).clamp(0., 1.);
                        el.bg(linear_gradient(
                            angle,
                            linear_color_stop(color.opacity(alpha), 0.),
                            linear_color_stop(color.opacity(0.), 1.),
                        ))
                    },
                ),
            );
        }
        root.style().refine(&refine);
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> GradientPalette {
        GradientPalette::from_hex(0x061821, [0x1FA8C9, 0x2F6BE0, 0x2BBF9A])
    }

    fn lit_palette() -> GradientPalette {
        GradientPalette::from_hex(0xF2F7F8, [0x9ADCE6, 0xB9C8F2, 0xA9E5CF])
    }

    #[test]
    fn from_hex_builds_opaque_colors() {
        let palette = palette();
        assert_eq!(
            palette.base,
            Rgba {
                r: 6. / 255.,
                g: 24. / 255.,
                b: 33. / 255.,
                a: 1.
            }
        );
        assert_eq!(
            palette.lights[1],
            Rgba {
                r: 47. / 255.,
                g: 107. / 255.,
                b: 224. / 255.,
                a: 1.
            }
        );
    }

    #[test]
    fn lerp_palette_hits_both_ends_and_midpoint() {
        let a = palette();
        let b = lit_palette();
        assert_eq!(lerp_palette(a, b, 0.), a);
        assert_eq!(lerp_palette(a, b, 1.), b);
        let mid = lerp_palette(a, b, 0.5);
        assert!((mid.base.r - (a.base.r + b.base.r) / 2.).abs() < 1e-6);
        assert!((mid.lights[2].b - (a.lights[2].b + b.lights[2].b) / 2.).abs() < 1e-6);
    }

    #[test]
    fn first_show_fades_in() {
        let a = palette();
        let mut state = BackdropState::new(ThemeMode::Dark, a);
        let t0 = Instant::now();
        let (_, presence, animating) = state.step(t0, a, ThemeMode::Dark, true, false);
        assert_eq!(presence, 0.);
        assert!(animating);
        let (_, presence, animating) =
            state.step(t0 + FADE_DURATION / 2, a, ThemeMode::Dark, true, false);
        assert!(presence > 0. && presence < 1.);
        assert!(animating);
        let (_, presence, animating) =
            state.step(t0 + FADE_DURATION, a, ThemeMode::Dark, true, false);
        assert_eq!(presence, 1.);
        assert!(!animating);
    }

    #[test]
    fn hide_mid_fade_reverses_and_show_resumes_from_current_value() {
        let a = palette();
        let mut state = BackdropState::new(ThemeMode::Dark, a);
        let t0 = Instant::now();
        state.step(t0, a, ThemeMode::Dark, true, false);
        state.step(t0 + FADE_DURATION, a, ThemeMode::Dark, true, false);
        let t1 = t0 + FADE_DURATION;
        let (_, presence, animating) = state.step(t1, a, ThemeMode::Dark, false, false);
        assert_eq!(presence, 1.);
        assert!(animating);
        let t2 = t1 + FADE_DURATION / 2;
        let (_, hidden, animating) = state.step(t2, a, ThemeMode::Dark, false, false);
        assert!(hidden > 0. && hidden < 1.);
        assert!(animating);
        let (_, shown, animating) = state.step(t2, a, ThemeMode::Dark, true, false);
        assert!((shown - hidden).abs() < 1e-5);
        assert!(animating);
        let (_, presence, animating) =
            state.step(t2 + FADE_DURATION, a, ThemeMode::Dark, true, false);
        assert_eq!(presence, 1.);
        assert!(!animating);
    }

    #[test]
    fn palette_retarget_mid_fade_starts_from_blended_colors() {
        let a = palette();
        let b = lit_palette();
        let c = GradientPalette::from_hex(0x000000, [0x000000, 0x000000, 0x000000]);
        let mut state = BackdropState::new(ThemeMode::Dark, a);
        let t0 = Instant::now();
        state.step(t0, a, ThemeMode::Dark, true, false);
        state.step(t0 + FADE_DURATION, b, ThemeMode::Dark, true, false);
        let mid_time = t0 + FADE_DURATION + FADE_DURATION / 2;
        let (mid, _, animating) = state.step(mid_time, b, ThemeMode::Dark, true, false);
        assert!(animating);
        let (retargeted, _, animating) = state.step(mid_time, c, ThemeMode::Dark, true, false);
        assert!(animating);
        assert!((retargeted.base.r - mid.base.r).abs() < 1e-5);
        assert!((retargeted.lights[1].g - mid.lights[1].g).abs() < 1e-5);
        let (done, _, _) = state.step(mid_time + FADE_DURATION, c, ThemeMode::Dark, true, false);
        assert_eq!(done, c);
    }

    #[test]
    fn reduced_motion_snaps_palette_and_visibility() {
        let a = palette();
        let b = lit_palette();
        let mut state = BackdropState::new(ThemeMode::Dark, a);
        let t0 = Instant::now();
        let (palette, presence, animating) = state.step(t0, b, ThemeMode::Dark, true, true);
        assert_eq!(presence, 1.);
        assert_eq!(palette, b);
        assert!(!animating);
        let (palette, presence, animating) = state.step(t0, a, ThemeMode::Dark, false, true);
        assert_eq!(presence, 0.);
        assert_eq!(palette, a);
        assert!(!animating);
    }

    #[test]
    fn theme_switch_snaps_palette_and_fades_in_from_base() {
        let dark = palette();
        let light = lit_palette();
        let mut state = BackdropState::new(ThemeMode::Dark, dark);
        let t0 = Instant::now();
        state.step(t0, dark, ThemeMode::Dark, true, false);
        state.step(t0 + FADE_DURATION, dark, ThemeMode::Dark, true, false);
        let t1 = t0 + FADE_DURATION;
        let (palette, presence, animating) = state.step(t1, light, ThemeMode::Light, true, false);
        assert_eq!(palette, light);
        assert_eq!(presence, 0.);
        assert!(animating);
        let (_, presence, animating) =
            state.step(t1 + FADE_DURATION / 2, light, ThemeMode::Light, true, false);
        assert!(presence > 0. && presence < 1.);
        assert!(animating);
        let (_, presence, animating) =
            state.step(t1 + FADE_DURATION, light, ThemeMode::Light, true, false);
        assert_eq!(presence, 1.);
        assert!(!animating);
    }
}
