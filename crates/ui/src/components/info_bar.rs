//! A status banner for informational, success, warning and error messages.

use std::rc::Rc;

use gpui::{
    AnimationExt as _, AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, Rgba,
    Role, SharedString, StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::components::{FontIcon, IconButton};
use crate::motion;
use crate::spacing;
use crate::theme::Theme;

/// How an [`InfoBar`] reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InfoBarSeverity {
    #[default]
    Informational,
    Success,
    Warning,
    Error,
}

/// What the close button runs.
pub type InfoBarCloseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A full-width status banner with an optional action and close button.
#[derive(IntoElement)]
pub struct InfoBar {
    id: ElementId,
    open: bool,
    severity: InfoBarSeverity,
    title: SharedString,
    message: Option<SharedString>,
    action: Option<AnyElement>,
    on_close: Option<InfoBarCloseHandler>,
    refine: StyleRefinement,
}

impl InfoBar {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            open: true,
            severity: InfoBarSeverity::default(),
            title: title.into(),
            message: None,
            action: None,
            on_close: None,
            refine: StyleRefinement::default(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn severity(mut self, severity: InfoBarSeverity) -> Self {
        self.severity = severity;
        self
    }

    pub fn message(mut self, message: impl Into<SharedString>) -> Self {
        self.message = Some(message.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }

    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl Styled for InfoBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for InfoBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            open,
            severity,
            title,
            message,
            action,
            on_close,
            refine,
        } = self;
        if !open {
            return div().into_any_element();
        }
        let (color, glyph) = match severity {
            InfoBarSeverity::Informational => (theme.accent, "\u{E946}"),
            InfoBarSeverity::Success => (theme.success, "\u{E73E}"),
            InfoBarSeverity::Warning => (theme.warning, "\u{E7BA}"),
            InfoBarSeverity::Error => (theme.danger_text, "\u{E783}"),
        };
        let mut row = div()
            .id(id.clone())
            .role(Role::Alert)
            .w_full()
            .flex()
            .items_start()
            .gap(spacing::M_NUDGE)
            .p(spacing::M)
            .rounded(px(8.))
            .border_1()
            .border_color(Rgba { a: 0.28, ..color })
            .bg(Rgba { a: 0.12, ..color })
            .text_color(theme.text)
            .child(
                div()
                    .flex_none()
                    .mt(px(1.))
                    .text_color(color)
                    .child(FontIcon::new(glyph).size(px(16.))),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(spacing::XXS)
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .children(message.map(|message| {
                        div()
                            .text_size(px(12.))
                            .line_height(px(17.))
                            .text_color(theme.text_muted)
                            .child(message)
                    })),
            )
            .children(action);
        if let Some(handler) = on_close {
            row = row.child(
                IconButton::new((id.clone(), "close"), "\u{E8BB}", "Close")
                    .on_click(move |_, window, cx| handler(window, cx)),
            );
        }
        row.style().refine(&refine);
        row.with_animation(
            (id, "enter"),
            motion::MotionConfig::global(cx).enter_animation(),
            |el, t| el.opacity(t).relative().top(px((1. - t) * 4.)),
        )
        .into_any_element()
    }
}
