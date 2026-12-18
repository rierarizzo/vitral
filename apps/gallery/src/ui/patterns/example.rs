//! Sample card pattern used by every control page.

use gpui::{IntoElement, div, prelude::*};
use vitral_ui::prelude::*;

use vitral_ui::theme::Theme;

pub(crate) fn example(
    _theme: &Theme,
    title: &'static str,
    content: impl IntoElement,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(spacing::S)
        .w_full()
        .child(TextBlock::new(title).variant(TextVariant::BodyStrong))
        .child(Border::new().w_full().child(content))
}
