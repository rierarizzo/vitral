//! Design tokens: the light and dark color palettes.
//!
//! Fluent-inspired layering with Vitral's own copper-and-teal identity. The title bar
//! and navigation pane are transparent, the page is a translucent layer on top, and cards
//! add one more layer. Text, lines and fills are alpha colors so the layers composite cleanly.
//!
//! Components never hard-code a color; they read [`Theme`] from GPUI's global state
//! through [`Theme::global`]. Layout spacing lives in [`crate::spacing`], radii in
//! [`crate::radius`], control heights in [`crate::metrics`], and text styles in
//! [`TypeScale`].

use std::sync::{Arc, OnceLock};

use gpui::{
    App, BoxShadow, FontFeatures, FontWeight, Global, Pixels, Rgba, SharedString, Styled,
    TextStyleRefinement, WindowAppearance, point, px, rgb, rgba,
};

/// Which palette is in use.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    #[default]
    Dark,
}

/// The app's theme choice: follow Windows, or force Light or Dark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemePreference {
    /// Follows the window appearance.
    #[default]
    System,
    Light,
    Dark,
}

impl ThemePreference {
    /// The option order used by settings combos.
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];

    /// Maps a settings ComboBox index to a preference; invalid indices use System.
    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or_default()
    }

    /// Resolves the palette mode for a window appearance.
    pub fn mode(self, appearance: WindowAppearance) -> ThemeMode {
        match self {
            Self::System => Theme::for_appearance(appearance).mode,
            Self::Light => ThemeMode::Light,
            Self::Dark => ThemeMode::Dark,
        }
    }
}

/// The semantic colors every component reads. Spacing is not a theme field; use
/// [`crate::spacing`]. Radii and type sizes are tokens in [`crate::radius`] and
/// [`TypeScale`].
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub mode: ThemeMode,
    /// The opaque window base.
    pub background: Rgba,
    /// The frame (title bar and navigation pane); transparent, so it shows the base.
    pub surface: Rgba,
    /// The content layer between the frame and the cards; WinUI's
    /// `LayerFillColorDefault`.
    pub layer: Rgba,
    /// The commanding layer painted over a Mica Alt base (title bar, navigation
    /// and other commanding surfaces); WinUI's `LayerOnMicaBaseAltFillColorDefault`.
    pub mica_alt_layer: Rgba,
    /// The fill of a card on the page layer.
    pub card: Rgba,
    /// The dimming layer behind a modal dialog.
    pub scrim: Rgba,
    /// Menus, dialogs and tooltips that float above the window.
    pub overlay: Rgba,
    pub text: Rgba,
    pub text_muted: Rgba,
    pub text_subtle: Rgba,
    pub text_disabled: Rgba,
    pub line: Rgba,
    pub line_strong: Rgba,
    pub wash: Rgba,
    pub wash_strong: Rgba,
    /// The accent: selection, focus, primary buttons, progress.
    pub accent: Rgba,
    pub accent_hover: Rgba,
    pub accent_pressed: Rgba,
    /// Text drawn on the accent fill.
    pub on_accent: Rgba,
    /// The accent edge of a focused text box.
    pub signal_line: Rgba,
    /// Filled danger controls.
    pub danger: Rgba,
    pub danger_hover: Rgba,
    pub danger_pressed: Rgba,
    /// Danger text and outlines on a surface (lighter than the fill in the dark theme).
    pub danger_text: Rgba,
    /// Text drawn on the danger fill.
    pub on_danger: Rgba,
    pub success: Rgba,
    /// Warning status text and icons.
    pub warning: Rgba,
    /// The fill of a filled control that can't be used.
    pub fill_disabled: Rgba,
    /// The recessed track segmented controls sit in.
    pub segment_track: Rgba,
    /// A raised control fill (selected segment, slider thumb, badge ring); translucent
    /// so it tints over Mica and app backgrounds.
    pub segment_thumb: Rgba,
}

impl Global for Theme {}

