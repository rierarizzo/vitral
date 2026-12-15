//! A compact page indicator made of pips.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString, StyleRefinement,
    Styled, Window, div, prelude::*, px,
};

use crate::motion;
use crate::primitives::ButtonBase;
use crate::theme::{self, Theme};

const SLOT: f32 = 18.;

/// What a [`PipsPager`] runs when a pip is chosen.
pub type PipsPagerHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

struct PagerState {
    selected: usize,
    previous: Option<usize>,
    at: Instant,
}

/// A row of dots showing the current page of a small set.
///
/// Selection is controlled by the app through [`selected`](Self::selected),
/// a zero-based page index in `0..count`, and defaults to page `0`.
#[derive(IntoElement)]
pub struct PipsPager {
    id: ElementId,
    count: usize,
    selected: usize,
    on_select: Option<PipsPagerHandler>,
    refine: StyleRefinement,
}

impl PipsPager {
    pub fn new(id: impl Into<ElementId>, count: usize) -> Self {
        Self {
            id: id.into(),
            count,
            selected: 0,
            on_select: None,
            refine: StyleRefinement::default(),
        }
    }

    /// Selects the zero-based page index. Defaults to `0`.
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }

    /// Runs when the user picks another page, with its zero-based index.
    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Styled for PipsPager {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for PipsPager {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            count,
            selected,
            on_select,
            refine,
        } = self;
        let state = window.use_keyed_state((id.clone(), "pips-pager"), cx, |_, _| PagerState {
            selected,
            previous: None,
            at: Instant::now(),
        });
        let config = motion::MotionConfig::global(cx);
        let now = Instant::now();
        let reduce_motion = !config.active(cx);
        let (previous, progress, animating) = state.update(cx, |state, _| {
            if state.selected != selected {
                state.previous = Some(state.selected);
                state.selected = selected;
                state.at = now;
            }
            if reduce_motion {
                state.previous = None;
                return (None, 1., false);
            }
            let Some(previous) = state.previous else {
                return (None, 1., false);
            };
            let total = config.base.as_secs_f32();
            if total <= 0. {
                state.previous = None;
                return (None, 1., false);
            }
            let t = now.saturating_duration_since(state.at).as_secs_f32() / total;
            if t >= 1. {
                state.previous = None;
                (None, 1., false)
            } else {
                (Some(previous), motion::ease_out_soft(t.clamp(0., 1.)), true)
            }
        });
        if animating {
            window.request_animation_frame();
        }

        let mut pager = div()
            .id(id.clone())
            .role(Role::TabList)
            .flex()
            .flex_none()
            .items_center()
            .h(px(SLOT));
        for ix in 0..count {
            let amount = pip_amount(ix, selected, previous, progress);
            let is_selected = ix == selected;
            let on_select = on_select.clone();
            let clickable = on_select.is_some();
            let item_id = (id.clone(), SharedString::from(format!("pip-{ix}")));
            let pip = ButtonBase::new(item_id)
                .role(Role::Tab)
                .accessibility_label(format!("Page {} of {}", ix + 1, count))
                .aria_selected(is_selected)
                .focusable(clickable)
                .tab_stop(clickable)
                .relative()
                .w(px(SLOT))
                .h(px(SLOT))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(999.))
                .when(clickable, |pip| {
                    pip.focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                        .cursor_pointer()
                        .hover(move |style| style.bg(theme.wash))
                })
                .when_some(on_select, |pip, handler| {
                    pip.on_click(move |_, window, cx| handler(ix, window, cx))
                })
                .child(
                    div()
                        .h(px(6.))
                        .w(px(6. + 10. * amount))
                        .rounded(px(999.))
                        .bg(theme::blend(theme.wash_strong, theme.accent, amount)),
                );
            pager = pager.child(pip);
        }
        pager.style().refine(&refine);
        pager
    }
}

fn pip_amount(index: usize, selected: usize, previous: Option<usize>, progress: f32) -> f32 {
    if index == selected {
        progress.clamp(0., 1.)
    } else if previous == Some(index) {
        (1. - progress).clamp(0., 1.)
    } else {
        0.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_active_pip_stretches_between_pages() {
        assert_eq!(pip_amount(1, 1, None, 1.), 1.);
        assert_eq!(pip_amount(0, 1, Some(0), 0.), 1.);
        assert_eq!(pip_amount(0, 1, Some(0), 1.), 0.);
        assert_eq!(pip_amount(1, 1, Some(0), 0.5), 0.5);
        assert_eq!(pip_amount(2, 1, Some(0), 0.5), 0.);
    }
}
