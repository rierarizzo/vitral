//! Base primitive for clickable controls.

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Entity, EntityId, FocusHandle, IntoElement,
    MouseButton, ParentElement, Pixels, Point, Refineable as _, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, Task, Window, anchored, deferred, div, point, prelude::*, px,
};

use crate::components::tooltip_bubble;
use crate::spacing;
use crate::theme::Theme;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

const TOOLTIP_PRIORITY: usize = 50;

struct TooltipState {
    hovered: bool,
    visible: bool,
    pointer: Point<Pixels>,
    generation: u64,
    task: Option<Task<()>>,
}

impl TooltipState {
    fn new() -> Self {
        Self {
            hovered: false,
            visible: false,
            pointer: Point::default(),
            generation: 0,
            task: None,
        }
    }
}

fn tooltip_should_show(hovered: bool, generation: u64, expected: u64) -> bool {
    hovered && generation == expected
}

// WinUI `ToolTipService::GetInitialShowDelay`: a first mouse hover waits 2× the
// Windows `SPI_GETMOUSEHOVERTIME` setting (400 ms by default, so 800 ms).
fn tooltip_delay_for_hover_time(hover_time_ms: u32) -> Duration {
    Duration::from_millis(u64::from(hover_time_ms.max(1)) * 2)
}

fn tooltip_show_delay() -> Duration {
    tooltip_delay_for_hover_time(crate::windows::mouse_hover_time_ms())
}

fn begin_hover(state: &mut TooltipState) -> u64 {
    state.hovered = true;
    state.generation = state.generation.wrapping_add(1);
    state.generation
}

fn show_tooltip_if_current(state: &mut TooltipState, generation: u64) -> bool {
    if tooltip_should_show(state.hovered, state.generation, generation) {
        state.visible = true;
        state.task = None;
        true
    } else {
        false
    }
}

fn hide_tooltip(state: &mut TooltipState) -> bool {
    state.hovered = false;
    state.generation = state.generation.wrapping_add(1);
    state.task = None;
    let was_visible = state.visible;
    state.visible = false;
    was_visible
}

fn dismiss_tooltip(state: &Entity<TooltipState>, view_id: EntityId, cx: &mut App) {
    let changed = state.update(cx, |state, _| hide_tooltip(state));
    if changed {
        cx.notify(view_id);
    }
}
type PressHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// An unstyled pressable element with focus, keyboard and accessibility behavior.
///
/// Compose a custom clickable control from it instead of hand-wiring focus,
/// disabled state, pointer/keyboard activation and hover/press styling.
///
/// ```no_run
/// use vitral_ui::gpui::Role;
/// use vitral_ui::prelude::*;
/// use vitral_ui::primitives::ButtonBase;
///
/// let _tile = ButtonBase::new("custom-tile")
///     .role(Role::Button)
///     .accessibility_label("Open note")
///     .on_click(|_, _, _| {})
///     .child(TextBlock::new("Open note"));
/// ```
#[derive(IntoElement)]
pub struct ButtonBase {
    id: ElementId,
    role: Role,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    tooltip: Option<SharedString>,
    selected: Option<bool>,
    toggled: Option<bool>,
    expanded: Option<bool>,
    focusable: bool,
    focus_handle: Option<FocusHandle>,
    tab_stop: bool,
    on_click: Option<ClickHandler>,
    on_press_change: Option<PressHandler>,
    style: StyleRefinement,
    hover_style: Option<StyleRefinement>,
    active_style: Option<StyleRefinement>,
    focus_visible_style: Option<StyleRefinement>,
    children: Vec<AnyElement>,
}

impl ButtonBase {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            role: Role::Button,
            disabled: false,
            accessibility_label: None,
            tooltip: None,
            selected: None,
            toggled: None,
            expanded: None,
            focusable: true,
            focus_handle: None,
            tab_stop: true,
            on_click: None,
            on_press_change: None,
            style: StyleRefinement::default(),
            hover_style: None,
            active_style: None,
            focus_visible_style: None,
            children: Vec::new(),
        }
    }

    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Shows a text tooltip when the control is hovered.
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    pub fn aria_selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn aria_toggled(mut self, toggled: bool) -> Self {
        self.toggled = Some(toggled);
        self
    }

    pub fn aria_expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }

    pub(crate) fn focus_handle(mut self, handle: FocusHandle) -> Self {
        self.focus_handle = Some(handle);
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Runs when a pointer press starts or ends on the control: `true` on mouse down,
    /// `false` on mouse up inside or outside it.
    pub fn on_press_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_press_change = Some(Rc::new(handler));
        self
    }

    pub fn hover(mut self, build: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.hover_style = Some(build(StyleRefinement::default()));
        self
    }

    pub fn active(mut self, build: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.active_style = Some(build(StyleRefinement::default()));
        self
    }

    pub fn focus_visible(mut self, build: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.focus_visible_style = Some(build(StyleRefinement::default()));
        self
    }
}

