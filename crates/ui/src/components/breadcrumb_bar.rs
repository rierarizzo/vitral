//! A trail of links to the current location.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::components::FontIcon;
use crate::motion;
use crate::primitives::ButtonBase;
use crate::radius;
use crate::spacing;
use crate::theme::{self, Theme, TypeScale};

/// What a [`BreadcrumbBar`] runs when an ancestor crumb is clicked.
pub type BreadcrumbHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

struct BreadcrumbState {
    items: Vec<SharedString>,
    transition: motion::Transition,
}

/// A horizontal path of crumbs; the last one is the current page.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _crumbs = BreadcrumbBar::new("path", ["Home", "Documents", "Report"])
///     .on_click(|_index, _, _| {});
/// ```
#[derive(IntoElement)]
pub struct BreadcrumbBar {
    id: ElementId,
    items: Vec<SharedString>,
    on_click: Option<BreadcrumbHandler>,
    refine: StyleRefinement,
}

impl BreadcrumbBar {
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().map(Into::into).collect(),
            on_click: None,
            refine: StyleRefinement::default(),
        }
    }

    pub fn on_click(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for BreadcrumbBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for BreadcrumbBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            items,
            on_click,
            refine,
        } = self;
        let m = motion::Motion::from_app(cx);
        let state =
            window.use_keyed_state((id.clone(), "breadcrumb"), cx, |_, _| BreadcrumbState {
                items: items.clone(),
                transition: motion::Transition::new(1.),
            });
        let now = Instant::now();
        let (presence, animating) = state.update(cx, |state, _| {
            if state.items != items {
                state.items = items.clone();
                state.transition.restart(0., 1., now);
            }
            state
                .transition
                .update(1., m.fast, motion::ease_out_soft, now, m.reduced)
        });
        motion::request_frame(window, animating);
        let presence = presence.clamp(0., 1.);
        let last = items.len().saturating_sub(1);
        let mut bar = div()
            .id(id.clone())
            .flex()
            .flex_none()
            .items_center()
            .gap(spacing::XXS)
            .h(px(28.))
            .opacity(presence)
            .relative()
            .top(px((1. - presence) * 4.));
        for (ix, label) in items.into_iter().enumerate() {
            let is_last = ix == last;
            let handler = on_click.clone();
            let clickable = !is_last && handler.is_some();
            let crumb_id = (id.clone(), SharedString::from(format!("crumb-{ix}")));
            let mut crumb = ButtonBase::new(crumb_id)
                .role(if clickable { Role::Link } else { Role::Label })
                .accessibility_label(label.clone())
                .focusable(clickable)
                .tab_stop(clickable)
                .flex()
                .flex_none()
                .items_center()
                .h(px(24.))
                .px(spacing::S_NUDGE)
                .rounded(radius::CONTROL)
                .text_body()
                .font_weight(if is_last {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if is_last {
                    theme.text
                } else {
                    theme.text_muted
                })
                .child(label);
            if clickable {
                crumb = crumb
                    .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                    .cursor_pointer()
                    .hover(move |style| style.bg(theme.wash).text_color(theme.text))
                    .on_click(move |_, window, cx| {
                        if let Some(handler) = &handler {
                            handler(ix, window, cx);
                        }
                    });
            }
            bar = bar.child(crumb);
            if !is_last {
                bar = bar.child(
                    div()
                        .flex_none()
                        .text_color(theme.text_subtle)
                        .child(FontIcon::new("\u{E76C}").size(px(10.))),
                );
            }
        }
        bar.style().refine(&refine);
        bar
    }
}
