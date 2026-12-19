//! A text button: accent, outlined, subtle, danger or outlined danger.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, RenderOnce, Rgba, SharedString,
    StyleRefinement, Styled, Window, prelude::*, px,
};

use crate::components::FontIcon;
use crate::metrics;
use crate::motion::{self, Motion, PressState};
use crate::primitives::ButtonBase;
use crate::radius;
use crate::spacing;
use crate::theme::{self, Theme, TypeScale};

/// What a button runs when pressed.
pub type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// How a [`Button`] looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Filled with the accent: the action the surface suggests.
    Accent,
    /// Outlined: every other action.
    #[default]
    Standard,
    /// No fill until hovered: a quiet action inside a row or a bar.
    Subtle,
    /// Filled with the danger color.
    Danger,
    /// Outlined in the danger color: a destructive action that must not shout.
    DangerOutline,
}

/// How big a [`Button`] is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    /// 24 px high: WinUI's compact density.
    Small,
    /// 32 px high: WinUI's default control height.
    #[default]
    Regular,
}

/// A text button.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _button = Button::new("open", "Open folder")
///     .variant(ButtonVariant::Accent)
///     .on_click(|_, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    icon: Option<SharedString>,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    tooltip: Option<SharedString>,
    on_click: Option<ClickHandler>,
    refine: StyleRefinement,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            variant: ButtonVariant::default(),
            size: ButtonSize::default(),
            disabled: false,
            tooltip: None,
            on_click: None,
            refine: StyleRefinement::default(),
        }
    }

    /// Draws a [`FontIcon`] before the label.
    pub fn icon(mut self, glyph: impl Into<SharedString>) -> Self {
        self.icon = Some(glyph.into());
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows a text tooltip when the button is hovered.
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            label,
            icon,
            variant,
            size,
            disabled,
            tooltip,
            on_click,
            refine,
        } = self;
        let height = match size {
            ButtonSize::Small => metrics::COMPACT_CONTROL_HEIGHT,
            ButtonSize::Regular => metrics::CONTROL_HEIGHT,
        };
        let palette = ButtonPalette::new(&theme, variant, disabled);
        let m = Motion::from_app(cx);
        let press_state =
            window.use_keyed_state((id.clone(), "button-press"), cx, |_, _| PressState::new());
        let now = Instant::now();
        let (press, animating) = press_state.update(cx, |state, _| {
            state.set_durations(m.fast, m.base);
            state.update(now, m.reduced)
        });
        motion::request_frame(window, animating);
        let press_events = press_state.clone();
        let press_keyboard = press_state;

        let mut el = ButtonBase::new(id)
            .disabled(disabled)
            .accessibility_label(label.clone())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(height)
            .px(metrics::BUTTON_PADDING_X)
            .rounded(radius::CONTROL)
            .whitespace_nowrap()
            .text_body()
            .text_color(palette.text);
        if let Some(icon) = icon {
            el = el
                .gap(spacing::S_NUDGE)
                .child(FontIcon::new(icon).size(px(16.)));
        }
        if let Some(tooltip) = tooltip {
            el = el.tooltip(tooltip);
        }
        el = el.child(label);

        if let Some(background) = palette.background {
            el = el.bg(background);
        }
        if let Some(border) = palette.border {
            el = el.border_1().border_color(border);
        }

        if !disabled {
            el = el
                .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                .cursor_pointer()
                .hover(move |style| style.bg(palette.hover_background))
                .active(move |style| style.bg(palette.pressed_background))
                .on_press_change(move |down, _window, cx| {
                    press_events.update(cx, |state, cx| {
                        let now = Instant::now();
                        if down {
                            state.start(now, false);
                        } else {
                            state.release(now);
                        }
                        cx.notify();
                    });
                });

            if let Some(handler) = on_click {
                el = el.on_click(move |event, window, cx| {
                    if matches!(event, ClickEvent::Keyboard(_)) {
                        press_keyboard.update(cx, |state, cx| {
                            state.start(Instant::now(), true);
                            cx.notify();
                        });
                    }
                    handler(event, window, cx);
                });
            }
        }

        el.style().refine(&refine);
        el.opacity(1. - 0.08 * press)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ButtonPalette {
    pub(crate) text: Rgba,
    pub(crate) background: Option<Rgba>,
    pub(crate) border: Option<Rgba>,
    pub(crate) hover_background: Rgba,
    pub(crate) pressed_background: Rgba,
}

impl ButtonPalette {
    pub(crate) fn new(theme: &Theme, variant: ButtonVariant, disabled: bool) -> Self {
        if disabled {
            let (background, border) = match variant {
                ButtonVariant::Accent | ButtonVariant::Danger => (Some(theme.fill_disabled), None),
                ButtonVariant::Standard => (Some(theme.fill_disabled), Some(theme.line)),
                ButtonVariant::Subtle => (None, None),
                ButtonVariant::DangerOutline => (None, Some(theme.line)),
            };
            return Self {
                text: theme.text_disabled,
                background,
                border,
                hover_background: theme.wash,
                pressed_background: theme.wash,
            };
        }

        match variant {
            ButtonVariant::Accent => Self {
                text: theme.on_accent,
                background: Some(theme.accent),
                border: None,
                hover_background: theme.accent_hover,
                pressed_background: theme.accent_pressed,
            },
            ButtonVariant::Danger => Self {
                text: theme.on_danger,
                background: Some(theme.danger),
                border: None,
                hover_background: theme.danger_hover,
                pressed_background: theme.danger_pressed,
            },
            ButtonVariant::Standard => Self {
                text: theme.text,
                background: Some(theme.wash),
                border: Some(theme.line_strong),
                hover_background: theme.wash,
                pressed_background: theme.wash_strong,
            },
            ButtonVariant::Subtle => Self {
                text: theme.text_muted,
                background: None,
                border: None,
                hover_background: theme.wash,
                pressed_background: theme.wash_strong,
            },
            ButtonVariant::DangerOutline => Self {
                text: theme.danger_text,
                background: None,
                border: Some(theme.danger_text),
                hover_background: Rgba {
                    a: 0.10,
                    ..theme.danger_text
                },
                pressed_background: Rgba {
                    a: 0.16,
                    ..theme.danger_text
                },
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_keeps_its_tooltip() {
        let button = Button::new("save", "Save").tooltip("Save file");
        assert_eq!(button.tooltip, Some(SharedString::new_static("Save file")));
    }

    #[test]
    fn standard_palette_matches_across_button_types() {
        let theme = Theme::light();
        let standard = ButtonPalette::new(&theme, ButtonVariant::Standard, false);
        assert_eq!(standard.background, Some(theme.wash));
        assert_eq!(standard.hover_background, theme.wash);
        assert_eq!(standard.pressed_background, theme.wash_strong);
        assert_eq!(standard.border, Some(theme.line_strong));
    }
}
