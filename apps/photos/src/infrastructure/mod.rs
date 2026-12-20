//! Image decoding and system integration for Photos.

pub mod image_loader;
pub mod palette;
pub mod system;

use gpui::px;
use vitral_ui::prelude::*;

pub fn window_config() -> WindowConfig {
    WindowConfig::new("Fotos")
        .size(px(1200.), px(800.))
        .min_size(px(640.), px(480.))
        .backdrop(BackdropChoice::Solid)
}
