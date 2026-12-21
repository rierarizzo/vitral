//! Gallery application state and state transitions.

use std::time::Instant;

use gpui::{Bounds, Context, Entity, Pixels, ScrollHandle, Subscription, Window, px};
use vitral_ui::prelude::*;

use crate::domain::Page;
use crate::infrastructure::settings::{load_gradient_enabled, save_gradient_enabled};

pub struct Gallery {
    pub(crate) page: Page,
    pub(crate) theme_combo: Entity<ComboBox>,
    pub(crate) backdrop_combo: Entity<ComboBox>,
    pub(crate) window_state: WindowState,
    pub(crate) nav_open: bool,
    pub(crate) window_width: Pixels,
    pub(crate) _window_bounds: Subscription,
    pub(crate) _window_appearance: Subscription,
    pub(crate) menu: Entity<DropDownButton>,
    pub(crate) demo_menu: Entity<DropDownButton>,
    pub(crate) combo: Entity<ComboBox>,
    pub(crate) clicks: usize,
    pub(crate) link_clicks: usize,
    pub(crate) thumbnails: bool,
    pub(crate) radio: usize,
    pub(crate) toggle_button: bool,
    pub(crate) icon_toggle: bool,
    pub(crate) icon_toggle_ghost: bool,
    pub(crate) auto_save: bool,
    pub(crate) info_bar_open: bool,
    pub(crate) pips_page: usize,
    pub(crate) breadcrumb: usize,
    pub(crate) spin_value: f64,
    pub(crate) expander_open: bool,
    pub(crate) opacity: f32,
    pub(crate) gain: f32,
    pub(crate) view: usize,
    pub(crate) name: Entity<TextBox>,
    pub(crate) search: Entity<TextBox>,
    pub(crate) frameless: Entity<TextBox>,
    pub(crate) multiline: Entity<TextBox>,
    pub(crate) auto_suggest: Entity<AutoSuggestBox>,
    pub(crate) auto_suggest_text: String,
    pub(crate) list_selected: Option<usize>,
    pub(crate) grid_selected: Option<usize>,
    pub(crate) menu_flyout_open: bool,
    pub(crate) menu_flyout_bounds: Bounds<Pixels>,
    pub(crate) flyout_open: bool,
    pub(crate) flyout_bounds: Bounds<Pixels>,
    pub(crate) selector_tab: usize,
    pub(crate) selector_animation: SelectionIndicatorAnimation,
    pub(crate) demo_nav_open: bool,
    pub(crate) demo_nav_selected: usize,
    pub(crate) demo_nav_actions: usize,
    pub(crate) demo_nav_mode: PaneDisplayMode,
    pub(crate) demo_nav_placement: PaneTogglePlacement,
    pub(crate) demo_nav_animation: SelectionIndicatorAnimation,
    pub(crate) demo_nav_compact: bool,
    pub(crate) dialog_open: bool,
    pub(crate) gradient_palette: usize,
    pub(crate) gradient_enabled: bool,
    pub(crate) backdrop_choice: BackdropChoice,
    gradient_pending: Option<GradientBackdropSwitch>,
    pub(crate) scroll: ScrollHandle,
    pub(crate) scroll_page: Page,
    #[cfg(feature = "profiler")]
    pub(crate) profile_next: Option<Instant>,
}

