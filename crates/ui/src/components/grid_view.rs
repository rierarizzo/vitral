//! A wrapping grid of selectable items, like WinUI's `GridView`.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, Role, ScrollEvent,
    ScrollHandle, StyleRefinement, Styled, Window, div, prelude::*,
};

use crate::components::list_view::{
    ListViewItemClickHandler, ListViewSelectionHandler, ListViewSelectionMode,
};
use crate::motion;
use crate::primitives::ButtonBase;
use crate::radius;
use crate::scroll::SmoothScroll;
use crate::spacing;
use crate::theme::{self, Theme};

struct GridScroll {
    handle: ScrollHandle,
    smooth: SmoothScroll,
    selections: Vec<motion::Transition>,
}

/// One tile of a [`GridView`].
pub struct GridViewItem {
    content: Option<AnyElement>,
    width: Option<Pixels>,
    height: Option<Pixels>,
    disabled: bool,
}

impl Default for GridViewItem {
    fn default() -> Self {
        Self::new()
    }
}

impl GridViewItem {
    pub fn new() -> Self {
        Self {
            content: None,
            width: None,
            height: None,
            disabled: false,
        }
    }

    pub fn child(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.width = Some(size);
        self.height = Some(size);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A wrapping grid with selectable tiles.
///
/// Selection is controlled by the app through [`selected`](Self::selected) and
/// uses [`ListViewSelectionMode`] intentionally: in WinUI, `GridView` and
/// `ListView` share the same `ListViewBase` selection model. Indices are
/// positions in `items` for the current render, including disabled tiles; map
/// stable model ids to the current index before rendering when items are
/// filtered or reordered.
#[derive(IntoElement)]
pub struct GridView {
    id: ElementId,
    items: Vec<GridViewItem>,
    selected: Option<usize>,
    selection_mode: ListViewSelectionMode,
    on_select: Option<ListViewSelectionHandler>,
    on_item_click: Option<ListViewItemClickHandler>,
    refine: StyleRefinement,
}

impl GridView {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selected: None,
            selection_mode: ListViewSelectionMode::default(),
            on_select: None,
            on_item_click: None,
            refine: StyleRefinement::default(),
        }
    }

    pub fn item(mut self, item: GridViewItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = GridViewItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Selects the tile at `selected`'s position in [`items`](Self::items), or
    /// clears the selection with `None`.
    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    /// Sets how many tiles may be selected, using WinUI's shared list selection mode.
    pub fn selection_mode(mut self, mode: ListViewSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Runs when the user selects a different tile, with its current index.
    /// [`on_item_click`](Self::on_item_click) also runs after this when both are set.
    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Runs when the user clicks or activates a tile, with its current index.
    pub fn on_item_click(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for GridView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for GridView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            items,
            selected,
            selection_mode,
            on_select,
            on_item_click,
            refine,
        } = self;
        let state = window.use_keyed_state((id.clone(), "grid-scroll"), cx, |_, _| GridScroll {
            handle: ScrollHandle::new(),
            smooth: SmoothScroll::new(),
            selections: Vec::new(),
        });
        let handle = state.read(cx).handle.clone();
        let wheel_state = state.clone();
        let view_id = window.current_view();
        state.update(cx, |state, cx| {
            let GridScroll { handle, smooth, .. } = state;
            smooth.advance(handle, window, cx);
        });
        let item_count = items.len();
        let m = motion::Motion::from_app(cx);
        let now = Instant::now();
        let (selection_values, selection_animating) = state.update(cx, |state, _| {
            let GridScroll { selections, .. } = state;
            if selections.len() < item_count {
                for ix in selections.len()..item_count {
                    let selected_here =
                        selection_mode != ListViewSelectionMode::None && selected == Some(ix);
                    selections.push(motion::Transition::new(if selected_here { 1. } else { 0. }));
                }
            }
            selections.truncate(item_count);
            let mut any = false;
            let values = (0..item_count)
                .map(|ix| {
                    let target =
                        if selection_mode != ListViewSelectionMode::None && selected == Some(ix) {
                            1.
                        } else {
                            0.
                        };
                    let (value, animating) =
                        selections[ix].update(target, m.fast, motion::ease_in_out, now, m.reduced);
                    any |= animating;
                    value.clamp(0., 1.)
                })
                .collect::<Vec<_>>();
            (values, any)
        });
        motion::request_frame(window, selection_animating);

        let mut tiles = div()
            .id((id.clone(), "tiles"))
            .flex()
            .flex_wrap()
            .gap(spacing::XXS)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&handle)
            .on_scroll(move |event: &ScrollEvent, window, cx| {
                let state = wheel_state.clone();
                let moved = state.update(cx, |state, cx| {
                    let GridScroll { handle, smooth, .. } = state;
                    smooth.on_wheel(handle, event, window, cx)
                });
                if moved {
                    cx.notify(view_id);
                }
            });

        for ((ix, item), selection_amount) in items.into_iter().enumerate().zip(selection_values) {
            let is_selected = selection_mode != ListViewSelectionMode::None && selected == Some(ix);
            let select_handler = on_select.clone();
            let click_handler = on_item_click.clone();
            let clickable = !item.disabled
                && (selection_mode == ListViewSelectionMode::Single || click_handler.is_some());
            let mut tile = ButtonBase::new(ElementId::named_usize(format!("{id}-item"), ix))
                .role(Role::ListItem)
                .disabled(item.disabled)
                .focusable(clickable)
                .tab_stop(clickable)
                .aria_selected(is_selected)
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(radius::CONTROL)
                .text_color(if item.disabled {
                    theme.text_disabled
                } else {
                    theme.text
                })
                .bg(theme::blend(
                    gpui::Rgba {
                        r: 0.,
                        g: 0.,
                        b: 0.,
                        a: 0.,
                    },
                    theme::accent_soft(&theme),
                    selection_amount,
                ))
                .when_some(item.width, |tile, width| tile.w(width))
                .when_some(item.height, |tile, height| tile.h(height))
                .when(clickable, |tile| {
                    tile.focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                        .cursor_pointer()
                        .hover(move |style| {
                            style.bg(if is_selected {
                                theme.wash_strong
                            } else {
                                theme.wash
                            })
                        })
                        .on_click(move |_, window, cx| {
                            if selection_mode == ListViewSelectionMode::Single
                                && selected != Some(ix)
                                && let Some(handler) = &select_handler
                            {
                                handler(ix, window, cx);
                            }
                            if let Some(handler) = &click_handler {
                                handler(ix, window, cx);
                            }
                        })
                });
            if let Some(content) = item.content {
                tile = tile.child(content);
            }
            tiles = tiles.child(tile);
        }

        let mut root = div()
            .id(id)
            .role(Role::List)
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(tiles);
        root.style().refine(&refine);
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::px;

    #[test]
    fn grid_items_keep_their_size() {
        let item = GridViewItem::new().size(px(42.)).child("🙂");
        assert_eq!(item.width, Some(px(42.)));
        assert_eq!(item.height, Some(px(42.)));
    }
}
