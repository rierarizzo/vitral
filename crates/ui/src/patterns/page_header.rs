//! The page title and description block.

use gpui::{App, FontWeight, IntoElement, RenderOnce, SharedString, Window, div, prelude::*};

use crate::metrics;
use crate::spacing::Space;
use crate::theme::{DisplayFont as _, Theme, TypeScale as _};

/// A page title with an optional muted description, at the Windows page
/// content width.
#[derive(IntoElement)]
pub struct PageHeader {
    title: SharedString,
    description: Option<SharedString>,
}

impl PageHeader {
    /// Creates the header with its title.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
        }
    }

    /// A secondary line under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl RenderOnce for PageHeader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        div()
            .flex()
            .flex_col()
            .gap(gpui::Pixels::from(Space::S))
            .max_w(metrics::PAGE_HEADER_MAX_WIDTH)
            .child(
                div()
                    .display_font()
                    .text_title()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.title),
            )
            .children(self.description.map(|description| {
                div()
                    .text_body()
                    .text_color(theme.text_muted)
                    .child(description)
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spacing;
    use gpui::Pixels;

    #[test]
    fn page_header_stores_its_builders() {
        let header = PageHeader::new("Settings");
        assert_eq!(header.title.as_ref(), "Settings");
        assert!(header.description.is_none());

        let header = header.description("Appearance and preferences.");
        assert_eq!(
            header.description.as_deref(),
            Some("Appearance and preferences.")
        );
        assert_eq!(Pixels::from(Space::S), spacing::S);
    }
}
