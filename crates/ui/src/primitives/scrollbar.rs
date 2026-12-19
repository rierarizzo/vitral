//! WinUI-style overlay scrollbars shared by the scrollable controls.
//!
//! The bar is drawn over the viewport, so it never reflows content. Geometry
//! follows WinUI 3's `ScrollBar_themeresources.xaml`: a 12 px lane inset 1 px
//! from the viewport edge, a thumb that rests at 2 px visible width and expands
//! to 6 px on hover/drag, a 30 px minimum thumb length, and auto-hide after
//! two seconds of inactivity. The bar starts hidden: it appears while the
//! viewport scrolls, while the pointer is over its edge lane, or while
//! dragging the thumb.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, App, Bounds, DispatchPhase, ElementId, EntityId, MouseButton, MouseMoveEvent,
    MouseUpEvent, Pixels, Point, Rgba, ScrollHandle, Task, Window, canvas, div, fill, point,
    prelude::*, px, size,
};

use crate::metrics;
use crate::motion::{self, Transition};
use crate::theme::Theme;

/// WinUI `ScrollBarExpandDuration` / `ScrollBarContractDuration`.
const EXPAND_DURATION: Duration = Duration::from_millis(167);
/// WinUI `ScrollBarOpacityChangeDuration`.
const FADE_DURATION: Duration = Duration::from_millis(83);
/// WinUI `ScrollBarContractDelay` / `ScrollViewerSeparatorContractDelay`.
const HIDE_DELAY: Duration = Duration::from_millis(2000);
/// Keeps the thumb translucent over content.
const THUMB_ALPHA: f32 = 0.6;
/// Keeps the expanded track subtle.
const TRACK_ALPHA: f32 = 0.6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) enum ScrollbarAxis {
    Vertical,
    Horizontal,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ScrollbarPaint {
    /// Fade opacity, 0 while hidden.
    pub opacity: f32,
    /// Thumb expansion, 0 resting (2 px) to 1 expanded (6 px).
    pub expand: f32,
    /// Whether the bar currently takes pointer input.
    pub interactive: bool,
}

struct Inner {
    view_id: Option<EntityId>,
    started: bool,
    visible: bool,
    bar_hovered: bool,
    dragging: bool,
    expand: Transition,
    fade: Transition,
    last_pos: f32,
    generation: u64,
    task: Option<Task<()>>,
    /// Pointer offset within the thumb when a drag starts.
    grab: f32,
}

/// Per-viewport scrollbar state. Cheap to clone; keep one per scroll handle.
#[derive(Clone)]
pub(crate) struct Scrollbar(Rc<RefCell<Inner>>);

impl Default for Scrollbar {
    fn default() -> Self {
        Self::new()
    }
}

impl Scrollbar {
    pub(crate) fn new() -> Self {
        Self(Rc::new(RefCell::new(Inner {
            view_id: None,
            started: false,
            visible: false,
            bar_hovered: false,
            dragging: false,
            expand: Transition::new(0.),
            fade: Transition::new(0.),
            last_pos: 0.,
            generation: 0,
            task: None,
            grab: 0.,
        })))
    }

    /// Advances the bar for the current frame and returns what to paint.
    /// Call once per render after the viewport's smooth scroll advanced.
    pub(crate) fn prepare(
        &self,
        handle: &ScrollHandle,
        axis: ScrollbarAxis,
        window: &mut Window,
        cx: &mut App,
    ) -> ScrollbarPaint {
        let now = Instant::now();
        let reduced = cx.reduce_motion();
        let view_id = window.current_view();
        let (pos, max, _) = axis_values(handle, axis);
        let bounds = handle.bounds();
        let (paint, animating, schedule) = {
            let mut inner = self.0.borrow_mut();
            inner.view_id = Some(view_id);
            let mut schedule = None;
            if !inner.started {
                inner.started = true;
                inner.last_pos = pos;
            } else if (pos - inner.last_pos).abs() > 0.5 {
                // Wheel, keyboard or programmatic scrolling moved the viewport.
                inner.last_pos = pos;
                inner.visible = true;
                if !inner.dragging {
                    inner.generation = inner.generation.wrapping_add(1);
                    schedule = Some(inner.generation);
                }
            }
            let fade_target = if inner.visible { 1. } else { 0. };
            let (fade, fade_animating) =
                inner
                    .fade
                    .update(fade_target, FADE_DURATION, motion::ease_out, now, reduced);
            let expand_target = if inner.bar_hovered || inner.dragging {
                1.
            } else {
                0.
            };
            let (expand, expand_animating) = inner.expand.update(
                expand_target,
                EXPAND_DURATION,
                motion::ease_out,
                now,
                reduced,
            );
            let overflow = max > 0. && bounds.size.width > px(0.) && bounds.size.height > px(0.);
            let paint = ScrollbarPaint {
                opacity: fade.clamp(0., 1.),
                expand: expand.clamp(0., 1.),
                interactive: overflow && inner.visible,
            };
            (paint, fade_animating || expand_animating, schedule)
        };
        if let Some(generation) = schedule {
            self.schedule_hide(generation, cx);
        }
        motion::request_frame(window, animating);
        paint
    }

    /// Clears visibility and motion, for layouts that always hide the bar
    /// (for example a collapsed navigation pane).
    pub(crate) fn reset(&self) {
        let mut inner = self.0.borrow_mut();
        inner.visible = false;
        inner.bar_hovered = false;
        inner.dragging = false;
        inner.started = false;
        inner.last_pos = 0.;
        inner.generation = inner.generation.wrapping_add(1);
        inner.expand = Transition::new(0.);
        inner.fade = Transition::new(0.);
    }

    fn schedule_hide(&self, generation: u64, cx: &mut App) {
        let Some(view_id) = self.0.borrow().view_id else {
            return;
        };
        let this = self.clone();
        let task = cx.spawn(async move |cx| {
            cx.background_executor().timer(HIDE_DELAY).await;
            let hide = {
                let mut inner = this.0.borrow_mut();
                if inner.generation == generation && !inner.bar_hovered && !inner.dragging {
                    inner.visible = false;
                    true
                } else {
                    false
                }
            };
            if hide {
                cx.update(|cx| cx.notify(view_id));
            }
        });
        self.0.borrow_mut().task = Some(task);
    }

    fn touch(&self, cx: &mut App) {
        let generation = {
            let mut inner = self.0.borrow_mut();
            inner.visible = true;
            inner.generation = inner.generation.wrapping_add(1);
            if inner.dragging {
                return;
            }
            inner.generation
        };
        self.schedule_hide(generation, cx);
    }

    pub(crate) fn bar_hovered(&self, hovered: bool, cx: &mut App) {
        let (view_id, schedule) = {
            let mut inner = self.0.borrow_mut();
            inner.bar_hovered = hovered;
            let mut schedule = None;
            if hovered {
                inner.visible = true;
                inner.generation = inner.generation.wrapping_add(1);
            } else if !inner.dragging {
                inner.generation = inner.generation.wrapping_add(1);
                schedule = Some(inner.generation);
            }
            (inner.view_id, schedule)
        };
        if let Some(generation) = schedule {
            self.schedule_hide(generation, cx);
        }
        if let Some(view_id) = view_id {
            cx.notify(view_id);
        }
    }

    fn end_drag(&self, cx: &mut App) {
        let (view_id, schedule) = {
            let mut inner = self.0.borrow_mut();
            inner.dragging = false;
            inner.generation = inner.generation.wrapping_add(1);
            let schedule = (!inner.bar_hovered).then_some(inner.generation);
            (inner.view_id, schedule)
        };
        if let Some(generation) = schedule {
            self.schedule_hide(generation, cx);
        }
        if let Some(view_id) = view_id {
            cx.notify(view_id);
        }
    }

    fn mouse_down(
        &self,
        handle: &ScrollHandle,
        axis: ScrollbarAxis,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let lane = lane_bounds(handle.bounds(), axis);
        let (pos, max, viewport) = axis_values(handle, axis);
        let Some(geom) = thumb_geometry(lane, axis, viewport, max, pos) else {
            return;
        };
        let local = axis_local(lane, axis, position);
        if geom.thumb.contains(&position) {
            let mut inner = self.0.borrow_mut();
            inner.dragging = true;
            inner.visible = true;
            inner.grab = local - geom.start;
            inner.generation = inner.generation.wrapping_add(1);
            drop(inner);
            if let Some(view_id) = self.0.borrow().view_id {
                cx.notify(view_id);
            }
            window.refresh();
            return;
        }
        let target = if local < geom.start {
            (pos - viewport).max(0.)
        } else {
            (pos + viewport).min(max)
        };
        set_axis_offset(handle, axis, target);
        self.touch(cx);
        if let Some(view_id) = self.0.borrow().view_id {
            cx.notify(view_id);
        }
        window.refresh();
    }

    fn drag_to(
        &self,
        handle: &ScrollHandle,
        axis: ScrollbarAxis,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let grab = self.0.borrow().grab;
        let lane = lane_bounds(handle.bounds(), axis);
        let (_, max, viewport) = axis_values(handle, axis);
        let track = match axis {
            ScrollbarAxis::Vertical => lane.size.height.as_f32(),
            ScrollbarAxis::Horizontal => lane.size.width.as_f32(),
        };
        let Some((_, len)) = thumb_range(
            track,
            viewport,
            max,
            0.,
            metrics::SCROLLBAR_THUMB_MIN.as_f32(),
        ) else {
            return;
        };
        let travel = track - len;
        if travel <= 0. {
            return;
        }
        let local = axis_local(lane, axis, position);
        let start = (local - grab).clamp(0., travel);
        set_axis_offset(handle, axis, (start / travel) * max);
        if let Some(view_id) = self.0.borrow().view_id {
            cx.notify(view_id);
        }
        window.refresh();
    }

    fn paint(
        &self,
        lane: Bounds<Pixels>,
        handle: &ScrollHandle,
        axis: ScrollbarAxis,
        paint: ScrollbarPaint,
        theme: &Theme,
        window: &mut Window,
    ) {
        let (pos, max, viewport) = axis_values(handle, axis);
        let Some(geom) = thumb_geometry(lane, axis, viewport, max, pos) else {
            return;
        };
        if paint.opacity <= 0.001 {
            return;
        }
        let radius = px(metrics::SCROLLBAR_RADIUS.as_f32());
        if paint.expand > 0.001 {
            let track = with_alpha(
                theme.wash_strong,
                TRACK_ALPHA * paint.expand * paint.opacity,
            );
            window.paint_quad(fill(lane, track).corner_radii(radius));
        }
        let thickness = metrics::SCROLLBAR_THUMB_REST.as_f32()
            + (metrics::SCROLLBAR_THUMB_EXPANDED.as_f32() - metrics::SCROLLBAR_THUMB_REST.as_f32())
                * paint.expand;
        let thumb = axis_rect(lane, axis, geom.start, geom.len, thickness);
        let thumb_color = with_alpha(theme.text_subtle, THUMB_ALPHA * paint.opacity);
        window.paint_quad(fill(thumb, thumb_color).corner_radii(px(thickness / 2.)));
    }

    fn register_drag_listeners(
        &self,
        handle: &ScrollHandle,
        axis: ScrollbarAxis,
        window: &mut Window,
    ) {
        let move_bar = self.clone();
        let move_handle = handle.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || !move_bar.0.borrow().dragging {
                return;
            }
            if event.pressed_button == Some(MouseButton::Left) {
                cx.stop_propagation();
                move_bar.drag_to(&move_handle, axis, event.position, window, cx);
            } else {
                move_bar.end_drag(cx);
                window.refresh();
            }
        });
        let up_bar = self.clone();
        window.on_mouse_event(move |_: &MouseUpEvent, phase, window, cx| {
            if phase != DispatchPhase::Bubble || !up_bar.0.borrow().dragging {
                return;
            }
            cx.stop_propagation();
            up_bar.end_drag(cx);
            window.refresh();
        });
    }
}

