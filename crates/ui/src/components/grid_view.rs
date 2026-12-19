//! A wrapping grid of selectable items, like WinUI's `GridView`.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, ElementId, FocusHandle, IntoElement, KeyDownEvent, ParentElement,
    Pixels, RenderOnce, Role, ScrollEvent, ScrollHandle, SharedString, StyleRefinement, Styled,
    Window, div, prelude::*,
};

use crate::components::list_view::{
    ListViewItemClickHandler, ListViewSelectionHandler, ListViewSelectionMode, selection_amount,
    visible_range,
};
use crate::motion;
use crate::primitives::ButtonBase;
use crate::primitives::scrollbar::{Scrollbar, ScrollbarAxis, scrollbar_element};
use crate::radius;
use crate::roving;
use crate::scroll::SmoothScroll;
use crate::spacing;
use crate::theme::{self, Theme};

struct GridScroll {
    handle: ScrollHandle,
    smooth: SmoothScroll,
    bar: Scrollbar,
    focus_handles: Vec<FocusHandle>,
    active: Option<usize>,
    bounds: Vec<Bounds<Pixels>>,
    columns: usize,
    selected: Option<usize>,
    previous: Option<usize>,
    selection: motion::Transition,
}

/// One tile of a [`GridView`].
pub struct GridViewItem {
    content: Option<AnyElement>,
    width: Option<Pixels>,
    height: Option<Pixels>,
    accessibility_label: Option<SharedString>,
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
            accessibility_label: None,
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

