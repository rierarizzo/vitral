//! A glyph from Segoe MDL2 Assets, the icon font Windows ships.
//!
//! It mirrors WinUI's `FontIcon`: the glyph inherits the text color of its parent, so a
//! button's hover color reaches it.

use gpui::{IntoElement, Pixels, RenderOnce, SharedString, Window, div, prelude::*, px};

/// The icon font Windows 10 and 11 ship, which has the Fluent/MDL2 symbol set.
pub const SYMBOL_FONT: &str = "Segoe MDL2 Assets";

/// A symbol from [`SYMBOL_FONT`], sized like WinUI's `FontIcon`.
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
