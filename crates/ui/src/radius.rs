//! Corner radii aligned with Windows 11 geometry.
//!
//! WinUI 3 exposes two radii: `ControlCornerRadius` (4 px) for controls and
//! bars, and `OverlayCornerRadius` (8 px) for flyouts, dialogs, menus and
//! cards. Circles and pills use [`PILL`]. Components use these tokens, and app
//! surfaces should use them too so custom chrome matches the controls.
//!
//! ```no_run
//! use vitral_ui::prelude::*;
//!
//! let _panel = Border::new().corner(CornerRadius::Overlay);
//! ```

use gpui::{Pixels, px};

/// `ControlCornerRadius`: buttons, inputs, list rows, expanders and bars.
pub const CONTROL: Pixels = px(4.);
/// `OverlayCornerRadius`: flyouts, dialogs, menus and cards.
pub const OVERLAY: Pixels = px(8.);
/// Fully rounded ends for circles and pills.
pub const PILL: Pixels = px(999.);