impl Styled for ButtonBase {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ButtonBase {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ButtonBase {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let disabled = self.disabled;
        let press_change = self.on_press_change;
        let tooltip_text = self.tooltip.clone();
        let id = self.id.clone();
        let mut el = div().id(self.id).role(self.role);
        if let Some(label) = self.accessibility_label {
            el = el.aria_label(label);
        }
        let tooltip_state = if tooltip_text.is_some() {
            let state =
                window.use_keyed_state((id, "tooltip-state"), cx, |_, _| TooltipState::new());
            let view_id = window.current_view();
            let hover_state = state.clone();
            let move_state = state.clone();
            let down_left = state.clone();
            let down_right = state.clone();
            el = el
                .on_hover(move |hovered, _, cx| {
                    if *hovered {
                        let generation = hover_state.update(cx, |state, _| begin_hover(state));
                        let pending = hover_state.clone();
                        let task = cx.spawn(async move |cx| {
                            cx.background_executor().timer(tooltip_show_delay()).await;
                            let show = pending
                                .update(cx, |state, _| show_tooltip_if_current(state, generation));
                            if show {
                                cx.update(|cx| cx.notify(view_id));
                            }
                        });
                        hover_state.update(cx, |state, _| state.task = Some(task));
                    } else {
                        dismiss_tooltip(&hover_state, view_id, cx);
                    }
                })
                .on_mouse_move(move |event, _, cx| {
                    move_state.update(cx, |state, _| state.pointer = event.position);
                })
                .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                    dismiss_tooltip(&down_left, view_id, cx);
                })
                .on_mouse_down(MouseButton::Right, move |_, _, cx| {
                    dismiss_tooltip(&down_right, view_id, cx);
                });
            Some(state)
        } else {
            None
        };
        if let Some(selected) = self.selected {
            el = el.aria_selected(selected);
        }
        if let Some(toggled) = self.toggled {
            el = el.aria_toggled(toggled.into());
        }
        if let Some(expanded) = self.expanded {
            el = el.aria_expanded(expanded);
        }
        if self.focusable && !disabled {
            el = match &self.focus_handle {
                Some(handle) => el.track_focus(handle),
                None => el.focusable(),
            };
            el = el.tab_stop(self.tab_stop);
        }
        if !disabled {
            if let Some(style) = self.hover_style {
                el = el.hover(move |_| style);
            }
            if let Some(style) = self.active_style {
                el = el.active(move |_| style);
            }
            if let Some(style) = self.focus_visible_style {
                el = el.focus_visible(move |_| style);
            }
            if let Some(handler) = self.on_click {
                el = el.on_click(move |event, window, cx| handler(event, window, cx));
            }
            if let Some(handler) = press_change {
                let down = handler.clone();
                el = el.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    down(true, window, cx)
                });
                let up = handler.clone();
                el = el.on_mouse_up(MouseButton::Left, move |_, window, cx| {
                    up(false, window, cx)
                });
                el = el.on_mouse_up_out(MouseButton::Left, move |_, window, cx| {
                    handler(false, window, cx)
                });
            }
        }
        let mut el = el.children(self.children);
        el.style().refine(&self.style);
        if let (Some(state), Some(text)) = (tooltip_state, tooltip_text) {
            let theme = *Theme::global(cx);
            let (visible, pointer) = {
                let state = state.read(cx);
                (state.visible, state.pointer)
            };
            if visible {
                let size = window.bounds().size;
                let position = point(pointer.x + px(10.), pointer.y + px(14.));
                el = el.child(
                    deferred(
                        anchored().child(
                            div().w(size.width).h(size.height).child(
                                anchored()
                                    .position(position)
                                    .snap_to_window_with_margin(spacing::S)
                                    .child(tooltip_bubble(text, &theme)),
                            ),
                        ),
                    )
                    .with_priority(TOOLTIP_PRIORITY),
                );
            }
        }
        el
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_only_shows_for_the_latest_hover_generation() {
        assert!(tooltip_should_show(true, 3, 3));
        assert!(!tooltip_should_show(false, 3, 3));
        assert!(!tooltip_should_show(true, 4, 3));
        assert_eq!(
            tooltip_delay_for_hover_time(400),
            Duration::from_millis(800)
        );
        assert_eq!(
            tooltip_delay_for_hover_time(1000),
            Duration::from_millis(2000)
        );
        assert_eq!(TOOLTIP_PRIORITY, 50);
    }

    #[test]
    fn dismissing_a_tooltip_hides_it_and_cancels_pending_timers() {
        let mut state = TooltipState::new();
        let first = begin_hover(&mut state);
        assert!(show_tooltip_if_current(&mut state, first));
        assert!(state.visible);
        assert!(hide_tooltip(&mut state));
        assert!(!state.visible);
        assert!(!show_tooltip_if_current(&mut state, first));

        let second = begin_hover(&mut state);
        let _ = hide_tooltip(&mut state);
        assert!(!show_tooltip_if_current(&mut state, second));
        assert!(!state.visible);
    }
}
