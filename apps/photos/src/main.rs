//! Photos viewer demo built with Vitral UI.

mod application;
mod domain;
mod infrastructure;
mod ui;

use gpui_platform::application;
use vitral_ui::prelude::*;

fn main() {
    application().run(|cx| {
        window::open(
            cx,
            infrastructure::window_config(),
            application::PhotosApp::new,
        );
    });
}
