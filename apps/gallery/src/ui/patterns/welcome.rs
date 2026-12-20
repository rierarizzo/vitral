//! Welcome hero pattern for the Gallery home page.

use gpui::{Context, IntoElement, div, linear_color_stop, linear_gradient, prelude::*, px};
use vitral_ui::prelude::*;
use vitral_ui::theme;

use crate::application::Gallery;
use crate::domain::Page;

pub(crate) fn welcome(theme: &Theme, cx: &mut Context<Gallery>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(spacing::L)
        .p(spacing::XXL)
        .rounded(radius::OVERLAY)
        .border_1()
        .border_color(theme.line_strong)
        .bg(linear_gradient(
            115.,
            linear_color_stop(theme.card, 0.),
            linear_color_stop(theme::blend(theme.card, theme::refraction(theme), 0.10), 1.),
        ))
        .child(
            TextBlock::new("Bienvenido a Vitral Gallery")
                .variant(TextVariant::TitleLarge)
                .display_font(),
        )
        .child(
            TextBlock::new("Explora los controles de Vitral UI, los tokens que los sostienen y las decisiones de diseño detrás de cada estado. Todo se ejecuta con GPUI sobre Windows.")
                .color(TextColor::Muted)
                .max_w(px(640.)),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(spacing::S)
                .child(
                    Button::new("welcome-controls", "Explorar controles")
                        .variant(ButtonVariant::Accent)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.show_page(Page::AllControls, window, cx);
                        })),
                )
                .child(
                    Button::new("welcome-design", "Ver fundamentos")
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.show_page(Page::Design, window, cx);
                        })),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(spacing::S)
                .child(InfoBadge::new("Fluent 2"))
                .child(InfoBadge::new("Windows 11"))
                .child(InfoBadge::new("GPUI 0.3")),
        )
}
