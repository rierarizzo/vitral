//! Derives a dark, muted gradient palette from a decoded photo.
//!
//! Sampling runs on the background loader thread. The dominant hue sets the
//! tint, but saturation and lightness are kept low so the backdrop stays calm
//! behind the photo and controls.

use gpui::{RenderImage, Rgba};
use vitral_ui::prelude::*;

/// Pixels sampled at most across the image.
const SAMPLE_PIXELS: usize = 4096;
/// Hue histogram buckets, 30 degrees each.
const HUE_BUCKETS: usize = 12;

/// Neutral slate gradient used before a photo is open or when none can be read.
pub fn default_palette() -> GradientPalette {
    GradientPalette::from_hex(0x070A0E, [0x161E26, 0x1A232C, 0x131A21])
}

/// Picks a dark, muted palette from the first frame of a decoded image.
pub fn palette_from_render(image: &RenderImage) -> GradientPalette {
    let size = image.size(0);
    let width = size.width.0.max(1) as usize;
    let height = size.height.0.max(1) as usize;
    match image.as_bytes(0) {
        Some(bytes) => palette_from_bgra(width, height, bytes),
        None => default_palette(),
    }
}

/// Builds the palette from raw BGRA pixels, as `RenderImage::as_bytes` returns them.
fn palette_from_bgra(width: usize, height: usize, bytes: &[u8]) -> GradientPalette {
    let pixels = width.saturating_mul(height);
    if pixels == 0 || bytes.len() < pixels.saturating_mul(4) {
        return default_palette();
    }
    let step = (pixels / SAMPLE_PIXELS).max(1);
    // Per bucket: accumulated weight, then weighted red, green and blue sums.
    let mut buckets = [[0f64; 4]; HUE_BUCKETS];
    for index in (0..pixels).step_by(step) {
        let offset = index * 4;
        let b = bytes[offset] as f32 / 255.;
        let g = bytes[offset + 1] as f32 / 255.;
        let r = bytes[offset + 2] as f32 / 255.;
        let a = bytes[offset + 3] as f32 / 255.;
        if a < 0.5 {
            continue;
        }
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        if max <= 0.02 {
            continue;
        }
        let delta = max - min;
        let saturation = delta / max;
        let weight = (saturation * max) as f64;
        if weight <= 0. {
            continue;
        }
        let hue = hue_degrees(r, g, b, max, delta);
        let bucket = ((hue / (360. / HUE_BUCKETS as f32)).floor() as usize).min(HUE_BUCKETS - 1);
        buckets[bucket][0] += weight;
        buckets[bucket][1] += r as f64 * weight;
        buckets[bucket][2] += g as f64 * weight;
        buckets[bucket][3] += b as f64 * weight;
    }

    let dominant = buckets
        .iter()
        .copied()
        .max_by(|a, b| a[0].total_cmp(&b[0]))
        .unwrap_or_default();
    let total: f64 = buckets.iter().map(|bucket| bucket[0]).sum();
    if dominant[0] <= 0. || total < 1.0 {
        return default_palette();
    }
    let weight = dominant[0];
    let r = (dominant[1] / weight) as f32;
    let g = (dominant[2] / weight) as f32;
    let b = (dominant[3] / weight) as f32;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let saturation = if max > 0. { (max - min) / max } else { 0. };
    if saturation < 0.08 {
        return default_palette();
    }
    let hue = hue_degrees(r, g, b, max, max - min);
    build_palette(hue, saturation)
}

fn build_palette(hue: f32, saturation: f32) -> GradientPalette {
    let s = (saturation * 0.45).clamp(0.14, 0.34);
    GradientPalette {
        base: hsl(hue, s * 0.75, 0.045),
        lights: [
            hsl(hue - 24., s * 0.85, 0.17),
            hsl(hue + 8., s, 0.19),
            hsl(hue + 40., s * 0.8, 0.16),
        ],
    }
}

fn hue_degrees(r: f32, g: f32, b: f32, max: f32, delta: f32) -> f32 {
    if delta <= 1e-6 {
        return 0.;
    }
    let hue = if max == r {
        ((g - b) / delta).rem_euclid(6.)
    } else if max == g {
        ((b - r) / delta) + 2.
    } else {
        ((r - g) / delta) + 4.
    };
    (hue * 60.).rem_euclid(360.)
}

fn hsl(hue: f32, saturation: f32, lightness: f32) -> Rgba {
    let h = hue.rem_euclid(360.);
    let s = saturation.clamp(0., 1.);
    let l = lightness.clamp(0., 1.);
    let c = (1. - (2. * l - 1.).abs()) * s;
    let x = c * (1. - ((h / 60.) % 2. - 1.).abs());
    let m = l - c / 2.;
    let (r, g, b) = match (h / 60.) as u32 {
        0 => (c, x, 0.),
        1 => (x, c, 0.),
        2 => (0., c, x),
        3 => (0., x, c),
        4 => (x, 0., c),
        _ => (c, 0., x),
    };
    Rgba {
        r: r + m,
        g: g + m,
        b: b + m,
        a: 1.,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid_bgra(width: usize, height: usize, b: u8, g: u8, r: u8, a: u8) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(width * height * 4);
        for _ in 0..width * height {
            bytes.extend_from_slice(&[b, g, r, a]);
        }
        bytes
    }

    fn chroma(color: Rgba) -> f32 {
        color.r.max(color.g).max(color.b) - color.r.min(color.g).min(color.b)
    }

    #[test]
    fn colored_photo_yields_dark_muted_palette() {
        let bytes = solid_bgra(64, 64, 0x2a, 0x66, 0xd8, 0xff);
        let palette = palette_from_bgra(64, 64, &bytes);
        assert_ne!(palette, default_palette());
        assert!(palette.base.r.max(palette.base.g).max(palette.base.b) < 0.2);
        assert!(
            palette
                .lights
                .iter()
                .all(|light| light.r.max(light.g).max(light.b) < 0.55)
        );
        assert!(palette.lights.iter().all(|light| chroma(*light) < 0.35));
        assert!(
            palette.base.r > palette.base.b,
            "warm source keeps a warm base"
        );
    }

    #[test]
    fn grayscale_photo_gets_neutral_cool_palette() {
        let bytes = solid_bgra(32, 32, 128, 128, 128, 255);
        let palette = palette_from_bgra(32, 32, &bytes);
        assert_eq!(palette, default_palette());
        assert!(palette.lights.iter().all(|light| chroma(*light) < 0.08));
        assert!(palette.base.b >= palette.base.r);
    }

    #[test]
    fn missing_or_transparent_pixels_fall_back() {
        assert_eq!(palette_from_bgra(0, 0, &[]), default_palette());
        assert_eq!(palette_from_bgra(8, 8, &[0; 8]), default_palette());
        let clear = solid_bgra(16, 16, 0xd8, 0x66, 0x2a, 0);
        assert_eq!(palette_from_bgra(16, 16, &clear), default_palette());
    }
}
