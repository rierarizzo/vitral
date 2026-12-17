//! A drop-down list for choosing one option, like WinUI's `ComboBox`.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    Anchor, AnyElement, App, ClickEvent, Context, ElementId, FocusHandle, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, Pixels, Point, Render, Role, ScrollEvent,
    ScrollHandle, SharedString, Window, div, point, prelude::*, px,
};

use crate::components::FontIcon;
use crate::metrics;
use crate::motion::{self, Motion, PressState};
use crate::primitives::{ButtonBase, Popup};
use crate::radius;
use crate::scroll::SmoothScroll;
use crate::spacing;
use crate::theme::{self, Theme, TypeScale};

/// What a [`ComboBox`] runs when an item is chosen.
pub type ComboSelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// A button that opens a single-choice list.
pub struct ComboBox {
    focus: FocusHandle,
    button_focus: FocusHandle,
    label: Option<SharedString>,
    placeholder: SharedString,
    items: Vec<SharedString>,
    selected: Option<usize>,
    open: bool,
    highlighted: Option<usize>,
    at: Point<Pixels>,
    anchor: Anchor,
    width: Pixels,
    scroll: ScrollHandle,
    smooth_scroll: SmoothScroll,
    press: PressState,
    open_progress: motion::Transition,
    on_select: Option<ComboSelectHandler>,
}

impl ComboBox {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
            button_focus: cx.focus_handle().tab_stop(true),
            label: None,
            placeholder: SharedString::new_static("Select an option"),
            items: Vec::new(),
            selected: None,
            open: false,
            highlighted: None,
            at: point(px(0.), px(0.)),
            anchor: Anchor::TopLeft,
            width: px(220.),
            scroll: ScrollHandle::new(),
            smooth_scroll: SmoothScroll::new(),
            press: PressState::new(),
            open_progress: motion::Transition::new(0.),
            on_select: None,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.items = items.into_iter().map(Into::into).collect();
        self
    }

    /// Sets the initial selected item. Builder order relative to
    /// [`items`](Self::items) does not matter, and this does not run
    /// [`on_select`](Self::on_select).
    pub fn initial_selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }

    /// Returns the selected item, or `None` when nothing valid is selected.
    pub fn selected(&self) -> Option<usize> {
        normalize_selection(self.selected, self.items.len())
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }

    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Replaces the selected item from app state without running
    /// [`on_select`](Self::on_select). An out-of-range index clears the selection.
    pub fn set_selected(&mut self, selected: Option<usize>, cx: &mut Context<Self>) {
        self.selected = normalize_selection(selected, self.items.len());
        cx.notify();
    }

    fn choose(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if index >= self.items.len() {
            return;
        }
        self.selected = Some(index);
        self.close(window, cx);
        if let Some(handler) = self.on_select.clone() {
            handler(index, window, cx);
        }
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        self.highlighted = None;
        window.focus(&self.button_focus, cx);
        cx.notify();
    }

    fn open_menu(&mut self, at: Point<Pixels>, window: &mut Window, cx: &mut Context<Self>) {
        self.open = true;
        self.at = at;
        self.highlighted = normalize_selection(self.selected, self.items.len())
            .or_else(|| (!self.items.is_empty()).then_some(0));
        if let Some(ix) = self.highlighted {
            self.scroll.scroll_to_item(ix);
        }
        window.focus(&self.focus, cx);
        cx.notify();
    }
}

impl Render for ComboBox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let m = Motion::from_app(cx);
        self.press.set_durations(m.fast, m.base);
        let now = Instant::now();
        let (press, press_animating) = self.press.update(now, m.reduced);
        let (open_t, open_animating) = self.open_progress.update(
            if self.open { 1. } else { 0. },
            m.fast,
            motion::ease_in_out,
            now,
            m.reduced,
        );
        motion::request_frame(window, press_animating || open_animating);
        {
            let ComboBox {
                scroll,
                smooth_scroll,
                ..
            } = self;
            smooth_scroll.advance(scroll, window, cx);
        }
        let theme = *Theme::global(cx);
        let entity_id = cx.entity_id();
        let open = self.open;
        let open_t = open_t.clamp(0., 1.);
        let width = self.width;
        let selected = normalize_selection(self.selected, self.items.len());
        let selected_label = selected.and_then(|ix| self.items.get(ix)).cloned();
        let display = selected_label
            .clone()
            .unwrap_or_else(|| self.placeholder.clone());
        let display_color = if selected_label.is_some() {
            theme.text
        } else {
            theme.text_muted
        };
        let aria_label = self
            .label
            .clone()
            .or_else(|| selected_label.clone())
            .unwrap_or_else(|| self.placeholder.clone());
        let hover = theme.wash;
        let pressed = theme.wash_strong;

        let button = div()
            .id(("combo-button", entity_id))
            .role(Role::ComboBox)
            .aria_label(aria_label)
            .aria_expanded(open)
            .track_focus(&self.button_focus)
            .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
            .w(width)
            .h(metrics::CONTROL_HEIGHT)
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .gap(spacing::S)
            .px(spacing::M_NUDGE)
            .rounded(radius::CONTROL)
            .border_1()
            .border_color(theme::blend(theme.line, theme.signal_line, open_t))
            .bg(theme::blend(theme.wash, theme.wash_strong, open_t))
            .text_body()
            .text_color(display_color)
            .cursor_pointer()
            .opacity(1. - 0.08 * press)
            .hover(move |button| button.bg(hover).border_color(theme.line_strong))
            .active(move |button| button.bg(pressed))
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
                let at = match event {
                    ClickEvent::Mouse(mouse) => mouse.down.position,
                    ClickEvent::Keyboard(keyboard) => keyboard.bounds.bottom_right(),
                    _ => window.mouse_position(),
                };
                this.open_menu(at, window, cx);
            }))
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .whitespace_nowrap()
                    .child(display),
            )
            .child(
                div()
                    .relative()
                    .flex_none()
                    .size(px(10.))
                    .child(
                        div()
                            .absolute()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .opacity((1. - open_t).clamp(0., 1.))
                            .child(FontIcon::new("\u{E70D}").size(px(9.))),
                    )
                    .child(
                        div()
                            .absolute()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .opacity(open_t)
                            .child(FontIcon::new("\u{E70E}").size(px(9.))),
                    ),
            );

        let list = self.render_list(theme, entity_id, cx);
        let entity = cx.entity().downgrade();
        div()
            .relative()
            .child(button)
            .child(
                Popup::new(("combo-popup", entity_id))
                    .open(open)
                    .at(self.at)
                    .anchor(self.anchor)
                    .offset(point(px(0.), px(4.)))
                    .on_dismiss(move |window, cx| {
                        let _ = entity.update(cx, |this, cx| this.close(window, cx));
                    })
                    .content(list),
            )
            .into_any_element()
    }
}

