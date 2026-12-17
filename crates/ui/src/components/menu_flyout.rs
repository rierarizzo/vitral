//! A menu flyout, WinUI's `MenuFlyout` and menu item types.

use std::rc::Rc;

use gpui::{
    Anchor, App, Axis, Bounds, ClickEvent, Div, ElementId, FocusHandle, IntoElement, KeyDownEvent,
    MouseButton, Pixels, Point, RenderOnce, Role, ScrollEvent, ScrollHandle, SharedString,
    Stateful, Window, div, point, prelude::*, px,
};

use crate::components::FontIcon;
use crate::metrics;
use crate::primitives::{ButtonBase, Popup};
use crate::radius;
use crate::scroll::SmoothScroll;
use crate::spacing;
use crate::theme::{self, Theme, TypeScale};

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
        Self {
            label: None,
            icon: None,
            danger: false,
            disabled: false,
            on_click: None,
        }
    }
}

/// Shared menu surface used by `MenuFlyout` and `DropDownButton`.
pub(crate) fn menu_surface(
    id: impl Into<ElementId>,
    width: Pixels,
    max_height: Pixels,
    theme: &Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Menu)
        .w(width)
        .max_h(max_height)
        .flex()
        .flex_col()
        .px(spacing::XS)
        .py(spacing::XXS)
        .overflow_y_scroll()
        .rounded(radius::OVERLAY)
        .bg(theme.overlay)
        .border_1()
        .border_color(theme.line_strong)
        .shadow(vec![theme::overlay_shadow(theme)])
        .text_body()
        .text_color(theme.text)
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
}

/// Shared separator row for menu surfaces.
/// Which corner of the trigger a menu anchored with [`MenuFlyout::target`] meets.
pub(crate) fn attached_corner(anchor: Anchor) -> Anchor {
    if matches!(anchor, Anchor::LeftCenter | Anchor::RightCenter) {
        anchor.other_side_along(Axis::Horizontal)
    } else {
        anchor.other_side_along(Axis::Vertical)
    }
}

pub(crate) fn menu_separator(theme: &Theme) -> Div {
    div().h(px(1.)).mx(-spacing::XS).my(px(1.)).bg(theme.line)
}

/// Shared menu item row; callers attach their own click handler.
pub(crate) fn menu_item_row(
    id: ElementId,
    item: &MenuFlyoutItem,
    highlighted: bool,
    theme: &Theme,
) -> ButtonBase {
    let hover = theme.wash;
    let label = item
        .label
        .clone()
        .unwrap_or_else(|| SharedString::new_static(""));
    let mut row = ButtonBase::new(id)
        .role(Role::MenuItem)
        .accessibility_label(label.clone())
        .disabled(item.disabled)
        .focusable(false)
        .tab_stop(false)
        .when(highlighted, |row| row.bg(hover))
        .my(spacing::XXS)
        .h(metrics::CONTROL_HEIGHT)
        .px(metrics::MENU_ITEM_PADDING_X)
        .flex()
        .items_center()
        .gap(spacing::M)
        .rounded(radius::CONTROL)
        .text_color(if item.disabled {
            theme.text_disabled
        } else if item.danger {
            theme.danger_text
        } else {
            theme.text
        });
    if !item.disabled {
        row = row.cursor_pointer().hover(move |row| row.bg(hover));
    }
    if let Some(glyph) = item.icon.clone() {
        row = row.child(FontIcon::new(glyph).size(px(16.)));
    }
    row.child(label)
}

struct MenuState {
    focus: FocusHandle,
    previous_focus: Option<FocusHandle>,
    highlighted: Option<usize>,
    scroll: ScrollHandle,
    smooth: SmoothScroll,
    was_open: bool,
}

fn restore_menu_focus(state: &gpui::Entity<MenuState>, window: &mut Window, cx: &mut App) {
    let previous = state.update(cx, |state, _| state.previous_focus.take());
    if let Some(previous) = previous {
        window.focus(&previous, cx);
    }
}

/// A controlled menu painted above the window at a point.
#[derive(IntoElement)]
pub struct MenuFlyout {
    id: ElementId,
    open: bool,
    at: Point<Pixels>,
    target: Option<Bounds<Pixels>>,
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
            target: None,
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

