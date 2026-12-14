//! A round avatar with initials derived from a display name.

use gpui::{
    App, FontWeight, IntoElement, ParentElement, Pixels, RenderOnce, SharedString, StyleRefinement,
    Styled, Window, div, prelude::*, px,
};

use crate::theme::{self, Theme};

/// A circular avatar showing up to two initials.
#[derive(IntoElement)]
pub struct PersonPicture {
    display_name: SharedString,
    initials: Option<SharedString>,
    size: Pixels,
    refine: StyleRefinement,
}

impl PersonPicture {
    pub fn new(display_name: impl Into<SharedString>) -> Self {
        Self {
            display_name: display_name.into(),
            initials: None,
            size: px(40.),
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
        let mut avatar = div()
            .flex_none()
            .size(diameter)
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(999.))
            .border_1()
            .border_color(theme.line)
            .bg(theme::accent_soft(&theme))
            .text_color(theme.accent)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(text_size)
            .child(initials);
        avatar.style().refine(&self.refine);
        avatar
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
}
