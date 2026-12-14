//! A Fluent-style navigation pane with a slim accent indicator on the selection.
//!
//! Expanded, it shows a pane title, scrolling labeled items, optional section headers and
//! a footer. Collapsed, it becomes a 48 px rail of icons with a built-in hamburger to open
//! it again (WinUI's compact display mode).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, Pixels,
    RenderOnce, Role, SharedString, Window, WindowId, div, prelude::*, px,
};

use crate::components::IconButton;
use crate::motion;
use crate::theme::{self, Theme};

/// How far a pane is between its 48 px rail (0) and its expanded width (1).
#[derive(Clone, Copy)]
struct PaneState {
    from: f32,
    to: f32,
    at: Instant,
    last_seen: Instant,
}

thread_local! {
    /// The current pane animations, keyed by window and the pane's element id.
    static PANES: RefCell<HashMap<(WindowId, ElementId), PaneState>> = RefCell::new(HashMap::new());
}

/// The eased position of a pane at `now`.
fn pane_fraction(state: PaneState, now: Instant) -> f32 {
    if state.from == state.to {
        return state.to;
    }
    let elapsed = now.saturating_duration_since(state.at).as_secs_f32();
    let t = (elapsed / motion::BASE.as_secs_f32()).min(1.);
    state.from + (state.to - state.from) * motion::ease_out_soft(t)
}

/// Whether a pane is still moving at `now`.
fn pane_animating(state: PaneState, now: Instant) -> bool {
    state.from != state.to && now.saturating_duration_since(state.at) < motion::BASE
}

/// The pane width at `fraction` between the rail and its expanded width.
fn pane_width(expanded: Pixels, fraction: f32) -> Pixels {
    px(48. + (expanded.as_f32() - 48.) * fraction.clamp(0., 1.))
}

/// What the pane toggle asks for: the new open state.
pub type NavigationToggleHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// What a navigation item runs when clicked.
pub type NavigationClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A navigation pane: a pane title, items and a footer, expanded or collapsed.
#[derive(IntoElement)]
pub struct NavigationView {
    id: ElementId,
    pane_title: Option<SharedString>,
    open: bool,
    show_toggle: bool,
    items: Vec<NavigationViewItem>,
    footer: Option<AnyElement>,
    width: Pixels,
    on_toggle: Option<NavigationToggleHandler>,
}

impl NavigationView {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            pane_title: None,
            open: true,
            show_toggle: true,
            items: Vec::new(),
            footer: None,
            width: px(248.),
            on_toggle: None,
        }
    }

    /// Whether the pane is expanded. The app owns this and updates it from `on_toggle`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The title beside the hamburger when expanded.
    pub fn pane_title(mut self, title: impl Into<SharedString>) -> Self {
        self.pane_title = Some(title.into());
        self
    }

    /// Whether the built-in hamburger is drawn (hide it when the `TitleBar` owns it).
    pub fn pane_toggle(mut self, show: bool) -> Self {
        self.show_toggle = show;
        self
    }

    pub fn on_toggle(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }

    pub fn item(mut self, item: NavigationViewItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// The expanded width; collapsed the pane is always 48 px wide.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
}

impl RenderOnce for NavigationView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            pane_title,
            open,
            show_toggle,
            items,
            footer,
            width,
            on_toggle,
        } = self;

        let window_id = window.window_handle().window_id();
        let items_id = ElementId::Name(format!("{id}-items").into());
        let now = Instant::now();
        let target = if open { 1. } else { 0. };
        let (fraction, animating) = PANES.with_borrow_mut(|panes| {
            panes.retain(|_, state| {
                now.saturating_duration_since(state.last_seen) < Duration::from_secs(300)
            });
            let state = panes.entry((window_id, id.clone())).or_insert(PaneState {
                from: target,
                to: target,
                at: now,
                last_seen: now,
            });
            state.last_seen = now;
            if (state.to - target).abs() > f32::EPSILON {
                state.from = pane_fraction(*state, now);
                state.to = target;
                state.at = now;
            }
            if cx.reduce_motion() {
                *state = PaneState {
                    from: target,
                    to: target,
                    at: now,
                    last_seen: now,
                };
                return (target, false);
            }
            (pane_fraction(*state, now), pane_animating(*state, now))
        });
        if animating {
            window.request_animation_frame();
        }

        // Keep the expanded layout while the pane narrows, so labels clip instead of jumping
        // to the compact rail; the rail takes over once the slide ends.
        let expanded = open || animating;
        let pane_w = pane_width(width, fraction);
        let show_header = show_toggle || (expanded && pane_title.is_some());
        let header = show_header.then(|| {
            let mut header = div()
                .h(px(48.))
                .flex_none()
                .flex()
                .items_center()
                .when(expanded, |header| header.gap(px(8.)).px(px(8.)))
                .when(!expanded, |header| header.justify_center());
            if show_toggle {
                header = header.child(toggle_button(open, on_toggle.clone()));
            }
            if expanded {
                header = header.children(pane_title.map(|title| {
                    div()
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text)
                        .opacity(fraction)
                        .child(title)
                }));
            }
            header
        });

        div()
            .id(id)
            .w(pane_w)
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .bg(theme.surface)
            .border_r_1()
            .border_color(theme.line)
            .overflow_hidden()
            .children(header)
            .child(
                div()
                    .id(items_id)
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap(px(2.))
                    .px(if expanded { px(8.) } else { px(4.) })
                    .py(px(8.))
                    .children(items.into_iter().map(|item| item.compact(!expanded))),
            )
            .children(
                footer
                    .filter(|_| expanded)
                    .map(|footer| div().p(px(12.)).opacity(fraction).child(footer)),
            )
    }
}