impl Theme {
    /// The theme installed by [`init`].
    pub fn global(cx: &App) -> &Self {
        cx.global::<Self>()
    }

    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark => Self::dark(),
        }
    }

    pub fn for_appearance(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light | WindowAppearance::VibrantLight => Self::light(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::dark(),
        }
    }

    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            background: rgb(0xf4f3f0),
            surface: rgba(0x00000000),
            layer: rgba(0xffffff80),
            mica_alt_layer: rgba(0xffffffb3),
            card: rgba(0xffffffb3),
            scrim: rgba(0x00000066),
            overlay: rgb(0xfffcfa),
            text: rgb(0x1c2026),
            text_muted: rgba(0x1c2026c2),
            text_subtle: rgba(0x1c2026a3),
            text_disabled: rgba(0x1c20265c),
            line: rgba(0x27344414),
            line_strong: rgba(0x27344429),
            wash: rgba(0x27344408),
            wash_strong: rgba(0x27344412),
            accent: rgb(0x9c4728),
            accent_hover: rgb(0x84391f),
            accent_pressed: rgb(0x6f301b),
            on_accent: rgb(0xffffff),
            signal_line: rgba(0x9c472899),
            danger: rgb(0xc42b1c),
            danger_hover: rgb(0xd13a2b),
            danger_pressed: rgb(0xa82417),
            danger_text: rgb(0xc42b1c),
            on_danger: rgb(0xffffff),
            success: rgb(0x247657),
            warning: rgb(0x8a5300),
            fill_disabled: rgba(0x27344414),
            segment_track: rgba(0x2734440c),
            segment_thumb: rgba(0xfffcfad9),
        }
    }

    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            background: rgb(0x181818),
            surface: rgba(0x00000000),
            layer: rgba(0x3a3a3a4c),
            mica_alt_layer: rgba(0x3a3a3a73),
            card: rgba(0xffffff0d),
            scrim: rgba(0x00000066),
            overlay: rgb(0x2a2a2a),
            text: rgb(0xf2f2f2),
            text_muted: rgba(0xf2f2f2c7),
            text_subtle: rgba(0xf2f2f2a3),
            text_disabled: rgba(0xf2f2f25c),
            line: rgba(0xffffff14),
            line_strong: rgba(0xffffff29),
            wash: rgba(0xffffff0a),
            wash_strong: rgba(0xffffff12),
            accent: rgb(0xf0a873),
            accent_hover: rgb(0xffc18c),
            accent_pressed: rgb(0xd98e58),
            on_accent: rgb(0x2b170d),
            signal_line: rgba(0xf0a87399),
            danger: rgb(0xc42b1c),
            danger_hover: rgb(0xd13a2b),
            danger_pressed: rgb(0xa82417),
            danger_text: rgb(0xff99a4),
            on_danger: rgb(0xffffff),
            success: rgb(0x79cda0),
            warning: rgb(0xf2c46d),
            fill_disabled: rgba(0xffffff14),
            segment_track: rgba(0x00000040),
            segment_thumb: rgba(0xffffff1f),
        }
    }
}

/// Both palettes installed together so custom themes survive light/dark switches.
#[derive(Clone, Copy, Debug)]
pub struct ThemeSet {
    light: Theme,
    dark: Theme,
}

impl Default for ThemeSet {
    fn default() -> Self {
        Self {
            light: Theme::light(),
            dark: Theme::dark(),
        }
    }
}

impl Global for ThemeSet {}

impl ThemeSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn light(&self) -> Theme {
        self.light
    }

    pub fn dark(&self) -> Theme {
        self.dark
    }

    pub fn for_mode(&self, mode: ThemeMode) -> Theme {
        match mode {
            ThemeMode::Light => self.light,
            ThemeMode::Dark => self.dark,
        }
    }

    /// Installs both palettes and activates the one matching Windows.
    pub fn apply(self, cx: &mut App) -> ThemeMode {
        let mode = Theme::for_appearance(cx.window_appearance()).mode;
        self.apply_mode(cx, mode);
        mode
    }

    /// Installs both palettes, activates `mode` and refreshes open windows.
    pub fn apply_mode(self, cx: &mut App, mode: ThemeMode) {
        cx.set_global(self);
        cx.set_global(self.for_mode(mode));
        cx.refresh_windows();
    }
}

