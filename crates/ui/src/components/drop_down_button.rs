//! A button that opens a menu flyout, like WinUI's `DropDownButton` with a
//! `MenuFlyout`.
//!
//! The menu is anchored to the button, paints above the window and light-dismisses
//! on a click outside or Escape. Item handlers run before the flyout closes.

use std::time::Instant;

use gpui::{
    Anchor, Bounds, ClickEvent, Context, FocusHandle, IntoElement, MouseButton, Pixels, Render,
    Role, SharedString, Window, div, point, prelude::*, px,
};

use crate::components::FontIcon;
use crate::components::menu_flyout::{MenuFlyout, MenuFlyoutItem};
use crate::metrics;
use crate::motion::{self, Motion, PressState};
use crate::radius;
use crate::spacing;
use crate::theme::{self, TypeScale};

/// A button with an optional label that opens a menu of [`MenuFlyoutItem`]s.
///
/// Entity-backed: create it with `cx.new`.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// struct Demo;
///
/// fn build(cx: &mut Context<Demo>) -> Entity<DropDownButton> {
///     cx.new(|cx| {
///         DropDownButton::new(cx)
///             .label("Sort")
///             .icon("\u{E8CB}")
///             .item(MenuFlyoutItem::new("Name").on_click(|_, _, _| {}))
///             .item(MenuFlyoutItem::new("Date modified"))
///     })
/// }
/// ```
pub struct DropDownButton {
    button_focus: FocusHandle,
    label: Option<SharedString>,
    icon: SharedString,
    items: Vec<MenuFlyoutItem>,
    open: bool,
    button_bounds: Bounds<Pixels>,
    anchor: Anchor,
    press: PressState,
}

impl DropDownButton {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            button_focus: cx.focus_handle().tab_stop(true),
            label: None,
            icon: SharedString::new_static("\u{E712}"),
            items: Vec::new(),
            open: false,
            button_bounds: Bounds::default(),
            anchor: Anchor::TopRight,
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

    pub fn item(mut self, item: impl Into<MenuFlyoutItem>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Which corner of the menu meets the button bounds.
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        window.focus(&self.button_focus, cx);
        cx.notify();
    }
}

impl Render for DropDownButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let m = Motion::from_app(cx);
        self.press.set_durations(m.fast, m.base);
        let now = Instant::now();
        let (press, press_animating) = self.press.update(now, m.reduced);
        motion::request_frame(window, press_animating);
        let theme = *theme::Theme::global(cx);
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
            .h(metrics::CONTROL_HEIGHT)
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .gap(spacing::S_NUDGE)
            .rounded(radius::CONTROL)
            .text_body()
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
                window.focus(&this.button_focus, cx);
                cx.notify();
            }));

        button = if label.is_some() {
            button.px(metrics::BUTTON_PADDING_X)
        } else {
            button.w(px(32.))
        };
        if let Some(label) = label {
            button = button
                .child(FontIcon::new(icon.clone()).size(px(16.)))
                .child(label)
                .child(FontIcon::new("\u{E70D}").size(px(12.)));
        } else {
            button = button.child(FontIcon::new(icon).size(px(16.)));
        }

        let anchor = self.anchor;
        let button_bounds = self.button_bounds;
        let size_entity = cx.entity().downgrade();
        let button = div()
            .on_children_prepainted(move |bounds: Vec<Bounds<Pixels>>, _, cx| {
                if let Some(bounds) = bounds.first().copied() {
                    let _ = size_entity.update(cx, |this, _| this.button_bounds = bounds);
                }
            })
            .child(button);
        let entity = cx.entity().downgrade();
        div()
            .relative()
            .child(button)
            .child(
                MenuFlyout::new(("dropdown-popup", entity_id))
                    .open(open)
                    .target(button_bounds)
                    .anchor(anchor)
                    .offset(point(px(0.), px(6.)))
                    .items(self.items.clone())
                    .on_dismiss(move |window, cx| {
                        let _ = entity.update(cx, |this, cx| this.close(window, cx));
                    }),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dropdown_keeps_submenu_items_for_its_menu() {
        let item = MenuFlyoutItem::new("Zoom").submenu([
            MenuFlyoutItem::new("In").accelerator("Ctrl++"),
            MenuFlyoutItem::new("Out").accelerator("Ctrl+-"),
        ]);
        let children = item.children.as_ref().unwrap();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].label.as_deref(), Some("In"));
    }
}
