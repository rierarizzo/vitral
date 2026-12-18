//! Application state and state transitions for the template app.

use vitral_ui::prelude::*;

use crate::domain::TemplatePage;

pub struct TemplateApp {
    pub(crate) page: TemplatePage,
    pub(crate) nav_open: bool,
    pub(crate) selected: Option<usize>,
    pub(crate) notifications: bool,
    pub(crate) window_state: WindowState,
    pub(crate) theme_combo: Entity<ComboBox>,
    pub(crate) backdrop_combo: Entity<ComboBox>,
    pub(crate) _window_appearance: Subscription,
}

impl TemplateApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let theme_owner = cx.entity().downgrade();
        let theme_combo = cx.new(|cx| {
            ComboBox::new(cx)
                .label("Tema de la aplicación")
                .items(["Usar el tema del sistema", "Claro", "Oscuro"])
                .initial_selected(Some(0))
                .on_select(move |index, window, cx| {
                    let _ = theme_owner.update(cx, |this, cx| {
                        this.apply_theme_choice(index, window, cx);
                    });
                })
        });

        let backdrop_owner = cx.entity().downgrade();
        let backdrop_combo = cx.new(|cx| {
            ComboBox::new(cx)
                .label("Fondo de ventana")
                .items(["Usar ajuste del sistema", "Sólido", "Mica", "Mica Alt"])
                .initial_selected(Some(0))
                .on_select(move |index, window, cx| {
                    let _ = backdrop_owner.update(cx, |this, cx| {
                        this.apply_backdrop_choice(index, window, cx);
                    });
                })
        });

        let mut window_state = WindowState::new(ThemePreference::System, BackdropChoice::System);
        window_state.apply(window, cx);
        let window_appearance =
            cx.observe_window_appearance(window, |this: &mut Self, window, cx| {
                this.window_state.apply(window, cx);
                cx.notify();
            });

        Self {
            page: TemplatePage::Home,
            nav_open: true,
            selected: Some(0),
            notifications: true,
            window_state,
            theme_combo,
            backdrop_combo,
            _window_appearance: window_appearance,
        }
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
        self.window_state
            .set_backdrop(BackdropChoice::from_index(index));
        self.window_state.apply(window, cx);
        cx.notify();
    }

    pub(crate) fn show_page(&mut self, page: TemplatePage, cx: &mut Context<Self>) {
        self.page = page;
        cx.notify();
    }
}
