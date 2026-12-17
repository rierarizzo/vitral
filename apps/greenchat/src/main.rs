mod model;
mod palette;
mod sample;
mod time;

use std::borrow::Cow;
use std::collections::HashMap;
use std::time::Duration;

use gpui::{
    Anchor, AnimationExt as _, AnyElement, App, AssetSource, Bounds, ClickEvent, Context, Div,
    ElementId, Entity, FontWeight, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    ObjectFit, ParentElement, Pixels, Point, Render, Rgba, Role, ScrollHandle, SharedString,
    Stateful, Styled, StyledImage, Subscription, Window, WindowBackgroundAppearance, WindowBounds,
    WindowOptions, div, img, linear_color_stop, linear_gradient, point, prelude::*, px, rgb, rgba,
    size,
};
use gpui_platform::application;
use vitral_ui::motion;
use vitral_ui::prelude::*;
use vitral_ui::theme::{self as vitral_theme, Theme, ThemeMode};

use model::*;
use palette::{GreenChatColors, greenchat_theme_set, hex};
use time as local_time;

const TITLE_SUBTITLE: &str = "Modo demo · datos de ejemplo";
const EMQUIS: [&str; 24] = [
    "😀", "😄", "😊", "🥹", "😍", "😘", "😂", "🤣", "🙌", "👏", "🙏", "💪", "✨", "🌿", "☕", "🎉",
    "❤️", "💚", "🔥", "👀", "👍", "🤝", "📌", "✅",
];
const WAVEFORM: [f32; 18] = [
    8., 14., 20., 12., 24., 18., 10., 22., 16., 26., 14., 20., 9., 18., 12., 22., 15., 8.,
];

struct GreenChatAssets;

impl AssetSource for GreenChatAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let bytes: Option<&'static [u8]> = match path {
            "AppIcon.png" => Some(include_bytes!("../assets/AppIcon.png")),
            "Samples/cafe.png" => Some(include_bytes!("../assets/Samples/cafe.png")),
            "Samples/coast.png" => Some(include_bytes!("../assets/Samples/coast.png")),
            "Samples/moodboard.png" => Some(include_bytes!("../assets/Samples/moodboard.png")),
            "Samples/mural.png" => Some(include_bytes!("../assets/Samples/mural.png")),
            _ => None,
        };
        Ok(bytes.map(Cow::Borrowed))
    }

    fn list(&self, _path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Chats,
    Calls,
    Updates,
    Saved,
    Archived,
    Settings,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Chats => "Chats",
            Self::Calls => "Llamadas",
            Self::Updates => "Novedades",
            Self::Saved => "Guardados",
            Self::Archived => "Archivados",
            Self::Settings => "Ajustes",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Chats => "\u{E8BD}",
            Self::Calls => "\u{E717}",
            Self::Updates => "\u{E91B}",
            Self::Saved => "\u{E734}",
            Self::Archived => "\u{E7B8}",
            Self::Settings => "\u{E713}",
        }
    }
}

#[derive(Clone)]
struct Notice {
    title: String,
    message: String,
}

#[derive(Clone)]
enum MenuKind {
    ContextChat(String),
    Conversation,
    Attach,
    NewCall,
}

#[derive(Clone)]
enum Overlay {
    Menu(MenuKind, Point<Pixels>),
    Info(Point<Pixels>),
    Emoji(Point<Pixels>),
}

struct GreenChat {
    model: AppModel,
    page: Page,
    nav_open: bool,
    search: Entity<AutoSuggestBox>,
    composer: Entity<TextBox>,
    theme_combo: Entity<ComboBox>,
    backdrop_combo: Entity<ComboBox>,
    composer_text: String,
    notice: Option<Notice>,
    notice_token: u64,
    overlay: Option<Overlay>,
    new_chat_dialog: bool,
    status_dialog: Option<String>,
    reply_tokens: HashMap<String, u64>,
    next_reply_token: u64,
    messages_scroll: ScrollHandle,
    chat_list_scroll: ScrollHandle,
    page_scroll: ScrollHandle,
    scroll_page: Page,
    scroll_selected: Option<String>,
    scroll_message_count: usize,
    _subscriptions: Vec<Subscription>,
}

