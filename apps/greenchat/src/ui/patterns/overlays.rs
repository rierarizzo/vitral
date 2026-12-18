//! Overlays: menus, flyouts, emoji picker and dialogs.

use gpui::{
    Anchor, AnyElement, Context, FontWeight, IntoElement, ObjectFit, ParentElement, Styled, div,
    img, linear_color_stop, linear_gradient, point, prelude::*, px, rgb,
};
use vitral_ui::prelude::*;
use vitral_ui::theme::Theme;

use crate::application::controller::{GreenChat, MenuAnchor, MenuKind};
use crate::domain::model::*;
use crate::infrastructure::theme::GreenChatColors;
use crate::ui::components::avatar::avatar;

const EMQUIS: [&str; 24] = [
    "😀", "😄", "😊", "🥹", "😍", "😘", "😂", "🤣", "🙌", "👏", "🙏", "💪", "✨", "🌿", "☕", "🎉",
    "❤️", "💚", "🔥", "👀", "👍", "🤝", "📌", "✅",
];

impl GreenChat {
    pub(crate) fn menu_items(
        &mut self,
        kind: MenuKind,
        cx: &mut Context<Self>,
    ) -> Vec<MenuFlyoutItem> {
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
                            this.close_overlays();
                            cx.notify();
                        }),
                    ));
                    items.push(MenuFlyoutItem::new(read_label).icon("\u{E8BD}").on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.model.toggle_read(&id_read);
                            this.close_overlays();
                            cx.notify();
                        }),
                    ));
                    items.push(MenuFlyoutItem::new(mute_label).icon("\u{E74F}").on_click(
                        cx.listener(move |this, _, _, cx| {
                            this.model.toggle_mute(&id_mute);
                            this.close_overlays();
                            cx.notify();
                        }),
                    ));
                    items.push(MenuFlyoutSeparator.into());
                    items.push(
                        MenuFlyoutItem::new("Archivar chat")
                            .icon("\u{E7B8}")
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.model.archive_chat(&id_archive);
                                this.close_overlays();
                                this.messages_scroll.scroll_to_bottom();
                                cx.notify();
                            })),
                    );
                }
            }
            MenuKind::Conversation => {
                if let Some(chat) = self.model.selected() {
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
                            this.close_overlays();
                            cx.notify();
                        }),
                    ));
                    items.push(MenuFlyoutItem::new(mute_label).icon("\u{E74F}").on_click(
                        cx.listener(|this, _, _, cx| {
                            if let Some(id) = this.model.selected_chat.clone() {
                                this.model.toggle_mute(&id);
                                let muted = this.model.chat(&id).is_some_and(|c| c.is_muted);
                                this.close_overlays();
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
                                    this.close_overlays();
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
                        this.close_overlays();
                        this.show_notice(
                            "Modo demo",
                            "El adjunto «documento» es una simulación en esta demo.",
                            cx,
                        );
                    }),
                ));
                items.push(MenuFlyoutItem::new("Ubicación").icon("\u{E707}").on_click(
                    cx.listener(|this, _, _, cx| {
                        this.close_overlays();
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
                            this.close_overlays();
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
                                this.close_overlays();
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

    pub(crate) fn render_overlays(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let theme = *theme;
        let colors = *colors;
        let mut overlays = Vec::new();

        let menu_open = self.menu_open;
        let menu_kind = self.menu_overlay.as_ref().map(|(kind, _)| kind.clone());
        let menu_target = self.menu_overlay.as_ref().map(|(_, anchor)| anchor.clone());
        let menu_anchor = match &menu_kind {
            Some(MenuKind::ContextChat(_) | MenuKind::Attach) => Anchor::TopLeft,
            _ => Anchor::TopRight,
        };
        let menu_items = match menu_kind {
            Some(kind) => self.menu_items(kind, cx),
            None => Vec::new(),
        };
        let close_menu = cx.entity().downgrade();
        let menu = MenuFlyout::new("greenchat-menu")
            .open(menu_open)
            .anchor(menu_anchor)
            .offset(point(px(0.), px(6.)))
            .items(menu_items)
            .on_dismiss(move |_, cx| {
                let _ = close_menu.update(cx, |this, cx| {
                    this.close_overlays();
                    cx.notify();
                });
            });
        let menu = match menu_target {
            Some(MenuAnchor::Bounds(bounds)) => menu.target(bounds),
            Some(MenuAnchor::Point(at)) => menu.at(at),
            None => menu.at(point(px(0.), px(0.))),
        };
        overlays.push(menu.into_any_element());

        let info_content = if self.info_overlay.is_some() {
            self.info_content(&theme, &colors)
        } else {
            div().into_any_element()
        };
        let close_info = cx.entity().downgrade();
        let info = Flyout::new("greenchat-info")
            .open(self.info_open)
            .placement(FlyoutPlacementMode::BottomEdgeAlignedRight)
            .on_dismiss(move |_, cx| {
                let _ = close_info.update(cx, |this, cx| {
                    this.close_overlays();
                    cx.notify();
                });
            })
            .content(info_content);
        let info = match self.info_overlay {
            Some(bounds) => info.target(bounds),
            None => info.at(point(px(0.), px(0.))),
        };
        overlays.push(info.into_any_element());

        let emoji_content = if self.emoji_overlay.is_some() {
            self.emoji_content(&theme, cx)
        } else {
            div().into_any_element()
        };
        let close_emoji = cx.entity().downgrade();
        let emoji = Flyout::new("greenchat-emoji")
            .open(self.emoji_open)
            .placement(FlyoutPlacementMode::TopEdgeAlignedRight)
            .on_dismiss(move |_, cx| {
                let _ = close_emoji.update(cx, |this, cx| {
                    this.close_overlays();
                    cx.notify();
                });
            })
            .content(emoji_content);
        let emoji = match self.emoji_overlay {
            Some(bounds) => emoji.target(bounds),
            None => emoji.at(point(px(0.), px(0.))),
        };
        overlays.push(emoji.into_any_element());

        overlays.push(self.render_new_chat_dialog(&theme, &colors, cx));
        overlays.push(self.render_status_dialog(&theme, &colors, cx));
        overlays
    }

    pub(crate) fn info_content(&self, theme: &Theme, colors: &GreenChatColors) -> AnyElement {
        let Some(chat) = self.model.selected() else {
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
                            .text_body_large()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(chat.name.clone()),
                    )
                    .child(
                        TextBlock::new(chat.header_subtitle())
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
                    ),
            )
            .child(div().h(px(1.)).bg(theme.line))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::XXS)
                    .child(
                        TextBlock::new("Teléfono")
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
                    )
                    .child(div().text_body().child(chat.phone.clone())),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::XXS)
                    .child(
                        TextBlock::new("Descripción")
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
                    )
                    .child(
                        div()
                            .text_body()
                            .whitespace_normal()
                            .child(chat.about.clone()),
                    ),
            )
            .into_any_element()
    }

    pub(crate) fn emoji_content(&mut self, _theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let entity = cx.entity().downgrade();
        let mut grid = GridView::new("greenchat-emoji-grid")
            .selection_mode(ListViewSelectionMode::None)
            .w(px(264.))
            .h(px(174.));
        for emoji in EMQUIS {
            grid = grid.item(
                GridViewItem::new()
                    .size(px(42.))
                    .accessibility_label(format!("Insertar {emoji}"))
                    .child(div().text_subtitle().child(emoji)),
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
                    this.close_overlays();
                    cx.notify();
                });
            }))
            .into_any_element()
    }

    pub(crate) fn render_new_chat_dialog(
        &mut self,
        _theme: &Theme,
        colors: &GreenChatColors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = *colors;
        let open = self.new_chat_dialog;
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
            .open(open)
            .width(px(420.))
            .close_label("Cancelar")
            .on_dismiss(move |_, cx| {
                let _ = close.update(cx, |this, cx| {
                    this.new_chat_dialog = false;
                    cx.notify();
                });
            })
            .child(
                TextBlock::new("Elige un contacto para abrir una conversación de ejemplo.")
                    .variant(TextVariant::Body)
                    .color(TextColor::Muted)
                    .whitespace_normal(),
            )
            .child(rows)
            .into_any_element()
    }

    pub(crate) fn render_status_dialog(
        &mut self,
        _theme: &Theme,
        colors: &GreenChatColors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let colors = *colors;
        let open = self.status_dialog_open;
        let item = self
            .status_dialog
            .as_deref()
            .and_then(|status_id| self.model.status(status_id).cloned());
        let Some(item) = item else {
            return ContentDialog::new("status-dialog", "")
                .open(false)
                .width(px(420.))
                .close_label("Cerrar")
                .into_any_element();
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
                    .rounded(radius::CONTROL)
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
                    .text_body()
                    .whitespace_normal()
                    .child(item.text.clone()),
            );
        } else {
            content = content.child(
                div()
                    .w_full()
                    .rounded(radius::CONTROL)
                    .px(spacing::XXL)
                    .py(spacing::XXL)
                    .bg(linear_gradient(
                        135.,
                        linear_color_stop(rgb(0x147d6a), 0.),
                        linear_color_stop(rgb(0x082f2a), 1.),
                    ))
                    .font_family("Georgia")
                    .text_subtitle()
                    .text_color(rgb(0xfff7e9))
                    .whitespace_normal()
                    .child(format!("«{}»", item.text)),
            );
        }
        content = content.child(
            TextBlock::new(item.time_label.clone())
                .variant(TextVariant::Caption)
                .color(TextColor::Muted),
        );

        ContentDialog::new("status-dialog", item.author_name.clone())
            .open(open)
            .width(px(420.))
            .close_label("Cerrar")
            .on_dismiss(move |_, cx| {
                let _ = close.update(cx, |this, cx| {
                    this.status_dialog_open = false;
                    cx.notify();
                });
            })
            .child(content)
            .into_any_element()
    }
}
