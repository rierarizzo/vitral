//! A drop-down list for choosing one option, like WinUI's `ComboBox`.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, ElementId, FocusHandle, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, Pixels, Render, Role, ScrollEvent, ScrollHandle,
    SharedString, Window, div, point, prelude::*, px,
};

use crate::components::FontIcon;
use crate::components::selection_indicator::{
    INDICATOR_LENGTH, INDICATOR_RADIUS, INDICATOR_THICKNESS, IndicatorState,
};
use crate::metrics;
use crate::motion::{self, Motion, PressState};
use crate::primitives::scrollbar::{Scrollbar, ScrollbarAxis, scrollbar_element};
use crate::primitives::{ButtonBase, Popup};
use crate::radius;
use crate::scroll::SmoothScroll;
use crate::spacing;
use crate::theme::{self, Elevation, Theme, TypeScale};

/// What a [`ComboBox`] runs when an item is chosen.
pub type ComboSelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

// WinUI's default ComboBox metrics: 32 px rows separated by 4 px gaps, a 4 px
// content margin plus 2 px item margin vertically (the list's 6 px vertical
// padding after its 1 px border), a 504 px max drop-down height and at most 7
// rows above the selected item.
const ROW_PITCH: Pixels = px(36.);
const ROW_CENTER_INSET: Pixels = px(23.);
const LIST_INSETS: Pixels = px(10.);
const MAX_LIST_HEIGHT: Pixels = px(504.);
const MAX_ROWS_ABOVE: usize = 7;

/// A button that opens a single-choice list.
///
/// Like WinUI's non-editable `ComboBox`, the popup opens at the control rather
/// than the pointer, with the selected item centered on the faceplate and the
/// surrounding items above and below it. Its selected-row accent indicator
/// slides between items with the same animation as `NavigationView`.
///
/// Entity-backed: create it with `cx.new`; `selected()` reports the choice and
/// `set_selected()` changes it programmatically without firing `on_select`.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// struct Demo;
///
/// fn build(cx: &mut Context<Demo>) -> Entity<ComboBox> {
///     cx.new(|cx| {
///         ComboBox::new(cx)
///             .label("Theme")
///             .items(["System", "Light", "Dark"])
///             .initial_selected(Some(0))
///             .on_select(|_index, _, _| {})
///     })
/// }
/// ```
pub struct ComboBox {
    focus: FocusHandle,
    button_focus: FocusHandle,
    label: Option<SharedString>,
    placeholder: SharedString,
    items: Vec<SharedString>,
    selected: Option<usize>,
    open: bool,
    highlighted: Option<usize>,
    center_item: usize,
    button_bounds: Bounds<Pixels>,
    width: Pixels,
    scroll: ScrollHandle,
    smooth_scroll: SmoothScroll,
    scroll_bar: Scrollbar,
    press: PressState,
    open_progress: motion::Transition,
    indicator: IndicatorState,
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
            center_item: 0,
            button_bounds: Bounds::default(),
            width: px(220.),
            scroll: ScrollHandle::new(),
            smooth_scroll: SmoothScroll::new(),
            scroll_bar: Scrollbar::new(),
            press: PressState::new(),
            open_progress: motion::Transition::new(0.),
            indicator: IndicatorState::new(None),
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

    fn open_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = true;
        let selected = normalize_selection(self.selected, self.items.len());
        self.highlighted = selected.or_else(|| (!self.items.is_empty()).then_some(0));
        self.center_item = selected.unwrap_or(0);
        let geometry = dropdown_geometry(
            self.button_bounds,
            window.viewport_size().height,
            self.items.len(),
            self.center_item,
        );
        self.scroll.set_offset(point(px(0.), geometry.scroll_y));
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