impl GreenChat {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let model = AppModel::new(local_time::now_minutes());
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
                .items(["Sólido", "Mica", "Mica Alt"])
                .initial_selected(Some(model.settings.selected_backdrop_index))
                .width(px(236.))
                .on_select(move |index, window, cx| {
                    let _ = greenchat.update(cx, |this, cx| {
                        this.model.settings.selected_backdrop_index = index;
                        this.apply_backdrop(window, cx);
                    });
                })
        });

        let window_appearance =
            cx.observe_window_appearance(window, |this: &mut Self, window, cx| {
                if this.model.settings.selected_theme_index == 0 {
                    this.apply_theme(window, cx);
                } else {
                    this.sync_backdrop(window, cx);
                }
            });
        Self {
            model,
            page: Page::Chats,
            nav_open: false,
            search,
            composer,
            theme_combo,
            backdrop_combo,
            composer_text: String::new(),
            notice: None,
            notice_token: 0,
            overlay: None,
            new_chat_dialog: false,
            status_dialog: None,
            reply_tokens: HashMap::new(),
            next_reply_token: 1,
            messages_scroll: ScrollHandle::new(),
            chat_list_scroll: ScrollHandle::new(),
            page_scroll: ScrollHandle::new(),
            scroll_page: Page::Chats,
            scroll_selected: None,
            scroll_message_count: 0,
            _subscriptions: vec![composer_sub, window_appearance],
        }
    }

    fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let choice = self.model.settings.selected_theme_index;
        let mode = match choice {
            1 => ThemeMode::Light,
            2 => ThemeMode::Dark,
            _ => Theme::for_appearance(cx.window_appearance()).mode,
        };
        vitral_theme::set_mode(cx, mode);
        self.sync_backdrop(window, cx);
        cx.notify();
    }

    fn apply_backdrop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_backdrop(window, cx);
        cx.notify();
    }

    fn sync_backdrop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        backdrop::apply(
            window,
            backdrop_appearance(self.model.settings.selected_backdrop_index),
            Theme::global(cx).mode,
        );
    }

    fn go_page(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page == page {
            return;
        }
        self.page = page;
        self.notice = None;
        self.overlay = None;
        self.new_chat_dialog = false;
        self.status_dialog = None;
        cx.notify();
    }

    fn show_notice(&mut self, title: &str, message: impl Into<String>, cx: &mut Context<Self>) {
        self.notice_token += 1;
        let token = self.notice_token;
        self.notice = Some(Notice {
            title: title.to_string(),
            message: message.into(),
        });
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(3800))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.notice_token == token {
                    this.notice = None;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn clear_composer(&mut self, cx: &mut Context<Self>) {
        if !self.composer_text.is_empty() || !self.composer.read(cx).text().is_empty() {
            self.composer_text.clear();
            self.composer.update(cx, |field, cx| {
                field.set_text("");
                cx.notify();
            });
        }
    }

    fn set_search_text(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.search.read(cx).text(cx) != text {
            self.search.update(cx, |field, cx| field.set_text(text, cx));
        }
        if self.model.search_query != text {
            self.model.search_query = text.to_string();
        }
    }

    fn open_chat(&mut self, id: &str, cx: &mut Context<Self>) {
        let changed = self.model.select_chat(id);
        if changed {
            self.clear_composer(cx);
        }
        self.messages_scroll.scroll_to_bottom();
        cx.notify();
    }

    fn clear_filters(&mut self, cx: &mut Context<Self>) {
        self.model.reset_filters();
        self.set_search_text("", cx);
        cx.notify();
    }

    fn start_chat(&mut self, contact: &Contact, cx: &mut Context<Self>) {
        let id = self
            .model
            .start_chat_with(contact, local_time::now_minutes());
        self.new_chat_dialog = false;
        self.set_search_text("", cx);
        self.clear_composer(cx);
        self.messages_scroll.scroll_to_bottom();
        let _ = id;
        cx.notify();
    }

    fn send_draft(&mut self, cx: &mut Context<Self>) {
        let text = self.composer.read(cx).text().to_string();
        if text.trim().is_empty() {
            return;
        }
        let Some((chat_id, message_id)) = self.model.send_message(&text, local_time::now_minutes())
        else {
            return;
        };
        self.clear_composer(cx);
        self.messages_scroll.scroll_to_bottom();
        self.schedule_follow_up(chat_id, message_id, false, cx);
        cx.notify();
    }

    fn send_photo(&mut self, cx: &mut Context<Self>) {
        if let Some((chat_id, message_id, is_photo)) =
            self.model.send_photo(local_time::now_minutes())
        {
            self.overlay = None;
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

    fn schedule_follow_up(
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
                    this.model.complete_follow_up(
                        &chat_id,
                        message_id,
                        is_photo,
                        local_time::now_minutes(),
                    );
                    if this.model.selected_chat.as_deref() == Some(&chat_id) {
                        this.messages_scroll.scroll_to_bottom();
                    }
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn cancel_replies(&mut self, cx: &mut Context<Self>) {
        self.next_reply_token += 1;
        self.reply_tokens.clear();
        for chat in &mut self.model.chats {
            chat.is_typing = false;
        }
        cx.notify();
    }

    fn reset_demo(&mut self, cx: &mut Context<Self>) {
        self.cancel_replies(cx);
        self.model.reset_demo_data(local_time::now_minutes());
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

impl Render for GreenChat {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let colors = GreenChatColors::from_theme(&theme);

        let main_content = match self.page {
            Page::Chats => self.render_chats(&theme, &colors, window, cx),
            Page::Calls => self.render_calls(&theme, &colors, cx),
            Page::Updates => self.render_updates(&theme, &colors, window, cx),
            Page::Saved => self.render_saved(&theme, &colors, cx),
            Page::Archived => self.render_archived(&theme, &colors, cx),
            Page::Settings => self.render_settings(&theme, &colors, cx),
        };
        let base = if self.model.settings.selected_backdrop_index == 0 {
            theme.background
        } else {
            theme.backdrop_base
        };
        let main_bg = match self.page {
            Page::Chats => colors.conversation_bg,
            _ => base,
        };
        let page = div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .child(main_content);
        let page_enter = page
            .with_animation(
                ("greenchat-page-enter", self.page as usize),
                motion::MotionConfig::global(cx).enter_animation(),
                |el, t| el.opacity(t).relative().top(px((1. - t) * 6.)),
            )
            .into_any_element();

        let mut root = div()
            .id("greenchat-root")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(base)
            .text_color(theme.text)
            .ui_font()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.modifiers.control
                    && !event.keystroke.modifiers.shift
                    && event.keystroke.key.to_lowercase() == "n"
                {
                    cx.stop_propagation();
                    this.new_chat_dialog = true;
                    cx.notify();
                }
            }))
            .child(
                TitleBar::new("greenchat-title-bar", "GreenChat")
                    .subtitle(TITLE_SUBTITLE)
                    .icon(
                        div()
                            .size(px(20.))
                            .rounded(px(4.))
                            .overflow_hidden()
                            .child(img("AppIcon.png").size_full().object_fit(ObjectFit::Cover)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.navigation(cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_hidden()
                            .rounded_tl(px(8.))
                            .border_t_1()
                            .border_l_1()
                            .border_color(theme.line)
                            .bg(main_bg)
                            .child(page_enter),
                    ),
            );

        for overlay in self.render_overlays(&theme, &colors, cx) {
            root = root.child(overlay);
        }
        root
    }
}

// ---------- shared UI helpers ----------

fn avatar(
    initials: &str,
    color: &str,
    diameter: f32,
    online: bool,
    colors: &GreenChatColors,
) -> Div {
    let mut root = div().relative().flex_none().size(px(diameter)).child(
        PersonPicture::new(initials)
            .initials(initials)
            .size(px(diameter))
            .bg(hex(color))
            .text_color(rgb(0xffffff))
            .border_color(rgba(0x00000000)),
    );
    if online {
        let ring = diameter * 0.42;
        let dot = diameter * 0.28;
        root = root.child(
            div()
                .absolute()
                .right(px(0.))
                .bottom(px(0.))
                .size(px(ring))
                .rounded(px(999.))
                .bg(colors.avatar_ring)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .size(px(dot))
                        .rounded(px(999.))
                        .bg(colors.presence_online),
                ),
        );
    }
    root
}

fn round_accent_button(
    id: impl Into<ElementId>,
    glyph: &'static str,
    label: &'static str,
    diameter: f32,
    enabled: bool,
    theme: &Theme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let theme = *theme;
    let mut button = div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .flex_none()
        .size(px(diameter))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(999.))
        .text_color(if enabled {
            theme.on_accent
        } else {
            theme.text_disabled
        })
        .bg(if enabled {
            theme.accent
        } else {
            theme.fill_disabled
        })
        .child(FontIcon::new(glyph).size(px((diameter * 0.38).max(13.))));
    if enabled {
        button = button
            .focusable()
            .tab_stop(true)
            .focus_visible(move |style| style.shadow(vec![vitral_theme::focus_ring(&theme)]))
            .cursor_pointer()
            .hover(move |style| style.bg(theme.accent_hover))
            .active(move |style| style.bg(theme.accent_pressed))
            .on_click(on_click);
    }
    button
}

fn pill(text: impl Into<SharedString>, bg: Rgba, fg: Rgba, size: f32) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .h(px(size))
        .min_w(px(size))
        .px(spacing::XS)
        .rounded(px(999.))
        .bg(bg)
        .text_color(fg)
        .text_size(px((size * 0.58).max(10.)))
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
}