/// Builds the overlay lane element for a scrollbar. Position the parent
/// container relative; the lane is absolutely positioned over the viewport.
pub(crate) fn scrollbar_element(
    id: impl Into<ElementId>,
    axis: ScrollbarAxis,
    bar: Scrollbar,
    handle: ScrollHandle,
    paint: ScrollbarPaint,
    theme: Theme,
) -> AnyElement {
    let mut lane = div().id(id).absolute();
    lane = match axis {
        ScrollbarAxis::Vertical => lane
            .right(metrics::SCROLLBAR_MARGIN)
            .top(metrics::SCROLLBAR_MARGIN)
            .bottom(metrics::SCROLLBAR_MARGIN)
            .w(metrics::SCROLLBAR_LANE),
        ScrollbarAxis::Horizontal => lane
            .bottom(metrics::SCROLLBAR_MARGIN)
            .left(metrics::SCROLLBAR_MARGIN)
            .right(metrics::SCROLLBAR_MARGIN)
            .h(metrics::SCROLLBAR_LANE),
    };
    let hover_bar = bar.clone();
    lane = lane.on_hover(move |hovered, _, cx| hover_bar.bar_hovered(*hovered, cx));
    if paint.interactive {
        let down_bar = bar.clone();
        let down_handle = handle.clone();
        lane = lane.block_mouse_except_scroll().on_mouse_down(
            MouseButton::Left,
            move |event, window, cx| {
                cx.stop_propagation();
                down_bar.mouse_down(&down_handle, axis, event.position, window, cx);
            },
        );
    }
    let paint_bar = bar.clone();
    let paint_handle = handle;
    lane.child(
        canvas(
            |bounds, _, _| bounds,
            move |lane_bounds, _, window, _| {
                paint_bar.paint(lane_bounds, &paint_handle, axis, paint, &theme, window);
                paint_bar.register_drag_listeners(&paint_handle, axis, window);
            },
        )
        .size_full(),
    )
    .into_any_element()
}

