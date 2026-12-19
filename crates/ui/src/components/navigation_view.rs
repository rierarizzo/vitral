//! A Fluent-style navigation pane with a slim accent indicator on the selection.
//!
//! Expanded, it shows a pane title, scrolling labeled items, optional section headers and
//! a footer. Collapsed, it becomes a 48 px rail of icons with a built-in hamburger to open
//! it again (WinUI's compact display mode). [`PaneDisplayMode`] picks the layout: always
//! expanded (`Left`), the compact rail (`LeftCompact`), a pane that only exists while open
//! (`LeftMinimal`) or a horizontal bar above the content (`Top`).

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, FontWeight, IntoElement, KeyDownEvent,
    ParentElement, Pixels, RenderOnce, ScrollEvent, ScrollHandle, SharedString, Window, div,
    prelude::*, px, rgba,
};

use crate::components::IconButton;
use crate::components::selection_indicator::{
    INDICATOR_LENGTH, INDICATOR_RADIUS, INDICATOR_THICKNESS, IndicatorState as NavIndicatorState,
    SelectionIndicatorAnimation,
};
use crate::components::selector_bar::measured_width;
use crate::metrics;
use crate::motion;
use crate::primitives::ButtonBase;
use crate::primitives::scrollbar::{Scrollbar, ScrollbarAxis, scrollbar_element};
use crate::radius;
use crate::roving;
use crate::scroll::SmoothScroll;
use crate::spacing;
use crate::theme::{self, Theme, TypeScale};

#[derive(Default)]
struct NavigationScroll {
    handle: ScrollHandle,
    smooth: SmoothScroll,
    bar: Scrollbar,
}

#[derive(Default)]
struct NavigationFocusState {
    handles: Vec<FocusHandle>,
    active: Option<usize>,
}

/// How far a pane is between its 48 px rail (0) and its expanded width (1).
struct PaneState {
    transition: motion::Transition,
}

/// The pane width at `fraction` between the rail and its expanded width.
fn pane_width(expanded: Pixels, compact: Pixels, fraction: f32) -> Pixels {
    px(compact.as_f32() + (expanded.as_f32() - compact.as_f32()) * fraction.clamp(0., 1.))
}

/// Where the pane's hamburger toggle is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaneTogglePlacement {
    /// Inside the pane header, the WinUI default.
    #[default]
    Pane,
    /// Hidden here so the app can place its own toggle in the title bar.
    TitleBar,
}

/// How the pane lays out its navigation, matching WinUI's `PaneDisplayMode`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaneDisplayMode {
    /// Always expanded; the pane toggle is hidden (WinUI `Left`).
    Left,
    /// Opens to the full pane and collapses to an icon rail (WinUI `LeftCompact`).
    #[default]
    LeftCompact,
    /// Hidden while closed; the menu button lives in the app's header (WinUI `LeftMinimal`).
    LeftMinimal,
    /// Horizontal bar of items above the content (WinUI `Top`).
    Top,
}

/// Whether the pane toggle is drawn for a display mode and placement.
fn toggle_visible(mode: PaneDisplayMode, placement: PaneTogglePlacement) -> bool {
    mode == PaneDisplayMode::LeftCompact && placement == PaneTogglePlacement::Pane
}

/// The width the pane rests at while closed; minimal takes no space at all.
fn closed_pane_width(mode: PaneDisplayMode, compact_width: Pixels) -> Pixels {
    if mode == PaneDisplayMode::LeftMinimal {
        px(0.)
    } else {
        compact_width
    }
}

/// Whether the item list is drawn at `fraction`; minimal hides it until the pane opens.
fn items_visible(mode: PaneDisplayMode, fraction: f32) -> bool {
    mode != PaneDisplayMode::LeftMinimal || fraction > 0.001
}

/// Footer items follow the visible pane as compact icons, like WinUI `FooterMenuItems`.
fn footer_items_visible(mode: PaneDisplayMode, fraction: f32) -> bool {
    items_visible(mode, fraction)
}

/// Lays out `widths` left to right: each `(left, width)` and the total axis length.
fn top_item_positions(widths: &[f32]) -> (Vec<(f32, f32)>, f32) {
    let mut x = 0.;
    let mut rects = Vec::with_capacity(widths.len());
    for &width in widths {
        rects.push((x, width));
        x += width;
    }
    (rects, x.max(1.))
}

/// What a pane back button runs when pressed.
pub type NavigationBackHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

fn navigation_badge(label: SharedString, theme: &Theme) -> gpui::Div {
    div()
        .flex_none()
        .h(px(18.))
        .min_w(px(18.))
        .px(spacing::XS)
        .flex()
        .items_center()
        .justify_center()
        .rounded(radius::PILL)
        .bg(theme.accent)
        .text_color(theme.on_accent)
        .text_caption()
        .font_weight(FontWeight::SEMIBOLD)
        .child(label)
}

/// What the pane toggle asks for: the new open state.
pub type NavigationToggleHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// What a navigation item runs when clicked.
pub type NavigationClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// A navigation pane: a pane title, items and a footer, expanded or collapsed.
/// The app owns `open` and `selected` and updates them from callbacks.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _nav = NavigationView::new("nav")
///     .pane_title("Notes")
///     .open(true)
///     .item(
///         NavigationViewItem::new("home", "Home")
///             .icon(FontIcon::new("\u{E80F}"))
///             .selected(true)
///             .on_click(|_, _, _| {}),
///     )
///     .footer_item(NavigationViewItem::new("settings", "Settings"));
/// ```
#[derive(IntoElement)]
pub struct NavigationView {
    id: ElementId,
    pane_title: Option<SharedString>,
    open: bool,
    toggle_placement: PaneTogglePlacement,
    display_mode: PaneDisplayMode,
    pane_header: Option<AnyElement>,
    pane_custom_content: Option<AnyElement>,
    items: Vec<NavigationViewItem>,
    footer: Option<AnyElement>,
    footer_items: Vec<NavigationViewItem>,
    footer_when_collapsed: bool,
    width: Pixels,
    compact_width: Pixels,
    indicator_animation: SelectionIndicatorAnimation,
    on_toggle: Option<NavigationToggleHandler>,
    back_enabled: Option<bool>,
    on_back: Option<NavigationBackHandler>,
}

