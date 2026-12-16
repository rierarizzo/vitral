//! A Fluent-style navigation pane with a slim accent indicator on the selection.
//!
//! Expanded, it shows a pane title, scrolling labeled items, optional section headers and
//! a footer. Collapsed, it becomes a 48 px rail of icons with a built-in hamburger to open
//! it again (WinUI's compact display mode).

use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, IntoElement, ParentElement, Pixels,
    RenderOnce, ScrollEvent, ScrollHandle, SharedString, Window, div, prelude::*, px, rgba,
};

use crate::components::IconButton;
use crate::components::selection_indicator::{SelectionIndicatorAnimation, slide_rect};
use crate::motion;
use crate::primitives::ButtonBase;
use crate::scroll::SmoothScroll;
use crate::spacing;
use crate::theme::{self, Theme};

#[derive(Default)]
struct NavigationScroll {
    handle: ScrollHandle,
    smooth: SmoothScroll,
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

fn navigation_badge(label: SharedString, theme: &Theme) -> gpui::Div {
    div()
        .flex_none()
        .h(px(18.))
        .min_w(px(18.))
        .px(spacing::XS)
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(999.))
        .bg(theme.accent)
        .text_color(theme.on_accent)
        .text_size(px(10.5))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label)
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
    toggle_placement: PaneTogglePlacement,
    items: Vec<NavigationViewItem>,
    footer: Option<AnyElement>,
    footer_item: Option<NavigationViewItem>,
    footer_when_collapsed: bool,
    width: Pixels,
    compact_width: Pixels,
    indicator_animation: SelectionIndicatorAnimation,
    on_toggle: Option<NavigationToggleHandler>,
}

impl NavigationView {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            pane_title: None,
            open: true,
            toggle_placement: PaneTogglePlacement::Pane,
            items: Vec::new(),
            footer: None,
            footer_item: None,
            footer_when_collapsed: false,
            width: px(248.),
            compact_width: px(48.),
            indicator_animation: SelectionIndicatorAnimation::default(),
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

    /// Keeps the footer visible while the pane is collapsed.
    pub fn show_footer_when_collapsed(mut self, show: bool) -> Self {
        self.footer_when_collapsed = show;
        self
    }

    /// A footer `NavigationViewItem` that follows the pane's collapsed/expanded layout.
    pub fn footer_item(mut self, item: NavigationViewItem) -> Self {
        self.footer_item = Some(item);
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
            items,
            footer,
            footer_item,
            footer_when_collapsed,
            width,
            compact_width,
            indicator_animation,
            on_toggle,
        } = self;
        let show_toggle = toggle_placement == PaneTogglePlacement::Pane;

