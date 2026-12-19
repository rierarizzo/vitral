//! A titled group of settings cards.

use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Window, div,
    prelude::*,
};

use crate::spacing::{self, Space};
use crate::theme::TypeScale as _;

/// A settings section: a body-strong heading above one or more `SettingsCard`s.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _group = SettingsGroup::new("Appearance").child(
///     SettingsCard::new("theme")
///         .title("App theme")
///         .description("Follow Windows or choose Light or Dark.")
///         .control(TextBlock::new("System")),
/// );
/// ```
#[derive(IntoElement)]
pub struct SettingsGroup {
    title: SharedString,
    children: Vec<AnyElement>,
}

impl SettingsGroup {
    /// Creates a group with its heading.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            children: Vec::new(),
        }
    }
}

impl ParentElement for SettingsGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SettingsGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap(gpui::Pixels::from(Space::S))
            .w_full()
            .child(
                div()
                    .text_body()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.title),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::S)
                    .w_full()
                    .children(self.children),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_group_stores_its_title() {
        let group = SettingsGroup::new("Appearance");
        assert_eq!(group.title.as_ref(), "Appearance");
        assert!(group.children.is_empty());
    }
}
