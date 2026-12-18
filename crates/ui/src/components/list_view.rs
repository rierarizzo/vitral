//! A vertical list with selection and item click handling, like WinUI's `ListView`.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, ElementId, FocusHandle, FontWeight, IntoElement, KeyDownEvent, ParentElement,
    RenderOnce, Role, ScrollEvent, ScrollHandle, SharedString, StyleRefinement, Styled, Window,
    div, prelude::*,
};

use crate::metrics;
use crate::motion;
use crate::primitives::ButtonBase;
use crate::radius;
use crate::roving;
use crate::scroll::SmoothScroll;
use crate::spacing;
use crate::theme::{self, Theme, TypeScale};

/// How many rows a list may select. WinUI's `ListViewSelectionMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ListViewSelectionMode {
    None,
    #[default]
    Single,
}

/// What a list runs when the selected item changes.
pub type ListViewSelectionHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;
/// What a list runs when an item is clicked.
pub type ListViewItemClickHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

struct ListScroll {
    handle: ScrollHandle,
    smooth: SmoothScroll,
    selections: Vec<motion::Transition>,
    focus_handles: Vec<FocusHandle>,
    active: Option<usize>,
}

/// One row of a [`ListView`].
pub struct ListViewItem {
    leading: Option<AnyElement>,
    title: Option<SharedString>,
    subtitle: Option<SharedString>,
    content: Option<AnyElement>,
    trailing: Option<AnyElement>,
    accessibility_label: Option<SharedString>,
    disabled: bool,
}

impl Default for ListViewItem {
    fn default() -> Self {
        Self::new()
    }
}

impl ListViewItem {
    pub fn new() -> Self {
        Self {
            leading: None,
            title: None,
            subtitle: None,
            content: None,
            trailing: None,
            accessibility_label: None,
            disabled: false,
        }
    }

    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Free-form row content, used instead of title/subtitle/leading/trailing.
    pub fn child(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }

    /// Accessible label for rows whose content has no title text.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A vertically scrollable list.
///
/// Selection is controlled by the app through [`selected`](Self::selected).
/// Indices are positions in `items` for the current render, including disabled
/// rows. If the app filters or reorders items, keep a stable item id in its
/// model, translate it to the current index before rendering, and translate
/// the callback index back through that render's item list.
#[derive(IntoElement)]
pub struct ListView {
    id: ElementId,
    items: Vec<ListViewItem>,
    selected: Option<usize>,
    selection_mode: ListViewSelectionMode,
    on_select: Option<ListViewSelectionHandler>,
    on_item_click: Option<ListViewItemClickHandler>,
    refine: StyleRefinement,
}

impl ListView {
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