/// Builds a light/dark pair on top of Vitral's default colors.
///
/// ```no_run
/// use vitral_ui::gpui::{App, rgb};
/// use vitral_ui::theme::ThemeBuilder;
///
/// fn apply_theme(cx: &mut App) {
///     ThemeBuilder::new()
///         .light(|theme| theme.accent = rgb(0x0c7a63))
///         .dark(|theme| theme.accent = rgb(0x6ad9bf))
///         .apply(cx);
/// }
/// ```
#[derive(Clone, Copy, Debug)]
pub struct ThemeBuilder {
    light: Theme,
    dark: Theme,
}

impl Default for ThemeBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl ThemeBuilder {
    /// Starts from Vitral's default light and dark palettes.
    pub fn new() -> Self {
        Self {
            light: Theme::light(),
            dark: Theme::dark(),
        }
    }

    /// Customizes tokens used in light mode; everything else keeps Vitral's defaults.
    pub fn light(mut self, customize: impl FnOnce(&mut Theme)) -> Self {
        customize(&mut self.light);
        self
    }

    /// Customizes tokens used in dark mode; everything else keeps Vitral's defaults.
    pub fn dark(mut self, customize: impl FnOnce(&mut Theme)) -> Self {
        customize(&mut self.dark);
        self
    }

    /// Replaces the accent tokens from one color, deriving hover, pressed,
    /// on-accent contrast and the signal line for both modes.
    pub fn accent_color(mut self, accent: Rgba) -> Self {
        apply_accent(&mut self.light, accent);
        apply_accent(&mut self.dark, accent);
        self
    }

    /// Uses the Windows accent color when available, deriving the rest of the
    /// accent tokens. Leaves Vitral's defaults on other platforms or when the
    /// system color cannot be read.
    pub fn system_accent(self) -> Self {
        match system_accent() {
            Some(accent) => self.accent_color(accent),
            None => self,
        }
    }

    pub fn build(self) -> ThemeSet {
        ThemeSet {
            light: self.light,
            dark: self.dark,
        }
    }

    /// Installs the pair and activates the mode matching Windows.
    pub fn apply(self, cx: &mut App) -> ThemeMode {
        self.build().apply(cx)
    }
}

/// The Windows accent color, when the platform exposes it.
///
/// Reads `HKCU\Software\Microsoft\Windows\DWM\AccentColor`; returns `None`
/// outside Windows or when the value is missing. Use [`ThemeBuilder::system_accent`]
/// to opt a theme into it without changing Vitral's default copper accent.
pub fn system_accent() -> Option<Rgba> {
    read_system_accent()
}

fn read_system_accent() -> Option<Rgba> {
    let data = crate::windows::read_dword("Software\\Microsoft\\Windows\\DWM", "AccentColor")?;
    // The DWM value is 0xAABBGGRR (alpha, blue, green, red).
    Some(Rgba {
        r: (data & 0xff) as f32 / 255.,
        g: ((data >> 8) & 0xff) as f32 / 255.,
        b: ((data >> 16) & 0xff) as f32 / 255.,
        a: 1.,
    })
}

fn apply_accent(theme: &mut Theme, accent: Rgba) {
    let accent = Rgba { a: 1., ..accent };
    let base = match theme.mode {
        ThemeMode::Light => accent,
        ThemeMode::Dark => blend(accent, rgb(0xffffff), 0.28),
    };
    theme.accent = base;
    theme.accent_hover = blend(base, rgb(0xffffff), 0.15);
    theme.accent_pressed = blend(base, rgb(0x000000), 0.15);
    theme.on_accent = readable_on(base);
    theme.signal_line = Rgba { a: 0.6, ..base };
}

fn relative_luminance(color: Rgba) -> f32 {
    let channel = |value: f32| {
        if value <= 0.04045 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.r) + 0.7152 * channel(color.g) + 0.0722 * channel(color.b)
}

