//! Small colored pills and tags used inside GreenChat rows.

use gpui::{Div, FontWeight, Rgba, SharedString, div, prelude::*, px};
use vitral_ui::prelude::*;

use crate::infrastructure::theme::GreenChatColors;

pub(crate) fn pill(text: impl Into<SharedString>, bg: Rgba, fg: Rgba, size: f32) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .h(px(size))
        .min_w(px(size))
        .px(spacing::XS)
        .rounded(radius::PILL)
        .bg(bg)
        .text_color(fg)
        .text_size(px((size * 0.58).max(10.)))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

pub(crate) fn tech_tag(text: &str, colors: &GreenChatColors) -> Div {
    div()
        .px(spacing::S)
        .py(spacing::XXS)
        .rounded(radius::PILL)
        .bg(colors.brand_soft_bg)
        .text_caption()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(colors.brand_soft_fg)
        .child(text.to_string())
}
