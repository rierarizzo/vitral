//! The scrolling content page.

use gpui::{
    AnimationExt as _, AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce,
    ScrollHandle, Window, div, prelude::*,
};

use crate::components::ScrollViewer;
use crate::motion;
use crate::spacing;

/// The scrolling page area: `XXL` content padding inside the scroll viewport,
/// an `XXL` column for sections and the enter transition. `AppShell` owns the
/// layered content surface behind it.
/// `id` drives the enter animation and keys the scroll state; pass a
/// page-dependent id to replay the transition and start at the top on
/// navigation.
///
/// The viewport is full-bleed, so scrolled content clips at the page edges
/// instead of a fixed padding frame.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _page = Page::new("notes-page")
///     .child(PageHeader::new("Home").description("Recent notes."))
///     .child(Section::new("Recent").child(TextBlock::new("Nothing yet.")));
/// ```
#[derive(IntoElement)]
pub struct Page {
    id: ElementId,
    scroll: Option<ScrollHandle>,
    children: Vec<AnyElement>,
}

impl Page {
    /// Creates an empty page with the element id used for its enter transition.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            scroll: None,
            children: Vec::new(),
        }
    }

    /// Attaches an app-owned scroll handle, like `ScrollViewer::handle`.
    pub fn scroll(mut self, scroll: ScrollHandle) -> Self {
        self.scroll = Some(scroll);
        self
    }
}

impl ParentElement for Page {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Page {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            scroll,
            children,
        } = self;
        let config = motion::MotionConfig::global(cx);
        let scroll_id = (id.clone(), "vitral-page");
        let body = div()
            .w_full()
            .px(spacing::XXL)
            .py(spacing::XXL)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::XXL)
                    .w_full()
                    .children(children),
            )
            .with_animation(id, config.enter_animation(), |el, t| {
                el.opacity(t).relative().top(gpui::px((1. - t) * 6.))
            });

        let mut viewer = ScrollViewer::new(scroll_id).flex_1().h_full().child(body);
        if let Some(scroll) = scroll {
            viewer = viewer.handle(scroll);
        }
        viewer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spacing::{self, Space};
    use gpui::Pixels;

    #[test]
    fn page_stores_its_scroll_handle() {
        let page = Page::new("content");
        assert!(page.scroll.is_none());
        assert!(page.children.is_empty());

        let with_scroll = Page::new("content").scroll(ScrollHandle::new());
        assert!(with_scroll.scroll.is_some());
        assert_eq!(Pixels::from(Space::Xxl), spacing::XXL);
    }
}
