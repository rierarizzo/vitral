//! A compact page indicator made of pips.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ElementId, FocusHandle, IntoElement, KeyDownEvent, ParentElement, RenderOnce, Role,
    SharedString, StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::motion;
use crate::primitives::ButtonBase;
use crate::radius;
use crate::theme::{self, Theme};

const SLOT: f32 = 18.;

/// What a [`PipsPager`] runs when a pip is chosen.
pub type PipsPagerHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

struct PagerState {
    selected: usize,
    previous: Option<usize>,
    progress: motion::Transition,
    focus_handles: Vec<FocusHandle>,
}

/// A row of dots showing the current page of a small set.
///
/// Selection is controlled by the app through [`selected`](Self::selected),
/// a zero-based page index in `0..count`, and defaults to page `0`.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _pager = PipsPager::new("onboarding", 3)
///     .selected(0)
///     .on_select(|_page, _, _| {});
/// ```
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
        let m = motion::Motion::from_app(cx);
        let selected = selected.min(count.saturating_sub(1));
        let state = window.use_keyed_state((id.clone(), "pips-pager"), cx, |_, cx| PagerState {
            selected,
            previous: None,
            progress: motion::Transition::new(1.),
            focus_handles: (0..count).map(|_| cx.focus_handle()).collect(),
        });
        let now = Instant::now();
        let (previous, progress, animating) = state.update(cx, |state, cx| {
            while state.focus_handles.len() < count {
                state.focus_handles.push(cx.focus_handle());
            }
            state.focus_handles.truncate(count);
            if state.selected != selected {
                state.previous = Some(state.selected);
                state.selected = selected;
                state.progress.restart(0., 1., now);
            }
            let Some(previous) = state.previous else {
                return (None, 1., false);
            };
            let (t, animating) = state.progress.progress(now, m.base, m.reduced);
            if !animating {
                state.previous = None;
                return (None, 1., false);
            }
            (Some(previous), motion::ease_out_soft(t.clamp(0., 1.)), true)
        });
        motion::request_frame(window, animating);
        let focus_handles = state.read(cx).focus_handles.clone();
        let key_handles = focus_handles.clone();
        let key_on_select = on_select.clone();
        let key_selected = selected;

        let mut pager = div()
            .id(id.clone())
            .role(Role::TabList)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let Some(next) = pip_for_key(&event.keystroke.key, key_selected, count) else {
                    return;
                };
                cx.stop_propagation();
                if let Some(handle) = key_handles.get(next) {
                    window.focus(handle, cx);
                }
                if next != key_selected
                    && let Some(handler) = &key_on_select
                {
                    handler(next, window, cx);
                }
            })
            .flex()
            .flex_none()
            .items_center()
            .h(px(SLOT));
        for (ix, focus_handle) in focus_handles.iter().enumerate() {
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
                .focus_handle(focus_handle.clone())
                .tab_stop(clickable && is_selected)
                .relative()
                .w(px(SLOT))
                .h(px(SLOT))
                .flex()
                .items_center()
                .justify_center()
                .rounded(radius::PILL)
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
                        .rounded(radius::PILL)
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

fn pip_for_key(key: &str, selected: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let selected = selected.min(last);
    Some(match key {
        "left" | "up" => selected.saturating_sub(1),
        "right" | "down" => (selected + 1).min(last),
        "home" => 0,
        "end" => last,
        _ => return None,
    })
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

    #[test]
    fn arrows_stay_inside_the_page_range() {
        assert_eq!(pip_for_key("left", 0, 3), Some(0));
        assert_eq!(pip_for_key("right", 2, 3), Some(2));
        assert_eq!(pip_for_key("right", 0, 3), Some(1));
        assert_eq!(pip_for_key("end", 0, 3), Some(2));
        assert_eq!(pip_for_key("home", 2, 3), Some(0));
        assert_eq!(pip_for_key("left", 5, 3), Some(1));
        assert_eq!(pip_for_key("right", 0, 0), None);
    }
}
