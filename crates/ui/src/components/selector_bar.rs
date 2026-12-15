//! A segmented control: a recessed track with the chosen segment raised.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ElementId, Font, FontWeight, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, TextRun, Window, div, hsla, prelude::*, px,
};

use crate::components::selection_indicator::{
    SelectionIndicatorAnimation, fade_amount, slide_rect,
};
use crate::motion;
use crate::theme::{self, Theme, UiFont};

const TRACK_PADDING: f32 = 2.;
const TRACK_GAP: f32 = 2.;
const SEGMENT_PADDING: f32 = 12.;
const SEGMENT_HEIGHT: f32 = 28.;

/// What a segmented control runs when another segment is picked.
pub type SelectorBarHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// How a [`SelectorBar`] draws its items.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectorBarAppearance {
    /// A recessed track with a raised pill: Vitral's own segmented control.
    #[default]
    Segmented,
    /// WinUI's SelectorBar: plain tabs with an accent underline under the selection.
    Tabs,
}

struct SelectionState {
    selected: usize,
    previous: Option<usize>,
    from_left: f32,
    from_width: f32,
    to_left: f32,
    to_width: f32,
    at: Instant,
}

/// One item of a [`SelectorBar`], equivalent to WinUI's `SelectorBarItem`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectorBarItem {
    label: SharedString,
    tag: Option<SharedString>,
}

impl SelectorBarItem {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            tag: None,
        }
    }

    /// An optional app value carried by the item. This is metadata only;
    /// selection is still reported by item index.
    pub fn tag(mut self, tag: impl Into<SharedString>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    pub fn label(&self) -> &SharedString {
        &self.label
    }

    pub fn tag_value(&self) -> Option<&SharedString> {
        self.tag.as_ref()
    }
}

impl From<&str> for SelectorBarItem {
    fn from(label: &str) -> Self {
        Self::new(label.to_owned())
    }
}

impl From<String> for SelectorBarItem {
    fn from(label: String) -> Self {
        Self::new(label)
    }
}

impl From<SharedString> for SelectorBarItem {
    fn from(label: SharedString) -> Self {
        Self::new(label)
    }
}

/// A segmented control.
///
/// Selection is controlled by the app through [`selected`](Self::selected),
/// which is a position in `items` for the current render. Unlike list controls,
/// `SelectorBar` always expects one selected item and defaults to index `0`.
#[derive(IntoElement)]
pub struct SelectorBar {
    id: ElementId,
    items: Vec<SelectorBarItem>,
    selected: usize,
    appearance: SelectorBarAppearance,
    indicator_animation: SelectionIndicatorAnimation,
    on_select: Option<SelectorBarHandler>,
    refine: StyleRefinement,
}