fn section_title(theme: &Theme, text: &str) -> Div {
    div()
        .text_size(px(15.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.text)
        .child(text.to_string())
}

fn card(theme: &Theme) -> Div {
    div()
        .rounded(px(12.))
        .border_1()
        .border_color(theme.line_strong)
        .bg(theme.card)
}

fn page_heading(theme: &Theme, title: &str, subtitle: &str) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(spacing::XS)
        .child(
            div()
                .display_font()
                .text_size(px(28.))
                .line_height(px(36.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title.to_string()),
        )
        .child(
            div()
                .text_size(px(14.))
                .line_height(px(20.))
                .text_color(theme.text_muted)
                .child(subtitle.to_string()),
        )
}

fn empty_state(
    theme: &Theme,
    colors: &GreenChatColors,
    glyph: &'static str,
    title: &str,
    body: &str,
    diameter: f32,
) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(spacing::M_NUDGE)
        .max_w(px(250.))
        .child(
            div()
                .size(px(diameter))
                .rounded(px(999.))
                .bg(colors.empty_bg)
                .flex()
                .items_center()
                .justify_center()
                .text_color(colors.empty_fg)
                .child(FontIcon::new(glyph).size(px(diameter * 0.38))),
        )
        .child(
            div()
                .text_size(px(15.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text)
                .child(title.to_string()),
        )
        .child(
            div()
                .text_size(px(13.))
                .line_height(px(18.))
                .text_align(gpui::TextAlign::Center)
                .text_color(theme.text_muted)
                .child(body.to_string()),
        )
}

impl GreenChat {
    fn navigation(&self, cx: &mut Context<Self>) -> NavigationView {
        let nav_entity = cx.entity().downgrade();
        let mut nav = NavigationView::new("greenchat-nav")
            .open(self.nav_open)
            .toggle_placement(PaneTogglePlacement::Pane)
            .compact_width(px(56.))
            .width(px(220.))
            .show_footer_when_collapsed(true)
            .on_toggle(move |open, _, cx| {
                let _ = nav_entity.update(cx, |this, cx| {
                    this.nav_open = open;
                    cx.notify();
                });
            });
        let pages = [
            Page::Chats,
            Page::Calls,
            Page::Updates,
            Page::Saved,
            Page::Archived,
        ];
        for page in pages {
            let badge = match page {
                Page::Chats => self.model.unread_total(),
                Page::Archived => self.model.archived_count() as i32,
                _ => 0,
            };
            let badge_text = if badge > 99 {
                "99+".to_string()
            } else {
                badge.to_string()
            };
            let mut item = NavigationViewItem::new(
                ElementId::Name(format!("nav-{}", page.title()).into()),
                page.title(),
            )
            .icon(FontIcon::new(page.icon()))
            .selected(self.page == page)
            .on_click(cx.listener(move |this, _, _, cx| this.go_page(page, cx)));
            if badge > 0 {
                item = item.badge(badge_text);
            }
            nav = nav.item(item);
        }
        let settings = NavigationViewItem::new("nav-ajustes", "Ajustes")
            .icon(FontIcon::new("\u{E713}"))
            .selected(self.page == Page::Settings)
            .on_click(cx.listener(|this, _, _, cx| this.go_page(Page::Settings, cx)));
        nav.footer_item(settings)
    }

    fn notice_element(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let notice = self.notice.as_ref()?;
        let weak = cx.entity().downgrade();
        Some(
            InfoBar::new("page-notice", notice.title.clone())
                .message(notice.message.clone())
                .on_close(move |_, cx| {
                    let _ = weak.update(cx, |this, cx| {
                        this.notice = None;
                        cx.notify();
                    });
                })
                .into_any_element(),
        )
    }

    fn render_chats(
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

    fn render_chat_list(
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
                            .text_size(px(28.))
                            .line_height(px(34.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Chats"),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_muted)
                            .child("Conversaciones de ejemplo"),
                    ),
            )
            .child(round_accent_button(
                "new-chat",
                "\u{E710}",
                "Nuevo chat",
                40.,
                true,
                &theme,
                cx.listener(|this, _, _, cx| {
                    this.new_chat_dialog = true;
                    cx.notify();
                }),
            ));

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
            let Some(chat) = self.model.chat(id).cloned() else {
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
                .rounded(px(10.))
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
                        this.overlay = Some(Overlay::Menu(
                            MenuKind::ContextChat(ctx_id.clone()),
                            event.position,
                        ));
                        cx.notify();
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
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .truncate()
                                        .text_size(px(14.))
                                        .font_weight(if unread {
                                            FontWeight::SEMIBOLD
                                        } else {
                                            FontWeight::NORMAL
                                        })
                                        .text_color(theme.text)
                                        .child(chat.name.clone()),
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
                                        .text_size(px(12.5))
                                        .line_height(px(17.))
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
                                    div()
                                        .flex_none()
                                        .text_size(px(11.))
                                        .text_color(theme.text_muted)
                                        .child(local_time::list_time(
                                            chat.last_activity(),
                                            local_time::now_minutes(),
                                        )),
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
                        .child(empty_state(
                            &theme,
                            &colors,
                            "\u{E721}",
                            "Sin resultados",
                            "Prueba con otro término o cambia el filtro para ver tus conversaciones.",
                            64.,
                        ))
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
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(self.model.user.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme.text_muted)
                            .truncate()
                            .child(self.model.user.about.clone()),
                    ),
            )
            .child(
                IconButton::new("open-settings", "\u{E713}", "Abrir ajustes")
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

    fn render_conversation(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *theme;
        let colors = *colors;
        let scroll_key = (
            self.model.selected_chat.clone(),
            self.model.selected().map(|c| c.messages.len()).unwrap_or(0),
        );
        if self.scroll_selected != scroll_key.0 || self.scroll_message_count != scroll_key.1 {
            self.scroll_selected = scroll_key.0;
            self.scroll_message_count = scroll_key.1;
            self.messages_scroll.scroll_to_bottom();
        }
        let Some(chat) = self.model.selected().cloned() else {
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
                .child(empty_state(
                    &theme,
                    &colors,
                    "\u{E8BD}",
                    "Elige una conversación",
                    "Selecciona un chat de la lista para leer los mensajes o empieza uno nuevo con el botón +.",
                    104.,
                ))
                .child(
                    Button::new("empty-new-chat", "Nuevo chat")
                        .variant(ButtonVariant::Accent)
                        .size(ButtonSize::Regular)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.new_chat_dialog = true;
                            cx.notify();
                        })),
                );
            return content.into_any_element();
        };

        let weak = cx.entity().downgrade();
        let close_notice = weak.clone();
        let notice = self.notice.as_ref().map(|notice| {
            InfoBar::new("chats-notice", notice.title.clone())
                .message(notice.message.clone())
                .on_close(move |_, cx| {
                    let _ = close_notice.update(cx, |this, cx| {
                        this.notice = None;
                        cx.notify();
                    });
                })
                .into_any_element()
        });

        let chat_id = chat.id.clone();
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
                            .text_size(px(15.))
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
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_muted)
                                    .truncate()
                                    .child(chat.header_subtitle()),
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
                    .child(
                        IconButton::new("chat-info", "\u{E946}", "Información del chat")
                            .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                                let at = click_point(event);
                                this.overlay = Some(Overlay::Info(at));
                                cx.notify();
                            })),
                    )
                    .child(
                        IconButton::new("chat-more", "\u{E712}", "Más opciones")
                            .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                                let at = click_point(event);
                                this.overlay = Some(Overlay::Menu(MenuKind::Conversation, at));
                                cx.notify();
                            })),
                    ),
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
                        .text_size(px(12.))
                        .child(chat.pinned_message_preview.clone().unwrap_or_default()),
                )
        });

        let now = local_time::now_minutes();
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
                                .rounded(px(10.))
                                .bg(theme.wash_strong)
                                .text_size(px(12.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.text_muted)
                                .child(local_time::date_divider(message.timestamp, now)),
                        ),
                );
            }
            messages = messages.child(render_message(
                message,
                &chat,
                &theme,
                &colors,
                now,
                show_read_receipts,
            ));
        }

        let send_enabled = !self.composer_text.trim().is_empty();
        let attach_at_handler = cx.listener(|this, event: &ClickEvent, _, cx| {
            let at = click_point(event);
            this.overlay = Some(Overlay::Menu(MenuKind::Attach, at));
            cx.notify();
        });
        let emoji_handler = cx.listener(|this, event: &ClickEvent, _, cx| {
            let at = click_point(event);
            this.overlay = Some(Overlay::Emoji(at));
            cx.notify();
        });
        let send_handler = cx.listener(|this, _, _, cx| this.send_draft(cx));
        let composer_pill = div()
            .flex()
            .items_center()
            .gap(spacing::XXS)
            .flex_1()
            .min_w_0()
            .min_h(px(44.))
            .px(spacing::S_NUDGE)
            .rounded(px(22.))
            .border_1()
            .border_color(colors.composer_border)
            .bg(colors.composer_bg)
            .child(
                IconButton::new("composer-attach", "\u{E723}", "Adjuntar")
                    .rounded(px(16.))
                    .on_click(attach_at_handler),
            )
            .child(div().flex_1().min_w_0().child(self.composer.clone()))
            .child(
                IconButton::new("composer-emoji", "\u{E76E}", "Insertar emoji")
                    .rounded(px(16.))
                    .on_click(emoji_handler),
            );
        let composer_row = div()
            .flex()
            .items_end()
            .gap(spacing::M_NUDGE)
            .px(spacing::XL)
            .pt(spacing::S)
            .pb(spacing::XL)
            .child(composer_pill)
            .child(round_accent_button(
                "composer-send",
                "\u{E724}",
                "Enviar mensaje",
                44.,
                send_enabled,
                &theme,
                send_handler,
            ));

        let conversation = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .children(notice.map(|n| div().px(spacing::L).pt(spacing::M_NUDGE).child(n)))
            .child(header)
            .children(pinned)
            .child(messages)
            .child(composer_row);
        let _ = chat_id;
        conversation.into_any_element()
    }
}

