//! Shared roving-focus helpers for keyboard-navigable collections.

use gpui::{Bounds, Pixels};

/// The item that owns the collection's single tab stop.
pub(crate) fn current(
    selected: Option<usize>,
    active: Option<usize>,
    enabled: &[bool],
) -> Option<usize> {
    let is_enabled = |ix: usize| enabled.get(ix).copied().unwrap_or(false);
    selected
        .filter(|&ix| is_enabled(ix))
        .or_else(|| active.filter(|&ix| is_enabled(ix)))
        .or_else(|| enabled.iter().position(|enabled| *enabled))
}

/// The next enabled item for a linear list or navigation collection.
pub(crate) fn target(key: &str, current: Option<usize>, enabled: &[bool]) -> Option<usize> {
    if !enabled.iter().any(|enabled| *enabled) {
        return None;
    }
    match key {
        "home" => enabled.iter().position(|enabled| *enabled),
        "end" => enabled.iter().rposition(|enabled| *enabled),
        "left" | "up" => step(enabled, current, false),
        "right" | "down" => step(enabled, current, true),
        _ => None,
    }
}

fn step(enabled: &[bool], current: Option<usize>, forward: bool) -> Option<usize> {
    let Some(current) = current else {
        return if forward {
            enabled.iter().position(|enabled| *enabled)
        } else {
            enabled.iter().rposition(|enabled| *enabled)
        };
    };
    if current >= enabled.len() {
        return None;
    }
    if forward {
        (current + 1..enabled.len()).find(|&ix| enabled[ix])
    } else {
        (0..current).rev().find(|&ix| enabled[ix])
    }
}

/// Moves in two dimensions using the items' last painted bounds, falling back
/// to linear order before the first paint.
pub(crate) fn directional_target(
    key: &str,
    current: Option<usize>,
    enabled: &[bool],
    bounds: &[Bounds<Pixels>],
) -> Option<usize> {
    if !matches!(key, "left" | "right" | "up" | "down") || bounds.len() != enabled.len() {
        return target(key, current, enabled);
    }
    let current = current.filter(|&ix| ix < bounds.len())?;
    let origin = bounds[current];
    if origin.size.width <= gpui::px(0.) || origin.size.height <= gpui::px(0.) {
        return None;
    }
    let origin_x = origin.origin.x.as_f32() + origin.size.width.as_f32() / 2.;
    let origin_y = origin.origin.y.as_f32() + origin.size.height.as_f32() / 2.;
    let mut best: Option<(f32, usize)> = None;
    for (ix, item) in bounds.iter().enumerate() {
        if ix == current
            || !enabled[ix]
            || item.size.width <= gpui::px(0.)
            || item.size.height <= gpui::px(0.)
        {
            continue;
        }
        let x = item.origin.x.as_f32() + item.size.width.as_f32() / 2.;
        let y = item.origin.y.as_f32() + item.size.height.as_f32() / 2.;
        let dx = x - origin_x;
        let dy = y - origin_y;
        let candidate = match key {
            "right" if dx > 1. => Some((dy.abs() * 4. + dx, ix)),
            "left" if dx < -1. => Some((dy.abs() * 4. - dx, ix)),
            "down" if dy > 1. => Some((dx.abs() * 4. + dy, ix)),
            "up" if dy < -1. => Some((dx.abs() * 4. - dy, ix)),
            _ => None,
        };
        if let Some((score, ix)) = candidate
            && best.is_none_or(|(best_score, _)| score < best_score)
        {
            best = Some((score, ix));
        }
    }
    best.map(|(_, ix)| ix)
}

pub(crate) fn grid_target(
    key: &str,
    current: Option<usize>,
    enabled: &[bool],
    columns: usize,
) -> Option<usize> {
    if columns == 0 || !enabled.iter().any(|enabled| *enabled) {
        return None;
    }
    match key {
        "up" | "down" => {
            let Some(mut ix) = current.filter(|&ix| ix < enabled.len()) else {
                return target(key, None, enabled);
            };
            loop {
                if key == "up" {
                    ix = ix.checked_sub(columns)?;
                } else {
                    ix = ix.checked_add(columns)?;
                    if ix >= enabled.len() {
                        return None;
                    }
                }
                if enabled[ix] {
                    return Some(ix);
                }
            }
        }
        _ => target(key, current, enabled),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px, size};

    fn bounds(x: f32, y: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(40.), px(40.)))
    }

    #[test]
    fn linear_navigation_skips_disabled_items() {
        let enabled = [true, false, true, false, true];
        assert_eq!(target("down", Some(0), &enabled), Some(2));
        assert_eq!(target("up", Some(4), &enabled), Some(2));
        assert_eq!(target("home", Some(4), &enabled), Some(0));
        assert_eq!(target("end", Some(0), &enabled), Some(4));
        assert_eq!(target("right", Some(4), &enabled), None);
        assert_eq!(target("a", Some(0), &enabled), None);
        assert_eq!(target("down", None, &[false, false]), None);
    }

    #[test]
    fn current_prefers_selection_then_active_then_first() {
        let enabled = [false, true, true];
        assert_eq!(current(Some(2), Some(1), &enabled), Some(2));
        assert_eq!(current(None, Some(1), &enabled), Some(1));
        assert_eq!(current(Some(0), Some(1), &enabled), Some(1));
        assert_eq!(current(None, None, &enabled), Some(1));
    }

    #[test]
    fn grid_target_moves_columns_and_skips_disabled_tiles() {
        let enabled = [true, true, true, true, false, true, true, true, true];
        assert_eq!(grid_target("right", Some(0), &enabled, 3), Some(1));
        assert_eq!(grid_target("down", Some(1), &enabled, 3), Some(7));
        assert_eq!(grid_target("up", Some(7), &enabled, 3), Some(1));
        assert_eq!(grid_target("down", Some(7), &enabled, 3), None);
        assert_eq!(grid_target("right", None, &enabled, 3), Some(0));
    }

    #[test]
    fn grid_navigation_moves_between_columns_and_rows() {
        let enabled = [true, true, true, true, true, true];
        let bounds: Vec<_> = (0..2)
            .flat_map(|row| (0..3).map(move |col| bounds(col as f32 * 40., row as f32 * 40.)))
            .collect();
        assert_eq!(
            directional_target("right", Some(0), &enabled, &bounds),
            Some(1)
        );
        assert_eq!(
            directional_target("down", Some(1), &enabled, &bounds),
            Some(4)
        );
        assert_eq!(
            directional_target("left", Some(4), &enabled, &bounds),
            Some(3)
        );
        assert_eq!(
            directional_target("up", Some(4), &enabled, &bounds),
            Some(1)
        );
        assert_eq!(
            directional_target("down", Some(2), &enabled, &bounds),
            Some(5)
        );
        assert_eq!(directional_target("down", Some(5), &enabled, &bounds), None);
    }
}
