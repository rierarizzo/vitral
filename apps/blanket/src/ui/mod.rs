//! Presentation layer for Blanket.

mod components;
mod patterns;

use gpui::{Context, IntoElement, Render, Styled, Window, img, px};
use vitral_ui::prelude::*;

use crate::application::Blanket;
use crate::domain::BlanketPage;

impl Render for Blanket {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let page = match self.page {
            BlanketPage::Sounds => patterns::sounds_page(self, &theme, cx),
            BlanketPage::Settings => patterns::settings_page(self),
        };
        let mut shell = AppShell::new("blanket-shell", "Blanket")
            .window_state(self.window_state)
            .subtitle(match self.page {
                BlanketPage::Settings => "Settings",
                BlanketPage::Sounds => "Listen to different sounds",
            })
            .icon(img("icons/app.svg").size(px(20.)))
            .content(page);
        if self.page == BlanketPage::Settings {
            shell = shell.leading(
                IconButton::new("title-back", "\u{E72B}", "Back")
                    .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx))),
            );
        }
        shell
    }
}
