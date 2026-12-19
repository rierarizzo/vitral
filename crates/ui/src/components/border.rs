//! A themed surface container, like WinUI's `Border`.

use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, Rgba, StyleRefinement, Styled, Window,
    div, prelude::*,
};

use crate::radius;
use crate::spacing::{self, Space};
use crate::theme::{self, Theme};

/// The themed fill and hairline of a [`Border`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Surface {
    /// Card surface: `theme.card` with `theme.line_strong`.
    #[default]
    Card,
    /// Page layer: `theme.layer` with `theme.line`.
    Layer,
    /// Subtle wash: `theme.wash` with `theme.line`.
    Subtle,
    /// Transparent surface with a hairline border.
    Outline,
    /// Accent-tinted callout: the accent wash with an accent border.
    Accent,
}

impl Surface {
    fn colors(self, theme: &Theme) -> (Rgba, Rgba) {
        match self {
            Self::Card => (theme.card, theme.line_strong),
            Self::Layer => (theme.layer, theme.line),
            Self::Subtle => (theme.wash, theme.line),
            Self::Outline => (theme.surface, theme.line_strong),
            Self::Accent => (theme::accent_soft(theme), theme.accent),
        }
    }
}

/// Corner radius choices from the Windows 11 radius tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CornerRadius {
    /// `radius::CONTROL` (4 px) for controls and bars.
    Control,
    /// `radius::OVERLAY` (8 px) for cards, panels and flyouts.
    #[default]
    Overlay,
    /// `radius::PILL` for circles and pills.
    Pill,
}

impl CornerRadius {
    fn resolve(self) -> gpui::Pixels {
        match self {
            Self::Control => radius::CONTROL,
            Self::Overlay => radius::OVERLAY,
            Self::Pill => radius::PILL,
        }
    }
}

/// A themed bordered surface with padding, like WinUI's `Border`.
///
/// Fill, border and radius come from closed semantic choices so app code never
/// needs raw colors or pixel values. `Styled` is available for layout sizing
/// (`.w_full()`, `.flex_1()`).
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _panel = Border::new()
///     .surface(Surface::Subtle)
///     .padding(Space::L)
///     .child(TextBlock::new("Status"));
/// ```
#[derive(IntoElement)]
pub struct Border {
    surface: Surface,
    corner: CornerRadius,
    padding: Space,
    children: Vec<AnyElement>,
    refine: StyleRefinement,
}

impl Border {
    /// Creates a card-colored panel with overlay corners and `L` padding.
    pub fn new() -> Self {
        Self {
            surface: Surface::default(),
            corner: CornerRadius::default(),
            padding: Space::L,
            children: Vec::new(),
            refine: StyleRefinement::default(),
        }
    }

    /// Selects the surface fill and hairline border.
    pub fn surface(mut self, surface: Surface) -> Self {
        self.surface = surface;
        self
    }

    /// Selects the corner radius token.
    pub fn corner(mut self, corner: CornerRadius) -> Self {
        self.corner = corner;
        self
    }

    /// Sets the inner padding on all sides.
    pub fn padding(mut self, padding: Space) -> Self {
        self.padding = padding;
        self
    }
}

impl Default for Border {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Border {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl ParentElement for Border {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Border {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let (background, border) = self.surface.colors(&theme);
        let mut panel = div()
            .flex()
            .flex_col()
            .gap(spacing::M)
            .p(gpui::Pixels::from(self.padding))
            .rounded(self.corner.resolve())
            .bg(background)
            .border_1()
            .border_color(border)
            .children(self.children);
        panel.style().refine(&self.refine);
        panel
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn border_stores_its_builders() {
        let border = Border::new();
        assert_eq!(border.surface, Surface::Card);
        assert_eq!(border.corner, CornerRadius::Overlay);
        assert_eq!(border.padding, Space::L);
        assert!(border.children.is_empty());

        let border = Border::new()
            .surface(Surface::Outline)
            .corner(CornerRadius::Control)
            .padding(Space::S);
        assert_eq!(border.surface, Surface::Outline);
        assert_eq!(border.corner, CornerRadius::Control);
        assert_eq!(border.padding, Space::S);
    }

    #[test]
    fn surfaces_map_to_theme_tokens() {
        let theme = Theme::light();
        assert_eq!(
            Surface::Card.colors(&theme),
            (theme.card, theme.line_strong)
        );
        assert_eq!(Surface::Layer.colors(&theme), (theme.layer, theme.line));
        assert_eq!(Surface::Subtle.colors(&theme), (theme.wash, theme.line));
        assert_eq!(
            Surface::Outline.colors(&theme),
            (theme.surface, theme.line_strong)
        );
        assert_eq!(
            Surface::Accent.colors(&theme),
            (theme::accent_soft(&theme), theme.accent)
        );
    }

    #[test]
    fn corners_map_to_radius_tokens() {
        assert_eq!(CornerRadius::Control.resolve(), radius::CONTROL);
        assert_eq!(CornerRadius::Overlay.resolve(), radius::OVERLAY);
        assert_eq!(CornerRadius::Pill.resolve(), radius::PILL);
    }
}
