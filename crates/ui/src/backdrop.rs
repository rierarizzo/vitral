//! Window backdrop support.
//!
//! Mica and Mica Alt are opt-in: see `docs/usage.md` for the Windows 11 22H2
//! requirement, the ClearType trade-off and the opaque fallback.

use gpui::{Rgba, Window, WindowBackgroundAppearance, rgba};

use crate::theme::{Theme, ThemeMode};

/// Whether Windows can show Mica: Windows 11 22H2 or later with transparency
/// effects enabled.
pub fn supports_mica() -> bool {
    crate::windows::build_number() >= 22621
        && crate::windows::read_dword(
            "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",
            "EnableTransparency",
        )
        .unwrap_or(1)
            != 0
}

/// The backdrop Windows itself would choose: Mica when available, otherwise
/// opaque.
pub fn system_backdrop() -> WindowBackgroundAppearance {
    choose_system_backdrop(supports_mica())
}

fn choose_system_backdrop(supported: bool) -> WindowBackgroundAppearance {
    if supported {
        WindowBackgroundAppearance::MicaBackdrop
    } else {
        WindowBackgroundAppearance::Opaque
    }
}

/// A window-backdrop option apps can expose in their settings UI.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BackdropChoice {
    /// Let Windows choose: Mica when available, otherwise opaque.
    #[default]
    System,
    Solid,
    Mica,
    MicaAlt,
}

impl BackdropChoice {
    /// The fixed option order used by settings combos.
    pub const ALL: [Self; 4] = [Self::System, Self::Solid, Self::Mica, Self::MicaAlt];

    /// Maps a settings ComboBox index to a choice; invalid indices use System.
    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or_default()
    }

    /// Resolves this choice against the system fallback.
    pub fn appearance(self, system: WindowBackgroundAppearance) -> WindowBackgroundAppearance {
        match self {
            Self::System => system,
            Self::Solid => WindowBackgroundAppearance::Opaque,
            Self::Mica => WindowBackgroundAppearance::MicaBackdrop,
            Self::MicaAlt => WindowBackgroundAppearance::MicaAltBackdrop,
        }
    }

    /// Whether this choice should be re-evaluated from Windows settings.
    pub fn follows_system(self) -> bool {
        matches!(self, Self::System)
    }

    /// Resolves this choice against the current machine, falling back to opaque
    /// when Mica is not available.
    pub fn resolved(self) -> WindowBackgroundAppearance {
        resolve(self, supports_mica())
    }
}

fn resolve(choice: BackdropChoice, mica_supported: bool) -> WindowBackgroundAppearance {
    match choice {
        BackdropChoice::System => choose_system_backdrop(mica_supported),
        BackdropChoice::Solid => WindowBackgroundAppearance::Opaque,
        BackdropChoice::Mica => {
            if mica_supported {
                WindowBackgroundAppearance::MicaBackdrop
            } else {
                WindowBackgroundAppearance::Opaque
            }
        }
        BackdropChoice::MicaAlt => {
            if mica_supported {
                WindowBackgroundAppearance::MicaAltBackdrop
            } else {
                WindowBackgroundAppearance::Opaque
            }
        }
    }
}

/// The root surface color for a window backdrop: transparent over Mica so the
/// material shows through, the commanding layer over Mica Alt, and opaque
/// otherwise.
pub fn base_color(theme: &Theme, appearance: WindowBackgroundAppearance) -> Rgba {
    match appearance {
        WindowBackgroundAppearance::Opaque | WindowBackgroundAppearance::Blurred => {
            theme.background
        }
        WindowBackgroundAppearance::Transparent | WindowBackgroundAppearance::MicaBackdrop => {
            rgba(0x00000000)
        }
        WindowBackgroundAppearance::MicaAltBackdrop => theme.mica_alt_layer,
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_backdrop_uses_mica_only_when_supported() {
        assert_eq!(
            choose_system_backdrop(true),
            WindowBackgroundAppearance::MicaBackdrop
        );
        assert_eq!(
            choose_system_backdrop(false),
            WindowBackgroundAppearance::Opaque
        );
    }

    #[test]
    fn backdrop_choices_map_indices_and_appearances() {
        let system = WindowBackgroundAppearance::MicaBackdrop;
        assert_eq!(BackdropChoice::from_index(0), BackdropChoice::System);
        assert_eq!(
            BackdropChoice::from_index(1).appearance(system),
            WindowBackgroundAppearance::Opaque
        );
        assert_eq!(
            BackdropChoice::from_index(2).appearance(system),
            WindowBackgroundAppearance::MicaBackdrop
        );
        assert_eq!(
            BackdropChoice::from_index(3).appearance(system),
            WindowBackgroundAppearance::MicaAltBackdrop
        );
        assert_eq!(
            BackdropChoice::from_index(99).appearance(system),
            WindowBackgroundAppearance::MicaBackdrop
        );
        assert!(BackdropChoice::System.follows_system());
        assert!(!BackdropChoice::Solid.follows_system());
    }

    #[test]
    fn resolved_backdrops_fall_back_to_opaque_without_mica() {
        assert_eq!(
            resolve(BackdropChoice::System, true),
            WindowBackgroundAppearance::MicaBackdrop
        );
        assert_eq!(
            resolve(BackdropChoice::System, false),
            WindowBackgroundAppearance::Opaque
        );
        assert_eq!(
            resolve(BackdropChoice::MicaAlt, true),
            WindowBackgroundAppearance::MicaAltBackdrop
        );
        assert_eq!(
            resolve(BackdropChoice::MicaAlt, false),
            WindowBackgroundAppearance::Opaque
        );
        assert_eq!(
            resolve(BackdropChoice::Mica, false),
            WindowBackgroundAppearance::Opaque
        );
        assert_eq!(
            resolve(BackdropChoice::Solid, true),
            WindowBackgroundAppearance::Opaque
        );
    }

    #[test]
    fn base_color_keeps_mica_visible() {
        let theme = Theme::dark();
        assert_eq!(
            base_color(&theme, WindowBackgroundAppearance::MicaBackdrop),
            rgba(0x00000000)
        );
        assert_eq!(
            base_color(&theme, WindowBackgroundAppearance::MicaAltBackdrop),
            theme.mica_alt_layer
        );
        assert_eq!(
            base_color(&theme, WindowBackgroundAppearance::Opaque),
            theme.background
        );
        assert_eq!(
            base_color(&theme, WindowBackgroundAppearance::Transparent),
            rgba(0x00000000)
        );
    }
}
