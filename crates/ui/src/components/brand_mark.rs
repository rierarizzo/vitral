//! Vitral's four-pane glass mark.

use gpui::{IntoElement, ParentElement, RenderOnce, Rgba, Window, div, prelude::*, px};

use crate::spacing;
use crate::theme::{self, Theme};

/// Vitral's brand mark: four panes of glass in the theme's copper accent and
/// refracted teal.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _mark = BrandMark::new();
/// ```
#[derive(Default, IntoElement)]
pub struct BrandMark;

impl BrandMark {
    pub fn new() -> Self {
        Self
    }
}

impl RenderOnce for BrandMark {
    fn render(self, _window: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
        let theme = Theme::global(cx);
        let refracted = theme::refraction(theme);
        let pane = |color: Rgba| div().size(px(8.)).rounded(px(2.)).bg(color);

        div()
            .size(px(18.))
            .flex_none()
            .flex()
            .flex_wrap()
            .gap(spacing::XXS)
            .child(pane(theme.accent))
            .child(pane(Rgba {
                a: 0.55,
                ..refracted
            }))
            .child(pane(Rgba {
                a: 0.45,
                ..theme.accent
            }))
            .child(pane(refracted))
    }
}
