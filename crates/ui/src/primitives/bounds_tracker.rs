//! Reports the painted bounds of its child, for anchoring overlays.

use std::rc::Rc;

use gpui::{AnyElement, App, Bounds, IntoElement, ParentElement, Pixels, RenderOnce, Window, div};

/// What a [`BoundsTracker`] runs after its child is prepainted.
pub type BoundsHandler = Rc<dyn Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static>;

/// A transparent wrapper that reports its child's painted bounds.
///
/// Use it as the target of a flyout or menu: measure the trigger element, store
/// the bounds, then pass them to `Flyout::target` or `MenuFlyout::target`.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _trigger = BoundsTracker::new(|_bounds, _, _| {})
///     .child(Button::new("menu", "Open menu"));
/// ```
#[derive(IntoElement)]
pub struct BoundsTracker {
    on_bounds: BoundsHandler,
    children: Vec<AnyElement>,
}

impl BoundsTracker {
    /// Creates a tracker that reports its child's bounds after prepaint.
    ///
    /// The handler runs after each prepaint; compare with the stored bounds
    /// before triggering state updates to avoid redundant work.
    pub fn new(handler: impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static) -> Self {
        Self {
            on_bounds: Rc::new(handler),
            children: Vec::new(),
        }
    }

    /// Adds the element whose bounds are measured.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.children.push(child.into_any_element());
        self
    }
}

impl RenderOnce for BoundsTracker {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self {
            on_bounds,
            children,
        } = self;
        div()
            .on_children_prepainted(move |bounds: Vec<Bounds<Pixels>>, window, cx| {
                if let Some(bounds) = first_bounds(&bounds) {
                    on_bounds(bounds, window, cx);
                }
            })
            .children(children)
    }
}

fn first_bounds(bounds: &[Bounds<Pixels>]) -> Option<Bounds<Pixels>> {
    bounds.first().copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px, size};

    #[test]
    fn first_bounds_returns_the_measured_child_bounds() {
        let bounds = Bounds::new(point(px(4.), px(8.)), size(px(120.), px(32.)));
        assert_eq!(first_bounds(&[bounds]), Some(bounds));
        assert_eq!(first_bounds(&[]), None);
    }

    #[test]
    fn tracker_stores_the_handler_and_child() {
        let tracker = BoundsTracker::new(|_, _, _| {}).child(div());
        assert_eq!(tracker.children.len(), 1);
    }
}
