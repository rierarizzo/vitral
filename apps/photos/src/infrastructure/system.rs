//! Clipboard adapter for Photos.

use std::path::Path;

use gpui::{App, ClipboardItem};

pub fn copy_path(cx: &mut App, path: &Path) {
    cx.write_to_clipboard(ClipboardItem::new_string(
        path.to_string_lossy().into_owned(),
    ));
}