impl SelectorBar {
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = impl Into<SelectorBarItem>>,
    ) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().map(Into::into).collect(),
            selected: 0,
            appearance: SelectorBarAppearance::default(),
            indicator_animation: SelectionIndicatorAnimation::default(),
            on_select: None,
            refine: StyleRefinement::default(),
        }
    }

    /// Selects the item at `selected`'s position in `items`. Defaults to `0`.
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }

    /// The tag of the item at `index`, when one was set.
    pub fn tag_at(&self, index: usize) -> Option<&SharedString> {
        self.items.get(index).and_then(SelectorBarItem::tag_value)
    }

    /// Selects the segmented or tab look.
    pub fn appearance(mut self, appearance: SelectorBarAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// Chooses the sliding mark or the in-place crossfade.
    pub fn indicator_animation(mut self, animation: SelectionIndicatorAnimation) -> Self {
        self.indicator_animation = animation;
        self
    }

    /// Runs when the user picks another item, with its current index.
    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Styled for SelectorBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for SelectorBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            items,
            selected,
            appearance,
            indicator_animation,
            on_select,
            refine,
        } = self;
        let tabs = appearance == SelectorBarAppearance::Tabs;
        let slide = indicator_animation == SelectionIndicatorAnimation::Slide;
        let (item_padding, item_gap, track_padding, segment_height, text_size) = if tabs {
            (12., 4., 0., 36., 14.)
        } else {
            (
                SEGMENT_PADDING,
                TRACK_GAP,
                TRACK_PADDING,
                SEGMENT_HEIGHT,
                13.,
            )
        };
        let count = items.len();
        let on_key_select = on_select.clone();

        let mut rects = Vec::with_capacity(items.len());
        let mut x = 0.;
        for (ix, item) in items.iter().enumerate() {
            let item = item.label();
            let width = measured_width(window, item, FontWeight::NORMAL, text_size)
                .max(measured_width(
                    window,
                    item,
                    FontWeight::SEMIBOLD,
                    text_size,
                ))
                .ceil()
                + item_padding * 2.;
            if ix > 0 {
                x += item_gap;
            }
            rects.push((x, width));
            x += width;
        }
        let inner_width = x;
        let track_width = inner_width + track_padding * 2.;
        let (target_left, target_width) = if tabs {
            rects
                .get(selected)
                .map_or((0., 0.), |&(left, width)| tab_indicator_rect(left, width))
        } else {
            rects
                .get(selected)
                .map_or((0., 0.), |&(left, width)| (left, width))
        };

        let state =
            window.use_keyed_state((id.clone(), "selector-thumb"), cx, |_, _| SelectionState {
                selected,
                previous: None,
                from_left: target_left,
                from_width: target_width,
                to_left: target_left,
                to_width: target_width,
                at: Instant::now(),
            });
        let config = motion::MotionConfig::global(cx);
        let now = Instant::now();
        let reduce_motion = !config.active(cx);
        let (left, width, previous, progress, animating) = state.update(cx, |state, _| {
            let selection_changed = state.selected != selected;
            let geometry_changed = (state.to_left - target_left).abs() > 0.01
                || (state.to_width - target_width).abs() > 0.01;
            if selection_changed || geometry_changed {
                let (current_left, current_width) = slide_rect(
                    state.from_left,
                    state.from_width,
                    state.to_left,
                    state.to_width,
                    state.at,
                    now,
                    inner_width,
                    config.base,
                );
                state.from_left = current_left;
                state.from_width = current_width;
                if selection_changed {
                    state.previous = Some(state.selected);
                }
                state.selected = selected;
                state.to_left = target_left;
                state.to_width = target_width;
                state.at = now;
            }
            if reduce_motion {
                state.from_left = state.to_left;
                state.from_width = state.to_width;
                state.previous = None;
                return (state.to_left, state.to_width, None, 1., false);
            }
            let moving = state.from_left != state.to_left
                || state.from_width != state.to_width
                || state.previous.is_some();
            if !moving {
                return (state.to_left, state.to_width, None, 1., false);
            }
            let total = config.base.as_secs_f32();
            let t = if total <= 0. {
                1.
            } else {
                now.saturating_duration_since(state.at).as_secs_f32() / total
            };
            if t >= 1. {
                state.from_left = state.to_left;
                state.from_width = state.to_width;
                state.previous = None;
                (state.to_left, state.to_width, None, 1., false)
            } else {
                let (left, width) = slide_rect(
                    state.from_left,
                    state.from_width,
                    state.to_left,
                    state.to_width,
                    state.at,
                    now,
                    inner_width,
                    config.base,
                );
                let progress = if state.previous.is_some() {
                    motion::ease_out_soft(t.clamp(0., 1.))
                } else {
                    1.
                };
                (left, width, state.previous, progress, true)
            }
        });
        if animating {
            window.request_animation_frame();
        }

        let mut track = div()
            .id(id)
            .role(Role::RadioGroup)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
            .on_key_down(move |event, window, cx| {
                let Some(next) = segment_for_key(&event.keystroke.key, selected, count) else {
                    return;
                };
                cx.stop_propagation();
                if next != selected
                    && let Some(handler) = &on_key_select
                {
                    handler(next, window, cx);
                }
            })
            .ui_font()
            .relative()
            .w(px(track_width))
            .flex()
            .gap(px(item_gap));
        if tabs {
            track = track.h(px(segment_height)).items_center();
        } else {
            track = track
                .p(px(track_padding))
                .rounded(px(10.))
                .bg(theme.segment_track);
        }

        if slide && width > 0.01 {
            track = track.child(if tabs {
                div()
                    .absolute()
                    .left(px(left))
                    .bottom(px(0.))
                    .w(px(width))
                    .h(px(3.))
                    .rounded(px(999.))
                    .bg(theme.accent)
            } else {
                div()
                    .absolute()
                    .left(px(track_padding + left))
                    .top(px(track_padding))
                    .w(px(width))
                    .h(px(segment_height))
                    .rounded(px(8.))
                    .bg(theme.segment_thumb)
            });
        }

        for (ix, item) in items.into_iter().enumerate() {
            let item = item.label;
            let is_selected = ix == selected;
            let on_select = on_select.clone();
            let amount = fade_amount(ix, selected, previous, progress);
            let text_color = theme::blend(theme.text_muted, theme.text, amount);
            let normal = div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .line_height(px(18.))
                .font_weight(FontWeight::NORMAL)
                .opacity((1. - amount).clamp(0., 1.))
                .child(item.clone());
            let semibold = div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .line_height(px(18.))
                .font_weight(FontWeight::SEMIBOLD)
                .opacity(amount.clamp(0., 1.))
                .child(item);
            let (_, segment_width) = rects[ix];
            let mut segment = div()
                .id(ElementId::named_usize("segment", ix))
                .role(Role::RadioButton)
                .aria_toggled(is_selected.into())
                .relative()
                .flex_none()
                .w(px(segment_width))
                .h(px(segment_height))
                .rounded(if tabs { px(4.) } else { px(8.) })
                .text_size(px(text_size))
                .text_color(text_color)
                .when(!is_selected, |segment| {
                    segment
                        .cursor_pointer()
                        .hover(|style| style.bg(theme.wash).text_color(theme.text))
                        .active(|style| style.bg(theme.wash_strong))
                })
                .when_some(on_select, |segment, handler| {
                    segment.on_click(move |_, window, cx| handler(ix, window, cx))
                });
            if !slide && amount > 0.001 {
                segment = segment.child(if tabs {
                    div()
                        .absolute()
                        .bottom(px(0.))
                        .left(px((segment_width - 16.) / 2.))
                        .w(px(16.))
                        .h(px(3.))
                        .rounded(px(999.))
                        .bg(theme.accent)
                        .opacity(amount)
                } else {
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .rounded(px(8.))
                        .bg(theme.segment_thumb)
                        .opacity(amount)
                });
            }
            segment = segment.child(normal).child(semibold);

            track = track.child(segment);
        }

        track.style().refine(&refine);
        track
    }
}

