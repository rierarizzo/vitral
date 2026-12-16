//! A numeric field with increment and decrement buttons.

use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString, StyleRefinement,
    Styled, Window, div, prelude::*, px,
};

use crate::components::FontIcon;
use crate::primitives::ButtonBase;
use crate::spacing;
use crate::theme::{self, Theme};

/// What a [`SpinButton`] runs when its value changes.
pub type SpinHandler = Rc<dyn Fn(f64, &mut Window, &mut App) + 'static>;

/// A numeric input with up/down buttons and arrow-key support.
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
        self.step = step.abs();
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
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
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
        let key_handler = on_change.clone();
        let up_next = spin_value("up", value, min, max, step).unwrap_or(value);
        let down_next = spin_value("down", value, min, max, step).unwrap_or(value);
        let up_handler = on_change.clone();
        let down_handler = on_change;

        let spin_button = |button_id: ElementId,
                           glyph: &'static str,
                           label: &'static str,
                           next: f64,
                           handler: Option<SpinHandler>|
         -> ButtonBase {
            let enabled = handler.is_some() && next != value;
            ButtonBase::new(button_id)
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
            .h(px(32.))
            .flex()
            .flex_none()
            .items_center()
            .rounded(px(8.))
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
                    .text_size(px(14.))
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
    if (value.fract()).abs() < 1e-9 {
        format!("{value:.0}")
    } else {
        let text = format!("{value:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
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
    }
}
