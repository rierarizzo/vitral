//! Window creation and appearance state shared by Vitral apps.
//!
//! Apps open windows through [`open`] and keep a [`WindowState`] to resolve the
//! theme preference and backdrop, including the Mica fallback on older Windows.

use gpui::{
    App, AppContext as _, Bounds, Context, Pixels, Render, Rgba, SharedString, Size, TaskExt as _,
    Window, WindowBackgroundAppearance, WindowBounds, WindowOptions, px, size,
};

use crate::backdrop::{self, BackdropChoice};
use crate::theme::{self, Theme, ThemeMode, ThemePreference};

/// Settings for opening an app window: centered bounds, transparent title bar
/// and the initial backdrop.
///
/// ```no_run
/// use vitral_ui::gpui::px;
/// use vitral_ui::prelude::*;
///
/// let _config = WindowConfig::new("Notes")
///     .size(px(1200.), px(800.))
///     .min_size(px(640.), px(480.))
///     .backdrop(BackdropChoice::MicaAlt);
/// ```
#[derive(Clone, Debug)]
pub struct WindowConfig {
    title: SharedString,
    size: Size<Pixels>,
    min_size: Option<Size<Pixels>>,
    backdrop: BackdropChoice,
}

impl WindowConfig {
    /// A 1200×800 window following the system backdrop.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            size: size(px(1200.), px(800.)),
            min_size: None,
            backdrop: BackdropChoice::System,
        }
    }

    /// Sets the centered window size.
    pub fn size(mut self, width: Pixels, height: Pixels) -> Self {
        self.size = size(width, height);
        self
    }

    /// Sets the minimum resizable size.
    pub fn min_size(mut self, width: Pixels, height: Pixels) -> Self {
        self.min_size = Some(size(width, height));
        self
    }

    /// Sets the backdrop used to open the window (`System` by default).
    pub fn backdrop(mut self, backdrop: BackdropChoice) -> Self {
        self.backdrop = backdrop;
        self
    }
}

/// Per-window theme preference and backdrop state.
///
/// Start with `WindowState::new(ThemePreference::System, BackdropChoice::System)`,
/// call `apply(window, cx)` on startup and after preference/backdrop changes, and
/// observe window appearance when following the System theme.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// fn apply_state(window: &mut Window, cx: &mut App, state: &mut WindowState) {
///     state.apply(window, cx);
/// }
///
/// let _state = WindowState::new(ThemePreference::System, BackdropChoice::System);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct WindowState {
    preference: ThemePreference,
    backdrop: BackdropChoice,
    appearance: WindowBackgroundAppearance,
}

impl WindowState {
    pub fn new(preference: ThemePreference, backdrop: BackdropChoice) -> Self {
        Self {
            preference,
            backdrop,
            appearance: backdrop.resolved(),
        }
    }

    /// The current theme preference.
    pub fn preference(&self) -> ThemePreference {
        self.preference
    }

    /// The current backdrop choice.
    pub fn backdrop(&self) -> BackdropChoice {
        self.backdrop
    }

    /// The backdrop resolved for this machine.
    pub fn appearance(&self) -> WindowBackgroundAppearance {
        self.appearance
    }

    /// Selects System, Light or Dark; call [`Self::apply`] to effect it.
    pub fn set_preference(&mut self, preference: ThemePreference) {
        self.preference = preference;
    }

    /// Selects the backdrop and re-resolves it; call [`Self::apply`] to effect it.
    pub fn set_backdrop(&mut self, backdrop: BackdropChoice) {
        self.backdrop = backdrop;
        self.appearance = backdrop.resolved();
    }

    /// The palette mode for the current window appearance and preference.
    pub fn mode(&self, window: &Window) -> ThemeMode {
        self.preference.mode(window.appearance())
    }

    /// The root surface color for the resolved backdrop.
    pub fn base_color(&self, theme: &Theme) -> Rgba {
        backdrop::base_color(theme, self.appearance)
    }

    /// Applies the current theme preference and backdrop to the window.
    pub fn apply(&mut self, window: &mut Window, cx: &mut App) -> ThemeMode {
        let mode = self.mode(window);
        theme::set_mode(cx, mode);
        self.appearance = self.backdrop.resolved();
        backdrop::apply(window, self.appearance, mode);
        mode
    }
}

/// Opens a centered window with Vitral initialized and transparent title bar,
/// using the resolved backdrop from the start (no opaque flash before Mica).
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// struct NotesApp;
///
/// impl Render for NotesApp {
///     fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
///         AppShell::new("notes", "Notes").content(PageHeader::new("Home"))
///     }
/// }
///
/// fn launch(cx: &mut App) {
///     window::open(cx, WindowConfig::new("Notes"), |_, _| NotesApp);
/// }
/// ```
pub fn open<V: Render + 'static>(
    cx: &mut App,
    config: WindowConfig,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
) {
    crate::init(cx);
    let bounds = Bounds::centered(None, config.size, cx);
    let window_background = config.backdrop.resolved();
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some(config.title),
                appears_transparent: true,
                ..Default::default()
            }),
            window_background,
            window_min_size: config.min_size,
            ..Default::default()
        },
        |window, cx| cx.new(|cx| build(window, cx)),
    )
    .detach_and_log_err(cx);
    cx.activate(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_tracks_preference_backdrop_and_base_color() {
        let theme = Theme::dark();
        let mut state = WindowState::new(ThemePreference::System, BackdropChoice::Solid);
        assert_eq!(state.preference(), ThemePreference::System);
        assert_eq!(state.backdrop(), BackdropChoice::Solid);
        assert_eq!(state.appearance(), WindowBackgroundAppearance::Opaque);
        assert_eq!(state.base_color(&theme), theme.background);

        state.set_backdrop(BackdropChoice::MicaAlt);
        let expected = BackdropChoice::MicaAlt.resolved();
        assert_eq!(expected, state.backdrop().resolved());
        if expected == WindowBackgroundAppearance::MicaAltBackdrop {
            assert_eq!(state.base_color(&theme), theme.mica_alt_layer);
        }

        state.set_preference(ThemePreference::Dark);
        assert_eq!(state.preference(), ThemePreference::Dark);
    }

    #[test]
    fn window_config_keeps_its_values() {
        let config = WindowConfig::new("App")
            .size(px(800.), px(600.))
            .min_size(px(400.), px(300.))
            .backdrop(BackdropChoice::MicaAlt);
        assert_eq!(config.title.as_ref(), "App");
        assert_eq!(config.size, size(px(800.), px(600.)));
        assert_eq!(config.min_size, Some(size(px(400.), px(300.))));
        assert_eq!(config.backdrop, BackdropChoice::MicaAlt);
    }
}
