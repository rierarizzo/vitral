//! Platform adapters for Blanket.

pub mod icons;
pub mod theme;

use gpui::px;
use vitral_ui::prelude::*;

pub use icons::BlanketAssets;

pub fn window_config() -> WindowConfig {
    WindowConfig::new("Blanket")
        .size(px(960.), px(700.))
        .min_size(px(720.), px(540.))
}