fn click_point(event: &ClickEvent) -> Point<Pixels> {
    match event {
        ClickEvent::Mouse(mouse) => mouse.down.position,
        ClickEvent::Keyboard(keyboard) => keyboard.bounds.bottom_right(),
        _ => point(px(0.), px(0.)),
    }
}

fn shown_status(status: MessageStatus, read_receipts: bool) -> MessageStatus {
    if read_receipts || status != MessageStatus::Read {
        status
    } else {
        MessageStatus::Delivered
    }
}

fn render_message(
    message: &Message,
    chat: &Chat,
    _theme: &Theme,
    colors: &GreenChatColors,
    _now: i64,
    read_receipts: bool,
) -> AnyElement {
    let outgoing = message.is_outgoing();
    let text_color = if outgoing {
        colors.outgoing_text
    } else {
        colors.incoming_text
    };
    let meta_color = if outgoing {
        colors.meta_out
    } else {
        colors.meta_in
    };
    let bubble_bg = if outgoing {
        colors.outgoing_bubble_bg
    } else {
        colors.incoming_bubble_bg
    };
    let bubble_border = if outgoing {
        colors.outgoing_bubble_border
    } else {
        colors.incoming_bubble_border
    };

    let mut bubble = div()
        .flex()
        .flex_col()
        .gap(spacing::S)
        .max_w(px(540.))
        .min_w_0()
        .px(spacing::M)
        .pt(spacing::S)
        .pb(spacing::S)
        .rounded(px(16.))
        .bg(bubble_bg)
        .border_1()
        .border_color(bubble_border)
        .when(!outgoing, |b| b.rounded_tl(px(4.)))
        .when(outgoing, |b| b.rounded_br(px(4.)));

    if message.has_reply() {
        let quote_bg = if outgoing {
            colors.quote_out_bg
        } else {
            colors.quote_in_bg
        };
        bubble = bubble.child(
            div()
                .flex()
                .flex_col()
                .gap(spacing::XXS)
                .w_full()
                .px(spacing::M_NUDGE)
                .py(spacing::S_NUDGE)
                .rounded(px(8.))
                .bg(quote_bg)
                .border_l_3()
                .border_color(colors.quote_bar)
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(colors.brand_foreground)
                        .child(message.reply_author.clone().unwrap_or_default()),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(colors.quote_text)
                        .truncate()
                        .child(message.reply_preview.clone().unwrap_or_default()),
                ),
        );
    }

    if message.is_image() {
        let path = message.image_path.clone().unwrap_or_default();
        bubble = bubble.child(
            div()
                .w(px(316.))
                .h(px(196.))
                .max_w_full()
                .rounded(px(12.))
                .overflow_hidden()
                .bg(colors.image_placeholder)
                .child(img(path).size_full().object_fit(ObjectFit::Cover)),
        );
        if message.has_caption() {
            bubble = bubble.child(
                div()
                    .text_size(px(13.))
                    .line_height(px(18.))
                    .text_color(text_color)
                    .whitespace_normal()
                    .child(message.text.clone()),
            );
        }
    }

    if message.is_voice() {
        let waveform_color = if outgoing {
            colors.waveform_out
        } else {
            colors.waveform_in
        };
        let play_bg = if outgoing {
            colors.voice_play_out
        } else {
            colors.voice_play_in
        };
        let mut waveform = div().flex().items_center().gap(spacing::XXS);
        for height in WAVEFORM {
            waveform = waveform.child(
                div()
                    .w(px(3.))
                    .h(px(height))
                    .rounded(px(2.))
                    .bg(waveform_color),
            );
        }
        bubble = bubble.child(
            div()
                .flex()
                .items_center()
                .gap(spacing::M_NUDGE)
                .min_w(px(220.))
                .child(
                    div()
                        .flex_none()
                        .size(px(36.))
                        .rounded(px(999.))
                        .bg(play_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(colors.brand_foreground)
                        .child(FontIcon::new("\u{E768}").size(px(13.))),
                )
                .child(waveform)
                .child(
                    div().text_size(px(11.)).text_color(meta_color).child(
                        message
                            .voice_duration
                            .clone()
                            .unwrap_or_else(|| "0:00".to_string()),
                    ),
                ),
        );
    }

    if message.is_text_message() {
        bubble = bubble.child(
            div()
                .text_size(px(14.))
                .line_height(px(20.))
                .text_color(text_color)
                .whitespace_normal()
                .child(message.text.clone()),
        );
    }

    let mut meta = div()
        .flex()
        .items_center()
        .justify_end()
        .gap(spacing::XS)
        .w_full()
        .child(
            div()
                .text_size(px(11.))
                .text_color(meta_color)
                .child(local_time::clock(message.timestamp)),
        );
    if outgoing {
        let status = shown_status(message.status, read_receipts);
        let status_color = match status {
            MessageStatus::Read => colors.reaction_accent,
            _ => meta_color,
        };
        match status {
            MessageStatus::Sent => {
                meta = meta.child(
                    div()
                        .text_color(status_color)
                        .child(FontIcon::new("\u{E73E}").size(px(10.))),
                );
            }
            MessageStatus::Delivered | MessageStatus::Read => {
                meta = meta
                    .child(
                        div()
                            .text_color(status_color)
                            .child(FontIcon::new("\u{E73E}").size(px(10.))),
                    )
                    .child(
                        div()
                            .ml(px(-4.))
                            .text_color(status_color)
                            .child(FontIcon::new("\u{E73E}").size(px(10.))),
                    );
            }
        }
    }
    bubble = bubble.child(meta);

    let mut column = div()
        .flex()
        .flex_col()
        .when(outgoing, |c| c.items_end())
        .when(!outgoing, |c| c.items_start())
        .max_w_full();
    if message.show_sender_name(chat.is_group) {
        column = column.child(
            div()
                .ml(spacing::M)
                .mb(spacing::XS)
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors.brand_foreground)
                .child(message.sender_name.clone()),
        );
    }
    column = column.child(bubble);
    if message.has_reaction() {
        column = column.child(
            div()
                .mt(px(-5.))
                .mx(spacing::M_NUDGE)
                .px(spacing::S)
                .py(spacing::XXS)
                .rounded(px(10.))
                .bg(colors.reaction_bg)
                .border_1()
                .border_color(colors.reaction_border)
                .text_size(px(12.))
                .text_color(colors.reaction_text)
                .child(format!(
                    "{} {}",
                    message.reaction_emoji.clone().unwrap_or_default(),
                    message.reaction_count
                )),
        );
    }

    div()
        .w_full()
        .flex()
        .py(spacing::XXS)
        .when(outgoing, |row| row.justify_end().pl(px(64.)))
        .when(!outgoing, |row| row.justify_start().pr(px(64.)))
        .child(column)
        .into_any_element()
}

impl GreenChat {
    fn render_page_scroll(
        &mut self,
        _theme: &Theme,
        _cx: &mut Context<Self>,
        content: impl IntoElement,
    ) -> AnyElement {
        if self.scroll_page != self.page || self.page == Page::Chats {
            self.scroll_page = self.page;
            self.page_scroll.set_offset(point(px(0.), px(0.)));
        }
        ScrollViewer::new("page-scroll")
            .handle(self.page_scroll.clone())
            .size_full()
            .child(content)
            .into_any_element()
    }

