mod icons;

use gpui::{
    AnyElement, App, Bounds, Context, ElementId, Entity, IntoElement, Pixels, Render, Rgba,
    Subscription, Window, WindowBackgroundAppearance, WindowBounds, WindowOptions, div, img,
    prelude::*, px, rgb, rgba, size,
};
use gpui_platform::application;
use vitral_ui::prelude::*;
use vitral_ui::theme as vt_theme;

use icons::BlanketAssets;

const SOUNDS: [(&str, &str, f32, bool); 14] = [
    ("Birds", "icons/birds.svg", 1.0, false),
    ("Boat", "icons/boat.svg", 0.51, false),
    ("City", "icons/city.svg", 0.50, false),
    ("Coffee Shop", "icons/coffee-shop.svg", 1.0, false),
    ("Fireplace", "icons/fireplace.svg", 0.50, true),
    ("Pink Noise", "icons/pink-noise.svg", 0.50, false),
    ("Rain", "icons/rain.svg", 0.50, false),
    ("Summer Night", "icons/summer-night.svg", 0.50, false),
    ("Storm", "icons/storm.svg", 0.50, true),
    ("Stream", "icons/stream.svg", 0.50, false),
    ("Train", "icons/train.svg", 0.50, false),
    ("Waves", "icons/waves.svg", 0.50, false),
    ("White Noise", "icons/white-noise.svg", 0.50, false),
    ("Wind", "icons/wind.svg", 0.50, false),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Sounds,
    Settings,
}

#[derive(Clone, Copy)]
struct Sound {
    title: &'static str,
    icon: &'static str,
    volume: f32,
    enabled: bool,
}

struct Blanket {
    sounds: Vec<Sound>,
    master: f32,
    is_playing: bool,
    page: Page,
    window_width: Pixels,
    theme_choice: usize,
    backdrop_choice: usize,
    system_backdrop: WindowBackgroundAppearance,
    accent_choice: usize,
    theme_combo: Entity<ComboBox>,
    backdrop_combo: Entity<ComboBox>,
    accent_combo: Entity<ComboBox>,
    _window_bounds: Subscription,
    _window_appearance: Subscription,
}

impl Blanket {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let window_width = window.bounds().size.width;
        let window_bounds = cx.observe_window_bounds(window, |this: &mut Self, window, cx| {
            let width = window.bounds().size.width;
            if this.window_width != width {
                this.window_width = width;
                cx.notify();
            }
        });
        let window_appearance =
            cx.observe_window_appearance(window, |this: &mut Self, window, cx| {
                if this.theme_choice == 0 {
                    this.apply_theme(window, cx);
                } else {
                    this.sync_backdrop(window, cx);
                }
            });

        let owner = cx.entity().downgrade();
        let theme_owner = owner.clone();
        let theme_combo = cx.new(|cx| {
            ComboBox::new(cx)
                .label("App theme")
                .items(["Use system setting", "Light", "Dark"])
                .initial_selected(Some(0))
                .width(px(180.))
                .on_select(move |index, window, cx| {
                    let _ = theme_owner.update(cx, |this, cx| {
                        this.theme_choice = index;
                        this.apply_theme(window, cx);
                    });
                })
        });
        let backdrop_owner = owner.clone();
        let backdrop_combo = cx.new(|cx| {
            ComboBox::new(cx)
                .label("Window background")
                .items(["Use system setting", "Solid", "Mica", "Mica Alt"])
                .initial_selected(Some(0))
                .width(px(180.))
                .on_select(move |index, window, cx| {
                    let _ = backdrop_owner.update(cx, |this, cx| {
                        this.backdrop_choice = index;
                        this.apply_backdrop(window, cx);
                    });
                })
        });
        let accent_owner = owner;
        let accent_combo = cx.new(|cx| {
            ComboBox::new(cx)
                .label("Accent color")
                .items(["Use system setting", "Default"])
                .initial_selected(Some(0))
                .width(px(180.))
                .on_select(move |index, _window, cx| {
                    let _ = accent_owner.update(cx, |this, cx| {
                        this.accent_choice = index;
                        this.apply_accent(cx);
                    });
                })
        });

