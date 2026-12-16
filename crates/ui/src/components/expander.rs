//! A collapsible section with a header and content.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnimationExt as _, AnyElement, App, ElementId, FontWeight, IntoElement, ParentElement,
    RenderOnce, Role, SharedString, StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::components::FontIcon;
use crate::motion;
use crate::primitives::ButtonBase;
use crate::spacing;
use crate::theme::{self, Theme};

struct ExpanderState {
    transition: motion::Transition,
}

/// What an [`Expander`] runs when its header is toggled.
pub type ExpanderHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// A section that shows or hides its content.
#[derive(IntoElement)]
pub struct Expander {
    id: ElementId,
    header: SharedString,
    open: bool,
    content: Option<AnyElement>,
    on_toggle: Option<ExpanderHandler>,
    refine: StyleRefinement,
}

impl Expander {
    pub fn new(id: impl Into<ElementId>, header: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            header: header.into(),
            open: false,
            content: None,
            on_toggle: None,
            refine: StyleRefinement::default(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    pub fn on_toggle(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl Styled for Expander {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for Expander {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            header,
            open,
            content,
            on_toggle,
            refine,
        } = self;
        let m = motion::Motion::from_app(cx);
        let state = window.use_keyed_state((id.clone(), "expander"), cx, |_, _| ExpanderState {
            transition: motion::Transition::new(if open { 1. } else { 0. }),
        });
        let now = Instant::now();
        let (progress, animating) = state.update(cx, |state, _| {
            state.transition.update(
                if open { 1. } else { 0. },
                m.fast,
                motion::ease_out_soft,
                now,
                m.reduced,
            )
        });
        motion::request_frame(window, animating);
        let at = progress.clamp(0., 1.);
        let chevron = div()
            .relative()
            .size(px(16.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .absolute()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity((1. - at).clamp(0., 1.))
                    .child(FontIcon::new("\u{E70D}").size(px(10.))),
            )
            .child(
                div()
                    .absolute()
                    .size_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(at.clamp(0., 1.))
                    .child(FontIcon::new("\u{E70E}").size(px(10.))),
            );
        let clickable = on_toggle.is_some();
        let mut toggle = ButtonBase::new(id.clone())
            .role(Role::Button)
            .accessibility_label(header.clone())
            .aria_expanded(open)
            .focusable(clickable)
            .tab_stop(clickable)
            .flex()
            .w_full()
            .items_center()
            .justify_between()
            .gap(spacing::S)
            .h(px(44.))
            .px(spacing::M)
            .rounded(px(8.))
            .text_size(px(14.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme.text)
            .child(header)
            .child(chevron);
        if clickable {
            toggle = toggle
                .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                .cursor_pointer()
                .hover(move |style| style.bg(theme.wash))
                .on_click(move |_, window, cx| {
                    if let Some(handler) = &on_toggle {
                        handler(!open, window, cx);
                    }
                });
        }

        let mut section = div()
            .id(id.clone())
            .flex()
            .flex_col()
            .w_full()
            .child(toggle);
        if open {
            let body = content.unwrap_or_else(|| div().into_any_element());
            let body = div()
                .child(body)
                .with_animation(
                    (id, "expander-content"),
                    motion::MotionConfig::global(cx).enter_animation(),
                    |el, t| el.opacity(t).relative().top(px((1. - t) * 4.)),
                )
                .into_any_element();
            section = section.child(div().px(spacing::M).pb(spacing::M).child(body));
        }
        section.style().refine(&refine);
        section
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_expander_chevron_rotates_between_states() {
        let at = Instant::now();
        let mut transition = motion::Transition::new(0.);
        assert_eq!(
            transition.update(1., motion::FAST, motion::ease_out_soft, at, false),
            (0., true)
        );
        let halfway =
            transition.value_at(at + motion::FAST / 2, motion::FAST, motion::ease_out_soft);
        assert!(halfway > 0.5 && halfway < 1.);
        let done = transition.update(
            1.,
            motion::FAST,
            motion::ease_out_soft,
            at + motion::FAST,
            false,
        );
        assert_eq!(done, (1., false));
    }
}