    fn render_calls(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *theme;
        let colors = *colors;
        let notice = self.notice_element(cx);
        let visible = self.model.visible_calls();
        let missed_only = self.model.calls_missed_only;
        let missed_summary = self.model.missed_summary();

        let mut rows = div().flex().flex_col();
        if visible.is_empty() {
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(spacing::XXL)
                    .child(empty_state(
                        &theme,
                        &colors,
                        "\u{E717}",
                        "Todo al día",
                        "No tienes llamadas perdidas. Buen momento para devolver una.",
                        64.,
                    )),
            );
        }
        for call in visible {
            let call = call.clone();
            let row_id = format!("call-{}", call.id);
            let call_name = call.name.clone();
            let call_name2 = call.name.clone();
            let row = div()
                .flex()
                .items_center()
                .gap(spacing::L)
                .px(spacing::M)
                .py(spacing::M_NUDGE)
                .child(avatar(
                    &call.initials,
                    &call.avatar_color,
                    44.,
                    false,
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
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .truncate()
                                .child(call.name.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(if call.direction == CallDirection::Missed {
                                    colors.missed
                                } else {
                                    theme.text_muted
                                })
                                .child(call.detail_text()),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .min_w(px(112.))
                        .items_end()
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(theme.text_muted)
                                .child(local_time::list_time(call.timestamp, local_time::now_minutes())),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(theme.text_subtle)
                                .child(call.duration_text()),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(spacing::XXS)
                        .child(
                            IconButton::new(ElementId::Name(format!("{row_id}-voice").into()), "\u{E717}", format!("Llamar a {}", call.name))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.show_notice(
                                        "Modo demo",
                                        format!("Llamada de voz simulada con {call_name}. Esta demo no se conecta a ningún servicio."),
                                        cx,
                                    );
                                })),
                        )
                        .child(
                            IconButton::new(ElementId::Name(format!("{row_id}-video").into()), "\u{E714}", format!("Videollamar a {}", call.name))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.show_notice(
                                        "Modo demo",
                                        format!("Videollamada simulada con {call_name2}. Esta demo no se conecta a ningún servicio."),
                                        cx,
                                    );
                                })),
                        ),
                );
            rows = rows.child(row);
        }

        let new_call_button = Button::new("new-call", "Nueva llamada")
            .variant(ButtonVariant::Accent)
            .size(ButtonSize::Regular)
            .on_click(cx.listener(|this, event: &ClickEvent, _window, cx| {
                let at = click_point(event);
                this.overlay = Some(Overlay::Menu(MenuKind::NewCall, at));
                cx.notify();
            }));

        let calls_entity = cx.entity().downgrade();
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
                    .items_center()
                    .justify_between()
                    .gap(spacing::L)
                    .child(page_heading(
                        &theme,
                        "Llamadas",
                        "Tu historial reciente de llamadas de ejemplo.",
                    ))
                    .child(new_call_button),
            )
            .children(notice)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(spacing::M)
                    .child(
                        SelectorBar::new("calls-filter", ["Todas", "Perdidas"])
                            .appearance(SelectorBarAppearance::Tabs)
                            .selected(if missed_only { 1 } else { 0 })
                            .on_select(move |index, _, cx| {
                                let _ = calls_entity.update(cx, |this, cx| {
                                    this.model.calls_missed_only = index == 1;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(spacing::S_NUDGE)
                            .child(div().size(px(7.)).rounded(px(999.)).bg(colors.missed))
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_muted)
                                    .child(missed_summary),
                            ),
                    ),
            )
            .child(card(&theme).p(spacing::S).child(rows));
        self.render_page_scroll(&theme, cx, content)
    }

    fn render_updates(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *theme;
        let colors = *colors;
        let notice = self.notice_element(cx);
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
            .child(page_heading(
                &theme,
                "Novedades",
                "Estados recientes de tus contactos, solo como muestra visual.",
            ))
            .child(
                Button::new("new-status", "Nuevo estado")
                    .variant(ButtonVariant::Accent)
                    .size(ButtonSize::Regular)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.show_notice(
                            "Modo demo",
                            "Crear estados es una simulación en esta demo.",
                            cx,
                        );
                    })),
            );

        let my_status = card(&theme)
            .p(spacing::XL)
            .flex()
            .items_center()
            .gap(spacing::L)
            .child(
                div()
                    .flex_none()
                    .size(px(58.))
                    .rounded(px(999.))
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
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Mis estados"),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(theme.text_muted)
                            .whitespace_normal()
                            .child("Comparte un momento de ejemplo con tus contactos."),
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
            .children(notice)
            .child(my_status)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .mt(spacing::XS)
                    .child(section_title(&theme, "Recientes"))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_muted)
                            .child("Toca una tarjeta para verla completa"),
                    ),
            )
            .child(grid);
        self.render_page_scroll(&theme, cx, content)
    }

    fn render_saved(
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
            let mut row = card(&theme)
                .px(spacing::XL)
                .py(spacing::L)
                .flex()
                .items_center()
                .gap(spacing::L)
                .child(
                    div()
                        .flex_none()
                        .size(px(46.))
                        .rounded(px(12.))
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
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .whitespace_normal()
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(theme.text_muted)
                                .child(subtitle),
                        ),
                );
            if let Some(tag) = tag {
                row = row.child(
                    div()
                        .flex_none()
                        .px(spacing::S)
                        .py(spacing::XS)
                        .rounded(px(10.))
                        .bg(theme.wash_strong)
                        .text_size(px(11.))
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
            .child(page_heading(
                &theme,
                "Guardados",
                "Mensajes y momentos que quieres tener a mano.",
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(spacing::L)
                    .p(spacing::XL)
                    .rounded(px(14.))
                    .bg(colors.brand_soft_bg)
                    .child(
                        div()
                            .flex_none()
                            .size(px(42.))
                            .rounded(px(999.))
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
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Tu rincón tranquilo"),
                            )
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .opacity(0.86)
                                    .whitespace_normal()
                                    .child("Aquí reunimos los mensajes que guardas para volver a ellos cuando quieras. Estos son ejemplos de esta sesión."),
                            ),
                    ),
            )
            .child(div().mt(spacing::XS).child(section_title(&theme, "Guardado recientemente")))
            .child(items)
            .child(
                div()
                    .text_align(gpui::TextAlign::Center)
                    .text_size(px(12.))
                    .text_color(theme.text_subtle)
                    .child("Los elementos guardados son datos de ejemplo y no se sincronizan."),
            );
        self.render_page_scroll(&theme, cx, content)
    }

    fn render_archived(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *theme;
        let colors = *colors;
        let notice = self.notice_element(cx);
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
                    .child(empty_state(
                        &theme,
                        &colors,
                        "\u{E7B8}",
                        "No hay chats archivados",
                        "Cuando archives una conversación aparecerá aquí sin ocupar tu lista principal.",
                        64.,
                    )),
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
                                        .text_size(px(14.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .truncate()
                                        .child(chat.name.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.))
                                        .text_color(theme.text_subtle)
                                        .child(local_time::list_time(
                                            chat.last_activity(),
                                            local_time::now_minutes(),
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(theme.text_muted)
                                .truncate()
                                .child(chat.last_message_preview()),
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
                                    this.notice = None;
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
                    .child(page_heading(
                        &theme,
                        "Archivados",
                        "Chats que guardaste fuera de tu lista principal. Ábrelos para devolverlos a Chats o desarchívalos cuando quieras.",
                    ))
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .items_center()
                            .gap(spacing::S_NUDGE)
                            .px(spacing::M)
                            .py(spacing::S_NUDGE)
                            .rounded(px(14.))
                            .bg(colors.brand_soft_bg)
                            .text_color(colors.brand_soft_fg)
                            .text_size(px(13.))
                            .child(FontIcon::new("\u{E7B8}").size(px(13.)))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(count.to_string()),
                            )
                            .child("archivados"),
                    ),
            )
            .children(notice)
            .child(card(&theme).p(spacing::S).child(rows));
        self.render_page_scroll(&theme, cx, content)
    }

    fn render_settings(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *theme;
        let colors = *colors;
        let notice = self.notice_element(cx);
        let user = self.model.user.clone();
        let settings = self.model.settings.clone();

        let profile = card(&theme)
            .p(spacing::XL)
            .flex()
            .items_center()
            .gap(spacing::L)
            .child(avatar(
                &user.initials,
                &user.avatar_color,
                60.,
                false,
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
                            .text_size(px(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(user.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(theme.text_muted)
                            .child(user.about.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_subtle)
                            .child(user.phone.clone()),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .px(spacing::M_NUDGE)
                    .py(spacing::XS)
                    .rounded(px(12.))
                    .bg(colors.brand_soft_bg)
                    .text_size(px(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.brand_soft_fg)
                    .child("Cuenta de ejemplo"),
            );

        let appearance = card(&theme)
            .p(spacing::XL)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(spacing::L)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap(spacing::XXS)
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Tema de la aplicación"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(theme.text_muted)
                                    .whitespace_normal()
                                    .child("Elige entre seguir a Windows, el tema claro o el oscuro. El cambio se aplica al instante."),
                            ),
                    )
                    .child(self.theme_combo.clone()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(spacing::L)
                    .mt(spacing::L)
                    .pt(spacing::L)
                    .border_t_1()
                    .border_color(theme.line)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap(spacing::XXS)
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Fondo de ventana"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(theme.text_muted)
                                    .whitespace_normal()
                                    .child("Mica y Mica Alt son opcionales; requieren Windows 11 22H2 o posterior y desactivan ClearType."),
                            ),
                    )
                    .child(self.backdrop_combo.clone()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(spacing::L)
                    .mt(spacing::L)
                    .pt(spacing::L)
                    .border_t_1()
                    .border_color(theme.line)
                    .child(
                        div()
                            .flex_none()
                            .size(px(36.))
                            .rounded(px(999.))
                            .bg(theme.accent),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .gap(spacing::XXS)
                            .child(
                                div()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Jade de GreenChat"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(theme.text_muted)
                                    .whitespace_normal()
                                    .child("El acento de la app: botones, selección, interruptores e insignias comparten este color."),
                            ),
                    ),
            );

        let settings_entity = cx.entity().downgrade();
        let toggle_row = |label: &'static str,
                          description: &'static str,
                          checked: bool,
                          id: &'static str,
                          handler: fn(&mut Settings, bool)| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(spacing::L)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .gap(spacing::XXS)
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(label),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(theme.text_muted)
                                .whitespace_normal()
                                .child(description),
                        ),
                )
                .child({
                    let settings_entity = settings_entity.clone();
                    ToggleSwitch::new(id)
                        .label(label)
                        .on(checked)
                        .on_change(move |on, _, cx| {
                            let _ = settings_entity.update(cx, |this, cx| {
                                handler(&mut this.model.settings, on);
                                cx.notify();
                            });
                        })
                })
        };

        let privacy = card(&theme)
            .p(spacing::XL)
            .child(toggle_row(
                "Confirmaciones de lectura",
                "Muestra el doble check en tus mensajes cuando se han leído.",
                settings.read_receipts_enabled,
                "toggle-receipts",
                |s, on| s.read_receipts_enabled = on,
            ))
            .child(
                div()
                    .mt(spacing::L)
                    .text_size(px(12.))
                    .text_color(theme.text_subtle)
                    .whitespace_normal()
                    .child("Las preferencias se aplican solo durante esta sesión de demostración."),
            );

        let demo_data = card(&theme)
            .p(spacing::XL)
            .flex()
            .items_center()
            .justify_between()
            .gap(spacing::L)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(spacing::XXS)
                    .child(
                        div()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Volver a las conversaciones iniciales"),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(theme.text_muted)
                            .whitespace_normal()
                            .child("Restablece chats, mensajes, filtros y archivados. No cambia el tema ni estas preferencias."),
                    ),
            )
            .child(
                Button::new("reset-demo", "Restablecer chats de ejemplo")
                    .on_click(cx.listener(|this, _, _, cx| this.reset_demo(cx))),
            );

        let about = card(&theme)
            .p(spacing::XL)
            .flex()
            .items_start()
            .gap(spacing::L)
            .child(
                div()
                    .flex_none()
                    .size(px(56.))
                    .rounded(px(12.))
                    .overflow_hidden()
                    .child(img("AppIcon.png").size_full().object_fit(ObjectFit::Cover)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(spacing::S_NUDGE)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(spacing::M_NUDGE)
                            .child(
                                div()
                                    .text_size(px(17.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("GreenChat"),
                            )
                            .child(
                                div()
                                    .px(spacing::S)
                                    .py(spacing::XXS)
                                    .rounded(px(9.))
                                    .bg(theme.wash_strong)
                                    .text_size(px(11.))
                                    .text_color(theme.text_muted)
                                    .child("Versión 1.0.0 · Demo UI"),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(px(19.))
                            .text_color(theme.text_muted)
                            .whitespace_normal()
                            .child("Un cliente de mensajería de demostración con la calma de Fluent Design. Todo lo que ves son datos de ejemplo: no se conecta a WhatsApp ni a ningún servicio externo."),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(spacing::S)
                            .child(tech_tag("Vitral", &colors))
                            .child(tech_tag("Fluent Design", &colors))
                            .child(tech_tag("Rust · GPUI", &colors)),
                    ),
            );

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
            .child(page_heading(
                &theme,
                "Ajustes",
                "Personaliza la apariencia y las preferencias de esta demo.",
            ))
            .children(notice)
            .child(profile)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::S)
                    .child(
                        div()
                            .mt(spacing::S_NUDGE)
                            .ml(spacing::XXS)
                            .child(section_title(&theme, "Apariencia")),
                    )
                    .child(appearance),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::S)
                    .child(
                        div()
                            .mt(spacing::S_NUDGE)
                            .ml(spacing::XXS)
                            .child(section_title(&theme, "Privacidad")),
                    )
                    .child(privacy),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::S)
                    .child(
                        div()
                            .mt(spacing::S_NUDGE)
                            .ml(spacing::XXS)
                            .child(section_title(&theme, "Datos de ejemplo")),
                    )
                    .child(demo_data),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::S)
                    .child(
                        div()
                            .mt(spacing::S_NUDGE)
                            .ml(spacing::XXS)
                            .child(section_title(&theme, "Acerca de GreenChat")),
                    )
                    .child(about),
            );
        self.render_page_scroll(&theme, cx, content)
    }
}