        let system_backdrop = backdrop::system_backdrop();
        let mut blanket = Self {
            sounds: SOUNDS
                .iter()
                .map(|&(title, icon, volume, enabled)| Sound {
                    title,
                    icon,
                    volume,
                    enabled,
                })
                .collect(),
            master: 1.0,
            is_playing: true,
            page: Page::Sounds,
            window_width,
            theme_choice: 0,
            backdrop_choice: 0,
            system_backdrop,
            accent_choice: 0,
            theme_combo,
            backdrop_combo,
            accent_combo,
            _window_bounds: window_bounds,
            _window_appearance: window_appearance,
        };
        blanket.sync_backdrop(window, cx);
        blanket
    }

    fn current_mode(&self, cx: &mut Context<Self>) -> ThemeMode {
        match self.theme_choice {
            1 => ThemeMode::Light,
            2 => ThemeMode::Dark,
            _ => Theme::for_appearance(cx.window_appearance()).mode,
        }
    }

    fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mode = self.current_mode(cx);
        vt_theme::set_mode(cx, mode);
        self.sync_backdrop(window, cx);
        cx.notify();
    }

    fn apply_backdrop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.sync_backdrop(window, cx);
        cx.notify();
    }

    fn apply_accent(&mut self, cx: &mut Context<Self>) {
        let mode = self.current_mode(cx);
        blanket_theme_builder(self.accent_choice)
            .build()
            .apply_mode(cx, mode);
        cx.notify();
    }

    fn resolved_backdrop(&self) -> WindowBackgroundAppearance {
        backdrop::BackdropChoice::from_index(self.backdrop_choice).appearance(self.system_backdrop)
    }

    fn sync_backdrop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if backdrop::BackdropChoice::from_index(self.backdrop_choice).follows_system() {
            self.system_backdrop = backdrop::system_backdrop();
        }
        backdrop::apply(window, self.resolved_backdrop(), Theme::global(cx).mode);
    }

    fn has_active(&self) -> bool {
        self.sounds.iter().any(|sound| sound.enabled)
    }

    fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.page = Page::Settings;
        cx.notify();
    }

    fn close_settings(&mut self, cx: &mut Context<Self>) {
        self.page = Page::Sounds;
        cx.notify();
    }

    fn toggle_playback(&mut self, cx: &mut Context<Self>) {
        if self.has_active() {
            self.is_playing = !self.is_playing;
            cx.notify();
        }
    }

    fn sounds_page(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let wide = self.window_width >= px(900.);
        let (hpad, top, bottom) = if wide {
            (32., 28., 48.)
        } else {
            (16., 20., 40.)
        };
        let page_width = self.window_width.min(px(1200.));
        let content_width = (page_width - px(2. * hpad)).max(px(0.));
        let layout = UniformGridLayout::new()
            .min_item_width(px(260.))
            .min_item_height(px(124.))
            .min_column_spacing(px(16.))
            .min_row_spacing(px(16.))
            .items_stretch(ItemsStretch::None);
        let columns = layout.columns_for_width(content_width);

        let heading = div()
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(div().text_title().text_color(theme.text).child("Sounds"))
            .child(
                div()
                    .text_body()
                    .text_color(theme.text_muted)
                    .child("Mix a space that helps you focus or rest."),
            );

        let commands = self.sound_commands(theme, cx);
        let header = if wide {
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(24.))
                .child(heading)
                .child(commands)
        } else {
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(heading)
                .child(commands)
        };

        let mut cards = Vec::with_capacity(self.sounds.len());
        for (index, sound) in self.sounds.iter().enumerate() {
            cards.push(self.sound_card(index, sound, theme, cx));
        }
        let grid = ItemsRepeater::new("sounds-grid")
            .layout(layout)
            .columns(columns)
            .items(cards);

        ScrollViewer::new("sounds-scroll")
            .size_full()
            .child(
                div().w_full().flex().justify_center().child(
                    div()
                        .w_full()
                        .max_w(px(1200.))
                        .flex()
                        .flex_col()
                        // Leave room for the collapsed InfoBar row the WinUI grid reserves.
                        .gap(px(40.))
                        .px(px(hpad))
                        .pt(px(top))
                        .pb(px(bottom))
                        .child(header)
                        .child(grid),
                ),
            )
            .into_any_element()
    }

    fn sound_commands(&self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let has_active = self.has_active();
        let playing = self.is_playing;
        let play_entity = cx.entity().downgrade();
        let play = IconButton::new(
            "play-pause",
            if playing { "\u{E769}" } else { "\u{E768}" },
            if playing { "Pause" } else { "Play" },
        )
        .variant(ButtonVariant::Accent)
        .size(px(40.))
        .disabled(!has_active)
        .tooltip(if playing { "Pause" } else { "Play" })
        .on_click(move |_, _, cx| {
            let _ = play_entity.update(cx, |this, cx| this.toggle_playback(cx));
        });

        let master_entity = cx.entity().downgrade();
        let master = Slider::new("master-volume", self.master)
            .label("Master volume")
            .w(px(140.))
            .flex_none()
            .track_color(slider_track(theme))
            .fill_color(slider_fill(theme))
            .thumb_color(theme.overlay)
            .thumb_border_color(theme.line_strong)
            .dot_color(theme.accent)
            .on_change(move |value, _, cx| {
                let _ = master_entity.update(cx, |this, cx| {
                    this.master = value;
                    cx.notify();
                });
            });

        let volume = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .flex_none()
                    .text_color(theme.text_muted)
                    .child(FontIcon::new("\u{E767}").size(px(16.))),
            )
            .child(master)
            .child(
                div()
                    .w(px(36.))
                    .text_caption()
                    .text_color(theme.text_muted)
                    .text_right()
                    .child(format!("{}%", volume_percent(self.master))),
            );

        let settings_entity = cx.entity().downgrade();
        let settings = IconButton::new("open-settings", "\u{E713}", "Settings")
            .variant(ButtonVariant::Standard)
            .size(px(40.))
            .bg(theme.card)
            .tooltip("Settings")
            .on_click(move |_, _, cx| {
                let _ = settings_entity.update(cx, |this, cx| this.open_settings(cx));
            });

        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(play)
            .child(volume)
            .child(settings)
            .into_any_element()
    }

    fn sound_card(
        &self,
        index: usize,
        sound: &Sound,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let entity = cx.entity().downgrade();
        let toggle_entity = entity.clone();
        let toggle = ToggleSwitch::new(ElementId::named_usize("sound-toggle", index))
            .on(sound.enabled)
            .accessibility_label(format!("Turn {} on or off", sound.title))
            .on_change(move |on, _, cx| {
                let _ = toggle_entity.update(cx, |this, cx| {
                    let had_active = this.has_active();
                    if let Some(sound) = this.sounds.get_mut(index) {
                        sound.enabled = on;
                    }
                    let has_active = this.has_active();
                    if !has_active {
                        this.is_playing = false;
                    } else if !had_active {
                        this.is_playing = true;
                    }
                    cx.notify();
                });
            });

        let slider_entity = entity.clone();
        let slider = Slider::new(ElementId::named_usize("sound-volume", index), sound.volume)
            .label(format!("{} volume", sound.title))
            .track_color(slider_track(theme))
            .fill_color(slider_fill(theme))
            .thumb_color(theme.overlay)
            .thumb_border_color(theme.line_strong)
            .dot_color(theme.accent)
            .on_change(move |value, _, cx| {
                let _ = slider_entity.update(cx, |this, cx| {
                    if let Some(sound) = this.sounds.get_mut(index) {
                        sound.volume = value;
                    }
                    cx.notify();
                });
            });

        let icon_box = div()
            .relative()
            .size(px(44.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(radius::OVERLAY)
            .bg(control_fill(theme))
            .when(sound.enabled, |this| {
                this.child(
                    div()
                        .absolute()
                        .size_full()
                        .rounded(radius::OVERLAY)
                        .bg(Rgba {
                            a: 0.12,
                            ..theme.accent
                        }),
                )
            })
            .child(
                img(sound.icon)
                    .size(px(28.))
                    .opacity(if sound.enabled { 1. } else { 0.7 }),
            );

        let top_row = div()
            .h(px(44.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(icon_box)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_body_strong()
                    .text_color(theme.text)
                    .child(sound.title),
            )
            .child(toggle);

        let volume_row = div()
            .h(px(32.))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .flex_none()
                    .text_color(theme.text_muted)
                    .child(FontIcon::new("\u{E767}").size(px(14.))),
            )
            .child(div().flex_1().min_w_0().child(slider))
            .child(
                div()
                    .w(px(36.))
                    .text_caption()
                    .text_color(theme.text_muted)
                    .text_right()
                    .child(format!("{}%", volume_percent(sound.volume))),
            );

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(16.))
            .rounded(radius::OVERLAY)
            .bg(theme.card)
            .border_1()
            .border_color(if sound.enabled {
                theme.accent
            } else {
                theme.line_strong
            })
            .child(top_row)
            .child(volume_row)
            .into_any_element()
    }

    fn settings_page(&self, theme: &Theme) -> AnyElement {
        let general = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .text_body_strong()
                    .text_color(theme.text)
                    .child("General"),
            )
            .child(
                SettingsCard::new("setting-theme")
                    .title("App theme")
                    .description("Choose how Blanket looks on this device.")
                    .control(self.theme_combo.clone()),
            )
            .child(
                SettingsCard::new("setting-backdrop")
                    .title("Window background")
                    .description("Follow Windows transparency settings, or choose a material.")
                    .control(self.backdrop_combo.clone()),
            )
            .child(
                SettingsCard::new("setting-accent")
                    .title("Accent color")
                    .description("Follow the Windows accent or keep the Vitral default.")
                    .control(self.accent_combo.clone()),
            );

        let about = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                div()
                    .text_body_strong()
                    .text_color(theme.text)
                    .child("About"),
            )
            .child(
                div()
                    .p(px(20.))
                    .rounded(radius::OVERLAY)
                    .bg(theme.card)
                    .border_1()
                    .border_color(theme.line_strong)
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(16.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .min_w_0()
                            .child(
                                div()
                                    .text_body_strong()
                                    .text_color(theme.text)
                                    .child("Blanket"),
                            )
                            .child(
                                div()
                                    .text_caption()
                                    .text_color(theme.text_muted)
                                    .child("Ambient sounds for focus and rest."),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .gap(px(4.))
                            .child(
                                div()
                                    .text_caption()
                                    .text_color(theme.text_muted)
                                    .child("Version"),
                            )
                            .child(div().text_body().text_color(theme.text).child("1.0.0.0")),
                    ),
            );

        ScrollViewer::new("settings-scroll")
            .size_full()
            .child(
                div().w_full().flex().justify_center().child(
                    div()
                        .w_full()
                        .max_w(px(1000.))
                        .flex()
                        .flex_col()
                        .gap(px(20.))
                        .px(px(16.))
                        .pt(px(20.))
                        .pb(px(40.))
                        .child(div().text_title().text_color(theme.text).child("Settings"))
                        .child(general)
                        .child(about),
                ),
            )
            .into_any_element()
    }
}

