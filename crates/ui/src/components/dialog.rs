//! A modal dialog: a scrim, a raised surface and an enter transition.

use std::rc::Rc;

use gpui::{
    AnimationExt as _, AnyElement, App, ElementId, FontWeight, IntoElement, MouseButton,
    ParentElement, Pixels, RenderOnce, Role, SharedString, StyleRefinement, Styled, Window,
    deferred, div, prelude::*, px, rgba,
};

use crate::components::Button;
use crate::motion;
use crate::theme::{self, Theme};

/// What a dialog runs when the scrim is clicked or the close button is pressed.
pub type DialogDismissHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A controlled modal dialog painted above the window.
#[derive(IntoElement)]
pub struct Dialog {
    id: ElementId,
    title: SharedString,
    open: bool,
    width: Pixels,
    close_label: Option<SharedString>,
    footer: Option<AnyElement>,
    on_dismiss: Option<DialogDismissHandler>,
    children: Vec<AnyElement>,
    refine: StyleRefinement,
}

impl Dialog {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            open: true,
            width: px(420.),
            close_label: None,
            footer: None,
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

    /// Adds the standard close button to the footer with this label.
    pub fn close_label(mut self, label: impl Into<SharedString>) -> Self {
        self.close_label = Some(label.into());
        self
    }

    /// A custom footer instead of the standard close button.
    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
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

impl Styled for Dialog {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for Dialog {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            title,
            open,
            width,
            close_label,
            footer,
            on_dismiss,
            children,
            refine,
        } = self;
        if !open {
            return div().into_any_element();
        }

        let dismiss_scrim = on_dismiss.clone();
        let dismiss_button = on_dismiss.clone();
        let mut footer_row = footer.or_else(|| {
            close_label.map(|label| {
                Button::new((id.clone(), "close"), label)
                    .on_click(move |_, window, cx| {
                        if let Some(handler) = &dismiss_button {
                            handler(window, cx);
                        }
                    })
                    .into_any_element()
            })
        });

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
        let card = card.with_animation((id.clone(), "card-enter"), motion::enter(), |el, t| {
            el.opacity(t).relative().top(px((1. - t) * 8.))
        });

        let scrim = div()
            .id((id.clone(), "scrim"))
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x00000066))
            .occlude()
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if let Some(handler) = &dismiss_scrim {
                    handler(window, cx);
                }
            })
            .child(card)
            .with_animation((id, "scrim-enter"), motion::enter(), |el, t| el.opacity(t));

        deferred(scrim).with_priority(200).into_any_element()
    }
}
