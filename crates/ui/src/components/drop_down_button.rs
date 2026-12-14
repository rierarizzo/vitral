//! A button that opens a menu flyout, like WinUI's `DropDownButton` with a
//! `MenuFlyout`.
//!
//! The flyout is anchored to the click point, paints above the window and light-dismisses
//! on a click outside or Escape. Item handlers run before the flyout closes.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    Anchor, AnyElement, App, ClickEvent, Context, ElementId, FocusHandle, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, Pixels, Point, Render, Role, ScrollEvent,
    ScrollHandle, SharedString, Window, div, point, prelude::*, px,
};

use crate::components::FontIcon;
use crate::motion::PressState;
use crate::primitives::{ButtonBase, Popup};
use crate::scroll::SmoothScroll;
use crate::theme::{self, Theme};

/// What a menu item runs when chosen.
pub type MenuHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// One row of a [`DropDownButton`]'s menu, or a separator.
pub struct MenuFlyoutItem {
    label: Option<SharedString>,
    danger: bool,
    on_click: Option<MenuHandler>,
}

impl MenuFlyoutItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: Some(label.into()),
            danger: false,
            on_click: None,
        }
    }

    /// A hairline between groups.
    pub fn separator() -> Self {
        Self {
            label: None,
            danger: false,
            on_click: None,
        }
    }

    /// Draws the row in the danger color.
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// A button with an optional label that opens a menu of [`MenuFlyoutItem`]s.
pub struct DropDownButton {
    focus: FocusHandle,
    button_focus: FocusHandle,
    label: Option<SharedString>,
    icon: SharedString,
    items: Vec<MenuFlyoutItem>,
    open: bool,
    /// The item arrow keys have reached while the menu is open.
    highlighted: Option<usize>,
    at: Point<Pixels>,
    anchor: Anchor,
    scroll: ScrollHandle,
    smooth_scroll: SmoothScroll,
    press: PressState,
}

impl DropDownButton {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            button_focus: cx.focus_handle().tab_stop(true),
            label: None,
            icon: SharedString::new_static("\u{E712}"),
            items: Vec::new(),
            open: false,
            highlighted: None,
            at: point(px(0.), px(0.)),
            anchor: Anchor::TopRight,
            scroll: ScrollHandle::new(),
            smooth_scroll: SmoothScroll::new(),
            press: PressState::new(),
        }
    }

    /// A text label beside the icon; without one the button is a square icon button.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The symbol drawn on the button (a [`FontIcon`] glyph).
    pub fn icon(mut self, glyph: impl Into<SharedString>) -> Self {
        self.icon = glyph.into();
        self
    }

    pub fn item(mut self, item: MenuFlyoutItem) -> Self {
        self.items.push(item);
        self
    }

    /// Which corner of the flyout meets the click point.
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        self.highlighted = None;
        window.focus(&self.button_focus, cx);
        cx.notify();
    }
}

impl Render for DropDownButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let reduce_motion = cx.reduce_motion();
        let (press, press_animating) = if reduce_motion {
            self.press.rest(now);
            (0., false)
        } else {
            self.press.advance(now);
            (self.press.amount(now), self.press.animating(now))
        };
        if press_animating {
            window.request_animation_frame();
        }
        let DropDownButton {
            scroll,
            smooth_scroll,
            ..
        } = self;
        smooth_scroll.advance(scroll, window, cx);
        let theme = *Theme::global(cx);
        let entity_id = cx.entity_id();
        let open = self.open;
        let label = self.label.clone();
        let icon = self.icon.clone();
        let hover = theme.wash;
        let pressed = theme.wash_strong;

        let aria_label = label
            .clone()
            .unwrap_or_else(|| SharedString::new_static("Menu"));
        let mut button = div()
            .id(("dropdown-button", entity_id))
            .role(Role::Button)
            .aria_label(aria_label)
            .aria_expanded(open)
            .track_focus(&self.button_focus)
            .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
            .h(px(32.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .rounded(px(8.))
            .text_size(px(13.))
            .text_color(theme.text_muted)
            .cursor_pointer()
            .hover(move |button| button.bg(hover).text_color(theme.text))
            .active(move |button| button.bg(pressed))
            .opacity(1. - 0.08 * press)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.press.start(Instant::now(), false);
                    cx.notify();
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.press.release(Instant::now());
                    cx.notify();
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.press.release(Instant::now());
                    cx.notify();
                }),
            )
            .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                if matches!(event, ClickEvent::Keyboard(_)) {
                    this.press.start(Instant::now(), true);
                }
                if this.open {
                    this.close(window, cx);
                    return;
                }
                this.open = true;
                this.at = match event {
                    ClickEvent::Mouse(mouse) => mouse.down.position,
                    ClickEvent::Keyboard(keyboard) => keyboard.bounds.bottom_right(),
                    _ => window.mouse_position(),
                };
                let enabled: Vec<bool> =
                    this.items.iter().map(|item| item.label.is_some()).collect();
                this.highlighted = step_highlight(&enabled, None, true);
                this.scroll.scroll_to_item(0);
                window.focus(&this.focus, cx);
                cx.notify();
            }));

        button = if label.is_some() {
            button.px(px(10.))
        } else {
            button.w(px(32.))
        };
        if let Some(label) = label {
            button = button
                .child(FontIcon::new(icon.clone()).size(px(14.)))
                .child(label)
                .child(FontIcon::new("\u{E70D}").size(px(9.)));
        } else {
            button = button.child(FontIcon::new(icon).size(px(16.)));
        }

        let size = window.bounds().size;
        let at = self.at;
        let anchor = self.anchor;
        let menu = self.render_menu(theme, entity_id, size.height - px(16.), cx);

        let entity = cx.entity().downgrade();
        div()
            .relative()
            .child(button)
            .child(
                Popup::new(("dropdown-popup", entity_id))
                    .open(open)
                    .at(at)
                    .anchor(anchor)
                    .offset(point(px(0.), px(6.)))
                    .on_dismiss(move |window, cx| {
                        let _ = entity.update(cx, |this, cx| this.close(window, cx));
                    })
                    .content(menu),
            )
            .into_any_element()
    }
}