        let items_id = ElementId::Name(format!("{id}-items").into());
        let view_id = window.current_view();
        let scroll_state = window.use_keyed_state((id.clone(), "navigation-scroll"), cx, |_, _| {
            NavigationScroll::default()
        });
        scroll_state.update(cx, |state, cx| {
            let NavigationScroll { handle, smooth } = state;
            smooth.advance(handle, window, cx);
        });
        let scroll_handle = scroll_state.read(cx).handle.clone();
        let scroll_wheel_state = scroll_state.clone();
        let m = motion::Motion::from_app(cx);
        let now = Instant::now();
        let target = if open { 1. } else { 0. };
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
        let pane_w = pane_width(width, compact_width, fraction);
        let show_header = show_toggle || (pane_title.is_some() && f > 0.001);
        let toggle_pl = ((compact_width.as_f32() - 32.) / 2.).max(0.);
        let slide_indicator = indicator_animation == SelectionIndicatorAnimation::Slide;
        let list_padding = 4. + 4. * f;
        let mut cursor = 8.;
        let mut item_tops: Vec<Option<(f32, f32)>> = Vec::with_capacity(items.len());
        for item in &items {
            let height = if item.is_header() { 9. + 25. * f } else { 40. };
            item_tops.push((!item.is_header()).then_some((cursor, height)));
            cursor += height + 2.;
        }
        let indicator_axis_len = (cursor + 8.).max(1.);
        let selected_main = items
            .iter()
            .enumerate()
            .find(|(_, item)| item.is_selected() && !item.is_header())
            .map(|(ix, _)| ix);
        let indicator_target = if slide_indicator {
            selected_main.and_then(|ix| {
                item_tops
                    .get(ix)
                    .copied()
                    .flatten()
                    .map(|(top, height)| (ix, top + (height - 16.) / 2., 16.))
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
        // Keep selection transitions in one state: large panes animate many rows per frame.
        let footer_target = footer_item.as_ref().is_some_and(|item| item.is_selected());
        let selection_state = window.use_keyed_state((id.clone(), "nav-selection"), cx, |_, _| {
            NavigationSelectionState {
                items: Vec::new(),
                footer: motion::Transition::new(0.),
                footer_initialized: false,
            }
        });
        let (selection_values, footer_selection, selection_animating) =
            selection_state.update(cx, |state, _| {
                if state.items.len() < items.len() {
                    for ix in state.items.len()..items.len() {
                        let initial = if Some(ix) == selected_main { 1. } else { 0. };
                        state.items.push(motion::Transition::new(initial));
                    }
                }
                state.items.truncate(items.len());
                if !state.footer_initialized {
                    state.footer = motion::Transition::new(if footer_target { 1. } else { 0. });
                    state.footer_initialized = true;
                }
                let mut any_animating = false;
                let values = items
                    .iter()
                    .enumerate()
                    .map(|(ix, item)| {
                        if item.is_header() {
                            return 0.;
                        }
                        let target = if Some(ix) == selected_main { 1. } else { 0. };
                        let (value, animating) = state.items[ix].update(
                            target,
                            m.fast,
                            motion::ease_in_out,
                            now,
                            m.reduced,
                        );
                        any_animating |= animating;
                        value.clamp(0., 1.)
                    })
                    .collect::<Vec<_>>();
                let (footer_value, footer_animating) = state.footer.update(
                    if footer_target { 1. } else { 0. },
                    m.fast,
                    motion::ease_in_out,
                    now,
                    m.reduced,
                );
                any_animating |= footer_animating;
                (values, footer_value.clamp(0., 1.), any_animating)
            });
        motion::request_frame(window, selection_animating);

        let header = show_header.then(|| {
            let mut header = div()
                .h(px(if show_toggle { 48. } else { 48. * f }))
                .flex_none()
                .flex()
                .items_center()
                .pl(px(toggle_pl))
                .pr(spacing::S)
                .gap(spacing::S);
            if show_toggle {
                header = header.child(toggle_button(open, on_toggle.clone()));
            }
            header = header.children(pane_title.map(|title| {
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text)
                    .opacity(f)
                    .child(title)
            }));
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
                    .track_scroll(&scroll_handle)
                    .on_scroll(move |event: &ScrollEvent, window, cx| {
                        let state = scroll_wheel_state.clone();
                        let moved = state.update(cx, |state, cx| {
                            let NavigationScroll { handle, smooth } = state;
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
                    ),
            )
            .children(
                footer_item
                    .filter(|_| footer_when_collapsed || f > 0.001)
                    .map(|item| {
                        div()
                            .px(px(list_padding))
                            .pb(spacing::S)
                            .child(item.progress(
                                f,
                                compact_width,
                                SelectionIndicatorAnimation::Fade,
                                None,
                                footer_selection,
                            ))
                    }),
            )
            .children(
                footer
                    .filter(|_| footer_when_collapsed || f > 0.001)
                    .map(|footer| {
                        div()
                            .px(px(4. + 8. * f))
                            .pb(spacing::S)
                            .opacity(if footer_when_collapsed { 1. } else { f })
                            .child(footer)
                    }),
            )
    }
}

fn toggle_button(open: bool, handler: Option<NavigationToggleHandler>) -> IconButton {
    let mut button = IconButton::new("navigation-toggle", "\u{E700}", "Toggle navigation");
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
        let mut state = NavIndicatorState::new(Some((0, 100., 16.)));
        assert_eq!(
            state.advance(Some((0, 100., 16.)), 300., at, false, motion::BASE),
            (Some((100., 16.)), false)
        );
        assert_eq!(
            state.advance(Some((0, 60., 16.)), 300., at, false, motion::BASE),
            (Some((60., 16.)), false)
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
}

struct NavigationSelectionState {
    items: Vec<motion::Transition>,
    footer: motion::Transition,
    footer_initialized: bool,
}

/// The single accent bar that slides between main navigation items.
struct NavIndicatorState {
    selected: Option<usize>,
    from_start: f32,
    from_len: f32,
    to_start: f32,
    to_len: f32,
    transition: motion::Transition,
}

impl NavIndicatorState {
    fn new(target: Option<(usize, f32, f32)>) -> Self {
        let (selected, start, len) = target
            .map(|(ix, start, len)| (Some(ix), start, len))
            .unwrap_or((None, 0., 0.));
        Self {
            selected,
            from_start: start,
            from_len: len,
            to_start: start,
            to_len: len,
            transition: motion::Transition::new(1.),
        }
    }

    fn advance(
        &mut self,
        target: Option<(usize, f32, f32)>,
        axis_len: f32,
        now: Instant,
        reduce_motion: bool,
        duration: Duration,
    ) -> (Option<(f32, f32)>, bool) {
        let target_idx = target.map(|(ix, _, _)| ix);
        let selection_changed = self.selected != target_idx;
        if selection_changed {
            match target {
                Some((ix, start, len)) => {
                    if self.selected.is_some() && self.to_len > 0. {
                        let t = if self.transition.animating(now, duration) {
                            self.transition.value_at(now, duration, motion::linear)
                        } else {
                            1.
                        };
                        let (current_start, current_len) = slide_rect(
                            self.from_start,
                            self.from_len,
                            self.to_start,
                            self.to_len,
                            axis_len,
                            t,
                        );
                        self.from_start = current_start;
                        self.from_len = current_len;
                    } else {
                        self.from_start = start;
                        self.from_len = len;
                    }
                    self.selected = Some(ix);
                    self.to_start = start;
                    self.to_len = len;
                    self.transition.restart(0., 1., now);
                }
                None => {
                    self.selected = None;
                }
            }
        } else if let Some((_, start, len)) = target {
            // Same selection: pane/header geometry moved, so shift the whole
            // slide path with the row instead of restarting its transition.
            let delta_start = start - self.to_start;
            let delta_len = len - self.to_len;
            if delta_start.abs() > 0.01 || delta_len.abs() > 0.01 {
                self.from_start += delta_start;
                self.to_start = start;
                self.from_len += delta_len;
                self.to_len = len;
            }
        }
        if self.selected.is_none() {
            return (None, false);
        }
        let moving = (self.from_start - self.to_start).abs() > 0.01
            || (self.from_len - self.to_len).abs() > 0.01;
        if !moving {
            return (Some((self.to_start, self.to_len)), false);
        }
        let (t, animating) = self.transition.progress(now, duration, reduce_motion);
        if !animating {
            self.from_start = self.to_start;
            self.from_len = self.to_len;
            return (Some((self.to_start, self.to_len)), false);
        }
        let rect = slide_rect(
            self.from_start,
            self.from_len,
            self.to_start,
            self.to_len,
            axis_len,
            t,
        );
        (Some(rect), true)
    }
}

/// One row in a [`NavigationView`].
#[derive(IntoElement)]
pub struct NavigationViewItem {
    id: ElementId,
    label: SharedString,
    icon: Option<AnyElement>,
    badge: Option<SharedString>,
    selected: bool,
    on_click: Option<NavigationClickHandler>,
    progress: f32,
    compact_width: Pixels,
    indicator_animation: SelectionIndicatorAnimation,
    slide_indicator: Option<(f32, f32)>,
    selection: f32,
    header: bool,
}

impl NavigationViewItem {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            badge: None,
            selected: false,
            on_click: None,
            progress: 1.,
            compact_width: px(48.),
            indicator_animation: SelectionIndicatorAnimation::Fade,
            slide_indicator: None,
            selection: 0.,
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

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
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
        self.header
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl RenderOnce for NavigationViewItem {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let f = self.progress.clamp(0., 1.);
        if self.header {
            let height = 9. + 25. * f;
            return div()
                .id(self.id)
                .relative()
                .flex_none()
                .h(px(height))
                .px(px(4. + 4. * f))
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
                    div().size_full().flex().items_end().pt(px(10. * f)).child(
                        div()
                            .text_size(px(12.))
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
        let clickable = on_click.is_some();
        let text = theme::blend(theme.text_muted, theme.text, selection);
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
                        .text_size(px(13.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .opacity(1. - f)
                        .child(fallback)
                        .into_any_element()
                }
            });

        let compact_pl = ((self.compact_width.as_f32() - 8. - 16.) / 2.).max(0.);
        let item_pl = compact_pl + (12. - compact_pl) * f;
        let selected_bg = theme::blend(rgba(0x00000000), theme.wash_strong, selection);
        let mut item = ButtonBase::new(self.id)
            .accessibility_label(label.clone())
            .focusable(clickable)
            .tab_stop(clickable)
            .relative()
            .flex_none()
            .flex()
            .items_center()
            .justify_start()
            .w_full()
            .h(px(40.))
            .pl(px(item_pl))
            .pr(spacing::S)
            .gap(spacing::M_NUDGE)
            .rounded(px(8.))
            .bg(selected_bg)
            .text_size(px(14.))
            .text_color(text)
            .font_weight(if selection >= 0.5 {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .when(
                selection > 0.001 && self.indicator_animation == SelectionIndicatorAnimation::Fade,
                |item| {
                    item.child(
                        div()
                            .absolute()
                            .left(px(0.))
                            .top_0()
                            .bottom_0()
                            .w(px(3.))
                            .flex()
                            .items_center()
                            .opacity(selection)
                            .child(div().w(px(3.)).h(px(16.)).rounded(px(2.)).bg(theme.accent)),
                    )
                },
            )
            .when(clickable, |item| {
                item.focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                    .cursor_pointer()
                    .hover(move |item| item.bg(hover).text_color(theme.text))
            });

        if let Some((top, length)) = self.slide_indicator {
            item = item.child(
                div()
                    .absolute()
                    .left(px(0.))
                    .top(px(top))
                    .w(px(3.))
                    .h(px(length))
                    .rounded(px(2.))
                    .bg(theme.accent),
            );
        }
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

        item.into_any_element()
    }
}