/// Geometry of the thumb inside the lane, in lane-local pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ThumbGeometry {
    track: f32,
    start: f32,
    len: f32,
    thumb: Bounds<Pixels>,
}

fn axis_values(handle: &ScrollHandle, axis: ScrollbarAxis) -> (f32, f32, f32) {
    let bounds = handle.bounds();
    let offset = handle.offset();
    let max = handle.max_offset();
    match axis {
        ScrollbarAxis::Vertical => (
            (-offset.y).max(px(0.)).as_f32(),
            max.y.max(px(0.)).as_f32(),
            bounds.size.height.as_f32(),
        ),
        ScrollbarAxis::Horizontal => (
            (-offset.x).max(px(0.)).as_f32(),
            max.x.max(px(0.)).as_f32(),
            bounds.size.width.as_f32(),
        ),
    }
}

fn set_axis_offset(handle: &ScrollHandle, axis: ScrollbarAxis, value: f32) {
    let current = handle.offset();
    match axis {
        ScrollbarAxis::Vertical => handle.set_offset(point(current.x, px(-value.max(0.)))),
        ScrollbarAxis::Horizontal => handle.set_offset(point(px(-value.max(0.)), current.y)),
    }
}

fn lane_bounds(viewport: Bounds<Pixels>, axis: ScrollbarAxis) -> Bounds<Pixels> {
    let margin = metrics::SCROLLBAR_MARGIN;
    let lane = metrics::SCROLLBAR_LANE;
    match axis {
        ScrollbarAxis::Vertical => Bounds::new(
            point(viewport.right() - margin - lane, viewport.top() + margin),
            size(lane, (viewport.size.height - margin * 2.).max(px(0.))),
        ),
        ScrollbarAxis::Horizontal => Bounds::new(
            point(viewport.left() + margin, viewport.bottom() - margin - lane),
            size((viewport.size.width - margin * 2.).max(px(0.)), lane),
        ),
    }
}

