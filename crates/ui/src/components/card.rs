//! A card: a title, an optional description and content on a raised surface.

use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, Rgba, SharedString,
    StyleRefinement, Styled, Window, div, linear_color_stop, linear_gradient, prelude::*, px,
};

use crate::radius;
use crate::spacing;
use crate::theme::{Theme, TypeScale};

/// A card.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _card = Card::new()
///     .title("Recent")
///     .description("Items you opened last.")
///     .child(TextBlock::new("Nothing yet."));
/// ```
#[derive(Default, IntoElement)]
pub struct Card {
    title: Option<SharedString>,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
    refine: StyleRefinement,
}

impl Card {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl Styled for Card {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::global(cx);
        let heading = (self.title.is_some() || self.description.is_some()).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(spacing::XXS)
                .children(self.title.map(|title| {
                    div()
                        .text_body_large()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title)
                }))
                .children(self.description.map(|description| {
                    div()
                        .text_body()
                        .text_color(theme.text_muted)
                        .child(description)
                }))
        });

        // A hairline of light along the top edge reads as glass without adding a shadow.
        let shine = div()
            .absolute()
            .top_0()
            .left(px(18.))
            .right(px(18.))
            .h(px(1.))
            .bg(linear_gradient(
                90.,
                linear_color_stop(
                    Rgba {
                        a: 0.,
                        ..theme.line_strong
                    },
                    0.,
                ),
                linear_color_stop(theme.line_strong, 1.),
            ));

        let mut card = div()
            .relative()
            .flex()
            .flex_col()
            .gap(spacing::L)
            .p(spacing::L)
            .rounded(radius::OVERLAY)
            .bg(theme.card)
            .border_1()
            .border_color(theme.line_strong)
            .child(shine)
            .children(heading)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M)
                    .children(self.children),
            );

        card.style().refine(&self.refine);
        card
    }
}
