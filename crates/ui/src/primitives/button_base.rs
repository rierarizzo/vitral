//! Base primitive for clickable controls.

use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, IntoElement, MouseButton, ParentElement,
    Refineable as _, RenderOnce, Role, SharedString, StyleRefinement, Styled, Window, div,
    prelude::*,
};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type PressHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// An unstyled pressable element with focus, keyboard and accessibility behavior.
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
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let disabled = self.disabled;
        let press_change = self.on_press_change;
        let mut el = div().id(self.id).role(self.role);
        if let Some(label) = self.accessibility_label {
            el = el.aria_label(label);
        }
        if let Some(text) = self.tooltip {
            el = el.tooltip(move |_, cx| {
                cx.new(|_| crate::components::Tooltip::new(text.clone()))
                    .into()
            });
        }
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
        el
    }
}