fn backdrop_appearance(index: usize) -> WindowBackgroundAppearance {
    match index {
        1 => WindowBackgroundAppearance::MicaBackdrop,
        2 => WindowBackgroundAppearance::MicaAltBackdrop,
        _ => WindowBackgroundAppearance::Opaque,
    }
}

fn tech_tag(text: &str, colors: &GreenChatColors) -> Div {
    div()
        .px(spacing::S)
        .py(spacing::XXS)
        .rounded(px(10.))
        .bg(colors.brand_soft_bg)
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(colors.brand_soft_fg)
        .child(text.to_string())
}

fn render_status_card(
    update: &StatusUpdate,
    theme: &Theme,
    colors: &GreenChatColors,
    cx: &mut Context<GreenChat>,
) -> AnyElement {
    let theme = *theme;
    let colors = *colors;
    let is_photo = update.kind == StatusKind::Photo;
    let card_id = format!("status-card-{}", update.id);
    let update_id = update.id.clone();
    let label = format!("Ver estado de {}", update.author_name);

    let mut bg_layer = div().absolute().inset_0();
    if is_photo {
        if let Some(path) = &update.image_path {
            bg_layer = bg_layer.child(img(path.clone()).size_full().object_fit(ObjectFit::Cover));
        }
        bg_layer = bg_layer.child(div().absolute().inset_0().bg(linear_gradient(
            180.,
            linear_color_stop(rgba(0x00000000), 0.25),
            linear_color_stop(rgba(0x0a1412d9), 1.),
        )));
    } else {
        bg_layer = bg_layer
            .bg(linear_gradient(
                135.,
                linear_color_stop(rgb(0x147d6a), 0.),
                linear_color_stop(rgb(0x082f2a), 1.),
            ))
            .child(
                div()
                    .absolute()
                    .left(px(16.))
                    .top(px(0.))
                    .font_family("Georgia")
                    .text_size(px(84.))
                    .text_color(rgba(0xfff7e933))
                    .child("“"),
            );
    }

    let ring_color = if update.is_seen {
        colors.status_ring_seen
    } else {
        rgb(0xfff7e9)
    };
    let top_avatar = div()
        .flex_none()
        .size(px(45.))
        .rounded(px(999.))
        .border_2()
        .border_color(ring_color)
        .flex()
        .items_center()
        .justify_center()
        .child(avatar(
            &update.initials,
            &update.avatar_color,
            35.,
            false,
            &colors,
        ));

    let mut body = div()
        .relative()
        .flex()
        .flex_col()
        .size_full()
        .min_w_0()
        .p(spacing::L)
        .child(top_avatar);
    if is_photo {
        body = body.child(div().flex_1()).child(
            div()
                .flex()
                .flex_col()
                .gap(spacing::S)
                .px(spacing::XXS)
                .pb(spacing::S)
                .text_size(px(14.))
                .line_height(px(19.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(0xffffff))
                .whitespace_normal()
                .child(update.text.clone()),
        );
    } else {
        body = body.child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .justify_center()
                .px(spacing::S)
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .font_family("Georgia")
                        .text_size(px(22.))
                        .line_height(px(28.))
                        .text_color(rgb(0xfff7e9))
                        .whitespace_normal()
                        .child(update.text.clone()),
                ),
        );
    }
    body = body.child(
        div()
            .flex()
            .flex_col()
            .gap(spacing::XXS)
            .px(spacing::XXS)
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(0xffffff))
                    .truncate()
                    .child(update.author_name.clone()),
            )
            .child(
                div()
                    .text_size(px(11.5))
                    .text_color(rgba(0xfff7e9d9))
                    .child(update.time_label.clone()),
            ),
    );

    div()
        .id(card_id)
        .role(Role::Button)
        .aria_label(label)
        .focusable()
        .tab_stop(true)
        .focus_visible(move |style| style.shadow(vec![vitral_theme::focus_ring(&theme)]))
        .relative()
        .w_full()
        .h(px(292.))
        .rounded(px(18.))
        .overflow_hidden()
        .bg(rgb(0x173b34))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.model.mark_status_seen(&update_id);
            this.status_dialog = Some(update_id.clone());
            cx.notify();
        }))
        .child(bg_layer)
        .child(body)
        .into_any_element()
}

