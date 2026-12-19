//! A square button with only an icon, like WinUI's icon buttons.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, Length, ParentElement, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, prelude::*, px,
};

use crate::components::button::ButtonPalette;
use crate::components::{ButtonVariant, FontIcon};
use crate::metrics;
use crate::motion::{self, Motion, PressState};
use crate::primitives::ButtonBase;
use crate::radius;
use crate::theme::{self, Theme};

const PRESSED_SCALE: f32 = 0.96;

/// What an icon button runs when pressed.
pub type IconHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A square icon button, 32 px by default. `label` is the accessible name read by
/// screen readers.
///
/// ```no_run
/// use vitral_ui::gpui::px;
/// use vitral_ui::prelude::*;
///
/// let _button = IconButton::new("save", "\u{E74E}", "Save")
///     .variant(ButtonVariant::Accent)
///     .size(px(40.))
///     .tooltip("Save")
///     .on_click(|_, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    glyph: SharedString,
    label: SharedString,
    variant: ButtonVariant,
    size: Length,
    disabled: bool,
    tooltip: Option<SharedString>,
    on_click: Option<IconHandler>,
    refine: StyleRefinement,
}

impl IconButton {
    /// Creates a 32 px icon button. `label` is the accessible name read by
    /// screen readers.
    pub fn new(
        id: impl Into<ElementId>,
        glyph: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            glyph: glyph.into(),
            label: label.into(),
            variant: ButtonVariant::Subtle,
            size: metrics::CONTROL_HEIGHT.into(),
            disabled: false,
            tooltip: None,
            on_click: None,
            refine: StyleRefinement::default(),
        }
    }

    /// Uses the same fill and foreground palette as [`crate::components::Button`].
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the square button size. The glyph stays 16 px.
    pub fn size(mut self, size: impl Into<Length>) -> Self {
        self.size = size.into();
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

impl Styled for IconButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            glyph,
            label,
            variant,
            size,
            disabled,
            tooltip,
            on_click,
            refine,
        } = self;
        let clickable = on_click.is_some() && !disabled;
        let m = Motion::from_app(cx);
        let press_state =
            window.use_keyed_state((id.clone(), "icon-press"), cx, |_, _| PressState::new());
        let now = Instant::now();
        let (amount, animating) = press_state.update(cx, |state, _| {
            state.set_durations(m.fast, m.base);
            state.update(now, m.reduced)
        });
        motion::request_frame(window, animating);
        let scale = 1. - (1. - PRESSED_SCALE) * amount;
        let press_events = press_state.clone();
        let press_keyboard = press_state;
        let palette = ButtonPalette::new(&theme, variant, disabled);
        // Squeeze the glyph, not the button: the button keeps its footprint so
        // the title beside it never moves and the focus handle stays put.
        let icon = FontIcon::new(glyph)
            .size(px(16. * scale))
            .into_any_element();

        let mut button = ButtonBase::new(id)
            .accessibility_label(label)
            .disabled(disabled)
            .focusable(clickable)
            .tab_stop(clickable)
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
        if let Some(border) = palette.border {
            button = button.border_1().border_color(border);
        }
        if let Some(tooltip) = tooltip {
            button = button.tooltip(tooltip);
        }
        button = button.child(icon);

        if clickable {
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
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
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

    fn scale_for(amount: f32) -> f32 {
        1. - (1. - PRESSED_SCALE) * amount
    }

    #[test]
    fn icon_button_keeps_its_accessible_label() {
        let button = IconButton::new("save", "\u{E74E}", "Guardar");
        assert_eq!(button.label, SharedString::new_static("Guardar"));
    }

    #[test]
    fn icon_button_defaults_to_subtle_and_accepts_variants_size_and_tooltip() {
        let default = IconButton::new("save", "\u{E74E}", "Save");
        assert_eq!(default.variant, ButtonVariant::Subtle);
        assert_eq!(default.size, Length::from(metrics::CONTROL_HEIGHT));

        let button = IconButton::new("play", "\u{E768}", "Play")
            .variant(ButtonVariant::Accent)
            .size(px(40.))
            .tooltip("Play");
        assert_eq!(button.variant, ButtonVariant::Accent);
        assert_eq!(button.size, Length::from(px(40.)));
        assert_eq!(button.tooltip, Some(SharedString::new_static("Play")));

        let theme = Theme::light();
        let accent = ButtonPalette::new(&theme, ButtonVariant::Accent, false);
        assert_eq!(accent.background, Some(theme.accent));
        assert_eq!(accent.text, theme.on_accent);
        let disabled = ButtonPalette::new(&theme, ButtonVariant::Accent, true);
        assert_eq!(disabled.background, Some(theme.fill_disabled));
    }

    #[test]
    fn a_press_holds_at_96_percent_and_releases_softly() {
        let start = Instant::now();
        let mut state = PressState::new();
        assert_eq!(scale_for(state.amount(start)), 1.);
        state.start(start, false);
        let halfway = scale_for(state.amount(start + motion::FAST / 2));
        assert!(halfway < 1. && halfway > PRESSED_SCALE);
        let held = start + motion::FAST * 2;
        assert!((scale_for(state.amount(held)) - PRESSED_SCALE).abs() < 1e-5);
        assert!(!state.animating(held));

        state.release(held);
        let returning = scale_for(state.amount(held + motion::BASE / 2));
        assert!(returning > PRESSED_SCALE && returning < 1.);
        let done = held + motion::BASE * 2;
        assert!((scale_for(state.amount(done)) - 1.).abs() < 1e-5);
        assert!(!state.animating(done));
    }

    #[test]
    fn a_keyboard_press_releases_itself() {
        let start = Instant::now();
        let mut state = PressState::new();
        state.start(start, true);
        let after_hold = start + motion::FAST;
        state.advance(after_hold);
        assert!((scale_for(state.amount(after_hold)) - PRESSED_SCALE).abs() < 1e-4);
        assert!((scale_for(state.amount(after_hold + motion::BASE)) - 1.).abs() < 1e-4);
    }
}
