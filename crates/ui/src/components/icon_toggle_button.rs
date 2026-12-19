//! A square icon button that toggles between checked and unchecked.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, Length, ParentElement, RenderOnce, Rgba, SharedString,
    StyleRefinement, Styled, Window, prelude::*, px,
};

use crate::components::FontIcon;
use crate::metrics;
use crate::motion::{self, Motion, PressState};
use crate::primitives::ButtonBase;
use crate::radius;
use crate::theme::{self, Theme};

const PRESSED_SCALE: f32 = 0.96;

/// What an icon toggle runs when its state changes.
pub type IconToggleHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// How an [`IconToggleButton`] shows its checked state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconToggleButtonAppearance {
    /// Fills the button with the accent color and uses the on-accent glyph.
    #[default]
    Filled,
    /// Leaves the button transparent and colors only the checked glyph accent.
    Ghost,
}

/// A square toggle button with only an icon, 32 px by default. `label` is the
/// accessible name read by screen readers.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _button = IconToggleButton::new("play", "\u{E768}", "Play")
///     .checked(true)
///     .appearance(IconToggleButtonAppearance::Ghost)
///     .tooltip("Play")
///     .on_change(|_checked, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct IconToggleButton {
    id: ElementId,
    glyph: SharedString,
    label: SharedString,
    checked: bool,
    appearance: IconToggleButtonAppearance,
    disabled: bool,
    size: Length,
    tooltip: Option<SharedString>,
    on_change: Option<IconToggleHandler>,
    refine: StyleRefinement,
}

