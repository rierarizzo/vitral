//! GreenChat application state and state transitions.

use std::collections::HashMap;
use std::time::Duration;

use gpui::{
    Bounds, Context, Entity, Pixels, Point, ScrollHandle, Subscription, Window, prelude::*, px,
};
use vitral_ui::prelude::*;

use crate::domain::model::*;
use crate::domain::page::Page;
use crate::infrastructure::clock;

#[derive(Clone)]
pub(crate) struct Notice {
    pub(crate) title: String,
    pub(crate) message: String,
}

#[derive(Clone)]
pub(crate) enum MenuKind {
    ContextChat(String),
    Conversation,
    Attach,
    NewCall,
}

#[derive(Clone)]
pub(crate) enum MenuAnchor {
    Point(Point<Pixels>),
    Bounds(Bounds<Pixels>),
}

pub struct GreenChat {
    pub(crate) model: AppModel,
    pub(crate) page: Page,
    pub(crate) nav_open: bool,
    pub(crate) search: Entity<AutoSuggestBox>,
    pub(crate) composer: Entity<TextBox>,
    pub(crate) theme_combo: Entity<ComboBox>,
    pub(crate) backdrop_combo: Entity<ComboBox>,
    pub(crate) window_state: WindowState,
    pub(crate) composer_text: String,
    pub(crate) notice: Option<Notice>,
    pub(crate) notice_open: bool,
    pub(crate) notice_token: u64,
    pub(crate) menu_overlay: Option<(MenuKind, MenuAnchor)>,
    pub(crate) menu_open: bool,
    pub(crate) info_overlay: Option<Bounds<Pixels>>,
    pub(crate) info_open: bool,
    pub(crate) emoji_overlay: Option<Bounds<Pixels>>,
    pub(crate) emoji_open: bool,
    pub(crate) trigger_bounds: HashMap<&'static str, Bounds<Pixels>>,
    pub(crate) new_chat_dialog: bool,
    pub(crate) status_dialog: Option<String>,
    pub(crate) status_dialog_open: bool,
    pub(crate) reply_tokens: HashMap<String, u64>,
    pub(crate) next_reply_token: u64,
    pub(crate) messages_scroll: ScrollHandle,
    pub(crate) chat_list_scroll: ScrollHandle,
    pub(crate) page_scroll: ScrollHandle,
    pub(crate) scroll_page: Page,
    pub(crate) _subscriptions: Vec<Subscription>,
}

impl GreenChat {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let model = AppModel::new(clock::now_minutes());
        let greenchat = cx.entity().downgrade();
        let search_entity = greenchat.clone();
        let search = cx.new(|cx| {
            AutoSuggestBox::new(cx, "Buscar chats o mensajes").on_text_changed(
                move |text, _, cx| {
                    let _ = search_entity.update(cx, |this, cx| {
                        if text != this.model.search_query {
                            this.model.search_query = text.to_string();
                            cx.notify();
                        }
                    });
                },
            )
        });
        let composer_entity = greenchat.clone();
        let composer = cx.new(|cx| {
            let composer_entity = composer_entity.clone();
            TextBox::new(cx, "Escribe un mensaje…")
                .frameless()
                .height(px(38.))
                .accepts_return(true)
                .max_height(px(132.))
                .on_submit(move |_, _, cx| {
                    let _ = composer_entity.update(cx, |this, cx| this.send_draft(cx));
                })
        });
        let composer_sub = cx.observe(&composer, |this: &mut Self, composer, cx| {
            let text = composer.read(cx).text().to_string();
            if text != this.composer_text {
                this.composer_text = text;
                cx.notify();
            }
        });
        let theme_combo = cx.new(|cx| {
            let greenchat = greenchat.clone();
            ComboBox::new(cx)
                .label("Tema de la aplicación")
                .items(["Usar el tema del sistema", "Claro", "Oscuro"])
                .initial_selected(Some(model.settings.selected_theme_index))
                .width(px(236.))
                .on_select(move |index, window, cx| {
                    let _ = greenchat.update(cx, |this, cx| {
                        this.model.settings.selected_theme_index = index;
                        this.apply_theme(window, cx);
                    });
                })
        });
        let backdrop_combo = cx.new(|cx| {
            let greenchat = greenchat.clone();
            ComboBox::new(cx)
                .label("Fondo de ventana")
                .items(["Usar ajuste del sistema", "Sólido", "Mica", "Mica Alt"])
                .initial_selected(Some(model.settings.selected_backdrop_index))
                .width(px(236.))
                .on_select(move |index, window, cx| {
                    let _ = greenchat.update(cx, |this, cx| {
                        this.model.settings.selected_backdrop_index = index;
                        this.apply_backdrop(window, cx);
                    });
                })
        });

