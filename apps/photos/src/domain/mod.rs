//! Pure photo metadata, format validation and zoom geometry.

use std::path::{Path, PathBuf};

pub const MIN_SCALE: f32 = 0.1;
pub const MAX_SCALE: f32 = 8.0;
pub const ZOOM_STEP: f32 = 1.25;
pub const WHEEL_ZOOM_STEP: f32 = 1.05;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageKind {
    Png,
    Jpeg,
    Webp,
    Gif,
    Bmp,
    Tiff,
    Ico,
}

impl ImageKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Png => "PNG",
            Self::Jpeg => "JPG",
            Self::Webp => "WEBP",
            Self::Gif => "GIF",
            Self::Bmp => "BMP",
            Self::Tiff => "TIFF",
            Self::Ico => "ICO",
        }
    }
}

#[derive(Clone, Debug)]
pub struct PhotoInfo {
    pub path: PathBuf,
    pub name: String,
    pub kind: ImageKind,
    pub size_bytes: u64,
    pub width: i32,
    pub height: i32,
}

pub fn image_kind(path: &Path) -> Option<ImageKind> {
    let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
    Some(match ext.as_str() {
        "png" => ImageKind::Png,
        "jpg" | "jpeg" => ImageKind::Jpeg,
        "webp" => ImageKind::Webp,
        "gif" => ImageKind::Gif,
        "bmp" => ImageKind::Bmp,
        "tif" | "tiff" => ImageKind::Tiff,
        "ico" => ImageKind::Ico,
        _ => return None,
    })
}

pub fn validate_image_path(path: &Path) -> Result<ImageKind, String> {
    image_kind(path).ok_or_else(|| {
        format!(
            "Formato no compatible: {}",
            path.extension()
                .map(|ext| ext.to_string_lossy().into_owned())
                .unwrap_or_else(|| "desconocido".into())
        )
    })
}

pub fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.;
    const MB: f64 = KB * 1024.;
    let bytes = bytes as f64;
    if bytes < KB {
        format!("{} B", bytes as u64)
    } else if bytes < MB {
        format!("{:.1} KB", bytes / KB)
    } else {
        format!("{:.1} MB", bytes / MB)
    }
}

pub fn fit_scale_for(viewport_w: f32, viewport_h: f32, width: f32, height: f32) -> f32 {
    if viewport_w <= 1. || viewport_h <= 1. || width <= 0. || height <= 0. {
        return 1.0;
    }
    (viewport_w / width).min(viewport_h / height).min(MAX_SCALE)
}

pub fn slider_to_scale(value: f32) -> f32 {
    MIN_SCALE * (MAX_SCALE / MIN_SCALE).powf(value.clamp(0., 1.))
}

pub fn scale_to_slider(scale: f32) -> f32 {
    ((scale.clamp(MIN_SCALE, MAX_SCALE) / MIN_SCALE).ln() / (MAX_SCALE / MIN_SCALE).ln())
        .clamp(0., 1.)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_slider_round_trips_log_scale() {
        for scale in [0.1, 0.25, 1.0, 2.0, 8.0] {
            let round_trip = slider_to_scale(scale_to_slider(scale));
            assert!(
                (round_trip - scale).abs() < 0.001,
                "{scale} -> {round_trip}"
            );
        }
        assert_eq!(slider_to_scale(0.), MIN_SCALE);
        assert_eq!(slider_to_scale(1.), MAX_SCALE);
    }

    #[test]
    fn fit_scale_fills_the_viewport_without_distorting() {
        let landscape = fit_scale_for(1200., 712., 1920., 1080.);
        assert!((landscape - 1200. / 1920.).abs() < 0.0001);
        let square = fit_scale_for(1200., 712., 1000., 1000.);
        assert!((square - 0.712).abs() < 0.0001);
        assert_eq!(fit_scale_for(0., 0., 1000., 1000.), 1.0);
        assert_eq!(fit_scale_for(100000., 100000., 10., 10.), MAX_SCALE);
        let wide = fit_scale_for(1200., 712., 20000., 10000.);
        assert!((wide - 0.06).abs() < 0.0001);
    }

    #[test]
    fn formats_and_sizes_are_readable() {
        assert_eq!(image_kind(Path::new("a.JPG")), Some(ImageKind::Jpeg));
        assert_eq!(image_kind(Path::new("a.png")), Some(ImageKind::Png));
        assert_eq!(image_kind(Path::new("a.exe")), None);
        assert_eq!(
            validate_image_path(Path::new("missing.exe")),
            Err("Formato no compatible: exe".to_string())
        );
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(292 * 1024), "292.0 KB");
        assert_eq!(format_size(3 * 1024 * 1024), "3.0 MB");
    }
}
