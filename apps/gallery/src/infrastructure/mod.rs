//! Platform adapters for Gallery.

pub mod profiling;

use gpui::px;
use vitral_ui::prelude::*;

pub fn window_config() -> WindowConfig {
    WindowConfig::new("Vitral Gallery")
        .size(px(1120.), px(760.))
        .backdrop(BackdropChoice::Solid)
}
