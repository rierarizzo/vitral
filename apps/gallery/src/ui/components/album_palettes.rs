//! Sample album palettes for the gradient backdrop page.
//!
//! In a music player these would come from the playing album's art; here they
//! are hand-tuned dark and light pairs that model the real variation.

use vitral_ui::prelude::*;

pub(crate) struct AlbumGradient {
    pub name: &'static str,
    pub artist: &'static str,
    pub dark: GradientPalette,
    pub light: GradientPalette,
}

pub(crate) const ALBUM_GRADIENTS: [AlbumGradient; 4] = [
    AlbumGradient {
        name: "Aurora",
        artist: "Lucio Vera",
        dark: GradientPalette::from_hex(0x04121C, [0x0F4E63, 0x183A78, 0x11604F]),
        light: GradientPalette::from_hex(0xF2F7F8, [0x9ADCE6, 0xB9C8F2, 0xA9E5CF]),
    },
    AlbumGradient {
        name: "Atardecer",
        artist: "Marea Baja",
        dark: GradientPalette::from_hex(0x140B17, [0x6E2A40, 0x7C421C, 0x452471]),
        light: GradientPalette::from_hex(0xFBF5F2, [0xF4B8C4, 0xF7CDA6, 0xD9C0EE]),
    },
    AlbumGradient {
        name: "Bosque",
        artist: "Norte Hondo",
        dark: GradientPalette::from_hex(0x07130C, [0x1A573B, 0x0B444C, 0x66521D]),
        light: GradientPalette::from_hex(0xF4F8F2, [0xB7DFC4, 0xA9DCE0, 0xEADBA3]),
    },
    AlbumGradient {
        name: "Medianoche",
        artist: "Órbita Sur",
        dark: GradientPalette::from_hex(0x08081A, [0x28327A, 0x492676, 0x6C2853]),
        light: GradientPalette::from_hex(0xF4F4FB, [0xBDC4F0, 0xD4BFF0, 0xEFBFE0]),
    },
];
