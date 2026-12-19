//! A modal dialog: a scrim, a raised surface and an enter transition, like WinUI's `ContentDialog`.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, ElementId, Entity, FocusHandle, FontWeight, IntoElement, MouseButton,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StyleRefinement, Styled, Window,
    deferred, div, prelude::*, px,
};

use crate::components::Button;
use crate::metrics;
use crate::motion;
use crate::radius;
use crate::spacing;
use crate::theme::{self, Elevation, Theme, TypeScale};

/// Which button a dialog treats as its default action.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContentDialogButton {
    #[default]
    Primary,
    Secondary,
    Close,
    None,
}

/// What a dialog runs when the scrim is clicked or the close button is pressed.
pub type DialogDismissHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
/// What a dialog runs when its primary or secondary button is pressed.
pub type DialogActionHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

struct DialogState {
    transition: motion::Transition,
    focus: FocusHandle,
    previous_focus: Option<FocusHandle>,
    was_open: bool,
}

fn default_action_available(
    button: ContentDialogButton,
    has_primary: bool,
    has_secondary: bool,
    has_close: bool,
    has_standard_buttons: bool,
) -> Option<ContentDialogButton> {
    if !has_standard_buttons {
        return None;
    }
    match button {
        ContentDialogButton::Primary if has_primary => Some(button),
        ContentDialogButton::Secondary if has_secondary => Some(button),
        ContentDialogButton::Close if has_close => Some(button),
        _ => None,
    }
}

fn actions_enabled(open: bool) -> bool {
    open
}

fn restore_focus(state: &Entity<DialogState>, window: &mut Window, cx: &mut App) {
    let previous = state.update(cx, |state, _| state.previous_focus.take());
    if let Some(previous) = previous {
        window.focus(&previous, cx);
    }
}

/// A controlled modal dialog painted above the window.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _dialog = ContentDialog::new("delete-note", "Delete note?")
///     .open(true)
///     .primary_label("Delete")
///     .close_label("Cancel")
///     .child(TextBlock::new("This cannot be undone."))
///     .on_primary(|_, _| {})
///     .on_dismiss(|_, _| {});
/// ```
#[derive(IntoElement)]
pub struct ContentDialog {
    id: ElementId,
    title: SharedString,
    open: bool,
    width: Pixels,
    primary_label: Option<SharedString>,
    secondary_label: Option<SharedString>,
    close_label: Option<SharedString>,
    default_button: ContentDialogButton,
    footer: Option<AnyElement>,
    on_primary: Option<DialogActionHandler>,
    on_secondary: Option<DialogActionHandler>,
    on_dismiss: Option<DialogDismissHandler>,
    children: Vec<AnyElement>,
    refine: StyleRefinement,
}

impl ContentDialog {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            open: true,
            width: px(420.),
            primary_label: None,
            secondary_label: None,
            close_label: None,
            default_button: ContentDialogButton::default(),
            footer: None,
            on_primary: None,
            on_secondary: None,
            on_dismiss: None,
            children: Vec::new(),
            refine: StyleRefinement::default(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The card width; it shrinks to fit narrow windows.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    /// The label of the accent action button.
    pub fn primary_label(mut self, label: impl Into<SharedString>) -> Self {
        self.primary_label = Some(label.into());
        self
    }

    /// The label of the secondary action button.
    pub fn secondary_label(mut self, label: impl Into<SharedString>) -> Self {
        self.secondary_label = Some(label.into());
        self
    }

    /// Adds the standard close button to the footer with this label.
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    /// Which button is treated as the default action.
    pub fn default_button(mut self, button: ContentDialogButton) -> Self {
        self.default_button = button;
        self
    }

    /// A custom footer instead of the standard buttons.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    pub fn on_primary(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_primary = Some(Rc::new(handler));
        self
    }

