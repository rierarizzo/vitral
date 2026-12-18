//! Blanket application state and state transitions.

use gpui::{Pixels, px};
use vitral_ui::prelude::*;

use crate::domain::{BlanketPage, SOUNDS, Sound, active_sound};
use crate::infrastructure::theme::blanket_theme_builder;

pub struct Blanket {
    pub(crate) sounds: Vec<Sound>,
    pub(crate) master: f32,
    pub(crate) is_playing: bool,
    pub(crate) page: BlanketPage,
    pub(crate) window_width: Pixels,
    pub(crate) window_state: WindowState,
    pub(crate) accent_choice: usize,
    pub(crate) theme_combo: Entity<ComboBox>,
    pub(crate) backdrop_combo: Entity<ComboBox>,
    pub(crate) accent_combo: Entity<ComboBox>,
    pub(crate) _window_bounds: Subscription,
    pub(crate) _window_appearance: Subscription,
}

impl Blanket {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let window_width = window.bounds().size.width;
        let window_bounds = cx.observe_window_bounds(window, |this: &mut Self, window, cx| {
            let width = window.bounds().size.width;
            if this.window_width != width {
                this.window_width = width;
                cx.notify();
            }
        });
        let mut window_state = WindowState::new(ThemePreference::System, BackdropChoice::System);
        window_state.apply(window, cx);
        let window_appearance =
            cx.observe_window_appearance(window, |this: &mut Self, window, cx| {
                this.window_state.apply(window, cx);
                cx.notify();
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
                        this.window_state
                            .set_preference(ThemePreference::from_index(index));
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
                        this.window_state
                            .set_backdrop(BackdropChoice::from_index(index));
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
                .on_select(move |index, window, cx| {
                    let _ = accent_owner.update(cx, |this, cx| {
                        this.accent_choice = index;
                        this.apply_accent(window, cx);
                    });
                })
        });

        Self {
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
            page: BlanketPage::Sounds,
            window_width,
            window_state,
            accent_choice: 0,
            theme_combo,
            backdrop_combo,
            accent_combo,
            _window_bounds: window_bounds,
            _window_appearance: window_appearance,
        }
    }

    pub(crate) fn apply_theme(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.window_state.apply(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_backdrop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.window_state.apply(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_accent(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mode = self.window_state.mode(window);
        blanket_theme_builder(self.accent_choice)
            .build()
            .apply_mode(cx, mode);
        self.window_state.apply(window, cx);
        cx.notify();
    }

    pub(crate) fn has_active(&self) -> bool {
        active_sound(&self.sounds)
    }

    pub(crate) fn open_settings(&mut self, cx: &mut Context<Self>) {
        self.page = BlanketPage::Settings;
        cx.notify();
    }

    pub(crate) fn close_settings(&mut self, cx: &mut Context<Self>) {
        self.page = BlanketPage::Sounds;
        cx.notify();
    }

    pub(crate) fn toggle_playback(&mut self, cx: &mut Context<Self>) {
        if self.has_active() {
            self.is_playing = !self.is_playing;
            cx.notify();
        }
    }

    pub(crate) fn set_master(&mut self, value: f32, cx: &mut Context<Self>) {
        self.master = value;
        cx.notify();
    }

    pub(crate) fn set_sound_enabled(&mut self, index: usize, on: bool, cx: &mut Context<Self>) {
        let had_active = self.has_active();
        if let Some(sound) = self.sounds.get_mut(index) {
            sound.enabled = on;
        }
        let has_active = self.has_active();
        if !has_active {
            self.is_playing = false;
        } else if !had_active {
            self.is_playing = true;
        }
        cx.notify();
    }

    pub(crate) fn set_sound_volume(&mut self, index: usize, value: f32, cx: &mut Context<Self>) {
        if let Some(sound) = self.sounds.get_mut(index) {
            sound.volume = value;
        }
        cx.notify();
    }
}