impl NavigationView {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            pane_title: None,
            open: true,
            toggle_placement: PaneTogglePlacement::Pane,
            display_mode: PaneDisplayMode::default(),
            pane_header: None,
            pane_custom_content: None,
            items: Vec::new(),
            footer: None,
            footer_items: Vec::new(),
            footer_when_collapsed: false,
            width: px(248.),
            compact_width: px(48.),
            indicator_animation: SelectionIndicatorAnimation::default(),
            on_toggle: None,
            back_enabled: None,
            on_back: None,
        }
    }

    /// Selects the pane layout, like WinUI's `PaneDisplayMode`.
    pub fn display_mode(mut self, mode: PaneDisplayMode) -> Self {
        self.display_mode = mode;
        self
    }

    /// Whether the pane is expanded. The app owns this and updates it from `on_toggle`.
    /// Ignored by [`PaneDisplayMode::Left`], which is always expanded.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Free-form element beside the pane title, like WinUI's `PaneHeader`.
    pub fn pane_header(mut self, header: impl IntoElement) -> Self {
        self.pane_header = Some(header.into_any_element());
        self
    }

    /// Free-form content under the pane header and above the items, like WinUI's
    /// `PaneCustomContent` (a search box or a filter). Left display modes only.
    pub fn pane_custom_content(mut self, content: impl IntoElement) -> Self {
        self.pane_custom_content = Some(content.into_any_element());
        self
    }

    /// Shows the back button enabled or disabled; hidden until called.
    pub fn back_enabled(mut self, enabled: bool) -> Self {
        self.back_enabled = Some(enabled);
        self
    }

    /// Runs when the back button is pressed while enabled.
    pub fn on_back(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_back = Some(Rc::new(handler));
        self
    }

    /// The title beside the hamburger when expanded.
    pub fn pane_title(mut self, title: impl Into<SharedString>) -> Self {
        self.pane_title = Some(title.into());
        self
    }

    /// Chooses whether the hamburger lives in the pane header or is left to the title bar.
    pub fn toggle_placement(mut self, placement: PaneTogglePlacement) -> Self {
        self.toggle_placement = placement;
        self
    }

    /// The width of the collapsed rail; 48 px by default, 56 px in WinUI Gallery style.
    pub fn compact_width(mut self, width: Pixels) -> Self {
        self.compact_width = width;
        self
    }

    /// Keeps a free-form `footer()` visible while the pane is collapsed.
    /// `footer_item()` entries already stay visible as compact icons.
    pub fn show_footer_when_collapsed(mut self, show: bool) -> Self {
        self.footer_when_collapsed = show;
        self
    }

    /// A footer `NavigationViewItem`, like WinUI's `FooterMenuItems`. Can be called
    /// more than once; the items follow the pane's collapsed/expanded layout and stay
    /// visible as compact icons in the collapsed rail.
    pub fn footer_item(mut self, item: NavigationViewItem) -> Self {
        self.footer_items.push(item);
        self
    }

    /// Chooses the sliding accent bar or the in-place crossfade for item selection.
    pub fn indicator_animation(mut self, animation: SelectionIndicatorAnimation) -> Self {
        self.indicator_animation = animation;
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
            toggle_placement,
            display_mode,
            pane_header,
            pane_custom_content,
            items,
            footer,
            footer_items,
            footer_when_collapsed,
            width,
            compact_width,
            indicator_animation,
            on_toggle,
            back_enabled,
            on_back,
        } = self;
        let m = motion::Motion::from_app(cx);
        let now = Instant::now();
        let selected_main = items
            .iter()
            .position(|item| item.is_selected() && item.is_selectable());
        let selected_footer = footer_items
            .iter()
            .position(|item| item.is_selected() && item.is_selectable());
        // Keep selection transitions in one state: large panes animate many rows per frame.
        let selection_state = window.use_keyed_state((id.clone(), "nav-selection"), cx, |_, _| {
            NavigationSelectionState {
                items: Vec::new(),
                footers: Vec::new(),
            }
        });
        let (selection_values, footer_selection_values, selection_animating) = selection_state
            .update(cx, |state, _| {
                let (values, items_animating) =
                    selection_values(&items, &mut state.items, selected_main, now, &m);
                let (footer_values, footers_animating) =
                    selection_values(&footer_items, &mut state.footers, selected_footer, now, &m);
                (values, footer_values, items_animating || footers_animating)
            });
        motion::request_frame(window, selection_animating);

        let back = back_enabled.map(|enabled| {
            let mut button = IconButton::new(
                ElementId::Name(format!("{id}-back").into()),
                "\u{E72B}",
                "Back",
            )
            .disabled(!enabled);
            if enabled && let Some(handler) = on_back.clone() {
                button = button.on_click(move |_, window, cx| handler(window, cx));
            }
            button
        });

        if display_mode == PaneDisplayMode::Top {
            let slide = indicator_animation == SelectionIndicatorAnimation::Slide;
            // Slots in drawing order: main items (headers hidden) then footer items.
            let mut entries: Vec<(NavigationViewItem, f32)> = items
                .into_iter()
                .zip(selection_values)
                .filter(|(item, _)| !item.is_header())
                .collect();
            entries.extend(
                footer_items
                    .into_iter()
                    .zip(footer_selection_values)
                    .filter(|(item, _)| !item.is_header()),
            );
            let widths: Vec<f32> = entries
                .iter()
                .map(|(item, _)| {
                    if item.is_separator() {
                        9.
                    } else {
                        top_item_width(window, item)
                    }
                })
                .collect();
            let (rects, axis_len) = top_item_positions(&widths);
            let selected_slot = entries
                .iter()
                .position(|(item, _)| item.is_selected() && item.is_selectable());
            let target = if slide {
                selected_slot.and_then(|ix| rects.get(ix).map(|&(left, width)| (ix, left, width)))
            } else {
                None
            };
            let indicator_state =
                window.use_keyed_state((id.clone(), "nav-top-indicator"), cx, |_, _| {
                    NavIndicatorState::new(target)
                });
            let (indicator_rect, indicator_animating) = indicator_state.update(cx, |state, _| {
                state.advance(target, axis_len, now, m.reduced, m.base)
            });
            motion::request_frame(window, indicator_animating);
            let top_enabled: Vec<bool> = entries
                .iter()
                .map(|(item, _)| item.on_click.is_some() && !item.disabled && item.is_selectable())
                .collect();
            let top_actions: Vec<Option<NavigationClickHandler>> = entries
                .iter()
                .map(|(item, _)| item.on_click.clone())
                .collect();
            let top_selected = entries
                .iter()
                .position(|(item, _)| item.is_selected() && item.is_selectable());
            let top_focus_state =
                window.use_keyed_state((id.clone(), "nav-top-focus"), cx, |_, _| {
                    NavigationFocusState::default()
                });
            let (top_handles, top_current) = top_focus_state.update(cx, |state, cx| {
                while state.handles.len() < entries.len() {
                    state.handles.push(cx.focus_handle());
                }
                state.handles.truncate(entries.len());
                state.active = roving::current(top_selected, state.active, &top_enabled);
                (state.handles.clone(), state.active)
            });
            let entries = entries
                .into_iter()
                .enumerate()
                .map(|(ix, (item, selection))| {
                    let item = roving_item(item, top_handles.get(ix), top_current == Some(ix));
                    (item, selection)
                })
                .collect::<Vec<_>>();
            let top_view_id = window.current_view();
            let top_key_state = top_focus_state.clone();
            let top_key_enabled = top_enabled;
            let mut row = div()
                .id(ElementId::Name(format!("{id}-top-items").into()))
                .flex_1()
                .min_w_0()
                .h_full()
                .relative()
                .flex()
                .items_center()
                .overflow_x_scroll()
                .on_key_down(
                    move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                        let focused = window.focused(cx);
                        let next = {
                            let state = top_key_state.read(cx);
                            if !focused
                                .as_ref()
                                .is_some_and(|focused| state.handles.iter().any(|h| h == focused))
                            {
                                return;
                            }
                            roving::target(
                                event.keystroke.key.as_str(),
                                state.active,
                                &top_key_enabled,
                            )
                        };
                        let Some(next) = next else {
                            return;
                        };
                        cx.stop_propagation();
                        let handle = top_key_state.update(cx, |state, _| {
                            state.active = Some(next);
                            state.handles.get(next).cloned()
                        });
                        if let Some(handle) = handle {
                            window.focus(&handle, cx);
                        }
                        if let Some(action) = top_actions.get(next).and_then(Clone::clone) {
                            action(&ClickEvent::default(), window, cx);
                        }
                        cx.notify(top_view_id);
                    },
                );
            for ((item, selection), width) in entries.into_iter().zip(widths) {
                row = row.child(item.into_top(cx, selection, width, !slide));
            }
            if let Some((left, width)) = indicator_rect {
                row = row.child(
                    div()
                        .absolute()
                        .left(px(left))
                        .bottom(px(0.))
                        .w(px(width))
                        .h(px(INDICATOR_THICKNESS))
                        .rounded(radius::PILL)
                        .bg(theme.accent),
                );
            }
            return div()
                .id(id)
                .w_full()
                .flex_none()
                .flex()
                .items_center()
                .gap(spacing::XS)
                .h(px(48.))
                .px(spacing::S)
                .bg(theme.surface)
                .border_b_1()
                .border_color(theme.line)
                .children(back)
                .children(pane_header)
                .child(row)
                .children(pane_custom_content)
                .children(footer)
                .into_any_element();
        }

        let show_toggle = toggle_visible(display_mode, toggle_placement);
        let target = match display_mode {
            PaneDisplayMode::Left => 1.,
            _ => {
                if open {
                    1.
                } else {
                    0.
                }
            }
        };
        let pane_state = window.use_keyed_state((id.clone(), "nav-pane"), cx, |_, _| PaneState {
            transition: motion::Transition::new(target),
        });
        let (fraction, animating) = pane_state.update(cx, |state, _| {
            state
                .transition
                .update(target, m.base, motion::ease_pane, now, m.reduced)
        });
        motion::request_frame(window, animating);

        let f = fraction.clamp(0., 1.);
        let pane_w = pane_width(
            width,
            closed_pane_width(display_mode, compact_width),
            fraction,
        );
        let show_back = back.is_some() && f > 0.001;
        let has_header_content = pane_title.is_some() || pane_header.is_some();
        let show_header = show_toggle || show_back || (has_header_content && f > 0.001);
        let toggle_pl = ((compact_width.as_f32() - 32.) / 2.).max(0.);
        let slide_indicator = indicator_animation == SelectionIndicatorAnimation::Slide;
        let list_padding = spacing::XS.as_f32() * (1. + f);

        let items_id = ElementId::Name(format!("{id}-items").into());
        let view_id = window.current_view();
        let nav_enabled: Vec<bool> = items
            .iter()
            .chain(footer_items.iter())
            .map(|item| item.is_selectable() && item.on_click.is_some() && !item.disabled)
            .collect();
        let nav_actions: Vec<Option<NavigationClickHandler>> = items
            .iter()
            .chain(footer_items.iter())
            .map(|item| item.on_click.clone())
            .collect();
        let main_count = items.len();
        let nav_selected = selected_main.or_else(|| selected_footer.map(|ix| main_count + ix));
        let nav_focus_state = window.use_keyed_state((id.clone(), "nav-focus"), cx, |_, _| {
            NavigationFocusState::default()
        });
        let (nav_handles, nav_current) = nav_focus_state.update(cx, |state, cx| {
            while state.handles.len() < main_count + footer_items.len() {
                state.handles.push(cx.focus_handle());
            }
            state.handles.truncate(main_count + footer_items.len());
            state.active = roving::current(nav_selected, state.active, &nav_enabled);
            (state.handles.clone(), state.active)
        });
        let items = items
            .into_iter()
            .enumerate()
            .map(|(ix, item)| roving_item(item, nav_handles.get(ix), nav_current == Some(ix)))
            .collect::<Vec<_>>();
        let footer_items = footer_items
            .into_iter()
            .enumerate()
            .map(|(ix, item)| {
                let combined = main_count + ix;
                roving_item(
                    item,
                    nav_handles.get(combined),
                    nav_current == Some(combined),
                )
            })
            .collect::<Vec<_>>();
        let scroll_state = window.use_keyed_state((id.clone(), "navigation-scroll"), cx, |_, _| {
            NavigationScroll::default()
        });
        scroll_state.update(cx, |state, cx| {
            let NavigationScroll { handle, smooth, .. } = state;
            smooth.advance(handle, window, cx);
        });
        let scroll_handle = scroll_state.read(cx).handle.clone();
        let pane_expanded = target > 0.5;
        let nav_bar = scroll_state.read(cx).bar.clone();
        let nav_bar_paint = if pane_expanded {
            nav_bar.prepare(&scroll_handle, ScrollbarAxis::Vertical, window, cx)
        } else {
            nav_bar.reset();
            Default::default()
        };
        let nav_bar_handle = scroll_handle.clone();
        let scroll_wheel_state = scroll_state.clone();

        let mut cursor = spacing::S.as_f32();
        let mut item_tops: Vec<Option<(f32, f32)>> = Vec::with_capacity(items.len());
        for item in &items {
            let height = if item.is_header() {
                9. + 25. * f
            } else if item.is_separator() {
                9.
            } else {
                40.
            };
            item_tops.push(item.is_selectable().then_some((cursor, height)));
            cursor += height + spacing::XXS.as_f32();
        }
        let indicator_axis_len = (cursor + 8.).max(1.);
        let indicator_target = if slide_indicator {
            selected_main.and_then(|ix| {
                item_tops.get(ix).copied().flatten().map(|(top, height)| {
                    (ix, top + (height - INDICATOR_LENGTH) / 2., INDICATOR_LENGTH)
                })
            })
        } else {
            None
        };
        let indicator_state = window.use_keyed_state((id.clone(), "nav-indicator"), cx, |_, _| {
            NavIndicatorState::new(indicator_target)
        });
        let (indicator_rect, indicator_animating) = indicator_state.update(cx, |state, _| {
            state.advance(indicator_target, indicator_axis_len, now, m.reduced, m.base)
        });
        motion::request_frame(window, indicator_animating);
        let item_animation = if selected_main.is_some() {
            indicator_animation
        } else {
            SelectionIndicatorAnimation::Fade
        };
        let slide_indicators: Vec<Option<(f32, f32)>> = item_tops
            .iter()
            .enumerate()
            .map(|(ix, top)| {
                if Some(ix) == selected_main {
                    indicator_rect
                        .and_then(|(start, length)| top.map(|(top, _)| (start - top, length)))
                } else {
                    None
                }
            })
            .collect();

        let header = show_header.then(|| {
            let mut header = div()
                .h(px(if show_toggle || show_back {
                    48.
                } else {
                    48. * f
                }))
                .flex_none()
                .flex()
                .items_center()
                .pl(px(toggle_pl))
                .pr(spacing::S)
                .gap(spacing::S);
            if show_back && let Some(back) = back {
                header = header.child(back);
            }
            if show_toggle {
                header = header.child(toggle_button(&id, open, on_toggle.clone()));
            }
            header = header.children(pane_title.map(|title| {
                div()
                    .text_body()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text)
                    .opacity(f)
                    .child(title)
            }));
            header = header.children(
                pane_header.map(|pane_header| div().flex_none().opacity(f).child(pane_header)),
            );
            header
        });

        let show_items = items_visible(display_mode, f);
        let body: AnyElement = if show_items {
            let scroll_body = div()
                .id(items_id)
                .track_scroll(&scroll_handle)
                .on_scroll(move |event: &ScrollEvent, window, cx| {
                    let state = scroll_wheel_state.clone();
                    let moved = state.update(cx, |state, cx| {
                        let NavigationScroll { handle, smooth, .. } = state;
                        smooth.on_wheel(handle, event, window, cx)
                    });
                    if moved {
                        cx.notify(view_id);
                    }
                })
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .gap(spacing::XXS)
                .px(px(list_padding))
                .py(spacing::S)
                .children(
                    items
                        .into_iter()
                        .zip(selection_values)
                        .zip(slide_indicators)
                        .map(move |((item, selection), slide_indicator)| {
                            item.progress(
                                f,
                                compact_width,
                                item_animation,
                                slide_indicator,
                                selection,
                            )
                        }),
                );
            // WinUI keeps the pane scrollbar out of the compact rail.
            let overlay = pane_expanded.then(|| {
                scrollbar_element(
                    (id.clone(), "nav-scrollbar"),
                    ScrollbarAxis::Vertical,
                    nav_bar,
                    nav_bar_handle,
                    nav_bar_paint,
                    theme,
                )
            });
            div()
                .relative()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .child(scroll_body)
                .children(overlay)
                .into_any_element()
        } else {
            div().flex_1().min_h_0().into_any_element()
        };

        let show_border = display_mode != PaneDisplayMode::LeftMinimal || f > 0.001;
        let mut pane = div()
            .id(id)
            .w(pane_w)
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .bg(theme.surface)
            .when(show_border, |pane| {
                pane.border_r_1().border_color(theme.line)
            })
            .overflow_hidden()
            .children(header)
            .child(body);

        if let Some(content) = pane_custom_content.filter(|_| show_items && f > 0.001) {
            pane = pane.child(
                div()
                    .px(px(spacing::XS.as_f32() + spacing::S.as_f32() * f))
                    .pb(spacing::S)
                    .opacity(f)
                    .child(content),
            );
        }

        let mut footer_rows: Vec<AnyElement> = Vec::new();
        if footer_items_visible(display_mode, f) {
            for (item, selection) in footer_items.into_iter().zip(footer_selection_values) {
                footer_rows.push(
                    div()
                        .px(px(list_padding))
                        .child(item.progress(
                            f,
                            compact_width,
                            SelectionIndicatorAnimation::Fade,
                            None,
                            selection,
                        ))
                        .into_any_element(),
                );
            }
        }
        if !footer_rows.is_empty() {
            pane = pane.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::XXS)
                    .pb(spacing::S)
                    .children(footer_rows),
            );
        }

        if let Some(footer) = footer.filter(|_| show_items && (footer_when_collapsed || f > 0.001))
        {
            pane = pane.child(
                div()
                    .px(px(spacing::XS.as_f32() + spacing::S.as_f32() * f))
                    .pb(spacing::S)
                    .opacity(if footer_when_collapsed { 1. } else { f })
                    .child(footer),
            );
        }

        let nav_key_state = nav_focus_state.clone();
        pane = pane.on_key_down(
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                let focused = window.focused(cx);
                let next = {
                    let state = nav_key_state.read(cx);
                    if !focused
                        .as_ref()
                        .is_some_and(|focused| state.handles.iter().any(|h| h == focused))
                    {
                        return;
                    }
                    roving::target(event.keystroke.key.as_str(), state.active, &nav_enabled)
                };
                let Some(next) = next else {
                    return;
                };
                cx.stop_propagation();
                let handle = nav_key_state.update(cx, |state, _| {
                    state.active = Some(next);
                    state.handles.get(next).cloned()
                });
                if let Some(handle) = handle {
                    window.focus(&handle, cx);
                }
                if let Some(action) = nav_actions.get(next).and_then(Clone::clone) {
                    action(&ClickEvent::default(), window, cx);
                }
                cx.notify(view_id);
            },
        );
        pane.into_any_element()
    }
}