fn axis_local(lane: Bounds<Pixels>, axis: ScrollbarAxis, position: Point<Pixels>) -> f32 {
    match axis {
        ScrollbarAxis::Vertical => (position.y - lane.top()).as_f32(),
        ScrollbarAxis::Horizontal => (position.x - lane.left()).as_f32(),
    }
}

/// Thumb position and length in lane-local pixels.
fn thumb_range(track: f32, viewport: f32, max: f32, pos: f32, min: f32) -> Option<(f32, f32)> {
    if max <= 0. || track <= 0. || viewport <= 0. {
        return None;
    }
    let content = viewport + max;
    let len = (track * viewport / content).clamp(min.min(track), track);
    let travel = track - len;
    let start = (pos.max(0.) / max).clamp(0., 1.) * travel;
    Some((start, len))
}

fn thumb_geometry(
    lane: Bounds<Pixels>,
    axis: ScrollbarAxis,
    viewport: f32,
    max: f32,
    pos: f32,
) -> Option<ThumbGeometry> {
    let track = match axis {
        ScrollbarAxis::Vertical => lane.size.height.as_f32(),
        ScrollbarAxis::Horizontal => lane.size.width.as_f32(),
    };
    let (start, len) = thumb_range(
        track,
        viewport,
        max,
        pos,
        metrics::SCROLLBAR_THUMB_MIN.as_f32(),
    )?;
    let thickness = match axis {
        ScrollbarAxis::Vertical => lane.size.width.as_f32(),
        ScrollbarAxis::Horizontal => lane.size.height.as_f32(),
    };
    let thumb = axis_rect(lane, axis, start, len, thickness);
    Some(ThumbGeometry {
        track,
        start,
        len,
        thumb,
    })
}

