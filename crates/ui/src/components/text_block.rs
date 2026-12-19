//! A read-only text element with the Windows type ramp and semantic colors.

use gpui::{
    App, ElementId, IntoElement, RenderOnce, Rgba, SharedString, StyleRefinement, Styled, Text,
    Window, div, prelude::*,
};

use crate::theme::{Theme, TypeScale as _};

/// The type-ramp style of a [`TextBlock`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextVariant {
    /// 12 / 16 regular. Secondary labels and annotations.
    Caption,
    /// 14 / 20 regular. Default UI and content text.
    #[default]
    Body,
    /// 14 / 20 semibold. Emphasized labels and row titles.
    BodyStrong,
    /// 18 / 24 regular. Lead paragraphs and small headers.
    BodyLarge,
    /// 20 / 28 semibold. Section headers.
    Subtitle,
    /// 28 / 36 semibold. Page titles.
    Title,
    /// 40 / 52 semibold. Hero statements.
    TitleLarge,
}

/// A semantic color from the active [`Theme`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextColor {
    /// Primary text (`theme.text`).
    #[default]
    Primary,
    /// Secondary text (`theme.text_muted`).
    Muted,
    /// Tertiary text (`theme.text_subtle`).
    Subtle,
    /// Disabled text (`theme.text_disabled`).
    Disabled,
    /// Accent-colored text (`theme.accent`).
    Accent,
}

impl TextColor {
    /// Resolves the token against a theme.
    pub fn resolve(self, theme: &Theme) -> Rgba {
        match self {
            Self::Primary => theme.text,
            Self::Muted => theme.text_muted,
            Self::Subtle => theme.text_subtle,
            Self::Disabled => theme.text_disabled,
            Self::Accent => theme.accent,
        }
    }
}

/// A read-only run of text, like WinUI's `TextBlock`.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _text = TextBlock::new("3:42")
///     .variant(TextVariant::Caption)
///     .color(TextColor::Muted);
/// ```
#[derive(IntoElement)]
pub struct TextBlock {
    content: SharedString,
    variant: TextVariant,
    color: TextColor,
    wrap: bool,
    refine: StyleRefinement,
}

impl TextBlock {
    /// Creates a body block in the primary text color.
    pub fn new(content: impl Into<SharedString>) -> Self {
        Self {
            content: content.into(),
            variant: TextVariant::Body,
            color: TextColor::Primary,
            wrap: true,
            refine: StyleRefinement::default(),
        }
    }

    /// Selects a style from the Windows type ramp.
    pub fn variant(mut self, variant: TextVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Selects a semantic color token.
    pub fn color(mut self, color: TextColor) -> Self {
        self.color = color;
        self
    }

    /// Wraps long lines within the available width (`true` by default).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }
}

impl Styled for TextBlock {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for TextBlock {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            content,
            variant,
            color,
            wrap,
            refine,
        } = self;
        let text_color = color.resolve(&theme);
        let text_id = ElementId::Name(format!("text-block:{content}").into());
        let mut text = div()
            .text_color(text_color)
            .child(Text::new(text_id, content));
        text = match variant {
            TextVariant::Caption => text.text_caption(),
            TextVariant::Body => text.text_body(),
            TextVariant::BodyStrong => text.text_body_strong(),
            TextVariant::BodyLarge => text.text_body_large(),
            TextVariant::Subtitle => text.text_subtitle(),
            TextVariant::Title => text.text_title(),
            TextVariant::TitleLarge => text.text_title_large(),
        };
        let mut text = if wrap {
            text.whitespace_normal()
        } else {
            text.whitespace_nowrap()
        };
        text.style().refine(&refine);
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_block_stores_its_builders() {
        let text = TextBlock::new("3:42");
        assert_eq!(text.content.as_ref(), "3:42");
        assert_eq!(text.variant, TextVariant::Body);
        assert_eq!(text.color, TextColor::Primary);
        assert!(text.wrap);

        let text = TextBlock::new("Duration")
            .variant(TextVariant::Caption)
            .color(TextColor::Muted)
            .wrap(false);
        assert_eq!(text.variant, TextVariant::Caption);
        assert_eq!(text.color, TextColor::Muted);
        assert!(!text.wrap);

        let sized = TextBlock::new("Long label").flex_1().min_w_0();
        assert_eq!(sized.content.as_ref(), "Long label");
    }

    #[test]
    fn text_colors_resolve_against_the_theme() {
        let theme = Theme::dark();
        assert_eq!(TextColor::Primary.resolve(&theme), theme.text);
        assert_eq!(TextColor::Muted.resolve(&theme), theme.text_muted);
        assert_eq!(TextColor::Subtle.resolve(&theme), theme.text_subtle);
        assert_eq!(TextColor::Disabled.resolve(&theme), theme.text_disabled);
        assert_eq!(TextColor::Accent.resolve(&theme), theme.accent);
    }
}
