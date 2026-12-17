//! Control metrics shared by the components, matching WinUI 3's two densities.

use gpui::{Pixels, px};

/// Default control height (`Button`, `TextBox`, `ComboBox`, `Slider`...).
pub const CONTROL_HEIGHT: Pixels = px(32.);
/// Compact density control height, from WinUI's `Compact.xaml`.
pub const COMPACT_CONTROL_HEIGHT: Pixels = px(24.);
