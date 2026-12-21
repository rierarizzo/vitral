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
        dark: GradientPalette::from_hex(0x030D14, [0x0A3949, 0x122A59, 0x0C4639]),
        light: GradientPalette::from_hex(0xF2F7F8, [0x9ADCE6, 0xB9C8F2, 0xA9E5CF]),
    },
    AlbumGradient {
        name: "Atardecer",
        artist: "Marea Baja",
        dark: GradientPalette::from_hex(0x0F0811, [0x522035, 0x5C3015, 0x331B54]),
        light: GradientPalette::from_hex(0xFBF5F2, [0xF4B8C4, 0xF7CDA6, 0xD9C0EE]),
    },
    AlbumGradient {
        name: "Bosque",
        artist: "Norte Hondo",
        dark: GradientPalette::from_hex(0x050E08, [0x13412C, 0x08333A, 0x4B3C15]),
        light: GradientPalette::from_hex(0xF4F8F2, [0xB7DFC4, 0xA9DCE0, 0xEADBA3]),
    },
    AlbumGradient {
        name: "Medianoche",
        artist: "Órbita Sur",
        dark: GradientPalette::from_hex(0x060612, [0x1E265C, 0x371C59, 0x511D3E]),
        light: GradientPalette::from_hex(0xF4F4FB, [0xBDC4F0, 0xD4BFF0, 0xEFBFE0]),
    },
];
