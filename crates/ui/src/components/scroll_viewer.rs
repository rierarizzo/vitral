//! A scrollable viewport with smooth wheel scrolling, like WinUI's `ScrollViewer`.

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, ScrollEvent, ScrollHandle,
    StyleRefinement, Styled, Window, div, prelude::*,
};

use crate::primitives::scrollbar::{Scrollbar, ScrollbarAxis, scrollbar_element};
use crate::scroll::SmoothScroll;
use crate::theme::Theme;

struct ViewportState {
    handle: ScrollHandle,
    smooth: SmoothScroll,
    bar: Scrollbar,
}

/// A vertical scroll container. Pass a `ScrollHandle` when the app needs to
/// scroll programmatically; otherwise the viewport keeps its own handle.
///
/// Size it like any other element (`h`, `flex_1`, `size_full`) so the viewport
/// has a bounded height to scroll within. The overlay scrollbar starts hidden
/// and appears while scrolling or when the pointer reaches the viewport edge.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _viewer = ScrollViewer::new("details")
///     .h_full()
///     .child(TextBlock::new("Scrollable content"));
/// ```
#[derive(IntoElement)]
pub struct ScrollViewer {
    id: ElementId,
    handle: Option<ScrollHandle>,
    children: Vec<AnyElement>,
    refine: StyleRefinement,
}

impl ScrollViewer {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            handle: None,
            children: Vec::new(),
            refine: StyleRefinement::default(),
        }
    }

    pub fn handle(mut self, handle: ScrollHandle) -> Self {
        self.handle = Some(handle);
        self
    }

    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl Styled for ScrollViewer {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for ScrollViewer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            handle,
            children,
            refine,
        } = self;
        let state =
            window.use_keyed_state((id.clone(), "scroll-viewer"), cx, |_, _| ViewportState {
                handle: handle.clone().unwrap_or_default(),
                smooth: SmoothScroll::new(),
                bar: Scrollbar::new(),
            });
        let handle = handle.unwrap_or_else(|| state.read(cx).handle.clone());
        let wheel_handle = handle.clone();
        let scroll_state = state.clone();
        let view_id = window.current_view();
        state.update(cx, |state, cx| {
            state.smooth.advance(&handle, window, cx);
        });
        let bar = state.read(cx).bar.clone();
        let bar_paint = bar.prepare(&handle, ScrollbarAxis::Vertical, window, cx);
        let theme = *Theme::global(cx);
        let overlay = scrollbar_element(
            (id.clone(), "scrollbar"),
            ScrollbarAxis::Vertical,
            bar.clone(),
            handle.clone(),
            bar_paint,
            theme,
        );

        let viewport = div()
            .id(id)
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .track_scroll(&handle)
            .on_scroll(move |event: &ScrollEvent, window, cx| {
                let state = scroll_state.clone();
                let moved = state.update(cx, |state, cx| {
                    state.smooth.on_wheel(&wheel_handle, event, window, cx)
                });
                if moved {
                    cx.notify(view_id);
                }
            })
            .children(children);
        let mut root = div()
            .relative()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(viewport)
            .child(overlay);
        root.style().refine(&refine);
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacing_an_explicit_handle_replaces_the_stored_one() {
        let first = ScrollHandle::new();
        let second = ScrollHandle::new();
        second.set_offset(gpui::point(gpui::px(0.), gpui::px(-24.)));
        let viewer = ScrollViewer::new("scroll")
            .handle(first)
            .handle(second.clone());
        assert_eq!(viewer.handle.unwrap().offset().y, gpui::px(-24.));
        assert_eq!(second.offset().y, gpui::px(-24.));
    }
}
