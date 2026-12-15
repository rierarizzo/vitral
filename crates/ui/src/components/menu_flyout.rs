//! A menu flyout, WinUI's `MenuFlyout` and menu item types.

use std::rc::Rc;

use gpui::{
    Anchor, App, ClickEvent, ElementId, FocusHandle, IntoElement, KeyDownEvent, MouseButton,
    Pixels, Point, RenderOnce, Role, ScrollEvent, ScrollHandle, SharedString, Window, div, point,
    prelude::*, px,
};

use crate::components::FontIcon;
use crate::primitives::{ButtonBase, Popup};
use crate::scroll::SmoothScroll;
use crate::theme::{self, Theme};

/// What a menu item runs when chosen.
pub type MenuHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
/// What a menu flyout runs when dismissed.
pub type MenuDismissHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// One row of a [`MenuFlyout`].
#[derive(Clone)]
pub struct MenuFlyoutItem {
    pub(crate) label: Option<SharedString>,
    pub(crate) icon: Option<SharedString>,
    pub(crate) danger: bool,
    pub(crate) disabled: bool,
    pub(crate) on_click: Option<MenuHandler>,
}

impl MenuFlyoutItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: Some(label.into()),
            icon: None,
            danger: false,
            disabled: false,
            on_click: None,
        }
    }

    /// A hairline between groups. Kept for compatibility; prefer
    /// [`MenuFlyoutSeparator`] or [`MenuFlyout::separator`].
    pub fn separator() -> Self {
        Self {
            label: None,
            icon: None,
            danger: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn icon(mut self, glyph: impl Into<SharedString>) -> Self {
        self.icon = Some(glyph.into());
        self
    }

    /// Draws the row in the danger color.
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    pub(crate) fn is_enabled(&self) -> bool {
        self.label.is_some() && !self.disabled
    }
}

/// A separator row inside a [`MenuFlyout`].
#[derive(Clone, Copy, Debug, Default)]
pub struct MenuFlyoutSeparator;

impl MenuFlyoutSeparator {
    pub fn new() -> Self {
        Self
    }
}

impl From<MenuFlyoutSeparator> for MenuFlyoutItem {
    fn from(_: MenuFlyoutSeparator) -> Self {
        Self::separator()
    }
}

struct MenuState {
    focus: FocusHandle,
    highlighted: Option<usize>,
    scroll: ScrollHandle,
    smooth: SmoothScroll,
    was_open: bool,
}

/// A controlled menu painted above the window at a point.
#[derive(IntoElement)]
pub struct MenuFlyout {
    id: ElementId,
    open: bool,
    at: Point<Pixels>,
    anchor: Anchor,
    offset: Point<Pixels>,
    width: Pixels,
    items: Vec<MenuFlyoutItem>,
    on_dismiss: Option<MenuDismissHandler>,
}

impl MenuFlyout {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            at: point(px(0.), px(0.)),
            anchor: Anchor::TopLeft,
            offset: point(px(0.), px(6.)),
            width: px(220.),
            items: Vec::new(),
            on_dismiss: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn at(mut self, at: Point<Pixels>) -> Self {
        self.at = at;
        self
    }

    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    pub fn offset(mut self, offset: Point<Pixels>) -> Self {
        self.offset = offset;
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    pub fn item(mut self, item: impl Into<MenuFlyoutItem>) -> Self {
        self.items.push(item.into());
        self
    }

    pub fn separator(mut self) -> Self {
        self.items.push(MenuFlyoutSeparator::new().into());
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<MenuFlyoutItem>>) -> Self {
        self.items.extend(items.into_iter().map(Into::into));
        self
    }

    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for MenuFlyout {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            open,
            at,
            anchor,
            offset,
            width,
            items,
            on_dismiss,
        } = self;
        let theme = *Theme::global(cx);
        let state = window.use_keyed_state((id.clone(), "menu-state"), cx, |_, cx| MenuState {
            focus: cx.focus_handle(),
            highlighted: None,
            scroll: ScrollHandle::new(),
            smooth: SmoothScroll::new(),
            was_open: false,
        });
        state.update(cx, |state, cx| {
            let MenuState { scroll, smooth, .. } = state;
            smooth.advance(scroll, window, cx);
        });
        let enabled: Vec<bool> = items.iter().map(MenuFlyoutItem::is_enabled).collect();
        let first = step_highlight(&enabled, None, true);
        let opened = state.update(cx, |state, _| {
            let opening = open && !state.was_open;
            if opening {
                state.highlighted = first;
                state.scroll.scroll_to_item(0);
            } else if !open {
                state.highlighted = None;
            }
            state.was_open = open;
            opening
        });
        let focus = state.read(cx).focus.clone();
        let scroll = state.read(cx).scroll.clone();
        let highlighted = state.read(cx).highlighted;
        if opened {
            window.focus(&focus, cx);
        }

        let max_height = window.bounds().size.height - px(16.);
        let line = theme.line;
        let hover = theme.wash;
        let state_for_keys = state.clone();
        let state_for_wheel = state.clone();
        let items_for_keys = items.clone();
        let dismiss_for_keys = on_dismiss.clone();
        let view_id = window.current_view();

        let mut menu = div()
            .id((id.clone(), "surface"))
            .role(Role::Menu)
            .w(width)
            .max_h(max_height)
            .flex()
            .flex_col()
            .p(px(4.))
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .on_scroll(move |event: &ScrollEvent, window, cx| {
                let state = state_for_wheel.clone();
                state.update(cx, |state, cx| {
                    let MenuState { scroll, smooth, .. } = state;
                    if smooth.on_wheel(scroll, event, window, cx) {
                        window.on_next_frame(move |_, cx| cx.notify(view_id));
                    }
                });
            })
            .rounded(px(12.))
            .bg(theme.overlay)
            .border_1()
            .border_color(theme.line_strong)
            .shadow(vec![theme::overlay_shadow(&theme)])
            .text_size(px(13.))
            .text_color(theme.text)
            .track_focus(&focus)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                let enabled: Vec<bool> = items_for_keys
                    .iter()
                    .map(MenuFlyoutItem::is_enabled)
                    .collect();
                match key {
                    "escape" => {
                        cx.stop_propagation();
                        if let Some(handler) = &dismiss_for_keys {
                            handler(window, cx);
                        }
                    }
                    "up" | "down" => {
                        let current = state_for_keys.read(cx).highlighted;
                        let next = step_highlight(&enabled, current, key == "down");
                        state_for_keys.update(cx, |state, _| {
                            state.highlighted = next;
                            if let Some(next) = next {
                                state.scroll.scroll_to_item(next);
                            }
                        });
                        window.refresh();
                        cx.stop_propagation();
                    }
                    "enter" => {
                        let current = state_for_keys.read(cx).highlighted;
                        let handler = current
                            .and_then(|ix| items_for_keys.get(ix))
                            .filter(|item| item.is_enabled())
                            .and_then(|item| item.on_click.clone());
                        cx.stop_propagation();
                        if let Some(dismiss) = &dismiss_for_keys {
                            dismiss(window, cx);
                        }
                        if let Some(handler) = handler {
                            handler(&ClickEvent::default(), window, cx);
                        }
                    }
                    "tab" => {
                        cx.stop_propagation();
                        if let Some(dismiss) = &dismiss_for_keys {
                            dismiss(window, cx);
                        }
                    }
                    _ => {}
                }
            })
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            });

        for (ix, item) in items.into_iter().enumerate() {
            let Some(label) = item.label else {
                menu = menu.child(div().h(px(1.)).mx(px(8.)).my(px(4.)).bg(line));
                continue;
            };
            let danger = item.danger;
            let disabled = item.disabled;
            let icon = item.icon;
            let handler = item.on_click.clone();
            let dismiss = on_dismiss.clone();
            let mut row = ButtonBase::new(ElementId::named_usize(format!("{id}-item"), ix))
                .role(Role::MenuItem)
                .accessibility_label(label.clone())
                .disabled(disabled)
                .focusable(false)
                .tab_stop(false)
                .when(highlighted == Some(ix), |row| row.bg(hover))
                .h(px(32.))
                .px(px(8.))
                .flex()
                .items_center()
                .gap(px(8.))
                .rounded(px(6.))
                .text_color(if disabled {
                    theme.text_disabled
                } else if danger {
                    theme.danger_text
                } else {
                    theme.text
                })
                .when(!disabled, |row| {
                    row.cursor_pointer()
                        .hover(move |row| row.bg(hover))
                        .on_click(move |event, window, cx| {
                            if let Some(dismiss) = &dismiss {
                                dismiss(window, cx);
                            }
                            if let Some(handler) = &handler {
                                handler(event, window, cx);
                            }
                        })
                });
            if let Some(glyph) = icon {
                row = row.child(FontIcon::new(glyph).size(px(14.)));
            }
            row = row.child(label);
            menu = menu.child(row);
        }

        let mut popup = Popup::new((id, "popup"))
            .open(open)
            .at(at)
            .anchor(anchor)
            .offset(offset)
            .content(menu);
        if let Some(handler) = on_dismiss {
            popup = popup.on_dismiss(move |window, cx| handler(window, cx));
        }
        popup.into_any_element()
    }
}

