//! A small label: a count, a state, a keyword.

use gpui::{
    FontWeight, IntoElement, ParentElement, RenderOnce, Rgba, SharedString, StyleRefinement,
    Styled, Window, div, prelude::*, px,
};

use crate::radius;
use crate::spacing;
use crate::theme::{self, Theme, TypeScale};

/// How an [`InfoBadge`] reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InfoBadgeVariant {
    #[default]
    Neutral,
    Accent,
    Danger,
    Success,
}

/// A small label.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _badge = InfoBadge::new("3").variant(InfoBadgeVariant::Accent);
/// ```
#[derive(IntoElement)]
pub struct InfoBadge {
    label: SharedString,
    variant: InfoBadgeVariant,
    refine: StyleRefinement,
}

impl InfoBadge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            variant: InfoBadgeVariant::default(),
            refine: StyleRefinement::default(),
        }
    }

    pub fn variant(mut self, variant: InfoBadgeVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl Styled for InfoBadge {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for InfoBadge {
    fn render(self, _window: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
        let theme = Theme::global(cx);
        let (text, base) = match self.variant {
            InfoBadgeVariant::Neutral => (theme.text_muted, theme.text_muted),
            InfoBadgeVariant::Accent => (theme.accent, theme.accent),
            InfoBadgeVariant::Danger => (theme.danger_text, theme.danger_text),
            InfoBadgeVariant::Success => (theme.success, theme.success),
        };
        let fill = match self.variant {
            InfoBadgeVariant::Accent => theme::accent_soft(theme),
            _ => Rgba { a: 0.12, ..base },
        };

        let mut badge = div()
            .flex_none()
            .h(px(22.))
            .px(spacing::S)
            .flex()
            .items_center()
            .rounded(radius::PILL)
            .bg(fill)
            .text_caption()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(text)
            .child(self.label);

        badge.style().refine(&self.refine);
        badge
    }
}