    /// Accessible label for tiles whose visual content has no text.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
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
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _grid = GridView::new("tiles")
///     .selected(None)
///     .items([
///         GridViewItem::new().child(TextBlock::new("One")),
///         GridViewItem::new().child(TextBlock::new("Two")),
///     ])
///     .on_select(|_index, _, _| {});
/// ```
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
            bar: Scrollbar::new(),
            focus_handles: Vec::new(),
            active: None,
            bounds: Vec::new(),
            columns: 1,
            selected: None,
            previous: None,
            selection: motion::Transition::new(1.),
        });
        let handle = state.read(cx).handle.clone();
        let wheel_state = state.clone();
        let view_id = window.current_view();
        state.update(cx, |state, cx| {
            let GridScroll { handle, smooth, .. } = state;
            smooth.advance(handle, window, cx);
        });
        let bar = state.read(cx).bar.clone();
        let bar_paint = bar.prepare(&handle, ScrollbarAxis::Vertical, window, cx);
        let item_count = items.len();
        let focusable: Vec<bool> = items
            .iter()
            .map(|item| {
                !item.disabled
                    && (selection_mode == ListViewSelectionMode::Single || on_item_click.is_some())
            })
            .collect();
        let gap = spacing::XXS.as_f32();
        let uniform = items
            .first()
            .and_then(|first| first.width.zip(first.height))
            .filter(|(width, height)| {
                items
                    .iter()
                    .all(|item| item.width == Some(*width) && item.height == Some(*height))
            });
        let viewport_w = handle.bounds().size.width.as_f32();
        let viewport_h = handle.bounds().size.height.as_f32();
        let columns = uniform
            .filter(|_| viewport_w > 1.)
            .map(|(width, _)| {
                (((viewport_w + gap) / (width.as_f32() + gap)).floor() as usize).max(1)
            })
            .unwrap_or(1);
        let m = motion::Motion::from_app(cx);
        let now = Instant::now();
        let animated_selected = (selection_mode != ListViewSelectionMode::None)
            .then_some(selected)
            .flatten();
        let (selection_progress, selection_animating, focus_handles, current) =
            state.update(cx, |state, cx| {
                while state.focus_handles.len() < item_count {
                    state.focus_handles.push(cx.focus_handle());
                }
                state.focus_handles.truncate(item_count);
                state.bounds.truncate(item_count);
                state.bounds.resize(item_count, Bounds::default());
                state.columns = columns;
                state.active = roving::current(selected, state.active, &focusable);
                if state.selected != animated_selected {
                    state.previous = state.selected;
                    state.selected = animated_selected;
                    state.selection.restart(0., 1., now);
                }
                let (progress, animating) = if state.previous.is_some() {
                    let (t, animating) = state.selection.progress(now, m.fast, m.reduced);
                    if animating {
                        (motion::ease_in_out(t.clamp(0., 1.)), true)
                    } else {
                        state.previous = None;
                        (1., false)
                    }
                } else {
                    (1., false)
                };
                (
                    progress,
                    animating,
                    state.focus_handles.clone(),
                    state.active,
                )
            });
        motion::request_frame(window, selection_animating);
        let selected_now = state.read(cx).selected;
        let previous_now = state.read(cx).previous;
        let can_virtualize = uniform.is_some() && viewport_w > 1. && viewport_h > 1.;
        let (visible, top_spacer, bottom_spacer) = if can_virtualize {
            let (_, height) = uniform.unwrap();
            let height = height.as_f32();
            let row_count = item_count.div_ceil(columns);
            let row_heights = vec![height; row_count];
            let scroll_top = (-handle.offset().y.as_f32()).max(0.);
            let rows = visible_range(
                &row_heights,
                viewport_h,
                scroll_top,
                spacing::XXXL.as_f32() * 4.,
            );
            let start = rows.start * columns;
            let end = (rows.end * columns).min(item_count);
            let total_height = row_count as f32 * (height + gap) - gap;
            let top = if rows.start > 0 {
                rows.start as f32 * (height + gap) - gap
            } else {
                0.
            };
            let bottom = if end < item_count {
                (total_height - rows.end as f32 * (height + gap)).max(0.)
            } else {
                0.
            };
            (start..end, top.max(0.), bottom)
        } else {
            (0..item_count, 0., 0.)
        };
        let key_state = state.clone();
        let key_enabled = focusable;
        let key_selected = selected;
        let key_on_select = on_select.clone();
        let bounds_state = state.clone();
        let measured_start = visible.start;
        let measured_count = visible.end.saturating_sub(visible.start);
        let has_top_spacer = visible.start > 0;
        let mut tiles = div()
            .on_children_prepainted(move |bounds: Vec<Bounds<Pixels>>, _, cx| {
                if measured_count == 0 {
                    return;
                }
                bounds_state.update(cx, |state, _| {
                    for (offset, bounds) in bounds.iter().enumerate() {
                        if has_top_spacer && offset == 0 {
                            continue;
                        }
                        let index = offset - usize::from(has_top_spacer);
                        if index >= measured_count {
                            break;
                        }
                        let slot = measured_start + index;
                        if slot < state.bounds.len() && state.bounds[slot] != *bounds {
                            state.bounds[slot] = *bounds;
                        }
                    }
                });
            })
            .id((id.clone(), "tiles"))
            .flex()
            .flex_wrap()
            .gap(spacing::XXS)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&handle)
            .on_key_down(
                move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                    let next = {
                        let state = key_state.read(cx);
                        let key = event.keystroke.key.as_str();
                        roving::directional_target(key, state.active, &key_enabled, &state.bounds)
                            .or_else(|| {
                                roving::grid_target(key, state.active, &key_enabled, state.columns)
                            })
                    };
                    let Some(next) = next else {
                        return;
                    };
                    cx.stop_propagation();
                    let handle = key_state.update(cx, |state, _| {
                        state.active = Some(next);
                        state.focus_handles.get(next).cloned()
                    });
                    if let Some(handle) = handle {
                        window.focus(&handle, cx);
                    }
                    if selection_mode == ListViewSelectionMode::Single
                        && key_selected != Some(next)
                        && let Some(handler) = &key_on_select
                    {
                        handler(next, window, cx);
                    }
                    cx.notify(view_id);
                },
            )
            .on_scroll(move |event: &ScrollEvent, window, cx| {
                let state = wheel_state.clone();
                let _ = state.update(cx, |state, cx| {
                    let GridScroll { handle, smooth, .. } = state;
                    smooth.on_wheel(handle, event, window, cx)
                });
                cx.notify(view_id);
            });

        if has_top_spacer {
            tiles = tiles.child(div().w_full().flex_none().h(gpui::px(top_spacer)));
        }
        for (ix, item) in items.into_iter().enumerate() {
            if ix < visible.start || ix >= visible.end {
                continue;
            }
            let selection_amount =
                selection_amount(ix, selected_now, previous_now, selection_progress);
            let is_selected = selection_mode != ListViewSelectionMode::None && selected == Some(ix);
            let select_handler = on_select.clone();
            let click_handler = on_item_click.clone();
            let clickable = !item.disabled
                && (selection_mode == ListViewSelectionMode::Single || click_handler.is_some());
            let tile = ButtonBase::new(ElementId::named_usize(format!("{id}-item"), ix))
                .role(Role::ListItem)
                .when_some(
                    item.accessibility_label.filter(|label| !label.is_empty()),
                    |tile, label| tile.accessibility_label(label),
                )
                .disabled(item.disabled)
                .focusable(clickable)
                .when_some(focus_handles.get(ix).cloned(), |tile, handle| {
                    tile.focus_handle(handle)
                })
                .tab_stop(clickable && current == Some(ix))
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
            let tile = if let Some(content) = item.content {
                tile.child(content)
            } else {
                tile
            };
            tiles = tiles.child(tile);
        }
        if visible.end < item_count {
            tiles = tiles.child(div().w_full().flex_none().h(gpui::px(bottom_spacer)));
        }

        let overlay = scrollbar_element(
            (id.clone(), "scrollbar"),
            ScrollbarAxis::Vertical,
            bar,
            handle,
            bar_paint,
            theme,
        );
        let mut root = div()
            .id(id)
            .role(Role::List)
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(tiles)
            .child(overlay);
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