        let indicator_target = selected.map(|ix| {
            (
                ix,
                ix as f32 * ROW_PITCH.as_f32()
                    + (metrics::CONTROL_HEIGHT.as_f32() - INDICATOR_LENGTH) / 2.,
                INDICATOR_LENGTH,
            )
        });
        let indicator_axis_len = (self.items.len() as f32 * ROW_PITCH.as_f32()).max(1.);
        let (indicator_rect, indicator_animating) =
            self.indicator
                .advance(indicator_target, indicator_axis_len, now, m.reduced, m.base);
        motion::request_frame(window, indicator_animating && (open || open_t > 0.001));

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
            .px(spacing::M)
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
                this.open_menu(window, cx);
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
                    .size(px(12.))
                    .text_color(theme.text_muted)
                    .child(
                        div()
                            .absolute()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .opacity((1. - open_t).clamp(0., 1.))
                            .child(FontIcon::new("\u{E70D}").size(px(12.))),
                    )
                    .child(
                        div()
                            .absolute()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .opacity(open_t)
                            .child(FontIcon::new("\u{E70E}").size(px(12.))),
                    ),
            );

        let geometry = dropdown_geometry(
            self.button_bounds,
            window.viewport_size().height,
            self.items.len(),
            self.center_item,
        );
        let at = point(self.button_bounds.origin.x, geometry.top);
        let list = self.render_list(
            theme,
            entity_id,
            geometry.height,
            indicator_rect,
            window,
            cx,
        );
        let entity = cx.entity().downgrade();
        let bounds_entity = cx.entity().downgrade();
        let button = div()
            .on_children_prepainted(move |bounds: Vec<Bounds<Pixels>>, _, cx| {
                if let Some(bounds) = bounds.first().copied() {
                    let _ = bounds_entity.update(cx, |this, _| this.button_bounds = bounds);
                }
            })
            .child(button);
        div()
            .relative()
            .child(button)
            .child(
                Popup::new(("combo-popup", entity_id))
                    .open(open)
                    .at(at)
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
        height: Pixels,
        indicator: Option<(f32, f32)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let focus = self.focus.clone();
        let hover = theme.wash;
        let bar = self.scroll_bar.clone();
        let bar_paint = bar.prepare(&self.scroll, ScrollbarAxis::Vertical, window, cx);
        let mut list = div()
            .id(("combo-list", entity_id))
            .role(Role::ListBox)
            .w_full()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(spacing::XXS)
            .px(spacing::XS)
            .py(spacing::S_NUDGE)
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .on_scroll(cx.listener(|this, event: &ScrollEvent, window, cx| {
                if this.smooth_scroll.on_wheel(&this.scroll, event, window, cx) {
                    cx.notify();
                }
            }))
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
            let mut row = ButtonBase::new(ElementId::named_usize("combo-item", ix))
                .role(Role::ListBoxOption)
                .focusable(false)
                .tab_stop(false)
                .aria_selected(is_selected)
                .relative()
                .h(metrics::CONTROL_HEIGHT)
                .pl(spacing::M)
                .pr(spacing::S)
                .flex()
                .items_center()
                .rounded(radius::CONTROL)
                .text_color(theme.text)
                .cursor_pointer()
                .when(is_selected, |row| row.bg(hover))
                .when(!is_selected && highlighted == Some(ix), |row| row.bg(hover))
                .hover(move |row| {
                    row.bg(if is_selected {
                        theme.wash_strong
                    } else {
                        theme.wash
                    })
                })
                .on_click(handler);
            if is_selected && let Some((start, length)) = indicator {
                let row_top = ix as f32 * ROW_PITCH.as_f32();
                row = row.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(px(start - row_top))
                        .w(px(INDICATOR_THICKNESS))
                        .h(px(length))
                        .rounded(px(INDICATOR_RADIUS))
                        .bg(theme.accent),
                );
            }
            list = list.child(row.child(item.clone()));
        }
        let overlay = scrollbar_element(
            ("combo-scrollbar", entity_id),
            ScrollbarAxis::Vertical,
            bar,
            self.scroll.clone(),
            bar_paint,
            theme,
        );
        div()
            .relative()
            .w(self.width)
            .h(height)
            .flex()
            .flex_col()
            .rounded(radius::OVERLAY)
            .bg(theme.overlay)
            .border_1()
            .border_color(theme.line_strong)
            .shadow(theme::elevation_shadow(&theme, Elevation::Overlay))
            .overflow_hidden()
            .child(list)
            .child(overlay)
            .into_any_element()
    }
}

