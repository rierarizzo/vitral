//! An anchored flyout with arbitrary content, like WinUI's `Flyout`.

use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Bounds, ElementId, IntoElement, MouseButton, Pixels, Point,
    RenderOnce, StyleRefinement, Styled, Window, div, point, prelude::*, px,
};

use crate::primitives::Popup;
use crate::radius;
use crate::theme::{self, Elevation, Theme, TypeScale};

/// Where a flyout sits relative to its anchor point.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FlyoutPlacementMode {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
    TopEdgeAlignedLeft,
    TopEdgeAlignedRight,
    BottomEdgeAlignedLeft,
    BottomEdgeAlignedRight,
    LeftEdgeAlignedTop,
    LeftEdgeAlignedBottom,
    RightEdgeAlignedTop,
    RightEdgeAlignedBottom,
}

impl FlyoutPlacementMode {
    fn target_corner(self) -> Anchor {
        match self {
            Self::Top | Self::TopEdgeAlignedLeft | Self::Left | Self::LeftEdgeAlignedTop => {
                Anchor::TopLeft
            }
            Self::TopEdgeAlignedRight | Self::Right | Self::RightEdgeAlignedTop => Anchor::TopRight,
            Self::Bottom | Self::BottomEdgeAlignedLeft | Self::LeftEdgeAlignedBottom => {
                Anchor::BottomLeft
            }
            Self::BottomEdgeAlignedRight | Self::RightEdgeAlignedBottom => Anchor::BottomRight,
        }
    }

    /// The GPUI anchor and offset used to place the flyout.
    pub(crate) fn anchor_and_offset(self) -> (Anchor, Point<Pixels>) {
        match self {
            Self::Top | Self::TopEdgeAlignedLeft => (Anchor::BottomLeft, point(px(0.), px(-6.))),
            Self::TopEdgeAlignedRight => (Anchor::BottomRight, point(px(0.), px(-6.))),
            Self::Bottom | Self::BottomEdgeAlignedLeft => (Anchor::TopLeft, point(px(0.), px(6.))),
            Self::BottomEdgeAlignedRight => (Anchor::TopRight, point(px(0.), px(6.))),
            Self::Left | Self::LeftEdgeAlignedTop => (Anchor::TopRight, point(px(-6.), px(0.))),
            Self::LeftEdgeAlignedBottom => (Anchor::BottomRight, point(px(-6.), px(0.))),
            Self::Right | Self::RightEdgeAlignedTop => (Anchor::TopLeft, point(px(6.), px(0.))),
            Self::RightEdgeAlignedBottom => (Anchor::BottomLeft, point(px(6.), px(0.))),
        }
    }
}

/// What a flyout runs when the user clicks outside it.
pub type FlyoutDismissHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A controlled flyout painted above the window.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _flyout = Flyout::new("filters")
///     .open(false)
///     .content(TextBlock::new("Filters"))
///     .on_dismiss(|_, _| {});
/// ```
#[derive(IntoElement)]
pub struct Flyout {
    id: ElementId,
    open: bool,
    at: Point<Pixels>,
    target: Option<Bounds<Pixels>>,
    placement: FlyoutPlacementMode,
    offset: Option<Point<Pixels>>,
    width: Option<Pixels>,
    content: Option<AnyElement>,
    on_dismiss: Option<FlyoutDismissHandler>,
    refine: StyleRefinement,
}

impl Flyout {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            at: point(px(0.), px(0.)),
            target: None,
            placement: FlyoutPlacementMode::default(),
            offset: None,
            width: None,
            content: None,
            on_dismiss: None,
            refine: StyleRefinement::default(),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn at(mut self, at: Point<Pixels>) -> Self {
        self.at = at;
        self
    }

    /// Anchors the flyout to an element's bounds for the active placement; the
    /// opposite side is used automatically when the preferred one overflows.
    pub fn target(mut self, target: Bounds<Pixels>) -> Self {
        self.target = Some(target);
        self
    }

    pub fn placement(mut self, placement: FlyoutPlacementMode) -> Self {
        self.placement = placement;
        self
    }

    pub fn offset(mut self, offset: Point<Pixels>) -> Self {
        self.offset = Some(offset);
        self
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    pub fn on_dismiss(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

impl Styled for Flyout {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for Flyout {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            open,
            at,
            target,
            placement,
            offset,
            width,
            content,
            on_dismiss,
            refine,
        } = self;
        let (anchor, default_offset) = placement.anchor_and_offset();
        let offset = offset.unwrap_or(default_offset);
        let mut surface = div()
            .rounded(radius::OVERLAY)
            .border_1()
            .border_color(theme.line_strong)
            .bg(theme.overlay)
            .shadow(theme::elevation_shadow(&theme, Elevation::Overlay))
            .text_color(theme.text)
            .text_body()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        if let Some(width) = width {
            surface = surface.w(width);
        }
        surface = surface.children(content);
        surface.style().refine(&refine);

        let mut popup = Popup::new((id, "flyout"))
            .open(open)
            .anchor(anchor)
            .offset(offset)
            .content(surface);
        popup = if let Some(target) = target {
            popup.attach(target, placement.target_corner())
        } else {
            popup.at(at)
        };
        if let Some(handler) = on_dismiss {
            popup = popup.on_dismiss(move |window, cx| handler(window, cx));
        }
        popup.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placement_maps_to_the_expected_target_corner() {
        assert_eq!(
            FlyoutPlacementMode::TopEdgeAlignedRight.target_corner(),
            Anchor::TopRight
        );
        assert_eq!(
            FlyoutPlacementMode::BottomEdgeAlignedRight.target_corner(),
            Anchor::BottomRight
        );
        assert_eq!(
            FlyoutPlacementMode::LeftEdgeAlignedTop.target_corner(),
            Anchor::TopLeft
        );
        assert_eq!(
            FlyoutPlacementMode::RightEdgeAlignedBottom.target_corner(),
            Anchor::BottomRight
        );
    }

    #[test]
    fn placement_maps_to_the_expected_corner() {
        assert_eq!(
            FlyoutPlacementMode::BottomEdgeAlignedRight.anchor_and_offset(),
            (Anchor::TopRight, point(px(0.), px(6.)))
        );
        assert_eq!(
            FlyoutPlacementMode::TopEdgeAlignedLeft.anchor_and_offset(),
            (Anchor::BottomLeft, point(px(0.), px(-6.)))
        );
        assert_eq!(
            FlyoutPlacementMode::Right.anchor_and_offset(),
            (Anchor::TopLeft, point(px(6.), px(0.)))
        );
    }
}