impl Gallery {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| {
            let mut field = TextBox::new(cx, "Tu nombre");
            field.set_text("Ada Lovelace");
            field
        });
        let search = cx.new(|cx| TextBox::new(cx, "Buscar componentes"));
        let frameless = cx.new(|cx| {
            TextBox::new(cx, "Escribe un mensaje…")
                .frameless()
                .height(px(38.))
        });
        let multiline = cx.new(|cx| {
            TextBox::new(cx, "Escribe una nota…")
                .accepts_return(true)
                .max_height(px(120.))
        });
        let suggest_gallery = cx.entity().downgrade();
        let auto_suggest = cx.new(|cx| {
            AutoSuggestBox::new(cx, "Buscar componentes").on_text_changed(move |text, _, cx| {
                let _ = suggest_gallery.update(cx, |this, cx| {
                    this.auto_suggest_text = text.to_string();
                    cx.notify();
                });
            })
        });

        let gallery = cx.entity().downgrade();
        let window_width = window.bounds().size.width;
        let menu = cx.new(|cx| {
            let toggle_nav = gallery.clone();
            let settings = gallery.clone();
            let about = gallery;
            DropDownButton::new(cx)
                .item(
                    MenuFlyoutItem::new("Alternar navegación")
                        .accelerator("Ctrl+B")
                        .on_click(move |_, _, cx| {
                            let _ = toggle_nav.update(cx, |this, cx| {
                                this.toggle_nav(cx);
                            });
                        }),
                )
                .item(
                    MenuFlyoutItem::new("Ajustes")
                        .accelerator("Ctrl+,")
                        .on_click(move |_, window, cx| {
                            let _ = settings.update(cx, |this, cx| {
                                this.show_page(Page::Settings, window, cx);
                            });
                        }),
                )
                .item(MenuFlyoutSeparator)
                .item(
                    MenuFlyoutItem::new("Acerca de Vitral")
                        .accelerator("F1")
                        .on_click(move |_, window, cx| {
                            let _ = about.update(cx, |this, cx| {
                                this.show_page(Page::About, window, cx);
                            });
                        }),
                )
                .item(MenuFlyoutSeparator)
                .item(
                    MenuFlyoutItem::new("Salir")
                        .accelerator("Alt+F4")
                        .danger(true)
                        .on_click(|_, window, _| window.remove_window()),
                )
        });

        let demo_menu = cx.new(|cx| {
            DropDownButton::new(cx)
                .label("Abrir menú")
                .item(MenuFlyoutItem::new("Nueva ventana").accelerator("Ctrl+N"))
                .item(MenuFlyoutItem::new("Abrir carpeta").accelerator("Ctrl+O"))
                .item(MenuFlyoutSeparator)
                .item(MenuFlyoutItem::new("Propiedades").accelerator("Alt+Enter"))
        });

        let combo_gallery = cx.entity().downgrade();
        let combo = cx.new(|cx| {
            ComboBox::new(cx)
                .label("Framework")
                .placeholder("Elige un framework")
                .items(["WinUI 3", "Fluent 2", "GPUI", "Rust"])
                .initial_selected(Some(0))
                .on_select(move |_, _, cx| {
                    let _ = combo_gallery.update(cx, |_, cx| cx.notify());
                })
        });

        let theme_gallery = cx.entity().downgrade();
        let theme_combo = cx.new(|cx| {
            ComboBox::new(cx)
                .label("Tema de la aplicación")
                .items(["Usar el tema del sistema", "Claro", "Oscuro"])
                .initial_selected(Some(0))
                .width(px(236.))
                .on_select(move |index, window, cx| {
                    let _ = theme_gallery.update(cx, |this, cx| {
                        this.apply_theme_choice(index, window, cx);
                    });
                })
        });

        let backdrop_gallery = cx.entity().downgrade();
        let backdrop_combo = cx.new(|cx| {
            ComboBox::new(cx)
                .label("Fondo de ventana")
                .items(["Usar ajuste del sistema", "Sólido", "Mica", "Mica Alt"])
                .initial_selected(Some(1))
                .width(px(236.))
                .on_select(move |index, window, cx| {
                    let _ = backdrop_gallery.update(cx, |this, cx| {
                        this.apply_backdrop_choice(index, window, cx);
                    });
                })
        });

        let window_bounds = cx.observe_window_bounds(window, |this: &mut Self, window, cx| {
            let width = window.bounds().size.width;
            if this.window_width != width {
                this.window_width = width;
                cx.notify();
            }
        });
        let mut window_state = WindowState::new(ThemePreference::System, BackdropChoice::Solid);
        window_state.apply(window, cx);
        let window_appearance =
            cx.observe_window_appearance(window, |this: &mut Self, window, cx| {
                this.window_state.apply(window, cx);
                cx.notify();
            });
        #[cfg(feature = "profiler")]
        let profile_next = crate::infrastructure::profiling::init_profile(window);
        #[cfg(feature = "profiler")]
        let profile_auto = std::env::var_os("VITRAL_PROFILE_AUTO").is_some();
        #[cfg(feature = "profiler")]
        let initial_page = if profile_auto {
            Page::AllControls
        } else {
            Page::Home
        };
        #[cfg(not(feature = "profiler"))]
        let initial_page = Page::Home;

        let gallery = Self {
            page: initial_page,
            theme_combo,
            nav_open: true,
            window_width,
            backdrop_combo,
            window_state,
            _window_bounds: window_bounds,
            _window_appearance: window_appearance,
            menu,
            demo_menu,
            combo,
            clicks: 0,
            link_clicks: 0,
            thumbnails: true,
            radio: 0,
            toggle_button: false,
            icon_toggle: false,
            icon_toggle_ghost: false,
            auto_save: false,
            info_bar_open: true,
            pips_page: 1,
            breadcrumb: 2,
            spin_value: 12.,
            expander_open: true,
            opacity: 0.72,
            gain: 0.35,
            view: 0,
            name,
            search,
            frameless,
            multiline,
            auto_suggest,
            auto_suggest_text: String::new(),
            list_selected: Some(0),
            grid_selected: Some(3),
            menu_flyout_open: false,
            menu_flyout_bounds: Bounds::default(),
            flyout_open: false,
            flyout_bounds: Bounds::default(),
            selector_tab: 0,
            selector_animation: SelectionIndicatorAnimation::Slide,
            demo_nav_open: true,
            demo_nav_selected: 0,
            demo_nav_actions: 0,
            demo_nav_mode: PaneDisplayMode::LeftCompact,
            demo_nav_placement: PaneTogglePlacement::Pane,
            demo_nav_animation: SelectionIndicatorAnimation::Slide,
            demo_nav_compact: true,
            dialog_open: false,
            gradient_palette: 0,
            gradient_enabled: load_gradient_enabled(),
            backdrop_choice: BackdropChoice::Solid,
            gradient_pending: None,
            scroll: ScrollHandle::new(),
            scroll_page: Page::Home,
            #[cfg(feature = "profiler")]
            profile_next,
        };
        #[cfg(feature = "profiler")]
        if profile_auto {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(1200))
                        .await;
                    if this
                        .update(cx, |this, cx| {
                            this.toggle_nav(cx);
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        gallery
    }

    pub(crate) fn apply_theme_choice(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.window_state
            .set_preference(ThemePreference::from_index(index));
        self.window_state.apply(window, cx);
        cx.notify();
    }

    pub(crate) fn apply_backdrop_choice(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.backdrop_choice = BackdropChoice::from_index(index);
        self.sync_backdrop(window, cx);
        cx.notify();
    }

    fn apply_backdrop(
        &mut self,
        backdrop: BackdropChoice,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.window_state.backdrop() != backdrop {
            self.window_state.set_backdrop(backdrop);
            self.window_state.apply(window, cx);
        }
    }

    /// Turns the ambient gradient on or off and remembers the choice for the next launch.
    pub(crate) fn set_gradient_enabled(
        &mut self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.gradient_enabled == enabled {
            return;
        }
        self.gradient_enabled = enabled;
        save_gradient_enabled(enabled);
        self.sync_backdrop(window, cx);
        cx.notify();
    }

    /// An opaque gradient backdrop hides Mica, so an enabled gradient switches
    /// the window to solid once the gradient has faded in over the current
    /// backdrop; cutting to solid first would flash the theme base. Disabling it
    /// restores the user's backdrop choice while the gradient still covers it.
    fn sync_backdrop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.gradient_enabled {
            self.gradient_pending = None;
            self.apply_backdrop(self.backdrop_choice, window, cx);
            return;
        }
        if self.window_state.backdrop() == BackdropChoice::Solid || cx.reduce_motion() {
            self.gradient_pending = None;
            self.apply_backdrop(BackdropChoice::Solid, window, cx);
            return;
        }
        self.gradient_pending = Some(GradientBackdropSwitch {
            mode: Theme::global(cx).mode,
            since: None,
        });
    }

    /// Runs during render while the gradient fades in: the animation requests a
    /// frame each tick, so the switch to solid happens on the first frame where
    /// the gradient is already fully opaque. A theme change restarts the fade,
    /// which restarts the wait too; reduced motion snaps both at once.
    pub(crate) fn tick_gradient_backdrop(
        &mut self,
        window: &mut Window,
        theme: &Theme,
        reduced: bool,
    ) {
        if !self.gradient_enabled {
            self.gradient_pending = None;
            return;
        }
        let now = Instant::now();
        let Some(pending) = self.gradient_pending.as_mut() else {
            return;
        };
        if !gradient_switch_ready(pending, theme.mode, now, reduced) {
            return;
        }
        self.gradient_pending = None;
        self.window_state.set_backdrop(BackdropChoice::Solid);
        backdrop::apply(window, self.window_state.appearance(), theme.mode);
    }

    pub(crate) fn show_page(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.page = page;
        self.menu_flyout_open = false;
        self.flyout_open = false;
        self.sync_backdrop(window, cx);
        cx.notify();
    }

    pub(crate) fn toggle_nav(&mut self, cx: &mut Context<Self>) {
        self.nav_open = !self.nav_open;
        cx.notify();
    }
}

