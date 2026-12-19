//! A status banner for informational, success, warning and error messages.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, Rgba, Role, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::components::{FontIcon, IconButton};
use crate::metrics;
use crate::motion;
use crate::radius;
use crate::spacing;
use crate::theme::{Theme, TypeScale};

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

struct InfoBarState {
    transition: motion::Transition,
}

/// A full-width status banner with an optional action and close button.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _bar = InfoBar::new("sync-status", "Sync failed")
///     .severity(InfoBarSeverity::Error)
///     .message("Check your connection and try again.")
///     .action(Button::new("retry", "Retry"))
///     .open(true)
///     .on_close(|_, _| {});
/// ```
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
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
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
        let m = motion::Motion::from_app(cx);
        let state =
            window.use_keyed_state((id.clone(), "infobar-presence"), cx, |_, _| InfoBarState {
                transition: motion::Transition::new(if open { 1. } else { 0. }),
            });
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
            return div().hidden().into_any_element();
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
            .aria_label(title.clone())
            .when_some(message.clone(), |row, message| {
                row.aria_description(message)
            })
            .w_full()
            .flex()
            .items_start()
            .gap(metrics::INFO_BAR_ICON_GAP)
            .min_h(metrics::INFO_BAR_MIN_HEIGHT)
            .px(spacing::L)
            .pt(metrics::INFO_BAR_PADDING_TOP)
            .pb(metrics::INFO_BAR_PADDING_BOTTOM)
            .rounded(radius::CONTROL)
            .border_1()
            .border_color(Rgba { a: 0.28, ..color })
            .bg(Rgba { a: 0.12, ..color })
            .text_color(theme.text)
            .child(
                div()
                    .flex_none()
                    .mt(spacing::XXS)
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
                            .text_body()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .children(message.map(|message| {
                        div()
                            .text_caption()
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
        row.opacity(presence)
            .relative()
            .top(px((1. - presence) * 4.))
            .into_any_element()
    }
}