fn contrast_ratio(a: Rgba, b: Rgba) -> f32 {
    let a = relative_luminance(a);
    let b = relative_luminance(b);
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn readable_on(accent: Rgba) -> Rgba {
    let dark = rgb(0x1c2026);
    let light = rgb(0xffffff);
    if contrast_ratio(accent, dark) > contrast_ratio(accent, light) {
        dark
    } else {
        light
    }
}

/// A quiet accent fill for selected rows and status labels.
pub fn accent_soft(theme: &Theme) -> Rgba {
    Rgba {
        a: match theme.mode {
            ThemeMode::Light => 0.10,
            ThemeMode::Dark => 0.12,
        },
        ..theme.accent
    }
}

/// The decorative second pane of Vitral's brand; not a status or text color.
pub fn refraction(theme: &Theme) -> Rgba {
    match theme.mode {
        ThemeMode::Light => rgb(0x167d78),
        ThemeMode::Dark => rgb(0x75d2c8),
    }
}

/// WinUI elevation level for floating surfaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Elevation {
    /// Tooltips and the NavigationView overlay pane (16 px in WinUI).
    Tooltip,
    /// Flyouts, menus and ComboBox drop-downs (32 px in WinUI).
    Overlay,
    /// Modal dialogs (128 px in WinUI).
    Dialog,
}

/// Two-layer shadow approximation of WinUI's `ThemeShadow` at `elevation`.
/// GPUI has no Z-depth or shadow receivers, so cards and content stay flat.
pub fn elevation_shadow(theme: &Theme, elevation: Elevation) -> Vec<BoxShadow> {
    let (offset_y, blur, ambient_blur, key_alpha, ambient_alpha) = match elevation {
        Elevation::Tooltip => (2., 8., 12., 0.10, 0.06),
        Elevation::Overlay => (8., 24., 32., 0.16, 0.10),
        Elevation::Dialog => (16., 48., 64., 0.20, 0.12),
    };
    let dark_boost = match theme.mode {
        ThemeMode::Light => 1.,
        ThemeMode::Dark => 2.,
    };
    let layer = |offset_y: Pixels, blur_radius: Pixels, alpha: f32| BoxShadow {
        color: Rgba {
            r: 0.,
            g: 0.,
            b: 0.,
            a: alpha * dark_boost,
        }
        .into(),
        offset: point(px(0.), offset_y),
        blur_radius,
        spread_radius: px(0.),
        inset: false,
    };
    vec![
        layer(px(0.), px(ambient_blur), ambient_alpha),
        layer(px(offset_y), px(blur), key_alpha),
    ]
}

/// The UI font Windows uses: Segoe UI Variable Text on Windows 11. DirectWrite
/// substitutes Segoe UI where it is missing, so the app still reads as part of the system.
pub fn ui_font() -> SharedString {
    "Segoe UI Variable Text".into()
}

/// OpenType features for UI text: tabular figures (`tnum`), so every digit is one width
/// and counters line up, as in File Explorer. Fonts without the feature ignore it.
pub fn ui_font_features() -> FontFeatures {
    static FEATURES: OnceLock<FontFeatures> = OnceLock::new();
    FEATURES
        .get_or_init(|| FontFeatures(Arc::new(vec![("tnum".to_owned(), 1)])))
        .clone()
}

/// Applies the system UI font and its tabular figures; children inherit both.
pub trait UiFont: Styled + Sized {
    /// The UI font for this element and its children.
    #[must_use]
    fn ui_font(mut self) -> Self {
        let style = self.text_style();
        style.font_family = Some(ui_font());
        style.font_features = Some(ui_font_features());
        self
    }
}

impl<T: Styled> UiFont for T {}

/// The display face Windows 11 ships: Segoe UI Variable Display. Use it for page
/// titles and large statements, not for body text.
pub fn display_font() -> SharedString {
    "Segoe UI Variable Display".into()
}

/// Applies the display font; pairs with the UI font, which children still inherit.
pub trait DisplayFont: Styled + Sized {
    #[must_use]
    fn display_font(mut self) -> Self {
        self.text_style().font_family = Some(display_font());
        self
    }
}

impl<T: Styled> DisplayFont for T {}

fn apply_type_scale(
    style: &mut TextStyleRefinement,
    size: Pixels,
    line_height: Pixels,
    weight: FontWeight,
) {
    style.font_size = Some(size.into());
    style.line_height = Some(line_height.into());
    style.font_weight = Some(weight);
}

