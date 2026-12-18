//! Chats screen: chat list, filters and the active conversation.

use gpui::{
    AnyElement, Context, ElementId, FontWeight, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Role, Styled, Window, div, prelude::*, px, rgba,
};
use vitral_ui::prelude::*;
use vitral_ui::theme::{self as vitral_theme, Theme};

use crate::application::controller::{GreenChat, MenuAnchor, MenuKind};
use crate::domain::model::ChatFilter;
use crate::domain::page::Page;
use crate::domain::time as local_time;
use crate::infrastructure::clock;
use crate::infrastructure::theme::GreenChatColors;
use crate::ui::components::avatar::avatar;
use crate::ui::components::message_bubble::render_message;
use crate::ui::components::pill::pill;
use crate::ui::components::tracked_trigger;

impl GreenChat {
    pub(crate) fn render_chats(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let content = div()
            .flex()
            .size_full()
            .min_h_0()
            .child(self.render_chat_list(theme, colors, cx))
            .child(self.render_conversation(theme, colors, window, cx));
        content.into_any_element()
    }

    pub(crate) fn render_chat_list(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *theme;
        let colors = *colors;
        let visible = self.model.visible_chat_ids();
        let has_visible = !visible.is_empty();

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(spacing::S)
            .pl(spacing::XL)
            .pr(spacing::L)
            .pt(spacing::XL)
            .pb(spacing::S_NUDGE)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::XXS)
                    .child(
                        div()
                            .display_font()
                            .text_title()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Chats"),
                    )
                    .child(
                        TextBlock::new("Conversaciones de ejemplo")
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
                    ),
            )
            .child(
                IconButton::new("new-chat", "\u{E710}", "Nuevo chat")
                    .variant(ButtonVariant::Accent)
                    .size(px(40.))
                    .rounded(radius::PILL)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.new_chat_dialog = true;
                        cx.notify();
                    })),
            );

        let search_row = div()
            .px(spacing::L)
            .pt(spacing::XS)
            .pb(spacing::S)
            .child(self.search.clone());

        let filter_index = self.model.active_filter.index();
        let filter_entity = cx.entity().downgrade();
        let filter_bar =
            SelectorBar::new("chat-filters", ["Todos", "No leídos", "Fijados", "Grupos"])
                .appearance(SelectorBarAppearance::Tabs)
                .selected(filter_index)
                .on_select(move |index, _, cx| {
                    let _ = filter_entity.update(cx, |this, cx| {
                        this.model.active_filter = ChatFilter::from_index(index);
                        cx.notify();
                    });
                });
        let filter_row = div().px(spacing::S).pb(spacing::S_NUDGE).child(filter_bar);

        let mut list = ScrollViewer::new("chat-list")
            .handle(self.chat_list_scroll.clone())
            .flex_1()
            .w_full()
            .min_w_0()
            .min_h_0()
            .pb(spacing::S);

        for id in &visible {
            let Some(chat) = self.model.chat(id) else {
                continue;
            };
            let selected = self.model.selected_is(id);
            let row_theme = theme;
            let unread = chat.is_unread();
            let row_id = ElementId::Name(format!("chat-row-{}", chat.id).into());
            let hover = colors.chat_hover;
            let selected_hover = colors.chat_hover;
            let ctx_id = chat.id.clone();
            let click_id = chat.id.clone();
            let mut row = div()
                .id(row_id)
                .role(Role::Button)
                .aria_label(format!("Abrir chat con {}", chat.name))
                .focusable()
                .tab_stop(true)
                .focus_visible(move |style| {
                    style.shadow(vec![vitral_theme::focus_ring(&row_theme)])
                })
                .relative()
                .flex()
                .items_center()
                .gap(spacing::M)
                .mx(spacing::S)
                .my(spacing::XXS)
                .min_w_0()
                .px(spacing::M_NUDGE)
                .py(spacing::M_NUDGE)
                .rounded(radius::CONTROL)
                .bg(if selected {
                    colors.chat_selected
                } else {
                    rgba(0x00000000)
                })
                .cursor_pointer()
                .hover(move |style| style.bg(if selected { selected_hover } else { hover }))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_chat(&click_id, cx);
                }))
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        this.open_menu(
                            MenuKind::ContextChat(ctx_id.clone()),
                            MenuAnchor::Point(event.position),
                            cx,
                        );
                    }),
                )
                .child(avatar(
                    &chat.initials,
                    &chat.avatar_color,
                    46.,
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
                                .gap(spacing::S_NUDGE)
                                .child(
                                    TextBlock::new(chat.name.clone())
                                        .variant(TextVariant::Body)
                                        .color(TextColor::Primary)
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .font_weight(if unread {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::NORMAL
                                        }),
                                )
                                .children(chat.is_pinned.then(|| {
                                    div()
                                        .text_color(theme.text_muted)
                                        .child(FontIcon::new("\u{E718}").size(px(11.)))
                                }))
                                .children(chat.is_muted.then(|| {
                                    div()
                                        .text_color(theme.text_muted)
                                        .child(FontIcon::new("\u{E74F}").size(px(12.)))
                                })),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(spacing::S)
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_caption()
                                        .font_weight(if unread {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::NORMAL
                                        })
                                        .text_color(if unread {
                                            theme.text
                                        } else {
                                            theme.text_muted
                                        })
                                        .child(chat.last_message_preview()),
                                )
                                .child(
                                    TextBlock::new(local_time::list_time(
                                        chat.last_activity(),
                                        clock::now_minutes(),
                                    ))
                                    .variant(TextVariant::Caption)
                                    .color(TextColor::Muted)
                                    .flex_none(),
                                )
                                .children((chat.unread_count > 0).then(|| {
                                    if chat.is_muted {
                                        pill(
                                            chat.badge_text(),
                                            colors.muted_badge_bg,
                                            colors.muted_badge_fg,
                                            18.,
                                        )
                                    } else {
                                        pill(chat.badge_text(), theme.accent, theme.on_accent, 18.)
                                    }
                                })),
                        ),
                );
            if selected {
                row = row.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top_0()
                        .bottom_0()
                        .w(px(3.))
                        .flex()
                        .items_center()
                        .child(div().w(px(3.)).h(px(18.)).rounded(px(2.)).bg(theme.accent)),
                );
            }
            list = list.child(row);
        }

        let empty = (!has_visible).then(|| {
            let clear_button = self.model.has_active_filter().then(|| {
                Button::new("clear-filters", "Limpiar filtros")
                    .on_click(cx.listener(|this, _, _, cx| this.clear_filters(cx)))
            });
            div()
                .flex()
                .flex_1()
                .items_center()
                .justify_center()
                .p(spacing::XXL)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(spacing::M_NUDGE)
                        .child(EmptyState::new("Sin resultados").glyph("\u{E721}").message("Prueba con otro término o cambia el filtro para ver tus conversaciones."))
                        .children(clear_button),
                )
        });

        let profile_footer = div()
            .flex()
            .items_center()
            .gap(spacing::M_NUDGE)
            .px(spacing::L)
            .py(spacing::M_NUDGE)
            .border_t_1()
            .border_color(colors.chat_divider)
            .child(avatar(
                &self.model.user.initials,
                &self.model.user.avatar_color,
                34.,
                false,
                &colors,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_body()
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(self.model.user.name.clone()),
                    )
                    .child(
                        TextBlock::new(self.model.user.about.clone())
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted)
                            .truncate(),
                    ),
            )
            .child(
                IconButton::new("open-settings", "\u{E713}", "Abrir ajustes")
                    .tooltip("Abrir ajustes")
                    .on_click(cx.listener(|this, _, _, cx| this.go_page(Page::Settings, cx))),
            );

        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(340.))
            .h_full()
            .min_h_0()
            .bg(colors.chat_list_bg)
            .border_r_1()
            .border_color(colors.chat_divider)
            .child(header)
            .child(search_row)
            .child(filter_row)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .overflow_hidden()
                    .child(list)
                    .children(empty),
            )
            .child(profile_footer)
            .into_any_element()
    }

    pub(crate) fn render_conversation(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *theme;
        let colors = *colors;
        let Some(chat) = self.model.selected() else {
            let content = div()
                .relative()
                .flex()
                .flex_col()
                .flex_1()
                .h_full()
                .min_w_0()
                .items_center()
                .justify_center()
                .gap(spacing::L)
                .p(spacing::XXL)
                .child(EmptyState::new("Elige una conversación").glyph("\u{E8BD}").message("Selecciona un chat de la lista para leer los mensajes o empieza uno nuevo con el botón +."))
                .child(
                    Button::new("empty-new-chat", "Nuevo chat")
                        .variant(ButtonVariant::Accent)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.new_chat_dialog = true;
                            cx.notify();
                        })),
                );
            return content.into_any_element();
        };

        let notice = self
            .notice_bar("chats-notice", cx)
            .mx(spacing::L)
            .mt(spacing::M_NUDGE);

        let header = div()
            .flex()
            .items_center()
            .gap(spacing::M)
            .px(spacing::XL)
            .py(spacing::M)
            .border_b_1()
            .border_color(colors.chat_divider)
            .bg(colors.conversation_header_bg)
            .child(avatar(
                &chat.initials,
                &chat.avatar_color,
                42.,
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
                            .text_body()
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(chat.name.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(spacing::XS)
                            .children(chat.is_typing.then(|| {
                                ProgressRing::new("typing-ring").size(px(12.))
                            }))
                            .child(
                                TextBlock::new(chat.header_subtitle()).variant(TextVariant::Caption).color(TextColor::Muted).truncate(),
                            ),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(spacing::XXS)
                    .child(
                        IconButton::new("chat-voice-call", "\u{E717}", "Llamada de voz")
                            .tooltip("Llamada de voz")
                            .on_click(cx.listener(|this, _, _, cx| {
                                let name = this
                                    .model
                                    .selected()
                                    .map(|c| c.name.clone())
                                    .unwrap_or_else(|| "este chat".to_string());
                                this.show_notice(
                                    "Modo demo",
                                    format!("Llamada de voz simulada con {name}. Esta demo no se conecta a ningún servicio."),
                                    cx,
                                );
                            })),
                    )
                    .child(
                        IconButton::new("chat-video-call", "\u{E714}", "Videollamada")
                            .tooltip("Videollamada")
                            .on_click(cx.listener(|this, _, _, cx| {
                                let name = this
                                    .model
                                    .selected()
                                    .map(|c| c.name.clone())
                                    .unwrap_or_else(|| "este chat".to_string());
                                this.show_notice(
                                    "Modo demo",
                                    format!("Videollamada simulada con {name}. Esta demo no se conecta a ningún servicio."),
                                    cx,
                                );
                            })),
                    )
                    .child(tracked_trigger(
                        cx.entity().downgrade(),
                        "chat-info",
                        IconButton::new("chat-info", "\u{E946}", "Información del chat")
                            .tooltip("Información del chat")
                            .on_click(cx.listener(|this, _, _, cx| this.open_info(cx))),
                    ))
                    .child(tracked_trigger(
                        cx.entity().downgrade(),
                        "chat-more",
                        IconButton::new("chat-more", "\u{E712}", "Más opciones")
                            .tooltip("Más opciones")
                            .on_click(cx.listener(|this, _, _, cx| {
                                let bounds = this.bounds_for("chat-more");
                                this.open_menu(
                                    MenuKind::Conversation,
                                    MenuAnchor::Bounds(bounds),
                                    cx,
                                );
                            })),
                    )),
            );

        let pinned = chat.pinned_message().then(|| {
            div()
                .flex()
                .items_center()
                .gap(spacing::M_NUDGE)
                .px(spacing::XL)
                .py(spacing::S)
                .bg(colors.brand_soft_bg)
                .text_color(colors.brand_soft_fg)
                .child(FontIcon::new("\u{E718}").size(px(13.)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_caption()
                        .child(chat.pinned_message_preview.clone().unwrap_or_default()),
                )
        });

        let now = clock::now_minutes();
        let show_read_receipts = self.model.settings.read_receipts_enabled;
        let mut messages = ScrollViewer::new("messages-scroll")
            .handle(self.messages_scroll.clone())
            .flex_1()
            .min_h_0()
            .px(spacing::XXL)
            .pt(spacing::S)
            .pb(spacing::M_NUDGE)
            .gap(spacing::XXS);
        let mut last_day: Option<i64> = None;
        for message in &chat.messages {
            let day = message.timestamp.div_euclid(1440);
            if last_day != Some(day) {
                last_day = Some(day);
                messages = messages.child(
                    div()
                        .flex()
                        .justify_center()
                        .my(spacing::M_NUDGE)
                        .pt(spacing::XXS)
                        .pb(spacing::XS)
                        .child(
                            div()
                                .px(spacing::M)
                                .py(spacing::XS)
                                .rounded(radius::PILL)
                                .bg(theme.wash_strong)
                                .text_caption()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.text_muted)
                                .child(local_time::date_divider(message.timestamp, now)),
                        ),
                );
            }
            messages = messages.child(render_message(
                message,
                chat,
                &theme,
                &colors,
                now,
                show_read_receipts,
            ));
        }

        let send_enabled = !self.composer_text.trim().is_empty();
        let attach_handler = cx.listener(|this, _, _, cx| {
            let bounds = this.bounds_for("attach");
            this.open_menu(MenuKind::Attach, MenuAnchor::Bounds(bounds), cx);
        });
        let emoji_handler = cx.listener(|this, _, _, cx| this.open_emoji(cx));
        let send_handler = cx.listener(|this, _, _, cx| this.send_draft(cx));
        let composer_pill = div()
            .flex()
            .items_center()
            .gap(spacing::XXS)
            .flex_1()
            .min_w_0()
            .min_h(px(44.))
            .px(spacing::S_NUDGE)
            .rounded(radius::PILL)
            .border_1()
            .border_color(colors.composer_border)
            .bg(colors.composer_bg)
            .child(tracked_trigger(
                cx.entity().downgrade(),
                "attach",
                IconButton::new("composer-attach", "\u{E723}", "Adjuntar")
                    .tooltip("Adjuntar")
                    .rounded(radius::PILL)
                    .on_click(attach_handler),
            ))
            .child(div().flex_1().min_w_0().child(self.composer.clone()))
            .child(tracked_trigger(
                cx.entity().downgrade(),
                "emoji",
                IconButton::new("composer-emoji", "\u{E76E}", "Insertar emoji")
                    .tooltip("Insertar emoji")
                    .rounded(radius::PILL)
                    .on_click(emoji_handler),
            ));
        let composer_row = div()
            .flex()
            .items_end()
            .gap(spacing::M_NUDGE)
            .px(spacing::XL)
            .pt(spacing::S)
            .pb(spacing::XL)
            .child(composer_pill)
            .child(
                IconButton::new("composer-send", "\u{E724}", "Enviar mensaje")
                    .variant(ButtonVariant::Accent)
                    .size(px(44.))
                    .rounded(radius::PILL)
                    .disabled(!send_enabled)
                    .on_click(send_handler),
            );

        let conversation = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(notice)
            .child(header)
            .children(pinned)
            .child(messages)
            .child(composer_row);
        conversation.into_any_element()
    }
}