fn roving_item(
    item: NavigationViewItem,
    handle: Option<&FocusHandle>,
    tab_stop: bool,
) -> NavigationViewItem {
    if item.is_selectable()
        && item.on_click.is_some()
        && !item.disabled
        && let Some(handle) = handle.cloned()
    {
        item.roving(handle, tab_stop)
    } else {
        item
    }
}

fn toggle_button(
    id: &ElementId,
    open: bool,
    handler: Option<NavigationToggleHandler>,
) -> IconButton {
    let mut button = IconButton::new(
        ElementId::Name(format!("{id}-toggle").into()),
        "\u{E700}",
        "Toggle navigation",
    );
    if let Some(handler) = handler {
        button = button.on_click(move |_, window, cx| handler(!open, window, cx));
    }
    button
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moved_rows_keep_the_indicator_on_the_selected_item() {
        let at = Instant::now();
        let mut state = NavIndicatorState::new(Some((0, 100., INDICATOR_LENGTH)));
        assert_eq!(
            state.advance(
                Some((0, 100., INDICATOR_LENGTH)),
                300.,
                at,
                false,
                motion::BASE
            ),
            (Some((100., INDICATOR_LENGTH)), false)
        );
        assert_eq!(
            state.advance(
                Some((0, 60., INDICATOR_LENGTH)),
                300.,
                at,
                false,
                motion::BASE
            ),
            (Some((60., INDICATOR_LENGTH)), false)
        );
    }

    #[test]
    fn the_pane_moves_between_the_rail_and_its_width() {
        assert_eq!(pane_width(px(248.), px(48.), 0.), px(48.));
        assert_eq!(pane_width(px(248.), px(48.), 1.), px(248.));
        assert_eq!(pane_width(px(248.), px(48.), 0.5), px(148.));
        assert_eq!(pane_width(px(220.), px(56.), 0.), px(56.));
        assert_eq!(pane_width(px(220.), px(56.), 0.5), px(138.));
    }

    #[test]
    fn item_selection_eases_in() {
        let at = Instant::now();
        let mut transition = motion::Transition::new(0.);
        assert_eq!(
            transition.update(1., motion::FAST, motion::ease_in_out, at, false),
            (0., true)
        );
        let halfway = transition.value_at(at + motion::FAST / 2, motion::FAST, motion::ease_in_out);
        assert!(halfway > 0.1 && halfway < 1.);
        let done = transition.update(
            1.,
            motion::FAST,
            motion::ease_in_out,
            at + motion::FAST,
            false,
        );
        assert_eq!(done, (1., false));
    }

    #[test]
    fn the_pane_eases_over_its_duration() {
        let at = Instant::now();
        let mut transition = motion::Transition::new(0.);
        let (fraction, animating) =
            transition.update(1., motion::BASE, motion::ease_pane, at, false);
        assert_eq!(fraction, 0.);
        assert!(animating);
        let end = transition.value_at(at + motion::BASE, motion::BASE, motion::ease_pane);
        assert!((end - 1.).abs() < 1e-6);
        let done = transition.update(
            1.,
            motion::BASE,
            motion::ease_pane,
            at + motion::BASE,
            false,
        );
        assert_eq!(done, (1., false));
    }

    #[test]
    fn the_pane_toggle_follows_the_display_mode() {
        assert!(toggle_visible(
            PaneDisplayMode::LeftCompact,
            PaneTogglePlacement::Pane
        ));
        assert!(!toggle_visible(
            PaneDisplayMode::LeftMinimal,
            PaneTogglePlacement::Pane
        ));
        assert!(!toggle_visible(
            PaneDisplayMode::Left,
            PaneTogglePlacement::Pane
        ));
        assert!(!toggle_visible(
            PaneDisplayMode::Top,
            PaneTogglePlacement::Pane
        ));
        assert!(!toggle_visible(
            PaneDisplayMode::LeftCompact,
            PaneTogglePlacement::TitleBar
        ));
    }

    #[test]
    fn minimal_hides_the_rail_until_the_pane_opens() {
        assert!(items_visible(PaneDisplayMode::LeftCompact, 0.));
        assert!(!items_visible(PaneDisplayMode::LeftMinimal, 0.));
        assert!(items_visible(PaneDisplayMode::LeftMinimal, 0.5));
        assert!(items_visible(PaneDisplayMode::Left, 1.));
        assert_eq!(
            closed_pane_width(PaneDisplayMode::LeftMinimal, px(48.)),
            px(0.)
        );
        assert_eq!(
            closed_pane_width(PaneDisplayMode::LeftCompact, px(48.)),
            px(48.)
        );
    }

    #[test]
    fn footer_items_stay_in_the_collapsed_rail() {
        assert!(footer_items_visible(PaneDisplayMode::LeftCompact, 0.));
        assert!(footer_items_visible(PaneDisplayMode::Top, 0.));
        assert!(!footer_items_visible(PaneDisplayMode::LeftMinimal, 0.));
        assert!(footer_items_visible(PaneDisplayMode::LeftMinimal, 0.5));
    }

    #[test]
    fn top_items_line_up_left_to_right() {
        let (rects, axis) = top_item_positions(&[40., 60., 9.]);
        assert_eq!(rects, vec![(0., 40.), (40., 60.), (100., 9.)]);
        assert_eq!(axis, 109.);
        assert_eq!(top_item_positions(&[]), (vec![], 1.));
    }

    #[test]
    fn trailing_action_is_optional() {
        let item = NavigationViewItem::new("playlist", "Playlist");
        assert!(item.trailing_action.is_none());
        let item = item.trailing_action(IconButton::new("add", "+", "Add"));
        assert!(item.trailing_action.is_some());
    }

    #[test]
    fn trailing_action_is_hidden_in_the_collapsed_rail() {
        assert!(!trailing_action_visible(0.));
        assert!(!trailing_action_visible(0.5));
        assert!(trailing_action_visible(1.));
        assert_eq!(
            trailing_action_extent(),
            metrics::CONTROL_HEIGHT + spacing::XS
        );
    }

    #[test]
    fn selection_values_follow_the_selected_row() {
        let at = Instant::now();
        let m = motion::Motion {
            fast: motion::FAST,
            menu: motion::MENU,
            menu_fade: motion::MENU_FADE,
            base: motion::BASE,
            reduced: true,
        };
        let mut state = Vec::new();
        let items = [
            NavigationViewItem::new("a", "A"),
            NavigationViewItem::header("h", "H"),
            NavigationViewItem::new("b", "B").selected(true),
        ];
        let (values, animating) = selection_values(&items, &mut state, Some(2), at, &m);
        assert_eq!(values, vec![0., 0., 1.]);
        assert!(!animating);
        let (values, _) = selection_values(&items, &mut state, Some(0), at, &m);
        assert_eq!(values, vec![1., 0., 0.]);
    }
}