/// Applies a style from the Windows 11 type ramp: size, line height and weight.
///
/// ```no_run
/// use vitral_ui::gpui::div;
/// use vitral_ui::prelude::*;
///
/// let theme = Theme::dark();
/// let _label = div().text_body().text_color(theme.text);
/// ```
pub trait TypeScale: Styled + Sized {
    /// Caption: 12 / 16, regular. Secondary labels and annotations.
    #[must_use]
    fn text_caption(mut self) -> Self {
        apply_type_scale(self.text_style(), px(12.), px(16.), FontWeight::NORMAL);
        self
    }

    /// Body: 14 / 20, regular. Default UI and content text.
    #[must_use]
    fn text_body(mut self) -> Self {
        apply_type_scale(self.text_style(), px(14.), px(20.), FontWeight::NORMAL);
        self
    }

    /// Body strong: 14 / 20, semibold. Emphasized labels and row titles.
    #[must_use]
    fn text_body_strong(mut self) -> Self {
        apply_type_scale(self.text_style(), px(14.), px(20.), FontWeight::SEMIBOLD);
        self
    }

    /// Body large: 18 / 24, regular. Lead paragraphs and small headers.
    #[must_use]
    fn text_body_large(mut self) -> Self {
        apply_type_scale(self.text_style(), px(18.), px(24.), FontWeight::NORMAL);
        self
    }

    /// Subtitle: 20 / 28, semibold. Section headers.
    #[must_use]
    fn text_subtitle(mut self) -> Self {
        apply_type_scale(self.text_style(), px(20.), px(28.), FontWeight::SEMIBOLD);
        self
    }

    /// Title: 28 / 36, semibold. Page titles.
    #[must_use]
    fn text_title(mut self) -> Self {
        apply_type_scale(self.text_style(), px(28.), px(36.), FontWeight::SEMIBOLD);
        self
    }

    /// Title large: 40 / 52, semibold. Hero statements.
    #[must_use]
    fn text_title_large(mut self) -> Self {
        apply_type_scale(self.text_style(), px(40.), px(52.), FontWeight::SEMIBOLD);
        self
    }
}

impl<T: Styled> TypeScale for T {}

/// Installs the palette that matches the current Windows appearance.
pub fn init(cx: &mut App) {
    let appearance = cx.window_appearance();
    let mode = Theme::for_appearance(appearance).mode;
    let set = cx.try_global::<ThemeSet>().copied().unwrap_or_default();
    cx.set_global(set);
    cx.set_global(set.for_mode(mode));
}

/// Replaces the active palette, preserving a custom [`ThemeSet`] when installed.
pub fn set_mode(cx: &mut App, mode: ThemeMode) {
    let theme = cx
        .try_global::<ThemeSet>()
        .map(|set| set.for_mode(mode))
        .unwrap_or_else(|| Theme::for_mode(mode));
    cx.set_global(theme);
    cx.refresh_windows();
}