impl DropDownButton {
    fn render_menu(
        &self,
        theme: Theme,
        entity_id: gpui::EntityId,
        max_height: Pixels,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let focus = self.focus.clone();
        let line = theme.line;
        let hover = theme.wash;
        let mut menu = div()
            .id(("menu-flyout", entity_id))
            .role(Role::Menu)
            .w(px(220.))
            .max_h(max_height)
            .flex()
            .flex_col()
            .p(px(4.))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .on_scroll(cx.listener(|this, event: &ScrollEvent, window, cx| {
                if this.smooth_scroll.on_wheel(&this.scroll, event, window, cx) {
                    cx.notify();
                }
            }))
            .rounded(px(12.))
            .bg(theme.overlay)
            .border_1()
            .border_color(theme.line_strong)
            .shadow(vec![theme::overlay_shadow(&theme)])
            .text_size(px(13.))
            .track_focus(&focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "escape" => this.close(window, cx),
                    "up" | "down" => {
                        let enabled: Vec<bool> =
                            this.items.iter().map(|item| item.label.is_some()).collect();
                        if let Some(next) = step_highlight(
                            &enabled,
                            this.highlighted,
                            event.keystroke.key == "down",
                        ) {
                            this.highlighted = Some(next);
                            this.scroll.scroll_to_item(next);
                            cx.notify();
                        }
                    }
                    "enter" => {
                        let handler = this
                            .highlighted
                            .and_then(|ix| this.items.get(ix))
                            .and_then(|item| item.on_click.clone());
                        this.close(window, cx);
                        if let Some(handler) = handler {
                            handler(&ClickEvent::default(), window, cx);
                        }
                    }
                    "tab" => {
                        this.close(window, cx);
                        return;
                    }
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            });

        let highlighted = self.highlighted;
        for (ix, item) in self.items.iter().enumerate() {
            let Some(label) = item.label.clone() else {
                menu = menu.child(div().h(px(1.)).mx(px(8.)).my(px(4.)).bg(line));
                continue;
            };
            let danger = item.danger;
            let handler = item.on_click.clone();
            menu = menu.child(
                ButtonBase::new(ElementId::named_usize("menu-item", ix))
                    .role(Role::MenuItem)
                    .focusable(false)
                    .tab_stop(false)
                    .when(highlighted == Some(ix), |row| row.bg(hover))
                    .h(px(32.))
                    .px(px(8.))
                    .flex()
                    .items_center()
                    .rounded(px(6.))
                    .text_color(if danger {
                        theme.danger_text
                    } else {
                        theme.text
                    })
                    .cursor_pointer()
                    .hover(move |row| row.bg(hover))
                    .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                        this.close(window, cx);
                        if let Some(handler) = &handler {
                            handler(event, window, cx);
                        }
                    }))
                    .child(label),
            );
        }

        menu.into_any_element()
    }
}

/// Moves the highlight to the next enabled row, wrapping around.
fn step_highlight(enabled: &[bool], current: Option<usize>, forward: bool) -> Option<usize> {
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
        assert_eq!(step_highlight(&rows, Some(2), false), Some(0));
        assert_eq!(step_highlight(&[false, false], None, true), None);
    }
}
