//! A text button: accent, outlined, subtle, danger or outlined danger.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, Pixels, RenderOnce, Rgba,
    SharedString, StyleRefinement, Styled, Window, prelude::*, px,
};

use crate::components::FontIcon;
use crate::motion::{MotionConfig, PressState};
use crate::primitives::ButtonBase;
use crate::theme::{self, Theme};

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
    /// 26 px high, 12 px text.
    #[default]
    Small,
    /// 32 px high, 14 px text.
    Regular,
}

/// A text button.
///
/// ```ignore
/// Button::new("open", "Open folder")
///     .variant(ButtonVariant::Accent)
///     .on_click(cx.listener(|this, _, _, cx| { ... }));
/// ```
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    icon: Option<SharedString>,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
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
            on_click,
            refine,
        } = self;
        let look = Look::new(&theme, variant, size, disabled);
        let config = MotionConfig::global(cx);
        let press_state =
            window.use_keyed_state((id.clone(), "button-press"), cx, |_, _| PressState::new());
        let now = Instant::now();
        let reduce_motion = !config.active(cx);
        let (press, animating) = press_state.update(cx, |state, _| {
            state.set_durations(config.fast, config.base);
            if reduce_motion {
                state.rest(now);
                return (0., false);
            }
            state.advance(now);
            (state.amount(now), state.animating(now))
        });
        if animating {
            window.request_animation_frame();
        }
        let press_events = press_state.clone();
        let press_keyboard = press_state;

        let mut el = ButtonBase::new(id)
            .disabled(disabled)
            .accessibility_label(label.clone())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .h(look.height)
            .px(look.padding)
            .rounded(look.radius)
            .whitespace_nowrap()
            .text_size(look.text_size)
            .font_weight(FontWeight::MEDIUM)
            .text_color(look.text);
        if let Some(icon) = icon {
            el = el
                .gap(px(6.))
                .child(FontIcon::new(icon).size(px(look.text_size.as_f32() + 2.)));
        }
        el = el.child(label);

        el = match (variant, disabled) {
            (ButtonVariant::Accent, false) => el.bg(theme.accent),
            (ButtonVariant::Danger, false) => el.bg(theme.danger),
            (ButtonVariant::Accent | ButtonVariant::Danger, true) => el.bg(theme.fill_disabled),
            (ButtonVariant::Standard, true) => el
                .bg(theme.fill_disabled)
                .border_1()
                .border_color(theme.line),
            (ButtonVariant::Standard, false) => {
                el.bg(theme.wash).border_1().border_color(theme.line_strong)
            }
            (ButtonVariant::DangerOutline, true) => el.border_1().border_color(theme.line),
            (ButtonVariant::DangerOutline, false) => el.border_1().border_color(theme.danger_text),
            (ButtonVariant::Subtle, _) => el,
        };

        if !disabled {
            el = el
                .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                .cursor_pointer()
                .hover(move |style| style.bg(look.hover))
                .active(move |style| style.bg(look.pressed))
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
struct Look {
    height: Pixels,
    padding: Pixels,
    radius: Pixels,
    text_size: Pixels,
    text: Rgba,
    hover: Rgba,
    pressed: Rgba,
}

impl Look {
    fn new(theme: &Theme, variant: ButtonVariant, size: ButtonSize, disabled: bool) -> Self {
        let (height, padding, text_size) = match size {
            ButtonSize::Small => (px(26.), px(12.), px(12.)),
            ButtonSize::Regular => (px(32.), px(16.), px(14.)),
        };

        let (text, hover, pressed) = match (variant, disabled) {
            (_, true) => (theme.text_disabled, theme.wash, theme.wash),
            (ButtonVariant::Accent, false) => {
                (theme.on_accent, theme.accent_hover, theme.accent_pressed)
            }
            (ButtonVariant::Danger, false) => {
                (theme.on_danger, theme.danger_hover, theme.danger_pressed)
            }
            (ButtonVariant::Standard, false) => (theme.text, theme.wash, theme.wash_strong),
            (ButtonVariant::Subtle, false) => (theme.text_muted, theme.wash, theme.wash_strong),
            (ButtonVariant::DangerOutline, false) => (
                theme.danger_text,
                Rgba {
                    a: 0.10,
                    ..theme.danger_text
                },
                Rgba {
                    a: 0.16,
                    ..theme.danger_text
                },
            ),
        };

        Self {
            height,
            padding,
            radius: px(8.),
            text_size,
            text,
            hover,
            pressed,
        }
    }
}