/// A right-click context menu around an element.
#[derive(IntoElement)]
pub struct ContextFlyout {
    id: ElementId,
    child: Option<gpui::AnyElement>,
    items: Vec<MenuFlyoutItem>,
    width: Pixels,
}

struct ContextState {
    open: bool,
    at: Point<Pixels>,
}

impl ContextFlyout {
    pub fn new(id: impl Into<ElementId>, child: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            child: Some(child.into_any_element()),
            items: Vec::new(),
            width: px(220.),
        }
    }

    pub fn item(mut self, item: impl Into<MenuFlyoutItem>) -> Self {
        self.items.push(item.into());
        self
    }

    pub fn separator(mut self) -> Self {
        self.items.push(MenuFlyoutSeparator::new().into());
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
}

impl RenderOnce for ContextFlyout {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            child,
            items,
            width,
        } = self;
        let state =
            window.use_keyed_state((id.clone(), "context-state"), cx, |_, _| ContextState {
                open: false,
                at: point(px(0.), px(0.)),
            });
        let opener = state.clone();
        let open = state.read(cx).open;
        let at = state.read(cx).at;
        let child = child.unwrap_or_else(|| div().into_any_element());
        let trigger = div()
            .id((id.clone(), "trigger"))
            .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                opener.update(cx, |state, cx| {
                    state.open = true;
                    state.at = event.position;
                    cx.notify();
                });
                window.refresh();
            })
            .child(child);
        let dismiss_state = state.clone();
        let menu = MenuFlyout::new((id, "menu"))
            .open(open)
            .at(at)
            .width(width)
            .items(items)
            .on_dismiss(move |_, cx| {
                dismiss_state.update(cx, |state, cx| {
                    state.open = false;
                    cx.notify();
                });
            });
        div().relative().child(trigger).child(menu)
    }
}

/// Moves the highlight to the next enabled row, wrapping around.
pub(crate) fn step_highlight(
    enabled: &[bool],
    current: Option<usize>,
    forward: bool,
) -> Option<usize> {
    if !enabled.iter().any(|enabled| *enabled) {
        return None;
    }
    let count = enabled.len();
    let mut index = current.unwrap_or(if forward { count - 1 } else { 0 });
    for _ in 0..count {
        index = if forward {
            (index + 1) % count
        } else {
            (index + count - 1) % count
        };
        if enabled[index] {
            return Some(index);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrows_skip_separators_and_wrap() {
        let rows = [true, false, true];
        assert_eq!(step_highlight(&rows, None, true), Some(0));
        assert_eq!(step_highlight(&rows, Some(0), true), Some(2));
        assert_eq!(step_highlight(&rows, Some(2), true), Some(0));
        assert_eq!(step_highlight(&rows, Some(0), false), Some(2));
        assert_eq!(step_highlight(&[false, false], None, true), None);
    }

    #[test]
    fn separators_convert_to_menu_items() {
        let item: MenuFlyoutItem = MenuFlyoutSeparator::new().into();
        assert!(item.label.is_none());
        assert!(!item.is_enabled());
    }
}
