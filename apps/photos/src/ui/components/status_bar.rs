//! Bottom status bar with file metadata and zoom controls.

use gpui::{AnyElement, Context, Pixels, div, prelude::*, px};
use vitral_ui::prelude::*;

use crate::application::PhotosApp;
use crate::domain::{ZOOM_STEP, format_size, scale_to_slider, slider_to_scale};
use crate::ui::components::photo_canvas::STATUS_BAR_HEIGHT;

pub(crate) fn render_status_bar(
    app: &PhotosApp,
    theme: &Theme,
    cx: &mut Context<PhotosApp>,
) -> AnyElement {
    let divider = || div().w(px(1.)).h(px(16.)).bg(theme.line);
    let caption = |text: String| {
        TextBlock::new(text)
            .variant(TextVariant::Caption)
            .color(TextColor::Muted)
    };
    let mut bar = StackPanel::horizontal()
        .flex_none()
        .items_center()
        .spacing(Space::S)
        .h(STATUS_BAR_HEIGHT)
        .px(Pixels::from(Space::M))
        .border_t_1()
        .border_color(theme.line)
        .bg(theme.surface);
    if let Some(photo) = &app.photo {
        bar = bar
            .child(caption(photo.info.kind.label().to_string()))
            .child(divider())
            .child(caption(format!(
                "{} × {}",
                photo.info.width, photo.info.height
            )))
            .child(divider())
            .child(caption(format_size(photo.info.size_bytes)));
    } else {
        bar = bar.child(caption("Sin imagen".to_string()));
    }
    bar = bar.child(div().flex_1());
    if app.photo.is_some() {
        let percent = format!("{}%", (app.scale() * 100.).round() as i32);
        bar = bar
            .child(
                IconButton::new("photos-fit", "\u{E9A6}", "Ajustar a la ventana")
                    .size(px(28.))
                    .tooltip("Ajustar a la ventana")
                    .on_click(cx.listener(|this, _, _, cx| this.fit_to_window(cx))),
            )
            .child(
                IconButton::new("photos-zoom-out", "\u{E71F}", "Alejar")
                    .size(px(28.))
                    .tooltip("Alejar")
                    .on_click(cx.listener(|this, _, _, cx| this.zoom_by(1. / ZOOM_STEP, cx))),
            )
            .child(
                Slider::new("photos-zoom", scale_to_slider(app.scale()))
                    .label("Zoom")
                    .step(0.005)
                    .w(px(120.))
                    .flex_none()
                    .on_change({
                        let owner = cx.entity();
                        move |value, _, cx| {
                            owner.update(cx, |this, cx| {
                                this.set_scale(slider_to_scale(value), cx);
                            });
                        }
                    }),
            )
            .child(
                IconButton::new("photos-zoom-in", "\u{E8A3}", "Acercar")
                    .size(px(28.))
                    .tooltip("Acercar")
                    .on_click(cx.listener(|this, _, _, cx| this.zoom_by(ZOOM_STEP, cx))),
            )
            .child(caption(percent).w(px(48.)).text_right());
    }
    bar.into_any_element()
}