/// Vertical placement of the dropdown around the item aligned with the control.
fn dropdown_geometry(
    combo: Bounds<Pixels>,
    viewport_height: Pixels,
    item_count: usize,
    center: usize,
) -> DropdownGeometry {
    if item_count == 0 {
        return DropdownGeometry {
            top: combo.origin.y,
            height: LIST_INSETS,
            scroll_y: px(0.),
        };
    }
    let center = center.min(item_count - 1);
    let max_rows = ((MAX_LIST_HEIGHT - LIST_INSETS).as_f32() / ROW_PITCH.as_f32()).floor() as usize;
    let combo_center = px(combo.origin.y.as_f32() + combo.size.height.as_f32() / 2.);
    let rows_above = center
        .min(rows_that_fit(combo_center - spacing::S - ROW_CENTER_INSET))
        .min(MAX_ROWS_ABOVE)
        .min(max_rows.saturating_sub(1));
    let rows_below = (item_count - 1 - center)
        .min(rows_that_fit(
            viewport_height - spacing::S - combo_center - ROW_CENTER_INSET,
        ))
        .min(max_rows.saturating_sub(rows_above + 1));
    let first = center - rows_above;
    DropdownGeometry {
        top: combo_center - ROW_CENTER_INSET - ROW_PITCH * rows_above,
        height: LIST_INSETS + ROW_PITCH * (rows_above + 1 + rows_below),
        scroll_y: -ROW_PITCH * first,
    }
}

fn rows_that_fit(space: Pixels) -> usize {
    if space < px(0.) {
        return 0;
    }
    (space.as_f32() / ROW_PITCH.as_f32()).floor() as usize
}

struct DropdownGeometry {
    top: Pixels,
    height: Pixels,
    scroll_y: Pixels,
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

    #[test]
    fn the_selected_row_centers_on_the_control() {
        let combo = Bounds {
            origin: point(px(40.), px(200.)),
            size: gpui::size(px(200.), px(32.)),
        };
        let geometry = dropdown_geometry(combo, px(600.), 4, 1);
        assert_eq!(geometry.top, px(157.));
        assert_eq!(geometry.height, px(154.));
        assert_eq!(geometry.scroll_y, px(0.));
        let row_center = geometry.top + ROW_CENTER_INSET + ROW_PITCH;
        assert_eq!(row_center, combo.center().y);
    }

    #[test]
    fn a_dropdown_near_the_top_scrolls_so_the_selected_row_stays_aligned() {
        let combo = Bounds {
            origin: point(px(40.), px(20.)),
            size: gpui::size(px(200.), px(32.)),
        };
        let geometry = dropdown_geometry(combo, px(600.), 10, 5);
        assert_eq!(geometry.top, px(13.));
        assert_eq!(geometry.height, px(190.));
        assert_eq!(geometry.scroll_y, px(-180.));
        let row_center = geometry.top + ROW_CENTER_INSET;
        assert_eq!(row_center, combo.center().y);
    }

    #[test]
    fn a_dropdown_near_the_bottom_keeps_only_the_rows_that_fit() {
        let combo = Bounds {
            origin: point(px(40.), px(550.)),
            size: gpui::size(px(200.), px(32.)),
        };
        let geometry = dropdown_geometry(combo, px(600.), 10, 5);
        assert_eq!(geometry.top, px(363.));
        assert_eq!(geometry.height, px(226.));
        assert_eq!(geometry.scroll_y, px(0.));
        assert_eq!(
            geometry.top + ROW_CENTER_INSET + ROW_PITCH * 5,
            combo.center().y
        );
        assert!(geometry.top + geometry.height <= px(592.));
    }

    #[test]
    fn long_lists_cap_visible_rows_and_scroll_to_the_center() {
        let combo = Bounds {
            origin: point(px(40.), px(584.)),
            size: gpui::size(px(200.), px(32.)),
        };
        let geometry = dropdown_geometry(combo, px(1200.), 30, 15);
        assert!(geometry.height <= MAX_LIST_HEIGHT);
        assert_eq!(geometry.scroll_y, px(-288.));
        assert_eq!(
            geometry.top + ROW_CENTER_INSET + ROW_PITCH * 7,
            combo.center().y
        );
    }

    #[test]
    fn dropdown_metrics_match_the_row_layout() {
        assert_eq!(ROW_PITCH, metrics::CONTROL_HEIGHT + spacing::XXS * 2.);
        assert_eq!(
            ROW_CENTER_INSET,
            px(1.) + spacing::S_NUDGE + metrics::CONTROL_HEIGHT * 0.5
        );
        assert_eq!(
            LIST_INSETS + ROW_PITCH,
            (px(1.) + spacing::S_NUDGE) * 2. + metrics::CONTROL_HEIGHT
        );
    }
}
