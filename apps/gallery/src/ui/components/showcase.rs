//! Small presentation widgets used by the design and about pages.

use gpui::{FontWeight, IntoElement, ParentElement, Styled, div, px};
use vitral_ui::prelude::*;
use vitral_ui::theme::Theme;

pub(crate) fn principle(
    _theme: &Theme,
    index: &'static str,
    title: &'static str,
    body: &'static str,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(spacing::S_NUDGE)
        .flex_1()
        .min_w(px(220.))
        .child(
            TextBlock::new(index)
                .variant(TextVariant::Caption)
                .color(TextColor::Accent),
        )
        .child(TextBlock::new(title).variant(TextVariant::BodyStrong))
        .child(TextBlock::new(body).color(TextColor::Muted))
}

pub(crate) fn progress_row(
    _theme: &Theme,
    id: &'static str,
    label: &'static str,
    value: f32,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(spacing::S_NUDGE)
        .child(
            StackPanel::horizontal()
                .justify_between()
                .child(
                    TextBlock::new(label)
                        .variant(TextVariant::Caption)
                        .color(TextColor::Muted),
                )
                .child(
                    TextBlock::new(format!("{}%", (value * 100.).round() as i32))
                        .variant(TextVariant::Caption)
                        .color(TextColor::Muted),
                ),
        )
        .child(ProgressBar::new(id, value))
}

pub(crate) fn swatch(theme: &Theme, name: &'static str, color: gpui::Rgba) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(spacing::S_NUDGE)
        .w(px(120.))
        .child(
            div()
                .h(px(48.))
                .rounded(radius::OVERLAY)
                .bg(color)
                .border_1()
                .border_color(theme.line),
        )
        .child(TextBlock::new(name).variant(TextVariant::Caption))
}

pub(crate) fn radius_sample(
    theme: &Theme,
    label: &'static str,
    radius: gpui::Pixels,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(spacing::S_NUDGE)
        .child(
            div()
                .size(px(56.))
                .rounded(radius)
                .bg(theme.wash_strong)
                .border_1()
                .border_color(theme.line_strong),
        )
        .child(
            TextBlock::new(label)
                .variant(TextVariant::Caption)
                .color(TextColor::Muted),
        )
}

pub(crate) fn type_row(
    _theme: &Theme,
    label: &'static str,
    size: f32,
    weight: FontWeight,
    display: bool,
) -> impl IntoElement {
    let sample = div()
        .text_size(px(size))
        .font_weight(weight)
        .child("Vitral");
    div()
        .flex()
        .items_baseline()
        .gap(spacing::M)
        .child(if display {
            sample.display_font().into_any_element()
        } else {
            sample.into_any_element()
        })
        .child(
            TextBlock::new(label)
                .variant(TextVariant::Caption)
                .color(TextColor::Subtle),
        )
}

pub(crate) fn light_sample(
    theme: &Theme,
    label: &'static str,
    color: gpui::Rgba,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(spacing::S_NUDGE)
        .w(px(150.))
        .child(
            div()
                .h(px(64.))
                .rounded(radius::OVERLAY)
                .bg(color)
                .border_1()
                .border_color(theme.line),
        )
        .child(TextBlock::new(label).variant(TextVariant::Caption))
}