    pub fn on_secondary(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_secondary = Some(Rc::new(handler));
        self
    }

    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Styled for ContentDialog {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for ContentDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            title,
            open,
            width,
            primary_label,
            secondary_label,
            close_label,
            default_button,
            footer,
            on_primary,
            on_secondary,
            on_dismiss,
            children,
            refine,
        } = self;
        let m = motion::Motion::from_app(cx);
        let state =
            window.use_keyed_state((id.clone(), "dialog-presence"), cx, |_, cx| DialogState {
                transition: motion::Transition::new(if open { 1. } else { 0. }),
                focus: cx.focus_handle(),
                previous_focus: None,
                was_open: false,
            });
        let was_open = state.read(cx).was_open;
        let dialog_focus = state.read(cx).focus.clone();
        if open && !was_open {
            let previous_focus = window.focused(cx);
            state.update(cx, |state, _| {
                state.was_open = true;
                state.previous_focus = previous_focus;
            });
            window.focus(&dialog_focus, cx);
        } else if !open && was_open {
            state.update(cx, |state, _| state.was_open = false);
            restore_focus(&state, window, cx);
        }
        let now = Instant::now();
        let easing: fn(f32) -> f32 = if open {
            motion::ease_out
        } else {
            motion::ease_in
        };
        let duration = if open { m.base } else { m.fast };
        let (presence, animating) = state.update(cx, |state, _| {
            state
                .transition
                .update(if open { 1. } else { 0. }, duration, easing, now, m.reduced)
        });
        motion::request_frame(window, animating);
        let presence = presence.clamp(0., 1.);
        if !open && presence <= 0.001 {
            return div().into_any_element();
        }

        let standard_buttons = footer.is_none();
        let has_primary = primary_label.is_some();
        let has_secondary = secondary_label.is_some();
        let has_close = close_label.is_some();
        let dismiss_scrim = on_dismiss.clone();
        let mut footer_row = footer.or_else(|| {
            let has_buttons =
                primary_label.is_some() || secondary_label.is_some() || close_label.is_some();
            if !has_buttons {
                return None;
            }
            let mut row = div()
                .flex()
                .w_full()
                .items_center()
                .justify_end()
                .gap(spacing::S);
            if let Some(label) = secondary_label {
                let handler = on_secondary.clone();
                let accent = default_button == ContentDialogButton::Secondary;
                row = row.child(
                    Button::new((id.clone(), "secondary"), label)
                        .flex_1()
                        .min_w_0()
                        .max_w(metrics::CONTENT_DIALOG_BUTTON_MAX_WIDTH)
                        .variant(if accent {
                            crate::components::ButtonVariant::Accent
                        } else {
                            crate::components::ButtonVariant::Standard
                        })
                        .on_click(move |_, window, cx| {
                            if actions_enabled(open)
                                && let Some(handler) = &handler
                            {
                                handler(window, cx);
                            }
                        }),
                );
            }
            if let Some(label) = close_label {
                let dismiss = on_dismiss.clone();
                let close_state = state.clone();
                let accent = default_button == ContentDialogButton::Close;
                row = row.child(
                    Button::new((id.clone(), "close"), label)
                        .flex_1()
                        .min_w_0()
                        .max_w(metrics::CONTENT_DIALOG_BUTTON_MAX_WIDTH)
                        .variant(if accent {
                            crate::components::ButtonVariant::Accent
                        } else {
                            crate::components::ButtonVariant::Standard
                        })
                        .on_click(move |_, window, cx| {
                            if actions_enabled(open)
                                && let Some(handler) = &dismiss
                            {
                                restore_focus(&close_state, window, cx);
                                handler(window, cx);
                            }
                        }),
                );
            }
            if let Some(label) = primary_label {
                let handler = on_primary.clone();
                let accent = default_button == ContentDialogButton::Primary
                    || default_button == ContentDialogButton::None;
                row = row.child(
                    Button::new((id.clone(), "primary"), label)
                        .flex_1()
                        .min_w_0()
                        .max_w(metrics::CONTENT_DIALOG_BUTTON_MAX_WIDTH)
                        .variant(if accent {
                            crate::components::ButtonVariant::Accent
                        } else {
                            crate::components::ButtonVariant::Standard
                        })
                        .on_click(move |_, window, cx| {
                            if actions_enabled(open)
                                && let Some(handler) = &handler
                            {
                                handler(window, cx);
                            }
                        }),
                );
            }
            Some(row.into_any_element())
        });

