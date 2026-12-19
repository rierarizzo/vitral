//! An on/off switch, composed from the ToggleButton primitive.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, Rgba, Role, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::motion;
use crate::primitives::ToggleButton;
use crate::radius;
use crate::spacing;
use crate::theme::{self, Theme, TypeScale};

/// How far the thumb moves between off and on: track width less border, padding and thumb.
const TRAVEL: f32 = 18.;

struct ToggleState {
    transition: motion::Transition,
}

/// What a switch runs when its state changes.
pub type ToggleSwitchHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// A switch with an optional label.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _switch = ToggleSwitch::new("animations")
///     .on(true)
///     .label("Animations")
///     .on_change(|_on, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct ToggleSwitch {
    id: ElementId,
    on: bool,
    label: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    disabled: bool,
    on_change: Option<ToggleSwitchHandler>,
    refine: StyleRefinement,
}

impl ToggleSwitch {
    /// Creates a switch that starts off. Set its initial state with [`on`](Self::on).
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            on: false,
            label: None,
            accessibility_label: None,
            disabled: false,
            on_change: None,
            refine: StyleRefinement::default(),
        }
    }

    /// Sets the initial on/off state.
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the accessible name without drawing visible text. When omitted, the
    /// accessible name falls back to the visible [`label`](Self::label).
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for ToggleSwitch {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for ToggleSwitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            on,
            label,
            accessibility_label,
            disabled,
            on_change,
            refine,
        } = self;
        let m = motion::Motion::from_app(cx);
        let state = window.use_keyed_state((id.clone(), "switch-anim"), cx, |_, _| ToggleState {
            transition: motion::Transition::new(if on { 1. } else { 0. }),
        });
        let now = Instant::now();
        let (progress, animating) = state.update(cx, |state, _| {
            state.transition.update(
                if on { 1. } else { 0. },
                m.fast,
                motion::ease_in_out,
                now,
                m.reduced,
            )
        });
        motion::request_frame(window, animating);
        let amount = progress.clamp(0., 1.);

        let track = div()
            .flex_none()
            .w(px(40.))
            .h(px(20.))
            .flex()
            .items_center()
            .px(px(3.))
            .rounded(radius::PILL)
            .border_1()
            .bg(theme::blend(
                track_color(false, disabled, &theme),
                track_color(true, disabled, &theme),
                amount,
            ))
            .border_color(theme::blend(
                track_border(false, disabled, &theme),
                track_border(true, disabled, &theme),
                amount,
            ))
            .child(
                div()
                    .flex_none()
                    .size(px(14.))
                    .rounded(radius::PILL)
                    .ml(px(TRAVEL * amount))
                    .bg(theme::blend(
                        thumb_color(false, disabled, &theme),
                        thumb_color(true, disabled, &theme),
                        amount,
                    )),
            );

        let mut row = ToggleButton::new(id, on)
            .role(Role::Switch)
            .disabled(disabled)
            .flex()
            .flex_none()
            .items_center()
            .gap(spacing::M_NUDGE)
            .text_body()
            .text_color(if disabled {
                theme.text_disabled
            } else {
                theme.text
            });
        if let Some(name) = accessible_name(label.as_ref(), accessibility_label) {
            row = row.accessibility_label(name);
        }
        row = row.children(label).child(track);

        if !disabled {
            row = row
                .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                .cursor_pointer();
        }
        row = row.on_change(move |next, window, cx| {
            if let Some(handler) = &on_change {
                handler(next, window, cx);
            }
        });

        row.style().refine(&refine);
        row
    }
}

fn accessible_name(
    label: Option<&SharedString>,
    accessibility_label: Option<SharedString>,
) -> Option<SharedString> {
    accessibility_label.or_else(|| label.cloned())
}

/// The track's fill for a state.
fn track_color(on: bool, disabled: bool, theme: &Theme) -> Rgba {
    match (on, disabled) {
        (true, false) => theme.accent,
        (false, false) => theme.wash_strong,
        (true, true) => theme.fill_disabled,
        (false, true) => theme.wash,
    }
}

/// The track's edge for a state.
fn track_border(on: bool, disabled: bool, theme: &Theme) -> Rgba {
    match (on, disabled) {
        (true, false) => theme.accent,
        (false, false) => theme.line_strong,
        _ => theme.line,
    }
}

/// The thumb's fill for a state.
fn thumb_color(on: bool, disabled: bool, theme: &Theme) -> Rgba {
    match (on, disabled) {
        (true, false) => theme.on_accent,
        (false, false) => theme.text_muted,
        (_, true) => theme.text_disabled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_switch_is_off_and_on_sets_the_state() {
        assert!(!ToggleSwitch::new("switch").on);
        assert!(ToggleSwitch::new("switch").on(true).on);
    }

    #[test]
    fn an_explicit_accessibility_label_wins_over_the_visible_label() {
        let label = SharedString::new_static("Animations");
        let explicit = SharedString::new_static("Toggle animations");
        assert_eq!(
            accessible_name(Some(&label), Some(explicit)),
            Some(SharedString::new_static("Toggle animations"))
        );
        assert_eq!(
            accessible_name(Some(&label), None),
            Some(SharedString::new_static("Animations"))
        );
        assert_eq!(accessible_name(None, None), None);

        let switch = ToggleSwitch::new("animations").accessibility_label("Toggle animations");
        assert_eq!(
            switch.accessibility_label,
            Some(SharedString::new_static("Toggle animations"))
        );
    }

    #[test]
    fn the_switch_eases_between_states() {
        let at = Instant::now();
        let mut transition = motion::Transition::new(0.);
        assert_eq!(
            transition.update(1., motion::FAST, motion::ease_in_out, at, false),
            (0., true)
        );
        let half = transition.value_at(at + motion::FAST / 2, motion::FAST, motion::ease_in_out);
        assert!(half > 0.1 && half < 1.);
        let done = transition.update(
            1.,
            motion::FAST,
            motion::ease_in_out,
            at + motion::FAST,
            false,
        );
        assert_eq!(done, (1., false));
    }
}