impl Render for Blanket {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let mut title_bar = TitleBar::new("blanket-title-bar", "Blanket")
            .subtitle(if self.page == Page::Settings {
                "Settings"
            } else {
                "Listen to different sounds"
            })
            .icon(img("icons/app.svg").size(px(20.)));
        if self.page == Page::Settings {
            title_bar = title_bar.leading(
                IconButton::new("title-back", "\u{E72B}", "Back")
                    .on_click(cx.listener(|this, _, _, cx| this.close_settings(cx))),
            );
        }

        let page = match self.page {
            Page::Sounds => self.sounds_page(&theme, cx),
            Page::Settings => self.settings_page(&theme),
        };
        let base = match self.resolved_backdrop() {
            WindowBackgroundAppearance::MicaBackdrop
            | WindowBackgroundAppearance::MicaAltBackdrop => theme.backdrop_base,
            _ => theme.background,
        };

        div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(base)
            .text_color(theme.text)
            .ui_font()
            .child(title_bar)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(page),
            )
    }
}

fn volume_percent(volume: f32) -> i32 {
    (volume.clamp(0., 1.) * 100.).round() as i32
}

fn control_fill(theme: &Theme) -> Rgba {
    match theme.mode {
        ThemeMode::Light => rgba(0xffffffb3),
        ThemeMode::Dark => rgba(0xffffff1f),
    }
}