struct NavigationSelectionState {
    items: Vec<motion::Transition>,
    footers: Vec<motion::Transition>,
}

/// Presence of each row at the current frame, eases in place as selection moves.
fn selection_values(
    source: &[NavigationViewItem],
    state: &mut Vec<motion::Transition>,
    selected: Option<usize>,
    now: Instant,
    m: &motion::Motion,
) -> (Vec<f32>, bool) {
    for (ix, item) in source.iter().enumerate().skip(state.len()) {
        let initial = if Some(ix) == selected && item.is_selectable() {
            1.
        } else {
            0.
        };
        state.push(motion::Transition::new(initial));
    }
    state.truncate(source.len());
    let mut animating = false;
    let values = source
        .iter()
        .enumerate()
        .map(|(ix, item)| {
            if !item.is_selectable() {
                return 0.;
            }
            let target = if Some(ix) == selected { 1. } else { 0. };
            let (value, row_animating) =
                state[ix].update(target, m.fast, motion::ease_in_out, now, m.reduced);
            animating |= row_animating;
            value.clamp(0., 1.)
        })
        .collect();
    (values, animating)
}

/// One row in a [`NavigationView`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ItemKind {
    Item,
    Header,
    Separator,
}

#[derive(IntoElement)]
pub struct NavigationViewItem {
    id: ElementId,
    label: SharedString,
    icon: Option<AnyElement>,
    badge: Option<SharedString>,
    selected: bool,
    disabled: bool,
    kind: ItemKind,
    on_click: Option<NavigationClickHandler>,
    trailing_action: Option<IconButton>,
    progress: f32,
    compact_width: Pixels,
    indicator_animation: SelectionIndicatorAnimation,
    slide_indicator: Option<(f32, f32)>,
    selection: f32,
    focus_handle: Option<FocusHandle>,
    tab_stop: bool,
}

