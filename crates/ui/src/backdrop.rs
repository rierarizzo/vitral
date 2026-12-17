//! Window backdrop support.
//!
//! Mica and Mica Alt are opt-in: see `docs/usage.md` for the Windows 11 22H2
//! requirement, the ClearType trade-off and the opaque fallback.

use gpui::{Window, WindowBackgroundAppearance};

use crate::theme::ThemeMode;

/// Applies the window backdrop and, on Windows, tells DWM whether the window frame
/// and Mica tint are light or dark. Call it when the window opens and again after
/// changing the theme or the backdrop, so a forced Light/Dark theme does not clash
/// with Mica following the Windows appearance.
pub fn apply(window: &Window, backdrop: WindowBackgroundAppearance, mode: ThemeMode) {
    window.set_background_appearance(backdrop);
    #[cfg(target_os = "windows")]
    set_dark_frame(window, mode == ThemeMode::Dark);
}

#[cfg(target_os = "windows")]
fn set_dark_frame(window: &Window, dark: bool) {
    use core::ffi::c_void;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    // DWMWA_USE_IMMERSIVE_DARK_MODE is 20 on Windows 11 and Windows 10 20H1+.
    const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: *mut c_void,
            attribute: u32,
            value: *const c_void,
            size: u32,
        ) -> i32;
    }

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return;
    };
    let dark = i32::from(dark);
    // SAFETY: `win32.hwnd` is GPUI's live window and `dark` lives for the call.
    unsafe {
        DwmSetWindowAttribute(
            win32.hwnd.get() as *mut c_void,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark).cast(),
            std::mem::size_of::<i32>() as u32,
        );
    }
}
