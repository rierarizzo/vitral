//! A scrollable viewport with smooth wheel scrolling, like WinUI's `ScrollViewer`.

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, ScrollEvent, ScrollHandle,
    StyleRefinement, Styled, Window, div, prelude::*,
};

use crate::scroll::SmoothScroll;

struct ViewportState {
    handle: ScrollHandle,
    smooth: SmoothScroll,
}

/// A vertical scroll container. Pass a `ScrollHandle` when the app needs to
/// scroll programmatically; otherwise the viewport keeps its own handle.
///
/// Size it like any other element (`h`, `flex_1`, `size_full`) so the viewport
/// has a bounded height to scroll within.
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
            });
        let handle = handle.unwrap_or_else(|| state.read(cx).handle.clone());
        let scroll_state = state.clone();
        let view_id = window.current_view();
        state.update(cx, |state, cx| {
            state.smooth.advance(&handle, window, cx);
        });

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
                state.update(cx, |state, cx| {
                    let ViewportState { handle, smooth } = state;
                    if smooth.on_wheel(handle, event, window, cx) {
                        window.on_next_frame(move |_, cx| cx.notify(view_id));
                    }
                });
            })
            .children(children);
        let mut root = div()
            .min_h_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(viewport);
        root.style().refine(&refine);
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_explicit_handle_is_kept() {
        let handle = ScrollHandle::new();
        handle.set_offset(gpui::point(gpui::px(0.), gpui::px(-12.)));
        let viewer = ScrollViewer::new("scroll").handle(handle.clone());
        assert!(viewer.handle.is_some());
        assert_eq!(viewer.handle.unwrap().offset().y, gpui::px(-12.));
    }
}
