//! A WinUI-style settings card: title, description and a trailing control.
//!
//! Inspired by the Windows Community Toolkit `SettingsCard` pattern; this is a
//! Vitral component composed from GPUI flex layout, not a port of a WinUI control.

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, Role, SharedString,
    StyleRefinement, Styled, Window, div, prelude::*,
};

use crate::metrics;
use crate::radius;
use crate::spacing;
use crate::theme::{Theme, TypeScale};

/// A settings row on a raised card, with an optional icon and trailing control.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _card = SettingsCard::new("window-backdrop")
///     .title("Window background")
///     .description("Follow Windows transparency settings.")
///     .control(TextBlock::new("Mica"));
/// ```
#[derive(IntoElement)]
pub struct SettingsCard {
    id: ElementId,
    title: Option<SharedString>,
    description: Option<SharedString>,
    icon: Option<AnyElement>,
    control: Option<AnyElement>,
    stacked: bool,
    refine: StyleRefinement,
}

impl SettingsCard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            description: None,
            icon: None,
            control: None,
            stacked: false,
            refine: StyleRefinement::default(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A leading icon or avatar drawn before the text.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// The control shown at the right, or below the text when stacked.
    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }

    /// Places the control below the text instead of to its right.
    pub fn stacked(mut self, stacked: bool) -> Self {
        self.stacked = stacked;
        self
    }
}

impl Styled for SettingsCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for SettingsCard {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            title,
            description,
            icon,
            control,
            stacked,
            refine,
        } = self;

        let text = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(spacing::XXS)
            .children(
                title
                    .clone()
                    .map(|title| div().text_body_strong().text_color(theme.text).child(title)),
            )
            .children(description.map(|description| {
                div()
                    .text_caption()
                    .text_color(theme.text_muted)
                    .whitespace_normal()
                    .child(description)
            }));

        let body = div()
            .flex()
            .items_center()
            .flex_1()
            .min_w_0()
            .gap(spacing::XL)
            .children(icon.map(|icon| div().flex_none().child(icon)))
            .child(text);

        let mut card = div()
            .id(id)
            .role(Role::Group)
            .p(spacing::L)
            .min_h(metrics::SETTINGS_CARD_MIN_HEIGHT)
            .rounded(radius::OVERLAY)
            .bg(theme.card)
            .border_1()
            .border_color(theme.line_strong);
        if let Some(title) = title {
            card = card.aria_label(title);
        }
        if stacked {
            card = card.flex().flex_col().gap(spacing::M).child(body);
            if let Some(control) = control {
                card = card.child(div().flex_none().child(control));
            }
        } else {
            card = card
                .flex()
                .items_center()
                .justify_between()
                .gap(spacing::L)
                .child(body);
            if let Some(control) = control {
                card = card.child(div().flex_none().child(control));
            }
        }

        card.style().refine(&refine);
        card
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_card_stores_its_builders() {
        let card = SettingsCard::new("theme")
            .title("App theme")
            .description("Choose a theme.")
            .stacked(true);
        assert_eq!(card.title, Some(SharedString::new_static("App theme")));
        assert_eq!(
            card.description,
            Some(SharedString::new_static("Choose a theme."))
        );
        assert!(card.stacked);
        assert!(card.icon.is_none());
        assert!(card.control.is_none());
    }
}
