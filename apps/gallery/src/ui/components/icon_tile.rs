//! Icon tile used by the FontIcon gallery sample.

use gpui::{IntoElement, div, prelude::*, px};
use vitral_ui::prelude::*;
use vitral_ui::theme::Theme;

pub(crate) fn icon_tile(
    theme: &Theme,
    glyph: &'static str,
    name: &'static str,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(spacing::S_NUDGE)
        .w(px(96.))
        .child(
            div()
                .size(px(44.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(radius::OVERLAY)
                .bg(theme.wash_strong)
                .child(FontIcon::new(glyph).size(px(20.))),
        )
        .child(
            TextBlock::new(name)
                .variant(TextVariant::Caption)
                .color(TextColor::Subtle),
        )
}
