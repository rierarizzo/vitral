//! GreenChat: a WhatsApp-style messaging demo built with Vitral UI.

mod application;
mod domain;
mod infrastructure;
mod ui;

use gpui::{App, px};
use gpui_platform::application;
use vitral_ui::prelude::*;

use application::controller::GreenChat;
use infrastructure::assets::GreenChatAssets;
use infrastructure::theme::greenchat_theme_set;

fn main() {
    application()
        .with_assets(GreenChatAssets)
        .run(|cx: &mut App| {
            vitral_ui::init(cx);
            greenchat_theme_set().apply(cx);

            window::open(
                cx,
                WindowConfig::new("GreenChat")
                    .size(px(1320.), px(850.))
                    .backdrop(BackdropChoice::Solid),
                GreenChat::new,
            );
        });
}
