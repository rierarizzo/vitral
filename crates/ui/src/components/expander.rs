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
use crate::theme::{self, Theme};

struct ExpanderState {
    open: bool,
    from: f32,
    to: f32,
    at: Instant,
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
        let state = window.use_keyed_state((id.clone(), "expander"), cx, |_, _| ExpanderState {
            open,
            from: if open { 1. } else { 0. },
            to: if open { 1. } else { 0. },
            at: Instant::now(),
        });
        let config = motion::MotionConfig::global(cx);
        let now = Instant::now();
        let reduce_motion = !config.active(cx);
        let (progress, animating) = state.update(cx, |state, _| {
            if state.open != open {
                state.from = expander_progress(state.from, state.to, state.at, now, config.fast);
                state.open = open;
                state.to = if open { 1. } else { 0. };
                state.at = now;
            }
            if reduce_motion {
                state.from = state.to;
                return (state.to, false);
            }
            let value = expander_progress(state.from, state.to, state.at, now, config.fast);
            let animating =
                state.from != state.to && now.saturating_duration_since(state.at) < config.fast;
            (value, animating)
        });
        if animating {
            window.request_animation_frame();
        }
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
            .gap(px(8.))
            .h(px(44.))
            .px(px(12.))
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
            section = section.child(div().px(px(12.)).pb(px(12.)).child(
                div().child(body).with_animation(
                    (id, "expander-content"),
                    config.enter_animation(),
                    |el, t| el.opacity(t).relative().top(px((1. - t) * 4.)),
                ),
            ));
        }
        section.style().refine(&refine);
        section
    }
}

fn expander_progress(
    from: f32,
    to: f32,
    at: Instant,
    now: Instant,
    duration: std::time::Duration,
) -> f32 {
    if from == to {
        return to;
    }
    let elapsed = now.saturating_duration_since(at).as_secs_f32();
    let total = duration.as_secs_f32();
    if total <= 0. {
        return to;
    }
    let t = (elapsed / total).clamp(0., 1.);
    from + (to - from) * motion::ease_out_soft(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_expander_chevron_rotates_between_states() {
        let at = Instant::now();
        assert_eq!(expander_progress(0., 1., at, at, motion::FAST), 0.);
        let halfway = expander_progress(0., 1., at, at + motion::FAST / 2, motion::FAST);
        assert!(halfway > 0.5 && halfway < 1.);
        assert!((expander_progress(0., 1., at, at + motion::FAST, motion::FAST) - 1.).abs() < 1e-6);
    }
}