impl IconToggleButton {
    /// Creates an unchecked 32 px icon toggle. `label` is the accessible name
    /// read by screen readers.
    pub fn new(
        id: impl Into<ElementId>,
        glyph: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            glyph: glyph.into(),
            label: label.into(),
            checked: false,
            appearance: IconToggleButtonAppearance::default(),
            disabled: false,
            size: metrics::CONTROL_HEIGHT.into(),
            tooltip: None,
            on_change: None,
            refine: StyleRefinement::default(),
        }
    }

    /// Sets the controlled checked state.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Chooses the filled or ghost checked appearance.
    pub fn appearance(mut self, appearance: IconToggleButtonAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the square button size. The glyph stays 16 px.
    pub fn size(mut self, size: impl Into<Length>) -> Self {
        self.size = size.into();
        self
    }

    /// Shows a text tooltip when the button is hovered.
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// Runs with the new checked state when clicked or activated with
    /// Enter/Space.
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for IconToggleButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

#[derive(Clone, Copy)]
pub(crate) struct IconTogglePalette {
    pub(crate) background: Option<Rgba>,
    pub(crate) text: Rgba,
    pub(crate) hover_background: Rgba,
    pub(crate) pressed_background: Rgba,
}

impl IconTogglePalette {
    pub(crate) fn new(
        theme: &Theme,
        appearance: IconToggleButtonAppearance,
        checked: bool,
        disabled: bool,
    ) -> Self {
        let ghost = appearance == IconToggleButtonAppearance::Ghost;
        if disabled {
            return Self {
                background: (!ghost).then_some(theme.fill_disabled),
                text: theme.text_disabled,
                hover_background: if ghost {
                    theme.wash
                } else {
                    theme.fill_disabled
                },
                pressed_background: if ghost {
                    theme.wash_strong
                } else {
                    theme.fill_disabled
                },
            };
        }
        if ghost {
            return Self {
                background: None,
                text: if checked {
                    theme.accent
                } else {
                    theme.text_muted
                },
                hover_background: theme.wash,
                pressed_background: theme.wash_strong,
            };
        }
        if checked {
            Self {
                background: Some(theme.accent),
                text: theme.on_accent,
                hover_background: theme.accent_hover,
                pressed_background: theme.accent_pressed,
            }
        } else {
            Self {
                background: None,
                text: theme.text_muted,
                hover_background: theme.wash,
                pressed_background: theme.wash_strong,
            }
        }
    }
}

impl RenderOnce for IconToggleButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            glyph,
            label,
            checked,
            appearance,
            disabled,
            size,
            tooltip,
            on_change,
            refine,
        } = self;
        let m = Motion::from_app(cx);
        let press_state = window.use_keyed_state((id.clone(), "icon-toggle-press"), cx, |_, _| {
            PressState::new()
        });
        let now = Instant::now();
        let (amount, animating) = press_state.update(cx, |state, _| {
            state.set_durations(m.fast, m.base);
            state.update(now, m.reduced)
        });
        motion::request_frame(window, animating);
        let scale = 1. - (1. - PRESSED_SCALE) * amount;
        let press_events = press_state.clone();
        let press_keyboard = press_state;
        let palette = IconTogglePalette::new(&theme, appearance, checked, disabled);
        let icon = FontIcon::new(glyph)
            .size(px(16. * scale))
            .into_any_element();

        let mut button = ButtonBase::new(id)
            .accessibility_label(label)
            .aria_toggled(checked)
            .disabled(disabled)
            .focusable(!disabled)
            .tab_stop(!disabled)
            .size(size)
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(radius::CONTROL)
            .text_color(palette.text);
        if let Some(background) = palette.background {
            button = button.bg(background);
        }
        if let Some(tooltip) = tooltip {
            button = button.tooltip(tooltip);
        }
        button = button.child(icon);

        if !disabled {
            button = button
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
                })
                .on_click(move |event, window, cx| {
                    if matches!(event, ClickEvent::Keyboard(_)) {
                        press_keyboard.update(cx, |state, cx| {
                            state.start(Instant::now(), true);
                            cx.notify();
                        });
                    }
                    if let Some(handler) = &on_change {
                        handler(!checked, window, cx);
                    }
                });
        }

        button.style().refine(&refine);
        button
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_toggle_button_keeps_label_glyph_and_defaults() {
        let button = IconToggleButton::new("play", "\u{E768}", "Play");
        assert_eq!(button.glyph, SharedString::new_static("\u{E768}"));
        assert_eq!(button.label, SharedString::new_static("Play"));
        assert!(!button.checked);
        assert!(!button.disabled);
        assert_eq!(button.size, Length::from(metrics::CONTROL_HEIGHT));
        assert!(button.tooltip.is_none());
        assert!(button.on_change.is_none());
    }

    #[test]
    fn icon_toggle_button_builders_set_checked_disabled_size_tooltip_and_handler() {
        let button = IconToggleButton::new("repeat", "\u{E8EE}", "Repeat")
            .checked(true)
            .disabled(true)
            .size(px(40.))
            .tooltip("Repeat")
            .on_change(|_, _, _| {});
        assert!(button.checked);
        assert!(button.disabled);
        assert_eq!(button.size, Length::from(px(40.)));
        assert_eq!(button.tooltip, Some(SharedString::new_static("Repeat")));
        assert!(button.on_change.is_some());
    }

    #[test]
    fn palette_uses_theme_tokens_for_rest_hover_pressed_checked_and_disabled() {
        let theme = Theme::light();
        let filled = IconToggleButtonAppearance::Filled;
        let unchecked = IconTogglePalette::new(&theme, filled, false, false);
        assert_eq!(unchecked.background, None);
        assert_eq!(unchecked.text, theme.text_muted);
        assert_eq!(unchecked.hover_background, theme.wash);
        assert_eq!(unchecked.pressed_background, theme.wash_strong);

        let checked = IconTogglePalette::new(&theme, filled, true, false);
        assert_eq!(checked.background, Some(theme.accent));
        assert_eq!(checked.text, theme.on_accent);
        assert_eq!(checked.hover_background, theme.accent_hover);
        assert_eq!(checked.pressed_background, theme.accent_pressed);

        let disabled = IconTogglePalette::new(&theme, filled, true, true);
        assert_eq!(disabled.background, Some(theme.fill_disabled));
        assert_eq!(disabled.text, theme.text_disabled);
    }

    #[test]
    fn ghost_palette_colors_only_the_checked_glyph() {
        let theme = Theme::light();
        let ghost = IconToggleButtonAppearance::Ghost;
        let unchecked = IconTogglePalette::new(&theme, ghost, false, false);
        assert_eq!(unchecked.background, None);
        assert_eq!(unchecked.text, theme.text_muted);
        assert_eq!(unchecked.hover_background, theme.wash);
        assert_eq!(unchecked.pressed_background, theme.wash_strong);

        let checked = IconTogglePalette::new(&theme, ghost, true, false);
        assert_eq!(checked.background, None);
        assert_eq!(checked.text, theme.accent);
        assert_eq!(checked.hover_background, theme.wash);
        assert_eq!(checked.pressed_background, theme.wash_strong);

        let disabled = IconTogglePalette::new(&theme, ghost, true, true);
        assert_eq!(disabled.background, None);
        assert_eq!(disabled.text, theme.text_disabled);
    }

    #[test]
    fn appearance_defaults_to_filled_and_builder_overrides_it() {
        let button = IconToggleButton::new("mute", "\u{E74F}", "Mute");
        assert_eq!(button.appearance, IconToggleButtonAppearance::Filled);
        let button = button.appearance(IconToggleButtonAppearance::Ghost);
        assert_eq!(button.appearance, IconToggleButtonAppearance::Ghost);
    }
}