struct GradientBackdropSwitch {
    mode: ThemeMode,
    since: Option<Instant>,
}

fn gradient_switch_ready(
    pending: &mut GradientBackdropSwitch,
    mode: ThemeMode,
    now: Instant,
    reduced: bool,
) -> bool {
    if reduced {
        return true;
    }
    if pending.mode != mode || pending.since.is_none() {
        pending.mode = mode;
        pending.since = Some(now);
        return false;
    }
    pending
        .since
        .is_some_and(|since| now.saturating_duration_since(since) >= GradientBackdrop::FADE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn pending(mode: ThemeMode) -> GradientBackdropSwitch {
        GradientBackdropSwitch { mode, since: None }
    }

    #[test]
    fn gradient_switch_waits_a_full_fade_after_the_first_frame() {
        let mut switch = pending(ThemeMode::Dark);
        let t0 = Instant::now();
        assert!(!gradient_switch_ready(
            &mut switch,
            ThemeMode::Dark,
            t0,
            false
        ));
        assert_eq!(switch.since, Some(t0));
        let half = t0 + GradientBackdrop::FADE / 2;
        assert!(!gradient_switch_ready(
            &mut switch,
            ThemeMode::Dark,
            half,
            false
        ));
        let done = t0 + GradientBackdrop::FADE;
        assert!(gradient_switch_ready(
            &mut switch,
            ThemeMode::Dark,
            done,
            false
        ));
    }

    #[test]
    fn gradient_switch_waits_again_after_a_theme_change() {
        let mut switch = pending(ThemeMode::Dark);
        let t0 = Instant::now();
        assert!(!gradient_switch_ready(
            &mut switch,
            ThemeMode::Dark,
            t0,
            false
        ));
        let change = t0 + Duration::from_millis(400);
        assert!(!gradient_switch_ready(
            &mut switch,
            ThemeMode::Light,
            change,
            false
        ));
        assert_eq!(switch.since, Some(change));
        let old_deadline = t0 + GradientBackdrop::FADE;
        assert!(!gradient_switch_ready(
            &mut switch,
            ThemeMode::Light,
            old_deadline,
            false
        ));
        let new_deadline = change + GradientBackdrop::FADE;
        assert!(gradient_switch_ready(
            &mut switch,
            ThemeMode::Light,
            new_deadline,
            false
        ));
    }

    #[test]
    fn reduced_motion_switches_without_waiting() {
        let mut switch = pending(ThemeMode::Dark);
        let t0 = Instant::now();
        assert!(gradient_switch_ready(
            &mut switch,
            ThemeMode::Dark,
            t0,
            true
        ));
    }
}
