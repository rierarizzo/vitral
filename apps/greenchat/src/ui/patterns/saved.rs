//! Saved screen for GreenChat.

use gpui::{AnyElement, Context, FontWeight, ParentElement, Styled, div, px};
use vitral_ui::prelude::*;
use vitral_ui::theme::Theme;

use crate::application::controller::GreenChat;
use crate::infrastructure::theme::GreenChatColors;
use crate::ui::patterns::chrome::section_title;

impl GreenChat {
    pub(crate) fn render_saved(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *theme;
        let colors = *colors;
        let saved = [
            (
                "\u{E8BD}",
                "«Moodboard final · jade, arena y coral»",
                "Diseño · Lanzamiento · guardado hoy",
                Some("Diseño"),
            ),
            (
                "\u{E734}",
                "«Diseñar también es quitar lo que sobra.»",
                "Mateo Rivas · guardado ayer",
                Some("Cita"),
            ),
            (
                "\u{E91B}",
                "«Café de especialidad · Malasaña»",
                "Sofía Herrera · guardado ayer",
                Some("Foto"),
            ),
            (
                "\u{E787}",
                "Comida familiar · domingo a las 13:00",
                "Familia ❤️ · guardado ayer",
                None,
            ),
        ];
        let mut items = div().flex().flex_col().gap(spacing::M);
        for (glyph, title, subtitle, tag) in saved {
            let mut row = Border::new()
                .surface(Surface::Card)
                .padding(Space::None)
                .gap(px(0.))
                .px(spacing::XL)
                .py(spacing::L)
                .flex_row()
                .items_center()
                .gap(spacing::L)
                .child(
                    div()
                        .flex_none()
                        .size(px(46.))
                        .rounded(radius::OVERLAY)
                        .bg(colors.brand_soft_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(colors.brand_soft_fg)
                        .child(FontIcon::new(glyph).size(px(18.))),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap(spacing::XXS)
                        .child(
                            div()
                                .text_body()
                                .font_weight(FontWeight::SEMIBOLD)
                                .whitespace_normal()
                                .child(title),
                        )
                        .child(
                            TextBlock::new(subtitle)
                                .variant(TextVariant::Caption)
                                .color(TextColor::Muted),
                        ),
                );
            if let Some(tag) = tag {
                row = row.child(
                    div()
                        .flex_none()
                        .px(spacing::S)
                        .py(spacing::XS)
                        .rounded(radius::PILL)
                        .bg(theme.wash_strong)
                        .text_caption()
                        .text_color(theme.text_muted)
                        .child(tag),
                );
            }
            items = items.child(row);
        }

        let content = div()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(984.))
            .mx_auto()
            .gap(spacing::L)
            .px(spacing::XXXL)
            .pt(spacing::XXL)
            .pb(spacing::XXXL)
            .child(PageHeader::new("Guardados").description("Mensajes y momentos que quieres tener a mano."))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(spacing::L)
                    .p(spacing::XL)
                    .rounded(radius::OVERLAY)
                    .bg(colors.brand_soft_bg)
                    .child(
                        div()
                            .flex_none()
                            .size(px(42.))
                            .rounded(radius::PILL)
                            .bg(colors.conversation_bg)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(colors.brand_soft_fg)
                            .child(FontIcon::new("\u{E734}").size(px(18.))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap(spacing::XXS)
                            .text_color(colors.brand_soft_fg)
                            .child(
                                div()
                                    .text_body()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Tu rincón tranquilo"),
                            )
                            .child(
                                div()
                                    .text_body()
                                    .opacity(0.86)
                                    .whitespace_normal()
                                    .child("Aquí reunimos los mensajes que guardas para volver a ellos cuando quieras. Estos son ejemplos de esta sesión."),
                            ),
                    ),
            )
            .child(div().mt(spacing::XS).child(section_title("Guardado recientemente")))
            .child(items)
            .child(
                TextBlock::new("Los elementos guardados son datos de ejemplo y no se sincronizan.").variant(TextVariant::Caption).color(TextColor::Subtle).text_align(gpui::TextAlign::Center),
            );
        self.render_page_scroll(&theme, cx, content)
    }
}
