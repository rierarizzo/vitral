//! A titled section with optional description and trailing action.

use gpui::{
    AnyElement, App, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString,
    Text, Window, div, prelude::*,
};

use crate::spacing::{self, Space};
use crate::theme::{Theme, TypeScale as _};

/// A content section: header row (title, optional description, optional
/// action) kept closer to its content than to the previous section.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _section = Section::new("Recent")
///     .description("Items you opened last.")
///     .action(Button::new("clear", "Clear"))
///     .child(Card::new().child(TextBlock::new("Nothing yet.")));
/// ```
#[derive(IntoElement)]
pub struct Section {
    title: SharedString,
    description: Option<SharedString>,
    action: Option<AnyElement>,
    children: Vec<AnyElement>,
}

impl Section {
    /// Creates a section with its title.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            action: None,
            children: Vec::new(),
        }
    }

    /// A muted line under the section title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A trailing control aligned with the section title.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl ParentElement for Section {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Section {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let title_id = ElementId::Name(format!("section-title:{}", self.title).into());
        let description_id = self.description.as_ref().map(|description| {
            ElementId::Name(format!("section-description:{description}").into())
        });
        let heading = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(gpui::Pixels::from(Space::Xs))
            .child(
                div()
                    .text_body_large()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(Text::new(title_id, self.title)),
            )
            .children(self.description.map(|description| {
                div()
                    .text_body()
                    .text_color(theme.text_muted)
                    .child(Text::new(
                        description_id
                            .unwrap_or_else(|| ElementId::Name("section-description".into())),
                        description,
                    ))
            }));
        let header = div()
            .flex()
            .items_center()
            .gap(spacing::M)
            .w_full()
            .child(heading)
            .children(self.action.map(|action| div().flex_none().child(action)));

        div()
            .flex()
            .flex_col()
            .gap(gpui::Pixels::from(Space::S))
            .w_full()
            .child(header)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M)
                    .w_full()
                    .children(self.children),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Pixels;

    #[test]
    fn section_stores_its_builders() {
        let section = Section::new("Recent").description("Opened this week.");
        assert_eq!(section.title.as_ref(), "Recent");
        assert_eq!(section.description.as_deref(), Some("Opened this week."));
        assert!(section.action.is_none());
        assert!(section.children.is_empty());
    }

    #[test]
    fn section_defaults_match_the_spacing_ramp() {
        assert_eq!(Pixels::from(Space::S), spacing::S);
        assert_eq!(Pixels::from(Space::Xs), spacing::XS);
    }
}
