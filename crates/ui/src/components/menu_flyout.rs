//! A menu flyout, WinUI's `MenuFlyout` and menu item types.

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    Anchor, App, Axis, Bounds, ClickEvent, Div, ElementId, FocusHandle, IntoElement, KeyDownEvent,
    MouseButton, Pixels, Point, RenderOnce, Role, ScrollEvent, ScrollHandle, SharedString,
    Stateful, StyleRefinement, Styled, Task, Window, div, point, prelude::*, px,
};

use crate::components::FontIcon;
use crate::metrics;
use crate::primitives::scrollbar::{Scrollbar, ScrollbarAxis, scrollbar_element};
use crate::primitives::{ButtonBase, Popup, PopupMotion};
use crate::radius;
use crate::scroll::SmoothScroll;
use crate::spacing;
use crate::theme::{self, Elevation, Theme, TypeScale};

/// What a menu item runs when chosen.
pub type MenuHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
/// What a menu flyout runs when dismissed.
pub type MenuDismissHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// One row of a [`MenuFlyout`].
#[derive(Clone)]
pub struct MenuFlyoutItem {
    pub(crate) label: Option<SharedString>,
    pub(crate) icon: Option<SharedString>,
    pub(crate) accelerator: Option<SharedString>,
    pub(crate) danger: bool,
    pub(crate) disabled: bool,
    pub(crate) on_click: Option<MenuHandler>,
    pub(crate) children: Option<Vec<MenuFlyoutItem>>,
}

impl MenuFlyoutItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: Some(label.into()),
            icon: None,
            accelerator: None,
            danger: false,
            disabled: false,
            on_click: None,
            children: None,
        }
    }

    pub fn icon(mut self, glyph: impl Into<SharedString>) -> Self {
        self.icon = Some(glyph.into());
        self
    }

    /// Shows a keyboard shortcut on the right of the row, WinUI's
    /// `KeyboardAcceleratorTextOverride`. The app still owns the key binding.
    pub fn accelerator(mut self, text: impl Into<SharedString>) -> Self {
        self.accelerator = Some(text.into());
        self
    }

    /// Turns the row into a submenu opener with `items` in a child flyout.
    pub fn submenu(mut self, items: impl IntoIterator<Item = impl Into<MenuFlyoutItem>>) -> Self {
        self.children = Some(items.into_iter().map(Into::into).collect());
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
            accelerator: None,
            danger: false,
            disabled: false,
            on_click: None,
            children: None,
        }
    }
}

/// Shared menu surface used by `MenuFlyout` and `DropDownButton`.
pub(crate) fn menu_surface(
    id: impl Into<ElementId>,
    max_height: Pixels,
    theme: &Theme,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Menu)
        .w_full()
        .max_h(max_height)
        .flex_none()
        .flex()
        .flex_col()
        .px(spacing::XS)
        .py(spacing::XXS)
        .overflow_y_scroll()
        .text_body()
        .text_color(theme.text)
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
}

/// WinUI `DefaultMenuShowDelay`: hovering a submenu row waits 400 ms before opening.
/// Windows reads this from the `MenuShowDelay` registry value; 400 ms is its default.
pub(crate) const SUBMENU_SHOW_DELAY: Duration = Duration::from_millis(400);

/// Corner of a submenu row the child flyout meets.
fn submenu_corner() -> Anchor {
    Anchor::TopRight
}

/// Whether entering `ix` should arm the delayed submenu open.
fn hover_opens_submenu(
    ix: usize,
    open: Option<usize>,
    suppressed: Option<usize>,
    disabled: bool,
) -> bool {
    !disabled && open != Some(ix) && suppressed != Some(ix)
}

/// Arms the delayed submenu open for row `ix`; a later hover cancels it by replacing the task.
fn schedule_open_submenu(
    state: &gpui::Entity<MenuState>,
    ix: usize,
    view_id: gpui::EntityId,
    cx: &mut App,
) {
    let pending = state.clone();
    let task = cx.spawn(async move |cx| {
        cx.background_executor().timer(SUBMENU_SHOW_DELAY).await;
        let opened = pending.update(cx, |state, _| {
            if state.hover_row == Some(ix) && state.was_open {
                state.submenu = Some(ix);
                state.hover_task = None;
                state.suppressed_hover = None;
                true
            } else {
                false
            }
        });
        if opened {
            cx.update(|cx| cx.notify(view_id));
        }
    });
    state.update(cx, |state, _| {
        state.hover_row = Some(ix);
        state.hover_task = Some(task);
    });
}