/// Mixes two colors: `t` 0 gives `a`, 1 gives `b`. Values outside 0..1 are clamped.
pub fn blend(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0., 1.);
    if t == 0. {
        return a;
    }
    if t == 1. {
        return b;
    }
    Rgba {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

/// The keyboard focus ring: an inset shadow, so it adds no layout shift.
pub fn focus_ring(theme: &Theme) -> BoxShadow {
    BoxShadow {
        color: theme.text.into(),
        offset: point(px(0.), px(0.)),
        blur_radius: px(1.),
        spread_radius: px(2.),
        inset: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_preference_maps_indices_and_window_appearances() {
        assert_eq!(ThemePreference::from_index(0), ThemePreference::System);
        assert_eq!(ThemePreference::from_index(1), ThemePreference::Light);
        assert_eq!(ThemePreference::from_index(2), ThemePreference::Dark);
        assert_eq!(ThemePreference::from_index(99), ThemePreference::System);
        assert_eq!(
            ThemePreference::System.mode(WindowAppearance::Dark),
            ThemeMode::Dark
        );
        assert_eq!(
            ThemePreference::System.mode(WindowAppearance::Light),
            ThemeMode::Light
        );
        assert_eq!(
            ThemePreference::Dark.mode(WindowAppearance::Light),
            ThemeMode::Dark
        );
        assert_eq!(
            ThemePreference::Light.mode(WindowAppearance::Dark),
            ThemeMode::Light
        );
    }

    #[test]
    fn the_type_scale_matches_the_windows_ramp() {
        use gpui::div;

        let mut el = div().text_caption();
        assert_eq!(el.style().text.font_size, Some(px(12.).into()));
        assert_eq!(el.style().text.line_height, Some(px(16.).into()));
        assert_eq!(el.style().text.font_weight, Some(FontWeight::NORMAL));

        let mut el = div().text_body();
        assert_eq!(el.style().text.font_size, Some(px(14.).into()));
        assert_eq!(el.style().text.line_height, Some(px(20.).into()));
        assert_eq!(el.style().text.font_weight, Some(FontWeight::NORMAL));

        let mut el = div().text_body_strong();
        assert_eq!(el.style().text.font_size, Some(px(14.).into()));
        assert_eq!(el.style().text.line_height, Some(px(20.).into()));
        assert_eq!(el.style().text.font_weight, Some(FontWeight::SEMIBOLD));

        let mut el = div().text_body_large();
        assert_eq!(el.style().text.font_size, Some(px(18.).into()));
        assert_eq!(el.style().text.line_height, Some(px(24.).into()));
        assert_eq!(el.style().text.font_weight, Some(FontWeight::NORMAL));

        let mut el = div().text_subtitle();
        assert_eq!(el.style().text.font_size, Some(px(20.).into()));
        assert_eq!(el.style().text.line_height, Some(px(28.).into()));
        assert_eq!(el.style().text.font_weight, Some(FontWeight::SEMIBOLD));

        let mut el = div().text_title();
        assert_eq!(el.style().text.font_size, Some(px(28.).into()));
        assert_eq!(el.style().text.line_height, Some(px(36.).into()));
        assert_eq!(el.style().text.font_weight, Some(FontWeight::SEMIBOLD));

        let mut el = div().text_title_large();
        assert_eq!(el.style().text.font_size, Some(px(40.).into()));
        assert_eq!(el.style().text.line_height, Some(px(52.).into()));
        assert_eq!(el.style().text.font_weight, Some(FontWeight::SEMIBOLD));
    }

    #[test]
    fn the_two_palettes_differ_and_are_opaque_where_it_matters() {
        let light = Theme::light();
        let dark = Theme::dark();
        assert_ne!(light.background, dark.background);
        assert_ne!(light.text, dark.text);
        assert_eq!(light.text.a, 1.0);
        assert_eq!(dark.text.a, 1.0);
        assert_eq!(light.on_accent.a, 1.0);
        assert_eq!(dark.on_accent.a, 1.0);
        assert_eq!(light.on_danger.a, 1.0);
        assert_eq!(dark.on_danger.a, 1.0);
    }

    #[test]
    fn the_base_is_opaque_and_layers_stack_in_order() {
        let light = Theme::light();
        let dark = Theme::dark();

        assert_eq!(light.background.a, 1.0);
        assert_eq!(dark.background.a, 1.0);
        assert_eq!(light.surface.a, 0.0);
        assert_eq!(dark.surface.a, 0.0);

        assert!(light.layer.a > 0. && light.layer.a < light.card.a);
        assert!(dark.layer.a > 0. && dark.layer.a < 1.0);
        assert!(dark.card.a > 0. && dark.card.a < 1.0);
    }

    #[test]
    fn the_mica_alt_layer_is_translucent_in_both_modes() {
        for theme in [Theme::light(), Theme::dark()] {
            assert!(theme.mica_alt_layer.a > 0.0);
            assert!(theme.mica_alt_layer.a < 1.0);
        }
    }

    #[test]
    fn elevation_shadows_grow_with_depth() {
        let light = Theme::light();
        let tooltip = elevation_shadow(&light, Elevation::Tooltip);
        let overlay = elevation_shadow(&light, Elevation::Overlay);
        let dialog = elevation_shadow(&light, Elevation::Dialog);

        for shadows in [&tooltip, &overlay, &dialog] {
            assert_eq!(shadows.len(), 2);
            assert!(shadows.iter().all(|shadow| !shadow.inset));
            assert!(shadows.iter().all(|shadow| shadow.color.a > 0.));
        }
        let key = |shadows: &[BoxShadow]| shadows[1].clone();
        assert!(key(&tooltip).offset.y.as_f32() < key(&overlay).offset.y.as_f32());
        assert!(key(&overlay).offset.y.as_f32() < key(&dialog).offset.y.as_f32());
        assert!(key(&tooltip).blur_radius.as_f32() < key(&overlay).blur_radius.as_f32());
        assert!(key(&overlay).blur_radius.as_f32() < key(&dialog).blur_radius.as_f32());

        let dark = Theme::dark();
        let dark_key = elevation_shadow(&dark, Elevation::Overlay)[1].color.a;
        assert!(dark_key > key(&overlay).color.a);
    }

    #[test]
    fn prism_accents_stay_distinct_and_subtle() {
        for theme in [Theme::light(), Theme::dark()] {
            assert_ne!(theme.accent, refraction(&theme));
            assert!(accent_soft(&theme).a > 0.);
            assert!(accent_soft(&theme).a < 0.2);
        }
    }

    #[test]
    fn the_dark_palette_stays_neutral() {
        let dark = Theme::dark();
        for color in [
            dark.background,
            dark.layer,
            dark.mica_alt_layer,
            dark.overlay,
            dark.text,
            dark.segment_thumb,
        ] {
            assert_eq!(color.r, color.g);
            assert_eq!(color.g, color.b);
        }
    }

    #[test]
    fn builder_keeps_defaults_and_customizes_both_modes() {
        let set = ThemeBuilder::new()
            .light(|theme| theme.accent = rgb(0x112233))
            .dark(|theme| theme.accent = rgb(0x445566))
            .build();
        assert_eq!(set.light().accent, rgb(0x112233));
        assert_eq!(set.dark().accent, rgb(0x445566));
        assert_eq!(set.light().background, Theme::light().background);

        let untouched = ThemeBuilder::new().build();
        assert_eq!(untouched.light().accent, Theme::light().accent);
        assert_eq!(untouched.dark().accent, Theme::dark().accent);
        assert_eq!(untouched.light().scrim, Theme::light().scrim);
    }

    #[test]
    fn blend_mixes_colors_and_clamps() {
        let black = rgb(0x000000);
        let white = rgb(0xffffff);
        assert_eq!(blend(black, white, 0.), black);
        assert_eq!(blend(black, white, 1.), white);
        assert_eq!(blend(black, white, 2.), white);
        assert!((blend(black, white, 0.5).r - 0.5).abs() < 1e-6);

        let off = rgba(0xdde8ff29);
        let on = rgb(0xf0a873);
        assert_eq!(blend(off, on, 0.), off);
        assert_eq!(blend(off, on, 1.), on);
    }

    #[test]
    fn ui_text_asks_for_tabular_figures() {
        assert_eq!(
            ui_font_features().tag_value_list(),
            &[("tnum".to_owned(), 1)]
        );
    }

    #[test]
    fn accent_color_derives_both_modes_and_contrast() {
        let set = ThemeBuilder::new().accent_color(rgb(0x0078d4)).build();
        assert_eq!(set.light().accent, rgb(0x0078d4));
        assert_ne!(set.dark().accent, set.light().accent);
        assert_ne!(set.light().accent_hover, set.light().accent);
        assert_ne!(set.light().accent_pressed, set.light().accent);
        assert_eq!(set.light().on_accent, rgb(0xffffff));
        assert!((set.light().signal_line.a - 0.6).abs() < 1e-5);

        let light_accent = ThemeBuilder::new().accent_color(rgb(0xffeb99)).build();
        assert_eq!(light_accent.light().on_accent, rgb(0x1c2026));
        assert_eq!(light_accent.dark().on_accent, rgb(0x1c2026));

        let green = ThemeBuilder::new().accent_color(rgb(0x00a000)).build();
        assert_eq!(green.light().on_accent, rgb(0x1c2026));
        assert!(contrast_ratio(rgb(0x00a000), green.light().on_accent) >= 4.5);
    }

    #[test]
    fn system_accent_is_opaque_when_available() {
        let accent = system_accent();
        #[cfg(target_os = "windows")]
        let accent = Some(accent.expect("Windows exposes the DWM accent color"));
        if let Some(accent) = accent {
            assert_eq!(accent.a, 1.0);
            for channel in [accent.r, accent.g, accent.b] {
                assert!((0.0..=1.0).contains(&channel));
            }
        }
    }
}
