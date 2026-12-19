//! App-facing layout primitives aligned with WinUI 3's layout panels.
//!
//! `StackPanel` is the one general-purpose panel apps need; proportional
//! regions are expressed with patterns (`AppShell`, `Section`) and
//! `ItemsRepeater` rather than a declarative grid or attached properties.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, Pixels, RenderOnce, StyleRefinement, Styled,
    Window, div, prelude::*, px,
};

use crate::spacing::Space;

/// A single-line stack of children, like WinUI's `StackPanel`.
///
/// The panel does not constrain children along the stacking direction; wrap
/// content in a [`crate::components::ScrollViewer`] or [`crate::patterns::Page`]
/// for scrolling.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _stack = StackPanel::vertical()
///     .spacing(Space::M)
///     .child(TextBlock::new("First"))
///     .child(TextBlock::new("Second"));
/// ```
#[derive(IntoElement)]
pub struct StackPanel {
    horizontal: bool,
    spacing: Space,
    children: Vec<AnyElement>,
    refine: StyleRefinement,
}

impl StackPanel {
    /// A vertical stack (WinUI's default `Orientation`).
    pub fn vertical() -> Self {
        Self {
            horizontal: false,
            spacing: Space::None,
            children: Vec::new(),
            refine: StyleRefinement::default(),
        }
    }

    /// A horizontal stack.
    pub fn horizontal() -> Self {
        Self {
            horizontal: true,
            ..Self::vertical()
        }
    }

    /// The gap between adjacent children.
    pub fn spacing(mut self, spacing: Space) -> Self {
        self.spacing = spacing;
        self
    }
}

impl Styled for StackPanel {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl ParentElement for StackPanel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for StackPanel {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self {
            horizontal,
            spacing,
            children,
            refine,
        } = self;
        let mut panel = div()
            .flex()
            .when(horizontal, |el| el.flex_row())
            .when(!horizontal, |el| el.flex_col())
            .gap(Pixels::from(spacing))
            .children(children);
        panel.style().refine(&refine);
        panel
    }
}

/// Windows width categories from the WinUI breakpoint guidance, in effective
/// pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeClass {
    /// Up to 640 px.
    Small,
    /// 641 to 1007 px.
    Medium,
    /// 1008 px and up.
    Large,
}

/// Classifies an app window width using the Windows breakpoints.
pub fn size_class(width: Pixels) -> SizeClass {
    if width <= px(640.) {
        SizeClass::Small
    } else if width <= px(1007.) {
        SizeClass::Medium
    } else {
        SizeClass::Large
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_panel_stores_its_builders() {
        let panel = StackPanel::horizontal().spacing(Space::M);
        assert!(panel.horizontal);
        assert_eq!(panel.spacing, Space::M);
        assert!(panel.children.is_empty());

        let vertical = StackPanel::vertical();
        assert!(!vertical.horizontal);
        assert_eq!(vertical.spacing, Space::None);
    }

    #[test]
    fn size_class_uses_the_windows_breakpoints() {
        assert_eq!(size_class(px(0.)), SizeClass::Small);
        assert_eq!(size_class(px(640.)), SizeClass::Small);
        assert_eq!(size_class(px(641.)), SizeClass::Medium);
        assert_eq!(size_class(px(1007.)), SizeClass::Medium);
        assert_eq!(size_class(px(1008.)), SizeClass::Large);
        assert_eq!(size_class(px(1920.)), SizeClass::Large);
    }
}