impl NavigationViewItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            badge: None,
            selected: false,
            disabled: false,
            kind: ItemKind::Item,
            on_click: None,
            trailing_action: None,
            progress: 1.,
            compact_width: px(48.),
            indicator_animation: SelectionIndicatorAnimation::Fade,
            slide_indicator: None,
            selection: 0.,
            focus_handle: None,
            tab_stop: true,
        }
    }

    /// A caption that groups the items below it. Compact panes draw a hairline instead.
    pub fn header(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            kind: ItemKind::Header,
            ..Self::new(id, label)
        }
    }

    /// A hairline that groups navigation items, like WinUI's `NavigationViewItemSeparator`.
    pub fn separator(id: impl Into<ElementId>) -> Self {
        Self {
            kind: ItemKind::Separator,
            ..Self::new(id, "")
        }
    }

    /// The icon shown before the label, and alone while the pane is collapsed.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// An accent count pill shown at the end of the item, or beside the icon when compact.
    pub fn badge(mut self, label: impl Into<SharedString>) -> Self {
        self.badge = Some(label.into());
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self.selection = if selected { 1. } else { 0. };
        self
    }

    /// Disables the row: muted text, no hover, no focus and no click.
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

    /// Adds an independent icon action at the trailing edge of the expanded item.
    /// The action is hidden in the collapsed rail and tab order; a disabled item
    /// disables its action too.
    pub fn trailing_action(mut self, action: IconButton) -> Self {
        self.trailing_action = Some(action);
        self
    }

    fn roving(mut self, focus_handle: FocusHandle, tab_stop: bool) -> Self {
        self.focus_handle = Some(focus_handle);
        self.tab_stop = tab_stop;
        self
    }

    fn progress(
        mut self,
        progress: f32,
        compact_width: Pixels,
        indicator_animation: SelectionIndicatorAnimation,
        slide_indicator: Option<(f32, f32)>,
        selection: f32,
    ) -> Self {
        self.progress = progress.clamp(0., 1.);
        self.compact_width = compact_width;
        self.indicator_animation = indicator_animation;
        self.slide_indicator = slide_indicator;
        self.selection = selection.clamp(0., 1.);
        self
    }

    fn is_header(&self) -> bool {
        self.kind == ItemKind::Header
    }

    fn is_separator(&self) -> bool {
        self.kind == ItemKind::Separator
    }

    fn is_selectable(&self) -> bool {
        self.kind == ItemKind::Item
    }

    fn is_selected(&self) -> bool {
        self.selected
    }

    /// A top-bar tab: the item drawn horizontally with a bottom selection mark.
    fn into_top(
        self,
        cx: &mut App,
        selection: f32,
        width: f32,
        fade_indicator: bool,
    ) -> AnyElement {
        let theme = *Theme::global(cx);
        let selection = selection.clamp(0., 1.);
        if self.is_separator() {
            return div()
                .flex_none()
                .w(px(width))
                .h(px(16.))
                .flex()
                .items_center()
                .justify_center()
                .child(div().w(px(1.)).h_full().bg(theme.line))
                .into_any_element();
        }
        let disabled = self.disabled;
        let label = self.label.clone();
        let hover = theme.wash;
        let on_click = self.on_click;
        let trailing_action = self.trailing_action.map(|action| {
            if disabled {
                action.disabled(true)
            } else {
                action
            }
        });
        let clickable = on_click.is_some() && !disabled;
        let text = if disabled {
            theme.text_disabled
        } else {
            theme::blend(theme.text_muted, theme.text, selection)
        };
        let mut item = ButtonBase::new(self.id)
            .accessibility_label(label.clone())
            .aria_selected(self.selected)
            .disabled(disabled)
            .focusable(clickable)
            .when_some(self.focus_handle.clone(), |item, handle| {
                item.focus_handle(handle)
            })
            .tab_stop(clickable && self.tab_stop)
            .relative()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .justify_center()
            .gap(spacing::S)
            .h_full()
            .px(spacing::M)
            .text_body()
            .text_color(text)
            .font_weight(if selection >= 0.5 {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .when(clickable, |item| {
                item.focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                    .cursor_pointer()
                    .hover(move |item| item.bg(hover).text_color(theme.text))
            });
        if let Some(icon) = self.icon {
            item = item.child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(text)
                    .child(icon),
            );
        }
        item = item.child(div().min_w_0().truncate().child(label));
        if let Some(badge) = self.badge {
            item = item.child(navigation_badge(badge, &theme));
        }
        if let Some(handler) = on_click {
            item = item.on_click(move |event, window, cx| handler(event, window, cx));
        }

        let has_action = trailing_action.is_some();
        let mut row = div()
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .h_full()
            .w(px(width))
            .when(has_action, |row| row.pr(spacing::XS))
            .child(item);
        if let Some(action) = trailing_action {
            row = row.child(action);
        }
        if fade_indicator && selection > 0.001 {
            row = row.child(
                div()
                    .absolute()
                    .left(px(0.))
                    .right(px(0.))
                    .bottom(px(0.))
                    .h(px(INDICATOR_THICKNESS))
                    .rounded(radius::PILL)
                    .bg(theme.accent)
                    .opacity(selection),
            );
        }
        row.into_any_element()
    }
}