/// Arms the delayed close when the pointer rests on a non-submenu row.
fn schedule_close_submenu(
    state: &gpui::Entity<MenuState>,
    ix: usize,
    view_id: gpui::EntityId,
    cx: &mut App,
) {
    let pending = state.clone();
    let task = cx.spawn(async move |cx| {
        cx.background_executor().timer(SUBMENU_SHOW_DELAY).await;
        let closed = pending.update(cx, |state, _| {
            if state.hover_row == Some(ix) && state.was_open && state.submenu.is_some() {
                state.submenu = None;
                state.hover_row = None;
                state.hover_task = None;
                true
            } else {
                false
            }
        });
        if closed {
            cx.update(|cx| cx.notify(view_id));
        }
    });
    state.update(cx, |state, _| {
        state.hover_row = Some(ix);
        state.hover_task = Some(task);
    });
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
    row = row.child(div().flex_1().min_w_0().child(label));
    if let Some(accelerator) = item.accelerator.clone() {
        row = row.child(
            div()
                .flex_none()
                .text_caption()
                .text_color(if item.disabled {
                    theme.text_disabled
                } else {
                    theme.text_muted
                })
                .child(accelerator),
        );
    }
    row
}

struct MenuState {
    focus: FocusHandle,
    previous_focus: Option<FocusHandle>,
    highlighted: Option<usize>,
    scroll: ScrollHandle,
    smooth: SmoothScroll,
    bar: Scrollbar,
    was_open: bool,
    submenu: Option<usize>,
    row_bounds: Vec<Bounds<Pixels>>,
    hover_row: Option<usize>,
    hover_task: Option<Task<()>>,
    suppressed_hover: Option<usize>,
}

fn restore_menu_focus(state: &gpui::Entity<MenuState>, window: &mut Window, cx: &mut App) {
    let previous = state.update(cx, |state, _| state.previous_focus.take());
    if let Some(previous) = previous {
        window.focus(&previous, cx);
    }
}