        let mut window_state = WindowState::new(
            ThemePreference::from_index(model.settings.selected_theme_index),
            BackdropChoice::from_index(model.settings.selected_backdrop_index),
        );
        window_state.apply(window, cx);
        let window_appearance =
            cx.observe_window_appearance(window, |this: &mut Self, window, cx| {
                this.window_state.apply(window, cx);
                cx.notify();
            });
        Self {
            model,
            page: Page::Chats,
            nav_open: false,
            search,
            composer,
            theme_combo,
            backdrop_combo,
            window_state,
            composer_text: String::new(),
            notice: None,
            notice_open: false,
            notice_token: 0,
            menu_overlay: None,
            menu_open: false,
            info_overlay: None,
            info_open: false,
            emoji_overlay: None,
            emoji_open: false,
            trigger_bounds: HashMap::new(),
            new_chat_dialog: false,
            status_dialog: None,
            status_dialog_open: false,
            reply_tokens: HashMap::new(),
            next_reply_token: 1,
            messages_scroll: ScrollHandle::new(),
            chat_list_scroll: ScrollHandle::new(),
            page_scroll: ScrollHandle::new(),
            scroll_page: Page::Chats,
            _subscriptions: vec![composer_sub, window_appearance],
        }
    }

    pub(crate) fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.window_state
            .set_preference(ThemePreference::from_index(
                self.model.settings.selected_theme_index,
            ));
        self.window_state.apply(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_backdrop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.window_state.set_backdrop(BackdropChoice::from_index(
            self.model.settings.selected_backdrop_index,
        ));
        self.window_state.apply(window, cx);
        cx.notify();
    }

    pub(crate) fn bounds_for(&self, id: &str) -> Bounds<Pixels> {
        self.trigger_bounds.get(id).copied().unwrap_or_default()
    }

    pub(crate) fn open_menu(&mut self, kind: MenuKind, anchor: MenuAnchor, cx: &mut Context<Self>) {
        self.close_overlays();
        self.menu_overlay = Some((kind, anchor));
        self.menu_open = true;
        cx.notify();
    }

    pub(crate) fn open_info(&mut self, cx: &mut Context<Self>) {
        let bounds = self.bounds_for("chat-info");
        self.close_overlays();
        self.info_overlay = Some(bounds);
        self.info_open = true;
        cx.notify();
    }

    pub(crate) fn open_emoji(&mut self, cx: &mut Context<Self>) {
        let bounds = self.bounds_for("emoji");
        self.close_overlays();
        self.emoji_overlay = Some(bounds);
        self.emoji_open = true;
        cx.notify();
    }

    pub(crate) fn close_overlays(&mut self) {
        self.menu_open = false;
        self.info_open = false;
        self.emoji_open = false;
    }

    pub(crate) fn go_page(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page == page {
            return;
        }
        self.page = page;
        self.notice_open = false;
        self.close_overlays();
        self.new_chat_dialog = false;
        self.status_dialog_open = false;
        cx.notify();
    }

    pub(crate) fn show_notice(
        &mut self,
        title: &str,
        message: impl Into<String>,
        cx: &mut Context<Self>,
    ) {
        self.notice_token += 1;
        let token = self.notice_token;
        self.notice = Some(Notice {
            title: title.to_string(),
            message: message.into(),
        });
        self.notice_open = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(3800))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.notice_token == token {
                    this.notice_open = false;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    pub(crate) fn clear_composer(&mut self, cx: &mut Context<Self>) {
        if !self.composer_text.is_empty() || !self.composer.read(cx).text().is_empty() {
            self.composer_text.clear();
            self.composer.update(cx, |field, cx| {
                field.set_text("");
                cx.notify();
            });
        }
    }

    pub(crate) fn set_search_text(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.search.read(cx).text(cx) != text {
            self.search.update(cx, |field, cx| field.set_text(text, cx));
        }
        if self.model.search_query != text {
            self.model.search_query = text.to_string();
        }
    }

    pub(crate) fn open_chat(&mut self, id: &str, cx: &mut Context<Self>) {
        let changed = self.model.select_chat(id);
        if changed {
            self.clear_composer(cx);
        }
        self.messages_scroll.scroll_to_bottom();
        cx.notify();
    }

    pub(crate) fn clear_filters(&mut self, cx: &mut Context<Self>) {
        self.model.reset_filters();
        self.set_search_text("", cx);
        cx.notify();
    }

    pub(crate) fn start_chat(&mut self, contact: &Contact, cx: &mut Context<Self>) {
        let previous = self.model.selected_chat.clone();
        let id = self.model.start_chat_with(contact, clock::now_minutes());
        self.new_chat_dialog = false;
        self.set_search_text("", cx);
        if conversation_changed(previous.as_deref(), &id) {
            self.clear_composer(cx);
            self.messages_scroll.scroll_to_bottom();
        }
        cx.notify();
    }

    pub(crate) fn send_draft(&mut self, cx: &mut Context<Self>) {
        let text = self.composer.read(cx).text().to_string();
        if text.trim().is_empty() {
            return;
        }
        let Some((chat_id, message_id)) = self.model.send_message(&text, clock::now_minutes())
        else {
            return;
        };
        self.clear_composer(cx);
        self.messages_scroll.scroll_to_bottom();
        self.schedule_follow_up(chat_id, message_id, false, cx);
        cx.notify();
    }

    pub(crate) fn send_photo(&mut self, cx: &mut Context<Self>) {
        if let Some((chat_id, message_id, is_photo)) = self.model.send_photo(clock::now_minutes()) {
            self.close_overlays();
            self.messages_scroll.scroll_to_bottom();
            self.schedule_follow_up(chat_id, message_id, is_photo, cx);
            cx.notify();
        } else {
            self.show_notice(
                "Modo demo",
                "Abre una conversación para enviar una foto.",
                cx,
            );
        }
    }

    pub(crate) fn schedule_follow_up(
        &mut self,
        chat_id: String,
        message_id: u64,
        is_photo: bool,
        cx: &mut Context<Self>,
    ) {
        let token = self.next_reply_token;
        self.next_reply_token += 1;
        self.reply_tokens.insert(chat_id.clone(), token);
        cx.spawn(async move |this, cx| {
            let active = |this: &Self| this.reply_tokens.get(&chat_id).copied() == Some(token);

            cx.background_executor()
                .timer(Duration::from_millis(450))
                .await;
            if !this
                .update(cx, |this, cx| {
                    if !active(this) {
                        return false;
                    }
                    this.model
                        .set_outgoing_status(&chat_id, MessageStatus::Delivered);
                    cx.notify();
                    true
                })
                .unwrap_or(false)
            {
                return;
            }

            cx.background_executor()
                .timer(Duration::from_millis(850))
                .await;
            if !this
                .update(cx, |this, cx| {
                    if !active(this) {
                        return false;
                    }
                    this.model.set_typing(&chat_id, true);
                    cx.notify();
                    true
                })
                .unwrap_or(false)
            {
                return;
            }

            cx.background_executor()
                .timer(Duration::from_millis(1600))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.reply_tokens.get(&chat_id).copied() == Some(token) {
                    this.reply_tokens.remove(&chat_id);
                    let chat_visible = this.page == Page::Chats
                        && this.model.selected_chat.as_deref() == Some(chat_id.as_str());
                    this.model.complete_follow_up(
                        &chat_id,
                        message_id,
                        is_photo,
                        clock::now_minutes(),
                        chat_visible,
                    );
                    if chat_visible {
                        let offset = this.messages_scroll.offset().y;
                        let max = this.messages_scroll.max_offset().y;
                        if near_bottom(offset, max) {
                            this.messages_scroll.scroll_to_bottom();
                        }
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn cancel_replies(&mut self, cx: &mut Context<Self>) {
        self.next_reply_token += 1;
        self.reply_tokens.clear();
        for chat in &mut self.model.chats {
            chat.is_typing = false;
        }
        cx.notify();
    }

    pub(crate) fn reset_demo(&mut self, cx: &mut Context<Self>) {
        self.cancel_replies(cx);
        self.model.reset_demo_data(clock::now_minutes());
        self.search.update(cx, |field, cx| field.set_text("", cx));
        self.clear_composer(cx);
        self.messages_scroll.scroll_to_bottom();
        self.show_notice(
            "Datos restablecidos",
            "Los chats de ejemplo vuelven a su estado inicial.",
            cx,
        );
    }
}

pub(crate) fn conversation_changed(previous: Option<&str>, next: &str) -> bool {
    previous != Some(next)
}

pub(crate) fn near_bottom(offset_y: Pixels, max_offset_y: Pixels) -> bool {
    let distance = max_offset_y + offset_y;
    distance >= px(0.) && distance <= spacing::XXXL
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_the_current_chat_keeps_the_draft() {
        assert!(!conversation_changed(Some("sofia"), "sofia"));
        assert!(conversation_changed(Some("sofia"), "tomas"));
        assert!(conversation_changed(None, "tomas"));
    }

    #[test]
    fn incoming_replies_only_scroll_when_already_near_the_bottom() {
        assert!(near_bottom(px(-400.), px(400.)));
        assert!(near_bottom(px(-390.), px(400.)));
        assert!(!near_bottom(px(-100.), px(400.)));
    }
}
