//! Archived screen for GreenChat.

use gpui::{AnyElement, Context, ElementId, FontWeight, ParentElement, Styled, div, px};
use vitral_ui::prelude::*;
use vitral_ui::theme::Theme;

use crate::application::controller::GreenChat;
use crate::domain::page::Page;
use crate::domain::time as local_time;
use crate::infrastructure::clock;
use crate::infrastructure::theme::GreenChatColors;
use crate::ui::components::avatar::avatar;

impl GreenChat {
    pub(crate) fn render_archived(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *theme;
        let colors = *colors;
        let notice = self.notice_bar("page-notice", cx);
        let archived = self.model.archived_chat_ids();
        let count = self.model.archived_count();
        let mut rows = div().flex().flex_col();
        if archived.is_empty() {
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(spacing::XXL)
                    .child(EmptyState::new("No hay chats archivados").glyph("\u{E7B8}").message("Cuando archives una conversación aparecerá aquí sin ocupar tu lista principal.")),
            );
        }
        for id in archived {
            let Some(chat) = self.model.chat(&id).cloned() else {
                continue;
            };
            let open_id = chat.id.clone();
            let unarchive_id = chat.id.clone();
            let unarchive_name = chat.name.clone();
            let row = div()
                .flex()
                .items_center()
                .gap(spacing::L)
                .px(spacing::M)
                .py(spacing::M)
                .child(avatar(
                    &chat.initials,
                    &chat.avatar_color,
                    44.,
                    chat.is_online,
                    &colors,
                ))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .gap(spacing::XXS)
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(spacing::S)
                                .child(
                                    div()
                                        .text_body()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .truncate()
                                        .child(chat.name.clone()),
                                )
                                .child(
                                    TextBlock::new(local_time::list_time(
                                        chat.last_activity(),
                                        clock::now_minutes(),
                                    ))
                                    .variant(TextVariant::Caption)
                                    .color(TextColor::Subtle),
                                ),
                        )
                        .child(
                            TextBlock::new(chat.last_message_preview())
                                .variant(TextVariant::Caption)
                                .color(TextColor::Muted)
                                .truncate(),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(spacing::S)
                        .child(
                            Button::new(
                                ElementId::Name(format!("arch-open-{}", chat.id).into()),
                                "Abrir",
                            )
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.model.unarchive_chat(&open_id);
                                    this.page = Page::Chats;
                                    this.notice_open = false;
                                    this.open_chat(&open_id, cx);
                                },
                            )),
                        )
                        .child(
                            Button::new(
                                ElementId::Name(format!("arch-unarchive-{}", chat.id).into()),
                                "Desarchivar",
                            )
                            .variant(ButtonVariant::Accent)
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    this.model.unarchive_chat(&unarchive_id);
                                    this.show_notice(
                                        "Archivados",
                                        format!("«{}» está de vuelta en Chats.", unarchive_name),
                                        cx,
                                    );
                                },
                            )),
                        ),
                );
            rows = rows.child(row);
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
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap(spacing::L)
                    .child(PageHeader::new("Archivados").description("Chats que guardaste fuera de tu lista principal. Ábrelos para devolverlos a Chats o desarchívalos cuando quieras."))
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap(spacing::S_NUDGE)
                            .px(spacing::M)
                            .py(spacing::S_NUDGE)
                            .rounded(radius::PILL)
                            .bg(colors.brand_soft_bg)
                            .text_color(colors.brand_soft_fg)
                            .text_body()
                            .child(FontIcon::new("\u{E7B8}").size(px(13.)))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(count.to_string()),
                            )
                            .child("archivados"),
                    ),
            )
            .child(notice)
            .child(Border::new().surface(Surface::Card).padding(Space::None).gap(px(0.)).p(spacing::S).child(rows));
        self.render_page_scroll(&theme, cx, content)
    }
}
