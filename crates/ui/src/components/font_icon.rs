//! A glyph from Segoe Fluent Icons, the icon font WinUI 3 and Windows 11 ship.
//!
//! It mirrors WinUI's `FontIcon`: the glyph inherits the text color of its parent, so a
//! button's hover color reaches it.

use gpui::{IntoElement, Pixels, RenderOnce, SharedString, Window, div, prelude::*, px};

/// WinUI 3's symbol font, installed with Windows 11.
pub const SYMBOL_FONT: &str = "Segoe Fluent Icons";

/// A symbol from Segoe Fluent Icons, sized like WinUI's `FontIcon`.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _icon = FontIcon::new("\u{E80F}");
/// ```
#[derive(IntoElement)]
pub struct FontIcon {
    glyph: SharedString,
    size: Pixels,
}

impl FontIcon {
    pub fn new(glyph: impl Into<SharedString>) -> Self {
        Self {
            glyph: glyph.into(),
            size: px(16.),
        }
    }

    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for FontIcon {
    fn render(self, _window: &mut Window, _cx: &mut gpui::App) -> impl IntoElement {
        div()
            .flex_none()
            .font_family(SYMBOL_FONT)
            .text_size(self.size)
            .child(self.glyph)
    }
}
