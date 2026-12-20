//! Reads and validates an image file, decoding it off the UI thread.

use std::path::Path;
use std::sync::Arc;

use gpui::{Image, ImageFormat, RenderImage, SvgRenderer};
use vitral_ui::prelude::*;

use crate::domain::{ImageKind, PhotoInfo, validate_image_path};
use crate::infrastructure::palette::palette_from_render;

pub struct LoadedPhoto {
    pub info: PhotoInfo,
    pub image: Arc<RenderImage>,
    pub palette: GradientPalette,
}

pub fn load_photo(path: &Path, svg_renderer: SvgRenderer) -> Result<LoadedPhoto, String> {
    let kind = validate_image_path(path)?;
    let format = match kind {
        ImageKind::Png => ImageFormat::Png,
        ImageKind::Jpeg => ImageFormat::Jpeg,
        ImageKind::Webp => ImageFormat::Webp,
        ImageKind::Gif => ImageFormat::Gif,
        ImageKind::Bmp => ImageFormat::Bmp,
        ImageKind::Tiff => ImageFormat::Tiff,
        ImageKind::Ico => ImageFormat::Ico,
    };
    let bytes =
        std::fs::read(path).map_err(|error| format!("No se pudo leer la imagen: {error}"))?;
    let size_bytes = bytes.len() as u64;
    let image = Image::from_bytes(format, bytes);
    let render = image
        .to_image_data(svg_renderer)
        .map_err(|error| format!("No se pudo decodificar la imagen: {error}"))?;
    let dimensions = render.size(0);
    let palette = palette_from_render(&render);
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned());
    Ok(LoadedPhoto {
        info: PhotoInfo {
            path: path.to_path_buf(),
            name,
            kind,
            size_bytes,
            width: dimensions.width.0.max(1),
            height: dimensions.height.0.max(1),
        },
        image: render,
        palette,
    })
}
