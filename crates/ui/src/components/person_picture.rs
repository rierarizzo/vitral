//! A round avatar with initials derived from a display name.

use gpui::{
    App, FontWeight, IntoElement, ParentElement, Pixels, RenderOnce, SharedString, StyleRefinement,
    Styled, Window, div, prelude::*, px,
};

use crate::radius;
use crate::theme::{self, Theme};

/// A circular avatar showing up to two initials.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _avatar = PersonPicture::new("Ada Lovelace").badge_number(3);
/// ```
#[derive(IntoElement)]
pub struct PersonPicture {
    display_name: SharedString,
    initials: Option<SharedString>,
    size: Pixels,
    badge_glyph: Option<SharedString>,
    badge_number: Option<u32>,
    refine: StyleRefinement,
}

impl PersonPicture {
    pub fn new(display_name: impl Into<SharedString>) -> Self {
        Self {
            display_name: display_name.into(),
            initials: None,
            size: px(40.),
            badge_glyph: None,
            badge_number: None,
            refine: StyleRefinement::default(),
        }
    }

    pub fn initials(mut self, initials: impl Into<SharedString>) -> Self {
        self.initials = Some(initials.into());
        self
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// Draws a small glyph badge on the lower-right edge, like WinUI's `BadgeGlyph`.
    pub fn badge_glyph(mut self, glyph: impl Into<SharedString>) -> Self {
        self.badge_glyph = Some(glyph.into());
        self
    }

    /// Draws a numeric badge on the lower-right edge, like WinUI's `BadgeNumber`.
    pub fn badge_number(mut self, number: u32) -> Self {
        self.badge_number = Some(number);
        self
    }
}

impl Styled for PersonPicture {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for PersonPicture {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let initials = self
            .initials
            .unwrap_or_else(|| SharedString::from(initials_for(&self.display_name)));
        let diameter = self.size;
        let text_size = px((diameter.as_f32() * 0.36).clamp(11., 22.));
        let badge_label = self
            .badge_glyph
            .clone()
            .or_else(|| self.badge_number.map(badge_text));
        let mut avatar = div()
            .relative()
            .flex_none()
            .size(diameter)
            .flex()
            .items_center()
            .justify_center()
            .rounded(radius::PILL)
            .border_1()
            .border_color(theme.line)
            .bg(theme::accent_soft(&theme))
            .text_color(theme.accent)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(text_size)
            .child(initials);
        if let Some(label) = badge_label {
            let badge_size = px((diameter.as_f32() * 0.36).clamp(14., 20.));
            avatar = avatar.child(
                div()
                    .absolute()
                    .right(px(0.))
                    .bottom(px(0.))
                    .size(badge_size)
                    .rounded(radius::PILL)
                    .border_1()
                    .border_color(theme.segment_thumb)
                    .bg(theme.accent)
                    .text_color(theme.on_accent)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px((badge_size.as_f32() * 0.55).max(9.)))
                    .line_height(badge_size)
                    .child(label),
            );
        }
        avatar.style().refine(&self.refine);
        avatar
    }
}

fn badge_text(number: u32) -> SharedString {
    if number > 99 {
        SharedString::new_static("99+")
    } else {
        SharedString::from(number.to_string())
    }
}

fn initials_for(name: &str) -> String {
    let mut initials = String::new();
    for word in name.split_whitespace() {
        if let Some(ch) = word.chars().find(|ch| ch.is_alphanumeric()) {
            initials.extend(ch.to_uppercase());
            if initials.chars().count() == 2 {
                break;
            }
        }
    }
    if initials.is_empty() {
        initials.push('?');
    }
    initials
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_take_two_words() {
        assert_eq!(initials_for("Ada Lovelace"), "AL");
        assert_eq!(initials_for("  grace   brewster hopper "), "GB");
        assert_eq!(initials_for("Plato"), "P");
        assert_eq!(initials_for("   "), "?");
    }

    #[test]
    fn badge_numbers_cap_at_99_plus() {
        assert_eq!(badge_text(7).as_ref(), "7");
        assert_eq!(badge_text(99).as_ref(), "99");
        assert_eq!(badge_text(100).as_ref(), "99+");
    }
}