impl GreenChat {
    fn menu_items(&mut self, kind: MenuKind, cx: &mut Context<Self>) -> Vec<MenuFlyoutItem> {
        let mut items = Vec::new();
        match kind {
            MenuKind::ContextChat(chat_id) => {
                if let Some(chat) = self.model.chat(&chat_id).cloned() {
                    let pin_label = if chat.is_pinned {
                        "Desfijar chat"
                    } else {
                        "Fijar chat"
                    };
                    let read_label = if chat.is_unread() {
                        "Marcar como leído"
                    } else {
                        "Marcar como no leído"
                    };
                    let mute_label = if chat.is_muted {
                        "Activar notificaciones"
                    } else {
                        "Silenciar notificaciones"
                    };
                    let id_pin = chat_id.clone();
                    let id_read = chat_id.clone();
                    let id_mute = chat_id.clone();
                    let id_archive = chat_id.clone();
                    items.push(MenuFlyoutItem::new(pin_label).icon("\u{E718}").on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.model.toggle_pin(&id_pin);
                            this.overlay = None;
                            cx.notify();
                        }),
                    ));
                    items.push(MenuFlyoutItem::new(read_label).icon("\u{E8BD}").on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.model.toggle_read(&id_read);
                            this.overlay = None;
                            cx.notify();
                        }),
                    ));
                    items.push(MenuFlyoutItem::new(mute_label).icon("\u{E74F}").on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.model.toggle_mute(&id_mute);
                            this.overlay = None;
                            cx.notify();
                        }),
                    ));
                    items.push(MenuFlyoutSeparator.into());
                    items.push(
                        MenuFlyoutItem::new("Archivar chat")
                            .icon("\u{E7B8}")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.model.archive_chat(&id_archive);
                                this.overlay = None;
                                this.messages_scroll.scroll_to_bottom();
                                cx.notify();
                            })),
                    );
                }
            }
            MenuKind::Conversation => {
                if let Some(chat) = self.model.selected().cloned() {
                    let pin_label = if chat.is_pinned {
                        "Desfijar chat"
                    } else {
                        "Fijar chat"
                    };
                    let mute_label = if chat.is_muted {
                        "Activar notificaciones"
                    } else {
                        "Silenciar notificaciones"
                    };
                    let id = chat.id.clone();
                    items.push(MenuFlyoutItem::new(pin_label).icon("\u{E718}").on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.model.toggle_pin(&id);
                            this.overlay = None;
                            cx.notify();
                        }),
                    ));
                    items.push(MenuFlyoutItem::new(mute_label).icon("\u{E74F}").on_click(
                        cx.listener(|this, _, _, cx| {
                            if let Some(id) = this.model.selected_chat.clone() {
                                this.model.toggle_mute(&id);
                                let muted = this.model.chat(&id).is_some_and(|c| c.is_muted);
                                this.overlay = None;
                                let message = if muted {
                                    "Notificaciones del chat silenciadas."
                                } else {
                                    "Notificaciones del chat activadas."
                                };
                                this.show_notice("Modo demo", message, cx);
                            }
                        }),
                    ));
                    items.push(MenuFlyoutSeparator.into());
                    items.push(
                        MenuFlyoutItem::new("Archivar chat")
                            .icon("\u{E7B8}")
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(id) = this.model.selected_chat.clone() {
                                    this.model.archive_chat(&id);
                                    this.overlay = None;
                                    this.messages_scroll.scroll_to_bottom();
                                    cx.notify();
                                }
                            })),
                    );
                }
            }
            MenuKind::Attach => {
                items.push(
                    MenuFlyoutItem::new("Foto")
                        .icon("\u{E91B}")
                        .on_click(cx.listener(|this, _, _, cx| this.send_photo(cx))),
                );
                items.push(MenuFlyoutItem::new("Documento").icon("\u{E8A5}").on_click(
                    cx.listener(|this, _, _, cx| {
                        this.overlay = None;
                        this.show_notice(
                            "Modo demo",
                            "El adjunto «documento» es una simulación en esta demo.",
                            cx,
                        );
                    }),
                ));
                items.push(MenuFlyoutItem::new("Ubicación").icon("\u{E707}").on_click(
                    cx.listener(|this, _, _, cx| {
                        this.overlay = None;
                        this.show_notice(
                            "Modo demo",
                            "El adjunto «ubicación» es una simulación en esta demo.",
                            cx,
                        );
                    }),
                ));
                items.push(
                    MenuFlyoutItem::new("Contacto")
                        .icon("\u{E77B}")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.overlay = None;
                            this.show_notice(
                                "Modo demo",
                                "El adjunto «contacto» es una simulación en esta demo.",
                                cx,
                            );
                        })),
                );
            }
            MenuKind::NewCall => {
                let names = [
                    "Sofía Herrera",
                    "Mateo Rivas",
                    "Lucía Fernández",
                    "Diego Morales",
                    "Elena Torres",
                ];
                for name in names {
                    items.push(
                        MenuFlyoutItem::new(name)
                            .icon("\u{E717}")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.overlay = None;
                                this.show_notice(
                                    "Modo demo",
                                    format!("Llamada de voz simulada a {name}. Esta demo no se conecta a ningún servicio."),
                                    cx,
                                );
                            })),
                    );
                }
            }
        }
        items
    }
    fn render_overlays(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let theme = *theme;
        let colors = *colors;
        let mut overlays = Vec::new();
        if let Some(overlay) = self.overlay.clone() {
            let element = match overlay {
                Overlay::Menu(kind, at) => {
                    let anchor = match &kind {
                        MenuKind::ContextChat(_) | MenuKind::Attach => Anchor::TopLeft,
                        _ => Anchor::TopRight,
                    };
                    let items = self.menu_items(kind, cx);
                    let close = cx.entity().downgrade();
                    MenuFlyout::new("greenchat-menu")
                        .open(true)
                        .at(at)
                        .anchor(anchor)
                        .offset(point(px(0.), px(6.)))
                        .items(items)
                        .on_dismiss(move |_, cx| {
                            let _ = close.update(cx, |this, cx| {
                                this.overlay = None;
                                cx.notify();
                            });
                        })
                        .into_any_element()
                }
                Overlay::Info(at) => {
                    let close = cx.entity().downgrade();
                    let content = self.info_content(&theme, &colors);
                    Flyout::new("greenchat-info")
                        .open(true)
                        .at(at)
                        .placement(FlyoutPlacementMode::BottomEdgeAlignedRight)
                        .on_dismiss(move |_, cx| {
                            let _ = close.update(cx, |this, cx| {
                                this.overlay = None;
                                cx.notify();
                            });
                        })
                        .content(content)
                        .into_any_element()
                }
                Overlay::Emoji(at) => {
                    let close = cx.entity().downgrade();
                    let content = self.emoji_content(&theme, cx);
                    Flyout::new("greenchat-emoji")
                        .open(true)
                        .at(at)
                        .placement(FlyoutPlacementMode::TopEdgeAlignedRight)
                        .on_dismiss(move |_, cx| {
                            let _ = close.update(cx, |this, cx| {
                                this.overlay = None;
                                cx.notify();
                            });
                        })
                        .content(content)
                        .into_any_element()
                }
            };
            overlays.push(element);
        }

        if self.new_chat_dialog {
            overlays.push(self.render_new_chat_dialog(&theme, &colors, cx));
        }
        if let Some(status_id) = self.status_dialog.clone() {
            overlays.push(self.render_status_dialog(&status_id, &theme, &colors, cx));
        }
        overlays
    }

    fn info_content(&self, theme: &Theme, colors: &GreenChatColors) -> AnyElement {
        let Some(chat) = self.model.selected().cloned() else {
            return div().into_any_element();
        };
        let theme = *theme;
        let colors = *colors;
        div()
            .w(px(320.))
            .flex()
            .flex_col()
            .gap(spacing::L)
            .p(spacing::XL)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(spacing::XS)
                    .child(avatar(
                        &chat.initials,
                        &chat.avatar_color,
                        72.,
                        chat.is_online,
                        &colors,
                    ))
                    .child(
                        div()
                            .mt(spacing::S_NUDGE)
                            .text_size(px(18.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(chat.name.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_muted)
                            .child(chat.header_subtitle()),
                    ),
            )
            .child(div().h(px(1.)).bg(theme.line))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::XXS)
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_muted)
                            .child("Teléfono"),
                    )
                    .child(div().text_size(px(14.)).child(chat.phone.clone())),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::XXS)
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_muted)
                            .child("Descripción"),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .line_height(px(19.))
                            .whitespace_normal()
                            .child(chat.about.clone()),
                    ),
            )
            .into_any_element()
    }

    fn emoji_content(&mut self, _theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let entity = cx.entity().downgrade();
        let mut grid = GridView::new("greenchat-emoji-grid")
            .selection_mode(ListViewSelectionMode::None)
            .w(px(264.))
            .h(px(174.));
        for emoji in EMQUIS {
            grid = grid.item(
                GridViewItem::new()
                    .size(px(42.))
                    .child(div().text_size(px(20.)).child(emoji)),
            );
        }
        div()
            .p(spacing::S)
            .child(grid.on_item_click(move |ix, _, cx| {
                let emoji = EMQUIS.get(ix).copied().unwrap_or_default();
                let _ = entity.update(cx, |this, cx| {
                    let current = this.composer.read(cx).text().to_string();
                    this.composer.update(cx, |field, cx| {
                        field.set_text(format!("{current}{emoji}"));
                        cx.notify();
                    });
                    this.overlay = None;
                    cx.notify();
                });
            }))
            .into_any_element()
    }
    fn render_new_chat_dialog(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *theme;
        let colors = *colors;
        let close = cx.entity().downgrade();
        let contacts_for_click = self.model.contacts.clone();
        let entity = cx.entity();
        let rows = ListView::new("contacts-list")
            .h(px(300.))
            .selection_mode(ListViewSelectionMode::None)
            .items(self.model.contacts.iter().map(|contact| {
                ListViewItem::new()
                    .leading(avatar(
                        &contact.initials,
                        &contact.avatar_color,
                        42.,
                        false,
                        &colors,
                    ))
                    .title(contact.name.clone())
                    .subtitle(contact.subtitle.clone())
            }))
            .on_item_click(move |index, _, cx| {
                entity.update(cx, |this, cx| {
                    if let Some(contact) = contacts_for_click.get(index).cloned() {
                        this.start_chat(&contact, cx);
                    }
                });
            });

        ContentDialog::new("new-chat-dialog", "Nuevo chat")
            .open(true)
            .width(px(420.))
            .close_label("Cancelar")
            .on_dismiss(move |_, cx| {
                let _ = close.update(cx, |this, cx| {
                    this.new_chat_dialog = false;
                    cx.notify();
                });
            })
            .child(
                div()
                    .text_size(px(13.))
                    .text_color(theme.text_muted)
                    .whitespace_normal()
                    .child("Elige un contacto para abrir una conversación de ejemplo."),
            )
            .child(rows)
            .into_any_element()
    }
    fn render_status_dialog(
        &mut self,
        status_id: &str,
        theme: &Theme,
        colors: &GreenChatColors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *theme;
        let colors = *colors;
        let Some(item) = self.model.status(status_id).cloned() else {
            return div().into_any_element();
        };
        let close = cx.entity().downgrade();
        let mut content =
            div()
                .flex()
                .flex_col()
                .gap(spacing::M)
                .child(div().flex().justify_center().child(avatar(
                    &item.initials,
                    &item.avatar_color,
                    56.,
                    false,
                    &colors,
                )));
        if item.kind == StatusKind::Photo {
            content = content.child(
                div()
                    .w_full()
                    .h(px(290.))
                    .rounded(px(12.))
                    .overflow_hidden()
                    .bg(colors.image_placeholder)
                    .child(
                        img(item.image_path.clone().unwrap_or_default())
                            .size_full()
                            .object_fit(ObjectFit::Cover),
                    ),
            );
            content = content.child(
                div()
                    .text_size(px(14.))
                    .whitespace_normal()
                    .child(item.text.clone()),
            );
        } else {
            content = content.child(
                div()
                    .w_full()
                    .rounded(px(12.))
                    .px(spacing::XXL)
                    .py(spacing::XXL)
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(rgb(0x147d6a), 0.),
                        linear_color_stop(rgb(0x082f2a), 1.),
                    ))
                    .font_family("Georgia")
                    .text_size(px(22.))
                    .line_height(px(30.))
                    .text_color(rgb(0xfff7e9))
                    .whitespace_normal()
                    .child(format!("«{}»", item.text)),
            );
        }
        content = content.child(
            div()
                .text_size(px(12.))
                .text_color(theme.text_muted)
                .child(item.time_label.clone()),
        );

        ContentDialog::new("status-dialog", item.author_name.clone())
            .open(true)
            .width(px(420.))
            .close_label("Cerrar")
            .on_dismiss(move |_, cx| {
                let _ = close.update(cx, |this, cx| {
                    this.status_dialog = None;
                    cx.notify();
                });
            })
            .child(content)
            .into_any_element()
    }
}

fn main() {
    application()
        .with_assets(GreenChatAssets)
        .run(|cx: &mut App| {
            vitral_ui::init(cx);
            greenchat_theme_set().apply(cx);

            let bounds = Bounds::centered(None, size(px(1320.), px(850.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some("GreenChat".into()),
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    window_background: gpui::WindowBackgroundAppearance::Opaque,
                    ..Default::default()
                },
                |window, cx| cx.new(|cx| GreenChat::new(window, cx)),
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hiding_read_receipts_hides_the_read_state() {
        assert_eq!(shown_status(MessageStatus::Read, true), MessageStatus::Read);
        assert_eq!(
            shown_status(MessageStatus::Read, false),
            MessageStatus::Delivered
        );
        assert_eq!(
            shown_status(MessageStatus::Sent, false),
            MessageStatus::Sent
        );
    }
}
