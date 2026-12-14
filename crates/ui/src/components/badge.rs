//! A small label: a count, a state, a keyword.

use gpui::{
    FontWeight, IntoElement, ParentElement, RenderOnce, Rgba, SharedString, StyleRefinement,
    Styled, Window, div, prelude::*, px,
};

use crate::theme::{self, Theme};

/// How a [`Badge`] reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    #[default]
    Neutral,
    Accent,
    Danger,
    Success,
}

/// A small label.
#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    variant: BadgeVariant,
    refine: StyleRefinement,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: BadgeVariant::default(),
            refine: StyleRefinement::default(),
        }
    }

    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl Styled for Badge {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
        let theme = Theme::global(cx);
        let (text, base) = match self.variant {
            BadgeVariant::Neutral => (theme.text_muted, theme.text_muted),
            BadgeVariant::Accent => (theme.accent, theme.accent),
            BadgeVariant::Danger => (theme.danger_text, theme.danger_text),
            BadgeVariant::Success => (theme.success, theme.success),
        };
        let fill = match self.variant {
            BadgeVariant::Accent => theme::accent_soft(theme),
            _ => Rgba { a: 0.12, ..base },
        };

        let mut badge = div()
            .flex_none()
            .h(px(22.))
            .px(px(9.))
            .flex()
            .items_center()
            .rounded(px(999.))
            .bg(fill)
            .text_size(px(11.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(text)
            .child(self.label);

        badge.style().refine(&self.refine);
        badge
    }
}
