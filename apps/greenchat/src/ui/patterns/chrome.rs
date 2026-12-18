//! Shared screen chrome: navigation pane, notice bar and scrolling page shell.

use gpui::{AnyElement, Context, ElementId, IntoElement, point, prelude::*, px};
use vitral_ui::prelude::*;
use vitral_ui::theme::Theme;

use crate::application::controller::GreenChat;
use crate::domain::page::Page;

pub(crate) fn section_title(text: &str) -> TextBlock {
    TextBlock::new(text.to_string()).variant(TextVariant::BodyStrong)
}

impl GreenChat {
    pub(crate) fn navigation(&self, cx: &mut Context<Self>) -> NavigationView {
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

    pub(crate) fn notice_bar(&self, id: &'static str, cx: &mut Context<Self>) -> InfoBar {
        let (title, message) = self
            .notice
            .as_ref()
            .map(|notice| (notice.title.clone(), notice.message.clone()))
            .unwrap_or_default();
        let close = cx.entity().downgrade();
        InfoBar::new(id, title)
            .open(self.notice_open)
            .message(message)
            .on_close(move |_, cx| {
                let _ = close.update(cx, |this, cx| {
                    this.notice_open = false;
                    cx.notify();
                });
            })
    }

    pub(crate) fn render_page_scroll(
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
}