    /// Anchors the menu to an element's bounds instead of a window point; the
    /// opposite side is used automatically when the preferred one overflows.
    pub fn target(mut self, target: Bounds<Pixels>) -> Self {
        self.target = Some(target);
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
            target,
            anchor,
            offset,
            width,
            items,
            on_dismiss,
        } = self;
        let theme = *Theme::global(cx);
        let state = window.use_keyed_state((id.clone(), "menu-state"), cx, |_, cx| MenuState {
            focus: cx.focus_handle(),
            previous_focus: None,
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
        let was_open = state.read(cx).was_open;
        let opening = open && !was_open;
        let closing = !open && was_open;
        let focus = state.read(cx).focus.clone();
        if opening {
            let previous_focus = window.focused(cx);
            state.update(cx, |state, _| {
                state.was_open = true;
                state.previous_focus = previous_focus;
                state.highlighted = first;
                state.scroll.scroll_to_item(0);
            });
            window.focus(&focus, cx);
        } else if closing {
            state.update(cx, |state, _| {
                state.was_open = false;
                state.highlighted = None;
            });
            restore_menu_focus(&state, window, cx);
        } else if !open {
            state.update(cx, |state, _| state.highlighted = None);
        }
        let scroll = state.read(cx).scroll.clone();
        let highlighted = state.read(cx).highlighted;

        let max_height = window.bounds().size.height - spacing::L;
        let state_for_keys = state.clone();
        let state_for_wheel = state.clone();
        let items_for_keys = items.clone();
        let dismiss_for_keys = on_dismiss.clone();
        let view_id = window.current_view();

        let mut menu = menu_surface((id.clone(), "surface"), width, max_height, &theme)
            .track_scroll(&scroll)
            .on_scroll(move |event: &ScrollEvent, window, cx| {
                let state = state_for_wheel.clone();
                let moved = state.update(cx, |state, cx| {
                    let MenuState { scroll, smooth, .. } = state;
                    smooth.on_wheel(scroll, event, window, cx)
                });
                if moved {
                    cx.notify(view_id);
                }
            })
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
                            restore_menu_focus(&state_for_keys, window, cx);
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
                        if dismiss_for_keys.is_some() || handler.is_some() {
                            restore_menu_focus(&state_for_keys, window, cx);
                        }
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
                            restore_menu_focus(&state_for_keys, window, cx);
                            dismiss(window, cx);
                        }
                    }
                    _ => {}
                }
            });

        for (ix, item) in items.into_iter().enumerate() {
            if item.label.is_none() {
                menu = menu.child(menu_separator(&theme));
                continue;
            }
            let handler = item.on_click.clone();
            let dismiss = on_dismiss.clone();
            let row_state = state.clone();
            let mut row = menu_item_row(
                ElementId::named_usize(format!("{id}-item"), ix),
                &item,
                highlighted == Some(ix),
                &theme,
            );
            if !item.disabled {
                row = row.on_click(move |event, window, cx| {
                    if dismiss.is_some() || handler.is_some() {
                        restore_menu_focus(&row_state, window, cx);
                    }
                    if let Some(dismiss) = &dismiss {
                        dismiss(window, cx);
                    }
                    if let Some(handler) = &handler {
                        handler(event, window, cx);
                    }
                });
            }
            menu = menu.child(row);
        }

        let mut popup = Popup::new((id, "popup"))
            .open(open)
            .anchor(anchor)
            .offset(offset)
            .content(menu);
        popup = if let Some(target) = target {
            popup.attach(target, attached_corner(anchor))
        } else {
            popup.at(at)
        };
        if let Some(handler) = on_dismiss {
            let dismiss_state = state.clone();
            popup = popup.on_dismiss(move |window, cx| {
                restore_menu_focus(&dismiss_state, window, cx);
                handler(window, cx);
            });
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
    fn attached_corner_meets_the_trigger_on_the_chosen_side() {
        assert_eq!(attached_corner(Anchor::TopLeft), Anchor::BottomLeft);
        assert_eq!(attached_corner(Anchor::TopRight), Anchor::BottomRight);
        assert_eq!(attached_corner(Anchor::BottomLeft), Anchor::TopLeft);
        assert_eq!(attached_corner(Anchor::RightCenter), Anchor::LeftCenter);
    }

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