fn axis_rect(
    lane: Bounds<Pixels>,
    axis: ScrollbarAxis,
    start: f32,
    len: f32,
    thickness: f32,
) -> Bounds<Pixels> {
    match axis {
        ScrollbarAxis::Vertical => {
            let x = lane.left() + (lane.size.width - px(thickness)) / 2.;
            Bounds::new(
                point(x, lane.top() + px(start)),
                size(px(thickness), px(len)),
            )
        }
        ScrollbarAxis::Horizontal => {
            let y = lane.top() + (lane.size.height - px(thickness)) / 2.;
            Bounds::new(
                point(lane.left() + px(start), y),
                size(px(len), px(thickness)),
            )
        }
    }
}

fn with_alpha(color: Rgba, alpha: f32) -> Rgba {
    Rgba {
        a: color.a * alpha.clamp(0., 1.),
        ..color
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumb_geometry_scales_with_content_and_respects_the_minimum() {
        // 100 px viewport showing 300 px of content in a 100 px track.
        let (start, len) = thumb_range(100., 100., 200., 0., 30.).unwrap();
        assert!((len - 100. / 3.).abs() < 0.01);
        assert_eq!(start, 0.);
        let (start, len) = thumb_range(100., 100., 200., 100., 30.).unwrap();
        assert!((start - (100. - 100. / 3.) / 2.).abs() < 0.01);
        assert!((len - 100. / 3.).abs() < 0.01);
        // Very long content clamps the thumb to the 30 px minimum.
        let (_, len) = thumb_range(100., 100., 10_000., 0., 30.).unwrap();
        assert_eq!(len, 30.);
        assert!(thumb_range(100., 100., 0., 0., 30.).is_none());
    }

    #[test]
    fn dragging_the_thumb_maps_back_to_the_scroll_range() {
        let (start, len) = thumb_range(200., 100., 300., 0., 30.).unwrap();
        let travel = 200. - len;
        // Drag the thumb so its start lands halfway along the travel.
        let target = (travel / 2. / travel) * 300.;
        let (moved_start, _) = thumb_range(200., 100., 300., target, 30.).unwrap();
        assert!((moved_start - travel / 2.).abs() < 0.01);
        // End of the range keeps the thumb inside the track.
        let (end, _) = thumb_range(200., 100., 300., 300., 30.).unwrap();
        assert!((end - travel).abs() < 0.01);
        let _ = start;
    }

    #[test]
    fn reset_hides_the_bar_immediately() {
        let bar = Scrollbar::new();
        {
            let mut inner = bar.0.borrow_mut();
            inner.visible = true;
            inner.bar_hovered = true;
            inner.fade = Transition::new(1.);
            inner.expand = Transition::new(1.);
        }
        bar.reset();
        let inner = bar.0.borrow();
        assert!(!inner.visible);
        assert!(!inner.bar_hovered);
        assert!(!inner.dragging);
        assert_eq!(
            inner
                .fade
                .value_at(Instant::now(), FADE_DURATION, motion::ease_out),
            0.
        );
        assert_eq!(
            inner
                .expand
                .value_at(Instant::now(), EXPAND_DURATION, motion::ease_out),
            0.
        );
    }

    #[test]
    fn lane_sits_inside_the_viewport_with_winui_margins() {
        let viewport = Bounds::new(point(px(0.), px(0.)), size(px(200.), px(100.)));
        let vertical = lane_bounds(viewport, ScrollbarAxis::Vertical);
        assert_eq!(vertical.right(), px(199.));
        assert_eq!(vertical.size.width, px(12.));
        assert_eq!(vertical.top(), px(1.));
        let horizontal = lane_bounds(viewport, ScrollbarAxis::Horizontal);
        assert_eq!(horizontal.bottom(), px(99.));
        assert_eq!(horizontal.size.height, px(12.));
        assert_eq!(horizontal.left(), px(1.));
    }
}