        let card_focus = dialog_focus.clone();
        let key_focus = dialog_focus;
        let key_state = state.clone();
        let key_primary = on_primary.clone();
        let key_secondary = on_secondary.clone();
        let key_dismiss = on_dismiss.clone();
        let mut card = div()
            .id((id.clone(), "surface"))
            .role(Role::Dialog)
            .aria_label(title.clone())
            .w(width)
            .max_w_full()
            .flex()
            .flex_col()
            .rounded(radius::OVERLAY)
            .bg(theme.overlay)
            .border_1()
            .border_color(theme.line_strong)
            .shadow(theme::elevation_shadow(&theme, Elevation::Dialog))
            .opacity(presence)
            .relative()
            .top(px((1. - presence) * 8.))
            .when(open, move |card| {
                card.track_focus(&card_focus)
                    .focusable()
                    .tab_stop(false)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_key_down(move |event, window, cx| {
                        let key = event.keystroke.key.as_str();
                        match key {
                            "escape" => {
                                cx.stop_propagation();
                                if let Some(handler) = &key_dismiss {
                                    restore_focus(&key_state, window, cx);
                                    handler(window, cx);
                                }
                            }
                            "enter" if key_focus.is_focused(window) => {
                                cx.stop_propagation();
                                let action = default_action_available(
                                    default_button,
                                    has_primary,
                                    has_secondary,
                                    has_close,
                                    standard_buttons,
                                );
                                match action {
                                    Some(ContentDialogButton::Primary) => {
                                        if let Some(handler) = &key_primary {
                                            handler(window, cx);
                                        }
                                    }
                                    Some(ContentDialogButton::Secondary) => {
                                        if let Some(handler) = &key_secondary {
                                            handler(window, cx);
                                        }
                                    }
                                    Some(ContentDialogButton::Close) => {
                                        if let Some(handler) = &key_dismiss {
                                            restore_focus(&key_state, window, cx);
                                            handler(window, cx);
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            "tab" => {
                                cx.stop_propagation();
                                if event.keystroke.modifiers.shift {
                                    window.focus_prev(cx);
                                } else {
                                    window.focus_next(cx);
                                }
                                let inside = window
                                    .focused(cx)
                                    .is_some_and(|focused| key_focus.contains(&focused, window));
                                if !inside {
                                    window.focus(&key_focus, cx);
                                    window.focus_next(cx);
                                }
                            }
                            _ => {}
                        }
                    })
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .p(spacing::XXL)
                    .when(footer_row.is_some(), |body| {
                        body.border_b_1().border_color(theme.line)
                    })
                    .child(
                        div()
                            .pb(spacing::M)
                            .text_subtitle()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text)
                            .child(title),
                    )
                    .child(div().flex().flex_col().gap(spacing::L).children(children)),
            );
        if let Some(footer) = footer_row.take() {
            card = card.child(div().flex().flex_col().p(spacing::XXL).child(footer));
        }
        card.style().refine(&refine);
        let card = card.into_any_element();

        let mut scrim = div()
            .id((id.clone(), "scrim"))
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.scrim)
            .opacity(presence);
        if open {
            let dismiss_state = state.clone();
            scrim = scrim
                .occlude()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if let Some(handler) = &dismiss_scrim {
                        restore_focus(&dismiss_state, window, cx);
                        handler(window, cx);
                    }
                });
        }
        let mut scrim = scrim.child(card);
        if !actions_enabled(open) {
            scrim = scrim.child(
                div()
                    .id((id, "exit-blocker"))
                    .absolute()
                    .inset_0()
                    .occlude(),
            );
        }
        let scrim = scrim.into_any_element();

        deferred(scrim).with_priority(200).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_dialog_actions_are_ignored() {
        assert!(!actions_enabled(false));
        assert!(actions_enabled(true));
    }

    #[test]
    fn default_action_requires_its_button() {
        assert_eq!(
            default_action_available(ContentDialogButton::Primary, true, true, true, true),
            Some(ContentDialogButton::Primary)
        );
        assert_eq!(
            default_action_available(ContentDialogButton::Primary, false, true, true, true),
            None
        );
        assert_eq!(
            default_action_available(ContentDialogButton::Primary, true, true, true, false),
            None
        );
        assert_eq!(
            default_action_available(ContentDialogButton::None, true, true, true, true),
            None
        );
    }
}