fn slider_fill(theme: &Theme) -> Rgba {
    match theme.mode {
        ThemeMode::Light => rgb(0x363535),
        ThemeMode::Dark => rgba(0xf2f2f2e6),
    }
}

fn slider_track(theme: &Theme) -> Rgba {
    match theme.mode {
        ThemeMode::Light => rgb(0x8c8b8b),
        ThemeMode::Dark => rgba(0xf2f2f266),
    }
}

fn blanket_theme_builder(accent_choice: usize) -> ThemeBuilder {
    if accent_choice == 1 {
        ThemeBuilder::new()
    } else {
        ThemeBuilder::new().system_accent()
    }
}

fn main() {
    application()
        .with_assets(BlanketAssets)
        .run(|cx: &mut App| {
            vitral_ui::init(cx);
            blanket_theme_builder(0).apply(cx);

            let bounds = Bounds::centered(None, size(px(960.), px(700.)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(gpui::TitlebarOptions {
                        title: Some("Blanket".into()),
                        appears_transparent: true,
                        ..Default::default()
                    }),
                    window_background: WindowBackgroundAppearance::Opaque,
                    window_min_size: Some(size(px(720.), px(540.))),
                    ..Default::default()
                },
                |window, cx| cx.new(|cx| Blanket::new(window, cx)),
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vitral_default_accent_is_selectable() {
        let set = blanket_theme_builder(1).build();
        assert_eq!(set.light().accent, Theme::light().accent);
        assert_eq!(set.dark().accent, Theme::dark().accent);
    }
}
