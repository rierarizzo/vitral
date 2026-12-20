//! Presentation layer for Photos.

pub mod components;
pub mod patterns;

use gpui::{
    Context, ExternalPaths, IntoElement, KeyDownEvent, Render, SharedString, Window, div,
    prelude::*,
};
use vitral_ui::prelude::*;
use vitral_ui::theme::Theme;

use crate::application::PhotosApp;
use crate::domain::ZOOM_STEP;
use crate::ui::components::{photo_canvas::render_canvas, status_bar::render_status_bar};

impl Render for PhotosApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let base = self.window_state.base_color(&theme);
        let title: SharedString = self
            .photo
            .as_ref()
            .map(|photo| SharedString::from(photo.info.name.clone()))
            .unwrap_or_else(|| "Fotos".into());

        let overflow = BoundsTracker::new({
            let owner = cx.entity().downgrade();
            move |bounds, _, cx| {
                let _ = owner.update(cx, |this, _| this.menu_bounds = bounds);
            }
        })
        .child(
            IconButton::new("photos-menu-button", "\u{E712}", "Más opciones")
                .tooltip("Más opciones")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.menu_open = !this.menu_open;
                    cx.notify();
                })),
        );
        let leading = div()
            .flex()
            .items_center()
            .gap(spacing::XS)
            .child(
                IconButton::new("photos-open", "\u{E8E5}", "Abrir")
                    .tooltip("Abrir")
                    .on_click(cx.listener(|this, _, _, cx| this.pick_file(cx))),
            )
            .child(overflow);

        let drop_owner = cx.entity().downgrade();
        let canvas = render_canvas(self, &theme, cx);
        let status = render_status_bar(self, &theme, cx);
        let menu = patterns::menu::render_menu(self, cx);

        div()
            .id("photos-root")
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(base)
            .text_color(theme.text)
            .ui_font()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                let modifiers = &event.keystroke.modifiers;
                let key = event.keystroke.key.to_lowercase();
                if modifiers.control && modifiers.shift && key == "c" {
                    cx.stop_propagation();
                    this.copy_path(cx);
                } else if modifiers.control && key == "o" {
                    cx.stop_propagation();
                    this.pick_file(cx);
                } else if modifiers.control && key == "0" {
                    cx.stop_propagation();
                    this.fit_to_window(cx);
                } else if !modifiers.control && (key == "+" || key == "=") {
                    cx.stop_propagation();
                    this.zoom_by(ZOOM_STEP, cx);
                } else if !modifiers.control && key == "-" {
                    cx.stop_propagation();
                    this.zoom_by(1. / ZOOM_STEP, cx);
                } else if key == "escape" && this.menu_open {
                    cx.stop_propagation();
                    this.menu_open = false;
                    cx.notify();
                }
            }))
            .on_drop(move |paths: &ExternalPaths, _, cx| {
                if let Some(path) = paths.paths().first() {
                    let _ = drop_owner.update(cx, |this, cx| this.open_path(path.clone(), cx));
                }
            })
            .child(
                div().absolute().inset_0().child(
                    GradientBackdrop::new("photos-gradient", self.palette, self.palette)
                        .visible(self.photo.is_some()),
                ),
            )
            .child(
                TitleBar::new("photos-title-bar", title)
                    .centered_title(true)
                    .leading(leading),
            )
            .child(canvas)
            .child(status)
            .child(menu)
    }
}