/// The underline under a tab: 16 px wide, centered in the item.
fn tab_indicator_rect(left: f32, width: f32) -> (f32, f32) {
    let indicator = 16.;
    (left + (width - indicator) / 2., indicator)
}

/// The width of `text` at the selector's type scale and `weight`.
fn measured_width(window: &Window, text: &str, weight: FontWeight, size: f32) -> f32 {
    if text.is_empty() {
        return 0.;
    }
    let run = TextRun {
        len: text.len(),
        font: Font {
            family: theme::ui_font(),
            features: theme::ui_font_features(),
            weight,
            ..Default::default()
        },
        color: hsla(0., 0., 0., 1.),
        ..Default::default()
    };
    let line = window.text_system().shape_line(
        SharedString::from(text.to_owned()),
        px(size),
        &[run],
        None,
    );
    line.x_for_index(text.len()).as_f32()
}

/// The segment a key selects, or None for other keys.
fn segment_for_key(key: &str, selected: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match key {
        "left" | "up" => selected.saturating_sub(1),
        "right" | "down" => (selected + 1).min(last),
        "home" => 0,
        "end" => last,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_keys_stay_inside_the_segment_range() {
        assert_eq!(segment_for_key("right", 0, 3), Some(1));
        assert_eq!(segment_for_key("right", 2, 3), Some(2));
        assert_eq!(segment_for_key("left", 0, 3), Some(0));
        assert_eq!(segment_for_key("end", 0, 3), Some(2));
        assert_eq!(segment_for_key("home", 2, 3), Some(0));
        assert_eq!(segment_for_key("a", 0, 3), None);
        assert_eq!(segment_for_key("right", 0, 0), None);
    }

    #[test]
    fn the_tab_underline_is_centered_under_its_item() {
        assert_eq!(tab_indicator_rect(10., 60.), (32., 16.));
    }

    #[test]
    fn the_thumb_crossfades_between_segments() {
        assert_eq!(fade_amount(1, 1, None, 1.), 1.);
        assert_eq!(fade_amount(0, 1, Some(0), 0.), 1.);
        assert_eq!(fade_amount(1, 1, Some(0), 0.), 0.);
        assert_eq!(fade_amount(0, 1, Some(0), 0.5), 0.5);
        assert_eq!(fade_amount(1, 1, Some(0), 0.5), 0.5);
        assert_eq!(fade_amount(2, 1, Some(0), 0.5), 0.);
    }

    #[test]
    fn the_pill_slides_and_bulges_inside_the_track() {
        let at = Instant::now();
        let from = slide_rect(0., 60., 90., 80., at, at, 200., motion::BASE);
        assert!((from.0 - 0.).abs() < 1e-4 && (from.1 - 60.).abs() < 1e-4);
        let end = slide_rect(0., 60., 90., 80., at, at + motion::BASE, 200., motion::BASE);
        assert!((end.0 - 90.).abs() < 1e-4 && (end.1 - 80.).abs() < 1e-4);

        let mid = slide_rect(
            0.,
            60.,
            90.,
            80.,
            at,
            at + motion::BASE / 2,
            200.,
            motion::BASE,
        );
        let eased = motion::ease_out_soft(0.5);
        let base_width = 60. + 20. * eased;
        assert!(mid.1 > base_width);
        assert!(mid.0 >= 0.);
        assert!(mid.0 + mid.1 <= 200.);

        let single = slide_rect(
            0.,
            200.,
            0.,
            200.,
            at,
            at + motion::BASE / 2,
            200.,
            motion::BASE,
        );
        assert_eq!(single, (0., 200.));
    }
}