fn toggle_button(open: bool, handler: Option<NavigationToggleHandler>) -> IconButton {
    let mut button = IconButton::new("navigation-toggle", "\u{E700}").label("Toggle navigation");
    if let Some(handler) = handler {
        button = button.on_click(move |_, window, cx| handler(!open, window, cx));
    }
    button
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pane_moves_between_the_rail_and_its_width() {
        assert_eq!(pane_width(px(248.), 0.), px(48.));
        assert_eq!(pane_width(px(248.), 1.), px(248.));
        assert_eq!(pane_width(px(248.), 0.5), px(148.));
    }

    #[test]
    fn the_pane_eases_over_its_duration() {
        let at = Instant::now();
        let state = PaneState {
            from: 0.,
            to: 1.,
            at,
            last_seen: at,
        };
        assert_eq!(pane_fraction(state, at), 0.);
        assert!((pane_fraction(state, at + motion::BASE) - 1.).abs() < 1e-6);
        assert!(pane_animating(state, at));
        assert!(!pane_animating(state, at + motion::BASE));
    }
}

/// One row in a [`NavigationView`].
#[derive(IntoElement)]
pub struct NavigationViewItem {
    id: ElementId,
    label: SharedString,
    icon: Option<AnyElement>,
    selected: bool,
    on_click: Option<NavigationClickHandler>,
    compact: bool,
    header: bool,
}

impl NavigationViewItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            selected: false,
            on_click: None,
            compact: false,
            header: false,
        }
    }

    /// A caption that groups the items below it. Compact panes draw a hairline instead.
    pub fn header(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            header: true,
            ..Self::new(id, label)
        }
    }

    /// The icon shown before the label, and alone while the pane is collapsed.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
}

impl RenderOnce for NavigationViewItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let compact = self.compact;
        if self.header {
            return if compact {
                div()
                    .id(self.id)
                    .flex_none()
                    .h(px(9.))
                    .px(px(4.))
                    .child(div().h(px(1.)).w_full().bg(theme.line))
                    .into_any_element()
            } else {
                div()
                    .id(self.id)
                    .flex_none()
                    .h(px(34.))
                    .px(px(8.))
                    .pt(px(10.))
                    .flex()
                    .items_end()
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_muted)
                    .child(self.label)
                    .into_any_element()
            };
        }
        let selected = self.selected;
        let label = self.label.clone();
        let fallback = label.chars().next().unwrap_or('•').to_string();
        let hover = theme.wash;
        let on_click = self.on_click;
        let clickable = on_click.is_some();
        let text = if selected {
            theme.text
        } else {
            theme.text_muted
        };
        let icon = self.icon.map(|icon| {
            div()
                .flex_none()
                .text_color(if selected {
                    theme.text
                } else {
                    theme.text_muted
                })
                .child(icon)
                .into_any_element()
        });

        let mut item = div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(label.clone())
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .rounded(px(8.))
            .text_size(px(14.))
            .text_color(text)
            .when(selected, |item| {
                item.font_weight(FontWeight::MEDIUM).child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px(12.))
                        .w(px(3.))
                        .h(px(16.))
                        .rounded(px(2.))
                        .bg(theme.accent),
                )
            })
            .when(compact, |item| item.size(px(40.)).justify_center())
            .when(!compact, |item| {
                item.h(px(40.)).w_full().gap(px(10.)).px(px(8.))
            })
            .when(clickable, |item| {
                item.focusable()
                    .tab_stop(true)
                    .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                    .cursor_pointer()
                    .hover(move |item| item.bg(hover).text_color(theme.text))
            });

        if compact {
            item = item.child(match icon {
                Some(icon) => icon,
                None => div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(fallback)
                    .into_any_element(),
            });
        } else {
            item = item.children(icon).child(div().truncate().child(label));
        }

        if let Some(handler) = on_click {
            item = item.on_click(move |event, window, cx| handler(event, window, cx));
        }

        item.into_any_element()
    }
}