/// A controlled menu painted above the window at a point.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _menu = MenuFlyout::new("view-menu")
///     .open(false)
///     .item(
///         MenuFlyoutItem::new("Refresh")
///             .accelerator("F5")
///             .on_click(|_, _, _| {}),
///     )
///     .item(MenuFlyoutItem::new("Settings"))
///     .separator();
/// ```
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
    motion: PopupMotion,
    on_dismiss: Option<MenuDismissHandler>,
    ancestor_dismiss: Option<MenuDismissHandler>,
    nested: bool,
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
            motion: PopupMotion::Fade,
            on_dismiss: None,
            ancestor_dismiss: None,
            nested: false,
        }
    }

    /// Child flyout opened from a row: attaches beside the row and closes on Left.
    pub(crate) fn nested(mut self) -> Self {
        self.nested = true;
        self
    }

    /// Runs when a leaf item is chosen so the whole menu chain closes.
    pub(crate) fn ancestor_dismiss(mut self, handler: MenuDismissHandler) -> Self {
        self.ancestor_dismiss = Some(handler);
        self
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

    /// How the menu enters: [`PopupMotion::Fade`] in place, or
    /// [`PopupMotion::SlideDown`] out of the anchor's top edge.
    pub fn motion(mut self, motion: PopupMotion) -> Self {
        self.motion = motion;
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
            motion,
            on_dismiss,
            ancestor_dismiss,
            nested,
        } = self;
        let theme = *Theme::global(cx);
        let state = window.use_keyed_state((id.clone(), "menu-state"), cx, |_, cx| MenuState {
            focus: cx.focus_handle(),
            previous_focus: None,
            highlighted: None,
            scroll: ScrollHandle::new(),
            smooth: SmoothScroll::new(),
            bar: Scrollbar::new(),
            was_open: false,
            submenu: None,
            row_bounds: Vec::new(),
            hover_row: None,
            hover_task: None,
            suppressed_hover: None,
        });
        state.update(cx, |state, cx| {
            let MenuState { scroll, smooth, .. } = state;
            smooth.advance(scroll, window, cx);
        });
        let enabled: Vec<bool> = items.iter().map(MenuFlyoutItem::is_enabled).collect();
        let first = initial_highlight(&enabled, window.last_input_was_keyboard());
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
                state.submenu = None;
                state.row_bounds = vec![Bounds::default(); items.len()];
                state.hover_row = None;
                state.hover_task = None;
                state.suppressed_hover = None;
            });
            window.focus(&focus, cx);
        } else if closing {
            state.update(cx, |state, _| {
                state.was_open = false;
                state.highlighted = None;
                state.submenu = None;
                state.hover_row = None;
                state.hover_task = None;
                state.suppressed_hover = None;
            });
            restore_menu_focus(&state, window, cx);
        } else if !open {
            state.update(cx, |state, _| {
                state.highlighted = None;
                state.submenu = None;
                state.hover_row = None;
                state.hover_task = None;
                state.suppressed_hover = None;
            });
        }
        let scroll = state.read(cx).scroll.clone();
        let highlighted = state.read(cx).highlighted;
        let bar = state.read(cx).bar.clone();
        let bar_paint = bar.prepare(&scroll, ScrollbarAxis::Vertical, window, cx);

        let max_height = window.bounds().size.height - spacing::L;
        let state_for_keys = state.clone();
        let state_for_wheel = state.clone();
        let items_for_keys = items.clone();
        let dismiss_for_keys = on_dismiss.clone();
        let ancestor_for_keys = ancestor_dismiss.clone();
        let view_id = window.current_view();
        let base_id = id.clone();
        let submenu_request = state.read(cx).submenu.and_then(|ix| {
            let item = items.get(ix)?;
            let children = item.children.clone()?;
            let bounds = state.read(cx).row_bounds.get(ix).copied()?;
            Some((ix, children, bounds))
        });

        let mut menu = menu_surface((id.clone(), "surface"), max_height, &theme)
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
                    key @ ("escape" | "left") if key == "escape" || nested => {
                        cx.stop_propagation();
                        if let Some(handler) = &dismiss_for_keys {
                            restore_menu_focus(&state_for_keys, window, cx);
                            handler(window, cx);
                        }
                    }
                    "right" => {
                        let current = state_for_keys.read(cx).highlighted;
                        let opens_submenu = current.is_some_and(|ix| {
                            items_for_keys
                                .get(ix)
                                .is_some_and(|item| item.is_enabled() && item.children.is_some())
                        });
                        if opens_submenu {
                            state_for_keys.update(cx, |state, _| state.submenu = current);
                            cx.notify(view_id);
                        }
                        cx.stop_propagation();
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
                        cx.stop_propagation();
                        let opens_submenu = current.is_some_and(|ix| {
                            items_for_keys
                                .get(ix)
                                .is_some_and(|item| item.is_enabled() && item.children.is_some())
                        });
                        if opens_submenu {
                            state_for_keys.update(cx, |state, _| state.submenu = current);
                            cx.notify(view_id);
                            return;
                        }
                        let handler = current
                            .and_then(|ix| items_for_keys.get(ix))
                            .filter(|item| item.is_enabled())
                            .and_then(|item| item.on_click.clone());
                        if dismiss_for_keys.is_some() || handler.is_some() {
                            restore_menu_focus(&state_for_keys, window, cx);
                        }
                        if let Some(dismiss) = &dismiss_for_keys {
                            dismiss(window, cx);
                        }
                        if let Some(handler) = handler {
                            handler(&ClickEvent::default(), window, cx);
                        }
                        if let Some(ancestor) = &ancestor_for_keys {
                            ancestor(window, cx);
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

        let submenu_open = state.read(cx).submenu;
        for (ix, item) in items.into_iter().enumerate() {
            if item.label.is_none() {
                menu = menu.child(menu_separator(&theme));
                continue;
            }
            let handler = item.on_click.clone();
            let dismiss = on_dismiss.clone();
            let row_state = state.clone();
            let has_children = item.children.is_some();
            let mut row = menu_item_row(
                ElementId::named_usize(format!("{id}-item"), ix),
                &item,
                highlighted == Some(ix),
                &theme,
            );
            if has_children {
                row = row
                    .aria_expanded(submenu_open == Some(ix))
                    .child(FontIcon::new("\u{E76C}").size(px(12.)));
            }
            if has_children {
                let open_state = state.clone();
                if !item.disabled {
                    row = row.on_click(move |_, _, cx| {
                        open_state.update(cx, |state, _| {
                            state.hover_task = None;
                            state.hover_row = None;
                            state.suppressed_hover = None;
                            state.submenu = Some(ix);
                        });
                        cx.notify(view_id);
                    });
                }
            } else if !item.disabled {
                let ancestor = ancestor_dismiss.clone();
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
                    if let Some(ancestor) = &ancestor {
                        ancestor(window, cx);
                    }
                });
            }
            if !item.disabled {
                let bounds_state = state.clone();
                let hover_state = state.clone();
                let hover_row = div()
                    .id(ElementId::named_usize(format!("{id}-hover-row"), ix))
                    .on_hover(move |hovered, _, cx| {
                        if *hovered {
                            if has_children {
                                let should_open = {
                                    let state = hover_state.read(cx);
                                    hover_opens_submenu(
                                        ix,
                                        state.submenu,
                                        state.suppressed_hover,
                                        false,
                                    )
                                };
                                if should_open {
                                    schedule_open_submenu(&hover_state, ix, view_id, cx);
                                }
                            } else {
                                let has_submenu = hover_state.read(cx).submenu.is_some();
                                if has_submenu {
                                    schedule_close_submenu(&hover_state, ix, view_id, cx);
                                }
                            }
                        } else {
                            hover_state.update(cx, |state, _| {
                                if state.hover_row == Some(ix) {
                                    state.hover_row = None;
                                    state.hover_task = None;
                                }
                                if state.suppressed_hover == Some(ix) {
                                    state.suppressed_hover = None;
                                }
                            });
                        }
                    })
                    .child(row);
                if has_children {
                    menu = menu.child(
                        div()
                            .on_children_prepainted(move |bounds: Vec<Bounds<Pixels>>, _, cx| {
                                if let Some(bounds) = bounds.first().copied() {
                                    bounds_state.update(cx, |state, _| {
                                        if state.row_bounds.len() <= ix {
                                            state.row_bounds.resize(ix + 1, Bounds::default());
                                        }
                                        state.row_bounds[ix] = bounds;
                                    });
                                }
                            })
                            .child(hover_row),
                    );
                } else {
                    menu = menu.child(hover_row);
                }
            } else {
                menu = menu.child(row);
            }
        }

        let child_ancestor = {
            let parent_dismiss = on_dismiss.clone();
            let parent_ancestor = ancestor_dismiss.clone();
            if parent_dismiss.is_none() && parent_ancestor.is_none() {
                None
            } else {
                Some(Rc::new(move |window: &mut Window, cx: &mut App| {
                    if let Some(dismiss) = &parent_dismiss {
                        dismiss(window, cx);
                    }
                    if let Some(ancestor) = &parent_ancestor {
                        ancestor(window, cx);
                    }
                }) as MenuDismissHandler)
            }
        };
        let overlay = scrollbar_element(
            (base_id.clone(), "scrollbar"),
            ScrollbarAxis::Vertical,
            bar,
            scroll,
            bar_paint,
            theme,
        );
        let menu = div()
            .relative()
            .w(width)
            .max_h(max_height)
            .flex()
            .flex_col()
            .rounded(radius::OVERLAY)
            .bg(theme.overlay)
            .border_1()
            .border_color(theme.line_strong)
            .shadow(theme::elevation_shadow(&theme, Elevation::Overlay))
            .overflow_hidden()
            .child(menu)
            .child(overlay);
        let mut popup = Popup::new((id, "popup"))
            .open(open)
            .anchor(anchor)
            .offset(offset)
            .motion(motion)
            .passthrough(nested)
            .content(menu);
        popup = if let Some(target) = target {
            let corner = if nested {
                submenu_corner()
            } else {
                attached_corner(anchor)
            };
            popup.attach(target, corner)
        } else {
            popup.at(at)
        };
        if let Some(handler) = on_dismiss {
            let dismiss_state = state.clone();
            let backdrop_ancestor = if nested { child_ancestor.clone() } else { None };
            popup = popup.on_dismiss(move |window, cx| {
                restore_menu_focus(&dismiss_state, window, cx);
                handler(window, cx);
                if let Some(ancestor) = &backdrop_ancestor {
                    ancestor(window, cx);
                }
            });
        }
        let mut elements = div().child(popup.into_any_element());
        if let Some((ix, children, bounds)) = submenu_request {
            let close_state = state.clone();
            let mut child = MenuFlyout::new((base_id, "submenu"))
                .open(true)
                .target(bounds)
                .anchor(Anchor::TopLeft)
                .offset(point(px(0.), px(0.)))
                .width(width)
                .items(children)
                .nested()
                .on_dismiss(move |_, cx| {
                    close_state.update(cx, |state, _| {
                        state.submenu = None;
                        state.hover_row = None;
                        state.hover_task = None;
                        // WinUI reopens only after the pointer leaves and re-enters the row.
                        state.suppressed_hover = Some(ix);
                    });
                    cx.notify(view_id);
                });
            if let Some(ancestor) = child_ancestor {
                child = child.ancestor_dismiss(ancestor);
            }
            elements = elements.child(child);
        }
        elements
    }
}

