//! A numeric field with increment and decrement buttons.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ElementId, Entity, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::components::FontIcon;
use crate::metrics;
use crate::motion::{self, Motion, PressState};
use crate::primitives::ButtonBase;
use crate::radius;
use crate::spacing;
use crate::theme::{self, Theme, TypeScale};

struct SpinPress {
    up: PressState,
    down: PressState,
}

/// What a [`SpinButton`] runs when its value changes.
pub type SpinHandler = Rc<dyn Fn(f64, &mut Window, &mut App) + 'static>;

/// A numeric input with up/down buttons and arrow-key support.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _spin = SpinButton::new("columns", 3.0)
///     .min(1.0)
///     .max(8.0)
///     .step(1.0)
///     .label("Columns")
///     .on_change(|_value, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct SpinButton {
    id: ElementId,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    label: Option<SharedString>,
    disabled: bool,
    on_change: Option<SpinHandler>,
    refine: StyleRefinement,
}

impl SpinButton {
    pub fn new(id: impl Into<ElementId>, value: f64) -> Self {
        Self {
            id: id.into(),
            value,
            min: 0.,
            max: 100.,
            step: 1.,
            label: None,
            disabled: false,
            on_change: None,
            refine: StyleRefinement::default(),
        }
    }

    pub fn min(mut self, min: f64) -> Self {
        self.min = min;
        self
    }

    pub fn max(mut self, max: f64) -> Self {
        self.max = max;
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = if step.is_finite() { step.abs() } else { 1. };
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for SpinButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for SpinButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            value,
            min,
            max,
            step,
            label,
            disabled,
            on_change,
            refine,
        } = self;
        let min = if min.is_nan() { 0. } else { min };
        let max = if max.is_nan() { 100. } else { max };
        let (min, max) = if min <= max { (min, max) } else { (max, min) };
        let value = if value.is_finite() {
            value.clamp(min, max)
        } else {
            min
        };
        let text_color = if disabled {
            theme.text_disabled
        } else {
            theme.text
        };
        let m = Motion::from_app(cx);
        let press_state =
            window.use_keyed_state((id.clone(), "spin-press"), cx, |_, _| SpinPress {
                up: PressState::new(),
                down: PressState::new(),
            });
        let now = Instant::now();
        let (up_press, down_press, press_animating) = press_state.update(cx, |state, _| {
            state.up.set_durations(m.fast, m.base);
            state.down.set_durations(m.fast, m.base);
            let (up, up_animating) = state.up.update(now, m.reduced);
            let (down, down_animating) = state.down.update(now, m.reduced);
            (up, down, up_animating || down_animating)
        });
        motion::request_frame(window, press_animating);
        let key_handler = on_change.clone();
        let up_next = spin_value("up", value, min, max, step).unwrap_or(value);
        let down_next = spin_value("down", value, min, max, step).unwrap_or(value);
        let up_handler = on_change.clone();
        let down_handler = on_change;

        let spin_button = |button_id: ElementId,
                           glyph: &'static str,
                           label: &'static str,
                           next: f64,
                           handler: Option<SpinHandler>,
                           press: f32,
                           press_handle: Entity<SpinPress>,
                           is_up: bool|
         -> ButtonBase {
            let enabled = handler.is_some() && next != value;
            ButtonBase::new(button_id)
                .opacity(1. - 0.08 * press)
                .role(Role::Button)
                .accessibility_label(label)
                .disabled(disabled || !enabled)
                .focusable(false)
                .tab_stop(false)
                .flex_1()
                .w(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .text_color(if disabled {
                    theme.text_disabled
                } else {
                    theme.text_muted
                })
                .when(!disabled && enabled, |button| {
                    button
                        .cursor_pointer()
                        .hover(move |style| style.bg(theme.wash).text_color(theme.text))
                        .active(move |style| style.bg(theme.wash_strong))
                        .on_press_change(move |down, _, cx| {
                            press_handle.update(cx, |state, cx| {
                                let now = Instant::now();
                                let press = if is_up {
                                    &mut state.up
                                } else {
                                    &mut state.down
                                };
                                if down {
                                    press.start(now, false);
                                } else {
                                    press.release(now);
                                }
                                cx.notify();
                            });
                        })
                        .on_click(move |_, window, cx| {
                            if let Some(handler) = &handler {
                                handler(next, window, cx);
                            }
                        })
                })
                .child(FontIcon::new(glyph).size(px(9.)))
        };

        let mut field = div()
            .id(id.clone())
            .role(Role::SpinButton)
            .aria_numeric_value(value)
            .aria_min_numeric_value(min)
            .aria_max_numeric_value(max)
            .w(px(160.))
            .h(metrics::CONTROL_HEIGHT)
            .flex()
            .flex_none()
            .items_center()
            .rounded(radius::CONTROL)
            .border_1()
            .border_color(if disabled {
                theme.line
            } else {
                theme.line_strong
            })
            .bg(if disabled {
                theme.fill_disabled
            } else {
                theme.wash
            })
            .overflow_hidden();
        if let Some(label) = label {
            field = field.aria_label(label);
        }
        if !disabled {
            field = field
                .focusable()
                .tab_stop(true)
                .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                .on_key_down(move |event, window, cx| {
                    let Some(next) = spin_value(&event.keystroke.key, value, min, max, step) else {
                        return;
                    };
                    if next != value {
                        cx.stop_propagation();
                        if let Some(handler) = &key_handler {
                            handler(next, window, cx);
                        }
                    }
                });
        }
        field = field
            .child(
                div()
                    .flex()
                    .flex_1()
                    .items_center()
                    .h_full()
                    .px(spacing::M_NUDGE)
                    .text_body()
                    .text_color(text_color)
                    .child(format_spin(value)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(px(24.))
                    .h_full()
                    .border_l_1()
                    .border_color(theme.line)
                    .child(
                        spin_button(
                            ElementId::from((id.clone(), "up")),
                            "\u{E70E}",
                            "Increase",
                            up_next,
                            up_handler,
                            up_press,
                            press_state.clone(),
                            true,
                        )
                        .border_b_1()
                        .border_color(theme.line),
                    )
                    .child(spin_button(
                        ElementId::from((id.clone(), "down")),
                        "\u{E70D}",
                        "Decrease",
                        down_next,
                        down_handler,
                        down_press,
                        press_state,
                        false,
                    )),
            );
        field.style().refine(&refine);
        field
    }
}

fn spin_value(key: &str, value: f64, min: f64, max: f64, step: f64) -> Option<f64> {
    let next = match key {
        "up" => value + step,
        "down" => value - step,
        "home" => min,
        "end" => max,
        _ => return None,
    };
    Some(next.clamp(min, max))
}

fn format_spin(value: f64) -> String {
    value.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spin_values_clamp_and_format() {
        assert_eq!(spin_value("up", 9., 0., 10., 2.), Some(10.));
        assert_eq!(spin_value("down", 1., 0., 10., 2.), Some(0.));
        assert_eq!(spin_value("home", 5., 0., 10., 1.), Some(0.));
        assert_eq!(spin_value("end", 5., 0., 10., 1.), Some(10.));
        assert_eq!(spin_value("a", 5., 0., 10., 1.), None);
        assert_eq!(format_spin(12.), "12");
        assert_eq!(format_spin(12.5), "12.5");
        assert_eq!(format_spin(0.001), "0.001");
        let value = spin_value("up", 0., 0., 1., 0.001).unwrap();
        assert_eq!(format_spin(value), "0.001");
        assert_eq!(SpinButton::new("spin", 0.).step(f64::NAN).step, 1.);
    }
}