impl RenderOnce for NavigationViewItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let f = self.progress.clamp(0., 1.);
        if self.kind == ItemKind::Separator {
            return div()
                .id(self.id)
                .flex_none()
                .h(px(9.))
                .flex()
                .items_center()
                .child(div().w_full().h(px(1.)).bg(theme.line))
                .into_any_element();
        }
        if self.kind == ItemKind::Header {
            let height = 9. + 25. * f;
            return div()
                .id(self.id)
                .relative()
                .flex_none()
                .h(px(height))
                .px(px(spacing::XS.as_f32() * (1. + f)))
                .overflow_hidden()
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .top(px(4.))
                        .h(px(1.))
                        .bg(theme.line)
                        .opacity(1. - f),
                )
                .child(
                    div()
                        .size_full()
                        .flex()
                        .items_end()
                        .pt(spacing::M_NUDGE * f)
                        .child(
                            div()
                                .text_caption()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.text_muted)
                                .opacity(f)
                                .child(self.label),
                        ),
                )
                .into_any_element();
        }
        let selection = self.selection.clamp(0., 1.);
        let label = self.label.clone();
        let hover = theme.wash;
        let on_click = self.on_click;
        let clickable = on_click.is_some() && !self.disabled;
        let action = self
            .trailing_action
            .filter(|_| trailing_action_visible(f))
            .map(|action| {
                if self.disabled {
                    action.disabled(true)
                } else {
                    action
                }
            });
        let text = if self.disabled {
            theme.text_disabled
        } else {
            theme::blend(theme.text_muted, theme.text, selection)
        };
        let icon = div()
            .flex_none()
            .size(px(16.))
            .flex()
            .items_center()
            .justify_center()
            .text_color(text)
            .child(match self.icon {
                Some(icon) => icon,
                None => {
                    let fallback = label.chars().next().unwrap_or('•').to_string();
                    div()
                        .text_body()
                        .font_weight(FontWeight::SEMIBOLD)
                        .opacity(1. - f)
                        .child(fallback)
                        .into_any_element()
                }
            });

        let compact_pl = ((self.compact_width.as_f32() - 8. - 16.) / 2.).max(0.);
        let item_pl = compact_pl + (spacing::M.as_f32() - compact_pl) * f;
        let selected_bg = theme::blend(rgba(0x00000000), theme.wash_strong, selection);
        let mut item = ButtonBase::new(self.id)
            .accessibility_label(label.clone())
            .aria_selected(self.selected)
            .disabled(self.disabled)
            .focusable(clickable)
            .when_some(self.focus_handle.clone(), |item, handle| {
                item.focus_handle(handle)
            })
            .tab_stop(clickable && self.tab_stop)
            .relative()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .justify_start()
            .h_full()
            .pl(px(item_pl))
            .pr(spacing::S)
            .gap(spacing::M_NUDGE)
            .rounded(radius::CONTROL)
            .text_body()
            .text_color(text)
            .font_weight(if selection >= 0.5 {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .when(clickable, |item| {
                item.focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                    .cursor_pointer()
                    .hover(move |item| item.bg(hover).text_color(theme.text))
            });
        item = item.child(icon);
        if f > 0.001 {
            item = item.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .opacity(f)
                    .child(label.clone()),
            );
        }
        if let Some(badge) = self.badge {
            let pill = navigation_badge(badge, &theme);
            item = item.child(if f > 0.5 {
                pill
            } else {
                div().absolute().right(px(-2.)).top(px(-2.)).child(pill)
            });
        }
        if let Some(handler) = on_click {
            item = item.on_click(move |event, window, cx| handler(event, window, cx));
        }

        let mut row = div()
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .w_full()
            .h(px(40.))
            .rounded(radius::CONTROL)
            .bg(selected_bg)
            .when(action.is_some(), |row| row.pr(spacing::XS))
            .child(item);
        if let Some(action) = action {
            row = row.child(action);
        }
        if selection > 0.001 && self.indicator_animation == SelectionIndicatorAnimation::Fade {
            row = row.child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top_0()
                    .bottom_0()
                    .w(px(INDICATOR_THICKNESS))
                    .flex()
                    .items_center()
                    .opacity(selection)
                    .child(
                        div()
                            .w(px(INDICATOR_THICKNESS))
                            .h(px(INDICATOR_LENGTH))
                            .rounded(px(INDICATOR_RADIUS))
                            .bg(theme.accent),
                    ),
            );
        }
        if let Some((top, length)) = self.slide_indicator {
            row = row.child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(top))
                    .w(px(INDICATOR_THICKNESS))
                    .h(px(length))
                    .rounded(px(INDICATOR_RADIUS))
                    .bg(theme.accent),
            );
        }
        row.into_any_element()
    }
}

/// Width of a top-bar item: padding, icon, label and badge.
fn top_item_width(window: &Window, item: &NavigationViewItem) -> f32 {
    const PADDING: f32 = 12.;
    const ICON: f32 = 16. + 8.;
    const BADGE: f32 = 18. + 8.;
    if item.is_separator() {
        return 9.;
    }
    let label = item.label.as_ref();
    let text = measured_width(window, label, FontWeight::MEDIUM, 14.).max(measured_width(
        window,
        label,
        FontWeight::NORMAL,
        14.,
    ));
    let icon = if item.icon.is_some() { ICON } else { 0. };
    let badge = if item.badge.is_some() { BADGE } else { 0. };
    let action = if item.trailing_action.is_some() {
        trailing_action_extent().as_f32()
    } else {
        0.
    };
    (PADDING * 2. + icon + text + badge + action).ceil()
}

fn trailing_action_extent() -> Pixels {
    metrics::CONTROL_HEIGHT + spacing::XS
}

fn trailing_action_visible(progress: f32) -> bool {
    progress > 0.5
}
