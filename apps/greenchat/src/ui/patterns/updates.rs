//! Updates screen for GreenChat.

use gpui::{AnyElement, Context, FontWeight, ParentElement, Styled, Window, div, px};
use vitral_ui::prelude::*;
use vitral_ui::theme::Theme;

use crate::application::controller::GreenChat;
use crate::infrastructure::theme::GreenChatColors;
use crate::ui::components::avatar::avatar;
use crate::ui::components::status_card::render_status_card;
use crate::ui::patterns::chrome::section_title;

impl GreenChat {
    pub(crate) fn render_updates(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *theme;
        let colors = *colors;
        let notice = self.notice_bar("page-notice", cx);
        let updates = self.model.updates.clone();
        let user = self.model.user.clone();
        let width = window.bounds().size.width.as_f32();
        let available = (width - if self.nav_open { 220. } else { 56. } - 80.).max(0.);
        let columns = (((available + 16.) / (212. + 16.)).floor() as i32).clamp(1, 4) as u16;

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(spacing::L)
            .child(
                PageHeader::new("Novedades")
                    .description("Estados recientes de tus contactos, solo como muestra visual."),
            )
            .child(
                Button::new("new-status", "Nuevo estado")
                    .variant(ButtonVariant::Accent)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.show_notice(
                            "Modo demo",
                            "Crear estados es una simulación en esta demo.",
                            cx,
                        );
                    })),
            );

        let my_status = Border::new()
            .surface(Surface::Card)
            .padding(Space::None)
            .gap(px(0.))
            .p(spacing::XL)
            .flex_row()
            .items_center()
            .gap(spacing::L)
            .child(
                div()
                    .flex_none()
                    .size(px(58.))
                    .rounded(radius::PILL)
                    .border_2()
                    .border_color(theme.accent)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(avatar(
                        &user.initials,
                        &user.avatar_color,
                        48.,
                        false,
                        &colors,
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(spacing::XXS)
                    .child(
                        div()
                            .text_body()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Mis estados"),
                    )
                    .child(
                        TextBlock::new("Comparte un momento de ejemplo con tus contactos.")
                            .variant(TextVariant::Body)
                            .color(TextColor::Muted)
                            .whitespace_normal(),
                    ),
            )
            .child(
                Button::new("add-status", "Añadir").on_click(cx.listener(|this, _, _, cx| {
                    this.show_notice(
                        "Modo demo",
                        "Crear estados es una simulación en esta demo.",
                        cx,
                    );
                })),
            );

        let mut grid = div().grid().grid_cols(columns).gap(spacing::L);
        for update in updates {
            grid = grid.child(render_status_card(&update, &theme, &colors, cx));
        }

        let content = div()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(1104.))
            .mx_auto()
            .gap(spacing::L)
            .px(spacing::XXXL)
            .pt(spacing::XXL)
            .pb(spacing::XXXL)
            .child(header)
            .child(notice)
            .child(my_status)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mt(spacing::XS)
                    .child(section_title("Recientes"))
                    .child(
                        TextBlock::new("Toca una tarjeta para verla completa")
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
                    ),
            )
            .child(grid);
        self.render_page_scroll(&theme, cx, content)
    }
}