impl ComboBox {
    fn render_list(
        &self,
        theme: Theme,
        entity_id: gpui::EntityId,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let focus = self.focus.clone();
        let hover = theme.wash;
        let mut list = div()
            .id(("combo-list", entity_id))
            .role(Role::ListBox)
            .w(self.width)
            .max_h(px(280.))
            .flex()
            .flex_col()
            .p(spacing::XS)
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .on_scroll(cx.listener(|this, event: &ScrollEvent, window, cx| {
                if this.smooth_scroll.on_wheel(&this.scroll, event, window, cx) {
                    cx.notify();
                }
            }))
            .rounded(radius::OVERLAY)
            .bg(theme.overlay)
            .border_1()
            .border_color(theme.line_strong)
            .shadow(vec![theme::overlay_shadow(&theme)])
            .text_body()
            .track_focus(&focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "escape" => this.close(window, cx),
                    "up" | "down" => {
                        if let Some(next) = next_highlight(
                            this.highlighted,
                            this.items.len(),
                            event.keystroke.key == "down",
                        ) {
                            this.highlighted = Some(next);
                            this.scroll.scroll_to_item(next);
                            cx.notify();
                        }
                    }
                    "enter" => {
                        if let Some(ix) = this.highlighted {
                            this.choose(ix, window, cx);
                        } else {
                            this.close(window, cx);
                        }
                    }
                    "home" => {
                        if !this.items.is_empty() {
                            this.highlighted = Some(0);
                            this.scroll.scroll_to_item(0);
                            cx.notify();
                        }
                    }
                    "end" => {
                        if !this.items.is_empty() {
                            let last = this.items.len() - 1;
                            this.highlighted = Some(last);
                            this.scroll.scroll_to_item(last);
                            cx.notify();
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
        let selected = normalize_selection(self.selected, self.items.len());
        for (ix, item) in self.items.iter().enumerate() {
            let is_selected = selected == Some(ix);
            let handler = cx.listener(move |this, _: &ClickEvent, window, cx| {
                this.choose(ix, window, cx);
            });
            list = list.child(
                ButtonBase::new(ElementId::named_usize("combo-item", ix))
                    .role(Role::ListBoxOption)
                    .focusable(false)
                    .tab_stop(false)
                    .aria_selected(is_selected)
                    .when(highlighted == Some(ix), |row| row.bg(hover))
                    .h(metrics::CONTROL_HEIGHT)
                    .px(spacing::S)
                    .gap(spacing::S)
                    .flex()
                    .items_center()
                    .rounded(radius::CONTROL)
                    .text_color(if is_selected {
                        theme.accent
                    } else {
                        theme.text
                    })
                    .cursor_pointer()
                    .hover(move |row| row.bg(hover))
                    .on_click(handler)
                    .child(
                        div()
                            .flex_none()
                            .size(px(14.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(if is_selected {
                                FontIcon::new("\u{E73E}").size(px(11.)).into_any_element()
                            } else {
                                div().into_any_element()
                            }),
                    )
                    .child(item.clone()),
            );
        }
        list.into_any_element()
    }
}

fn normalize_selection(selected: Option<usize>, item_count: usize) -> Option<usize> {
    selected.filter(|index| *index < item_count)
}

fn next_highlight(current: Option<usize>, count: usize, forward: bool) -> Option<usize> {
    if count == 0 {
        return None;
    }
    Some(match current {
        None => {
            if forward {
                0
            } else {
                count - 1
            }
        }
        Some(current) if forward => (current + 1) % count,
        Some(current) => (current + count - 1) % count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_is_none_a_valid_index_or_cleared() {
        assert_eq!(normalize_selection(None, 3), None);
        assert_eq!(normalize_selection(Some(2), 3), Some(2));
        assert_eq!(normalize_selection(Some(3), 3), None);
        assert_eq!(normalize_selection(Some(0), 0), None);
    }

    #[test]
    fn arrows_move_and_wrap_the_combo_highlight() {
        assert_eq!(next_highlight(None, 3, true), Some(0));
        assert_eq!(next_highlight(None, 3, false), Some(2));
        assert_eq!(next_highlight(Some(2), 3, true), Some(0));
        assert_eq!(next_highlight(Some(0), 3, false), Some(2));
        assert_eq!(next_highlight(None, 0, true), None);
    }
}