    pub fn item(mut self, item: ListViewItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = ListViewItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Selects the row at `selected`'s position in [`items`](Self::items), or
    /// clears the selection with `None`.
    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    pub fn selection_mode(mut self, mode: ListViewSelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    /// Runs when the user selects a different row, with its current index.
    /// [`on_item_click`](Self::on_item_click) also runs after this when both are set.
    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Runs when the user clicks or activates a row, with its current index.
    pub fn on_item_click(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_item_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for ListView {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for ListView {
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
        let state = window.use_keyed_state((id.clone(), "list-scroll"), cx, |_, _| ListScroll {
            handle: ScrollHandle::new(),
            smooth: SmoothScroll::new(),
            selections: Vec::new(),
            focus_handles: Vec::new(),
            active: None,
        });
        let handle = state.read(cx).handle.clone();
        let wheel_state = state.clone();
        let view_id = window.current_view();
        state.update(cx, |state, cx| {
            let ListScroll { handle, smooth, .. } = state;
            smooth.advance(handle, window, cx);
        });
        let item_count = items.len();
        let focusable: Vec<bool> = items
            .iter()
            .map(|item| {
                !item.disabled
                    && (selection_mode == ListViewSelectionMode::Single || on_item_click.is_some())
            })
            .collect();
        state.update(cx, |state, cx| {
            while state.focus_handles.len() < item_count {
                state.focus_handles.push(cx.focus_handle());
            }
            state.focus_handles.truncate(item_count);
            state.active = roving::current(selected, state.active, &focusable);
        });
        let focus_handles = state.read(cx).focus_handles.clone();
        let current = state.read(cx).active;
        let m = motion::Motion::from_app(cx);
        let now = Instant::now();
        let (selection_values, selection_animating) = state.update(cx, |state, _| {
            let ListScroll { selections, .. } = state;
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

        let key_state = state.clone();
        let key_enabled = focusable;
        let key_selected = selected;
        let key_on_select = on_select.clone();
        let mut list = div()
            .id(id.clone())
            .role(Role::List)
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(spacing::XXS)
            .overflow_y_scroll()
            .track_scroll(&handle)
            .on_scroll(move |event: &ScrollEvent, window, cx| {
                let state = wheel_state.clone();
                let moved = state.update(cx, |state, cx| {
                    let ListScroll { handle, smooth, .. } = state;
                    smooth.on_wheel(handle, event, window, cx)
                });
                if moved {
                    cx.notify(view_id);
                }
            })
            .on_key_down(
                move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                    let next = {
                        let state = key_state.read(cx);
                        roving::target(event.keystroke.key.as_str(), state.active, &key_enabled)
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
            );

        for ((ix, item), selection_amount) in items.into_iter().enumerate().zip(selection_values) {
            let ListViewItem {
                leading,
                title,
                subtitle,
                content,
                trailing,
                accessibility_label,
                disabled,
            } = item;
            let is_selected = selection_mode != ListViewSelectionMode::None && selected == Some(ix);
            let select_handler = on_select.clone();
            let click_handler = on_item_click.clone();
            let clickable = !disabled
                && (selection_mode == ListViewSelectionMode::Single || click_handler.is_some());
            let label = accessibility_label
                .or(title.clone())
                .filter(|label| !label.is_empty());
            let mut row = ButtonBase::new(ElementId::named_usize(format!("{id}-item"), ix))
                .role(Role::ListItem)
                .when_some(label, |row, label| row.accessibility_label(label))
                .disabled(disabled)
                .focusable(clickable)
                .when_some(focus_handles.get(ix).cloned(), |row, handle| {
                    row.focus_handle(handle)
                })
                .tab_stop(clickable && current == Some(ix))
                .aria_selected(is_selected)
                .w_full()
                .flex_none()
                .pl(spacing::L)
                .pr(spacing::M)
                .py(spacing::S)
                .min_h(metrics::LIST_VIEW_ITEM_MIN_HEIGHT)
                .rounded(radius::CONTROL)
                .flex()
                .items_center()
                .gap(spacing::M)
                .text_color(if disabled {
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
                .when(clickable, |row| {
                    row.focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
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

            if let Some(content) = content {
                row = row.child(content);
            } else {
                if let Some(leading) = leading {
                    row = row.child(div().flex_none().child(leading));
                }
                let mut text_col = div().flex().flex_col().flex_1().min_w_0().gap(spacing::XXS);
                if let Some(title) = title {
                    text_col = text_col.child(
                        div()
                            .text_body()
                            .font_weight(FontWeight::MEDIUM)
                            .child(title),
                    );
                }
                if let Some(subtitle) = subtitle {
                    text_col = text_col.child(
                        div()
                            .text_caption()
                            .text_color(theme.text_muted)
                            .child(subtitle),
                    );
                }
                row = row.child(text_col);
                if let Some(trailing) = trailing {
                    row = row.child(div().flex_none().child(trailing));
                }
            }
            list = list.child(row);
        }

        list.style().refine(&refine);
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_list_selection_is_single() {
        assert_eq!(
            ListView::new("list").selection_mode,
            ListViewSelectionMode::Single
        );
    }

    #[test]
    fn list_accepts_items_and_none_selection() {
        let list = ListView::new("list")
            .selection_mode(ListViewSelectionMode::None)
            .item(ListViewItem::new().title("One"))
            .item(ListViewItem::new().title("Two"));
        assert_eq!(list.items.len(), 2);
        assert_eq!(list.selection_mode, ListViewSelectionMode::None);
    }
}
