//! Inter, bundled as a fixed alternative to the system UI font.

use std::borrow::Cow;

use gpui::App;

const REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.ttf");
const MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.ttf");
const SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.ttf");
const BOLD: &[u8] = include_bytes!("../assets/fonts/Inter-Bold.ttf");

/// Registers the bundled Inter faces. Called by [`crate::init`].
pub fn install(cx: &mut App) {
    // A failure leaves the system fallback in place instead of failing the app.
    let _ = cx.text_system().add_fonts(vec![
        Cow::Borrowed(REGULAR),
        Cow::Borrowed(MEDIUM),
        Cow::Borrowed(SEMIBOLD),
        Cow::Borrowed(BOLD),
    ]);
}