/// A right-click context menu around an element.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _menu = ContextFlyout::new("note-row", TextBlock::new("Right-click me"))
///     .item(MenuFlyoutItem::new("Copy"))
///     .separator()
///     .item(MenuFlyoutItem::new("Delete").danger(true));
/// ```
#[derive(IntoElement)]
pub struct ContextFlyout {
    id: ElementId,
    child: Option<gpui::AnyElement>,
    items: Vec<MenuFlyoutItem>,
    width: Pixels,
    refine: StyleRefinement,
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
            refine: StyleRefinement::default(),
        }
    }

    pub fn item(mut self, item: impl Into<MenuFlyoutItem>) -> Self {
        self.items.push(item.into());
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<MenuFlyoutItem>>) -> Self {
        self.items.extend(items.into_iter().map(Into::into));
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

impl Styled for ContextFlyout {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for ContextFlyout {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            child,
            items,
            width,
            refine,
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
            .size_full()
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
        let mut root = div().relative();
        root.style().refine(&refine);
        root.child(trigger).child(menu)
    }
}

/// Keyboard-opened menus focus the first enabled row; pointer-opened menus start
/// with no highlight, as in WinUI.
pub(crate) fn initial_highlight(enabled: &[bool], keyboard: bool) -> Option<usize> {
    if keyboard {
        step_highlight(enabled, None, true)
    } else {
        None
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

    #[test]
    fn items_keep_their_accelerator_and_submenu_children() {
        let item = MenuFlyoutItem::new("Save as")
            .accelerator("Ctrl+S")
            .submenu([
                MenuFlyoutItem::new("Desktop background"),
                MenuFlyoutSeparator::new().into(),
            ]);
        assert_eq!(item.accelerator.as_deref(), Some("Ctrl+S"));
        let children = item.children.as_ref().unwrap();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].label.as_deref(), Some("Desktop background"));
        assert!(children[1].label.is_none());
        assert!(item.is_enabled());
        assert!(!MenuFlyoutItem::new("Copy").disabled(true).is_enabled());
    }

    #[test]
    fn a_submenu_child_meets_the_row_at_its_top_right() {
        assert_eq!(submenu_corner(), Anchor::TopRight);
    }

    #[test]
    fn menu_flyout_motion_is_opt_in() {
        assert_eq!(MenuFlyout::new("m").motion, PopupMotion::Fade);
        assert_eq!(
            MenuFlyout::new("m").motion(PopupMotion::SlideDown).motion,
            PopupMotion::SlideDown
        );
    }

    #[test]
    fn pointer_opened_menus_start_without_a_highlight() {
        let rows = [true, true];
        assert_eq!(initial_highlight(&rows, false), None);
        assert_eq!(initial_highlight(&rows, true), Some(0));
        assert_eq!(initial_highlight(&[false, true], true), Some(1));
    }

    #[test]
    fn context_flyout_collects_items() {
        let flyout = ContextFlyout::new("ctx", div())
            .items([MenuFlyoutItem::new("A"), MenuFlyoutItem::new("B")])
            .separator();
        assert_eq!(flyout.items.len(), 3);
        assert_eq!(flyout.width, px(220.));
    }

    #[test]
    fn hover_waits_and_does_not_reopen_a_suppressed_row() {
        assert_eq!(SUBMENU_SHOW_DELAY, Duration::from_millis(400));
        assert!(hover_opens_submenu(1, None, None, false));
        assert!(!hover_opens_submenu(1, Some(1), None, false));
        assert!(!hover_opens_submenu(1, None, Some(1), false));
        assert!(hover_opens_submenu(2, Some(1), Some(1), false));
        assert!(!hover_opens_submenu(1, None, None, true));
    }
}
