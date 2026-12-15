//! A modal dialog: a scrim, a raised surface and an enter transition, like WinUI's `ContentDialog`.

use std::rc::Rc;

use gpui::{
    AnimationExt as _, AnyElement, App, ElementId, FontWeight, IntoElement, MouseButton,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StyleRefinement, Styled, Window,
    deferred, div, prelude::*, px,
};

use crate::components::Button;
use crate::motion;
use crate::theme::{self, Theme};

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

/// A controlled modal dialog painted above the window.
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
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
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
        if !open {
            return div().into_any_element();
        }

        let dismiss_scrim = on_dismiss.clone();
        let mut footer_row = footer.or_else(|| {
            let has_buttons =
                primary_label.is_some() || secondary_label.is_some() || close_label.is_some();
            if !has_buttons {
                return None;
            }
            let mut row = div().flex().items_center().justify_end().gap(px(8.));
            if let Some(label) = secondary_label {
                let handler = on_secondary.clone();
                let accent = default_button == ContentDialogButton::Secondary;
                row = row.child(
                    Button::new((id.clone(), "secondary"), label)
                        .variant(if accent {
                            crate::components::ButtonVariant::Accent
                        } else {
                            crate::components::ButtonVariant::Standard
                        })
                        .on_click(move |_, window, cx| {
                            if let Some(handler) = &handler {
                                handler(window, cx);
                            }
                        }),
                );
            }
            if let Some(label) = close_label {
                let dismiss = on_dismiss.clone();
                let accent = default_button == ContentDialogButton::Close;
                row = row.child(
                    Button::new((id.clone(), "close"), label)
                        .variant(if accent {
                            crate::components::ButtonVariant::Accent
                        } else {
                            crate::components::ButtonVariant::Standard
                        })
                        .on_click(move |_, window, cx| {
                            if let Some(handler) = &dismiss {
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
                        .variant(if accent {
                            crate::components::ButtonVariant::Accent
                        } else {
                            crate::components::ButtonVariant::Standard
                        })
                        .on_click(move |_, window, cx| {
                            if let Some(handler) = &handler {
                                handler(window, cx);
                            }
                        }),
                );
            }
            Some(row.into_any_element())
        });

        let config = motion::MotionConfig::global(cx);
        let mut card = div()
            .id((id.clone(), "surface"))
            .role(Role::Dialog)
            .aria_label(title.clone())
            .w(width)
            .max_w_full()
            .flex()
            .flex_col()
            .gap(px(14.))
            .p(px(24.))
            .rounded(px(12.))
            .bg(theme.overlay)
            .border_1()
            .border_color(theme.line_strong)
            .shadow(vec![theme::overlay_shadow(&theme)])
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .text_size(px(20.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text)
                    .child(title),
            )
            .children(children);
        if let Some(footer) = footer_row.take() {
            card = card.child(div().flex().justify_end().child(footer));
        }
        card.style().refine(&refine);
        let card = card.with_animation(
            (id.clone(), "card-enter"),
            config.enter_animation(),
            |el, t| el.opacity(t).relative().top(px((1. - t) * 8.)),
        );

        let scrim = div()
            .id((id.clone(), "scrim"))
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(theme.scrim)
            .occlude()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if let Some(handler) = &dismiss_scrim {
                    handler(window, cx);
                }
            })
            .child(card)
            .with_animation((id, "scrim-enter"), config.enter_animation(), |el, t| {
                el.opacity(t)
            });

        deferred(scrim).with_priority(200).into_any_element()
    }
}

/// Backwards-compatible name for [`ContentDialog`].
pub type Dialog = ContentDialog;
