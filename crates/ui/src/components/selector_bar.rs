//! A segmented control: a recessed track with the chosen segment raised.

use std::rc::Rc;
use std::time::Instant;

use gpui::{
    App, ElementId, Font, FontWeight, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, TextRun, Window, div, hsla, prelude::*, px,
};

use crate::motion;
use crate::theme::{self, Theme, UiFont};

const TRACK_PADDING: f32 = 2.;
const TRACK_GAP: f32 = 2.;
const SEGMENT_PADDING: f32 = 12.;
const SEGMENT_HEIGHT: f32 = 28.;

/// What a segmented control runs when another segment is picked.
pub type SelectorBarHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

struct SelectionState {
    selected: usize,
    previous: Option<usize>,
    from_left: f32,
    from_width: f32,
    to_left: f32,
    to_width: f32,
    at: Instant,
}

/// A segmented control.
#[derive(IntoElement)]
pub struct SelectorBar {
    id: ElementId,
    items: Vec<SharedString>,
    selected: usize,
    on_select: Option<SelectorBarHandler>,
    refine: StyleRefinement,
}

impl SelectorBar {
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().map(Into::into).collect(),
            selected: 0,
            on_select: None,
            refine: StyleRefinement::default(),
        }
    }

    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }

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
            on_select,
            refine,
        } = self;
        let count = items.len();
        let on_key_select = on_select.clone();

        let mut rects = Vec::with_capacity(items.len());
        let mut x = 0.;
        for (ix, item) in items.iter().enumerate() {
            let width = measured_width(window, item, FontWeight::NORMAL)
                .max(measured_width(window, item, FontWeight::SEMIBOLD))
                .ceil()
                + SEGMENT_PADDING * 2.;
            if ix > 0 {
                x += TRACK_GAP;
            }
            rects.push((x, width));
            x += width;
        }
        let inner_width = x;
        let track_width = inner_width + TRACK_PADDING * 2.;
        let target_left = rects.get(selected).map_or(0., |&(left, _)| left);
        let target_width = rects.get(selected).map_or(0., |&(_, width)| width);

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
        let now = Instant::now();
        let reduce_motion = cx.reduce_motion();
        let (left, width, previous, progress, animating) = state.update(cx, |state, _| {
            let selection_changed = state.selected != selected;
            let geometry_changed = (state.to_left - target_left).abs() > 0.01
                || (state.to_width - target_width).abs() > 0.01;
            if selection_changed || geometry_changed {
                let (current_left, current_width) = pill_rect(
                    state.from_left,
                    state.from_width,
                    state.to_left,
                    state.to_width,
                    state.at,
                    now,
                    inner_width,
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
            let t =
                now.saturating_duration_since(state.at).as_secs_f32() / motion::BASE.as_secs_f32();
            if t >= 1. {
                state.from_left = state.to_left;
                state.from_width = state.to_width;
                state.previous = None;
                (state.to_left, state.to_width, None, 1., false)
            } else {
                let (left, width) = pill_rect(
                    state.from_left,
                    state.from_width,
                    state.to_left,
                    state.to_width,
                    state.at,
                    now,
                    inner_width,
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
            .gap(px(TRACK_GAP))
            .p(px(TRACK_PADDING))
            .rounded(px(10.))
            .bg(theme.segment_track);

        if width > 0.01 {
            track = track.child(
                div()
                    .absolute()
                    .left(px(TRACK_PADDING + left))
                    .top(px(TRACK_PADDING))
                    .w(px(width))
                    .h(px(SEGMENT_HEIGHT))
                    .rounded(px(8.))
                    .bg(theme.segment_thumb),
            );
        }

        for (ix, item) in items.into_iter().enumerate() {
            let is_selected = ix == selected;
            let on_select = on_select.clone();
            let amount = segment_amount(ix, selected, previous, progress);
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
            let segment = div()
                .id(ElementId::named_usize("segment", ix))
                .role(Role::RadioButton)
                .aria_toggled(is_selected.into())
                .relative()
                .flex_none()
                .w(px(segment_width))
                .h(px(SEGMENT_HEIGHT))
                .rounded(px(8.))
                .text_size(px(13.))
                .text_color(text_color)
                .when(!is_selected, |segment| {
                    segment
                        .cursor_pointer()
                        .hover(|style| style.bg(theme.wash).text_color(theme.text))
                        .active(|style| style.bg(theme.wash_strong))
                })
                .when_some(on_select, |segment, handler| {
                    segment.on_click(move |_, window, cx| handler(ix, window, cx))
                })
                .child(normal)
                .child(semibold);

            track = track.child(segment);
        }

        track.style().refine(&refine);
        track
    }
}

/// The width of `text` at the selector's type scale and `weight`.
fn measured_width(window: &Window, text: &str, weight: FontWeight) -> f32 {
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
    let line =
        window
            .text_system()
            .shape_line(SharedString::from(text.to_owned()), px(13.), &[run], None);
    line.x_for_index(text.len()).as_f32()
}

/// The liquid pill between two segments at `now`, clamped inside `inner_width`.
fn pill_rect(
    from_left: f32,
    from_width: f32,
    to_left: f32,
    to_width: f32,
    at: Instant,
    now: Instant,
    inner_width: f32,
) -> (f32, f32) {
    if inner_width <= 0. {
        return (0., 0.);
    }
    let elapsed = now.saturating_duration_since(at).as_secs_f32();
    let t = (elapsed / motion::BASE.as_secs_f32()).clamp(0., 1.);
    let eased = motion::ease_out_soft(t);
    let from_center = from_left + from_width / 2.;
    let to_center = to_left + to_width / 2.;
    let center = from_center + (to_center - from_center) * eased;
    let base_width = from_width + (to_width - from_width) * eased;
    let travel = (to_center - from_center).abs();
    let bulge = (travel * 0.12).clamp(0., 6.) * (eased * std::f32::consts::PI).sin();
    let width = (base_width + bulge).min(inner_width);
    let half = width / 2.;
    let center = center.clamp(half, (inner_width - half).max(half));
    (center - half, width)
}

/// How raised `ix` is at `progress`: the new selection fades in, the old one out.
fn segment_amount(ix: usize, selected: usize, previous: Option<usize>, progress: f32) -> f32 {
    if ix == selected {
        progress.clamp(0., 1.)
    } else if previous == Some(ix) {
        (1. - progress).clamp(0., 1.)
    } else {
        0.
    }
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
    fn the_thumb_crossfades_between_segments() {
        assert_eq!(segment_amount(1, 1, None, 1.), 1.);
        assert_eq!(segment_amount(0, 1, Some(0), 0.), 1.);
        assert_eq!(segment_amount(1, 1, Some(0), 0.), 0.);
        assert_eq!(segment_amount(0, 1, Some(0), 0.5), 0.5);
        assert_eq!(segment_amount(1, 1, Some(0), 0.5), 0.5);
        assert_eq!(segment_amount(2, 1, Some(0), 0.5), 0.);
    }

    #[test]
    fn the_pill_slides_and_bulges_inside_the_track() {
        let at = Instant::now();
        let from = pill_rect(0., 60., 90., 80., at, at, 200.);
        assert!((from.0 - 0.).abs() < 1e-4 && (from.1 - 60.).abs() < 1e-4);
        let end = pill_rect(0., 60., 90., 80., at, at + motion::BASE, 200.);
        assert!((end.0 - 90.).abs() < 1e-4 && (end.1 - 80.).abs() < 1e-4);

        let mid = pill_rect(0., 60., 90., 80., at, at + motion::BASE / 2, 200.);
        let eased = motion::ease_out_soft(0.5);
        let base_width = 60. + 20. * eased;
        assert!(mid.1 > base_width);
        assert!(mid.0 >= 0.);
        assert!(mid.0 + mid.1 <= 200.);

        let single = pill_rect(0., 200., 0., 200., at, at + motion::BASE / 2, 200.);
        assert_eq!(single, (0., 200.));
    }
}
