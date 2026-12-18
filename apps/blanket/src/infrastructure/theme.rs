//! Blanket theme adapter and WinUI slider colors not mapped to Vitral tokens.

use gpui::{Rgba, rgb, rgba};
use vitral_ui::prelude::*;

pub fn control_fill(theme: &Theme) -> Rgba {
    match theme.mode {
        ThemeMode::Light => rgba(0xffffffb3),
        ThemeMode::Dark => rgba(0xffffff1f),
    }
}

pub fn slider_fill(theme: &Theme) -> Rgba {
    match theme.mode {
        ThemeMode::Light => rgb(0x363535),
        ThemeMode::Dark => rgba(0xf2f2f2e6),
    }
}

pub fn slider_track(theme: &Theme) -> Rgba {
    match theme.mode {
        ThemeMode::Light => rgb(0x8c8b8b),
        ThemeMode::Dark => rgba(0xf2f2f266),
    }
}

pub fn blanket_theme_builder(accent_choice: usize) -> ThemeBuilder {
    if accent_choice == 1 {
        ThemeBuilder::new()
    } else {
        ThemeBuilder::new().system_accent()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vitral_default_accent_is_selectable() {
        let set = blanket_theme_builder(1).build();
        assert_eq!(set.light().accent, Theme::light().accent);
        assert_eq!(set.dark().accent, Theme::dark().accent);
    }
}
