//! Blanket ambient-sound demo built with Vitral UI.

mod application;
mod domain;
mod infrastructure;
mod ui;

use gpui::App;
use gpui_platform::application;
use vitral_ui::prelude::*;

use application::Blanket;
use infrastructure::theme::blanket_theme_builder;

fn main() {
    application()
        .with_assets(infrastructure::BlanketAssets)
        .run(|cx: &mut App| {
            vitral_ui::init(cx);
            blanket_theme_builder(0).apply(cx);

            window::open(cx, infrastructure::window_config(), Blanket::new);
        });
}
