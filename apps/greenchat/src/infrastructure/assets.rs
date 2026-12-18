//! Embedded demo assets for GreenChat.

use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

pub struct GreenChatAssets;

impl AssetSource for GreenChatAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let bytes: Option<&'static [u8]> = match path {
            "AppIcon.png" => Some(include_bytes!("../../assets/AppIcon.png")),
            "Samples/cafe.png" => Some(include_bytes!("../../assets/Samples/cafe.png")),
            "Samples/coast.png" => Some(include_bytes!("../../assets/Samples/coast.png")),
            "Samples/moodboard.png" => Some(include_bytes!("../../assets/Samples/moodboard.png")),
            "Samples/mural.png" => Some(include_bytes!("../../assets/Samples/mural.png")),
            _ => None,
        };
        Ok(bytes.map(Cow::Borrowed))
    }

    fn list(&self, _path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}
