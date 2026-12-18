//! The image canvas: GPU painting, zoom/pan gestures and empty/error states.

use gpui::{
    AnyElement, Bounds, Context, IntoElement, MouseButton, MouseDownEvent, MouseUpEvent, Pixels,
    Point, ScrollDelta, ScrollEvent, Window, div, point, prelude::*, px, size,
};
use vitral_ui::prelude::*;

use crate::application::PhotosApp;

pub const TITLE_BAR_HEIGHT: Pixels = px(48.);
pub const STATUS_BAR_HEIGHT: Pixels = px(40.);

pub(crate) fn canvas_rect(window: &Window) -> Bounds<Pixels> {
    let viewport = window.viewport_size();
    let height = viewport.height - TITLE_BAR_HEIGHT - STATUS_BAR_HEIGHT;
    let height = if height < px(1.) { px(1.) } else { height };
    Bounds::new(
        point(px(0.), TITLE_BAR_HEIGHT),
        size(viewport.width, height),
    )
}

pub(crate) fn displayed_image_bounds(
    canvas: Bounds<Pixels>,
    image_w: f32,
    image_h: f32,
    fit: bool,
    zoom: f32,
    pan: Point<Pixels>,
) -> Bounds<Pixels> {
    let scale = if fit {
        crate::domain::fit_scale_for(
            canvas.size.width / px(1.),
            canvas.size.height / px(1.),
            image_w,
            image_h,
        )
    } else {
        zoom
    };
    let width = px(image_w * scale);
    let height = px(image_h * scale);
    let pan = if fit { point(px(0.), px(0.)) } else { pan };
    let center_x = canvas.origin.x + canvas.size.width / 2. + pan.x;
    let center_y = canvas.origin.y + canvas.size.height / 2. + pan.y;
    Bounds::new(
        point(center_x - width / 2., center_y - height / 2.),
        size(width, height),
    )
}

pub(crate) fn render_canvas(
    app: &PhotosApp,
    theme: &Theme,
    cx: &mut Context<PhotosApp>,
) -> AnyElement {
    let mut canvas = div()
        .id("photos-canvas")
        .size_full()
        .relative()
        .track_focus(&app.focus)
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, event: &MouseDownEvent, window, cx| {
                window.focus(&this.focus, cx);
                // Panning only applies when zoomed; fit mode follows the window.
                this.dragging = (!this.fit).then_some(event.position);
                this.menu_open = false;
                cx.notify();
            }),
        )
        .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
            if let Some(last) = this.dragging {
                this.pan.x += event.position.x - last.x;
                this.pan.y += event.position.y - last.y;
                this.dragging = Some(event.position);
                cx.notify();
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _: &MouseUpEvent, _, cx| {
                if this.dragging.take().is_some() {
                    cx.notify();
                }
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(|this, _: &MouseUpEvent, _, cx| {
                if this.dragging.take().is_some() {
                    cx.notify();
                }
            }),
        )
        .on_scroll(cx.listener(|this, event: &ScrollEvent, _, cx| {
            let dy = match event.delta {
                ScrollDelta::Lines(p) => p.y,
                ScrollDelta::Pixels(p) => p.y / px(40.),
            };
            if dy != 0. {
                this.zoom_at(
                    crate::domain::WHEEL_ZOOM_STEP.powf(dy.clamp(-3., 3.)),
                    event.position,
                    cx,
                );
            }
        }));

    if let Some(photo) = &app.photo {
        let bounds_owner = cx.entity().downgrade();
        let image = photo.image.clone();
        let image_w = photo.info.width as f32;
        let image_h = photo.info.height as f32;
        let fit = app.fit;
        let zoom = app.zoom;
        let pan = app.pan;
        canvas = canvas.child(
            div().absolute().inset_0().child(
                gpui::canvas(
                    move |bounds, _window, cx| {
                        let _ = bounds_owner.update(cx, |this, _| {
                            if this.canvas != bounds {
                                this.canvas = bounds;
                            }
                        });
                        displayed_image_bounds(bounds, image_w, image_h, fit, zoom, pan)
                    },
                    move |bounds, image_bounds, window, _| {
                        let _ = window.paint_image(
                            bounds,
                            image_bounds,
                            gpui::Corners::default(),
                            image.clone(),
                            0,
                            false,
                        );
                    },
                )
                .size_full(),
            ),
        );
    } else {
        let content = if let Some(error) = app.error.clone() {
            let owner = cx.entity().downgrade();
            StackPanel::vertical()
                .spacing(Space::M)
                .items_center()
                .max_w(px(520.))
                .child(
                    InfoBar::new("photos-error", "No se pudo abrir la imagen")
                        .severity(InfoBarSeverity::Error)
                        .message(error)
                        .on_close(move |_, cx| {
                            let _ = owner.update(cx, |this, cx| {
                                this.error = None;
                                cx.notify();
                            });
                        }),
                )
                .child(PhotosApp::open_button(cx))
                .into_any_element()
        } else {
            StackPanel::vertical()
                .spacing(Space::M)
                .items_center()
                .child(PhotosApp::open_button(cx))
                .child(
                    TextBlock::new("O arrastra una imagen a la ventana")
                        .variant(TextVariant::Caption)
                        .color(TextColor::Muted),
                )
                .into_any_element()
        };
        canvas = canvas.child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .child(content),
        );
    }

    let _ = theme;
    div()
        .flex_1()
        .min_h_0()
        .relative()
        .overflow_hidden()
        .child(
            ContextFlyout::new("photos-canvas-menu", canvas)
                .items(crate::ui::patterns::menu::menu_items(app, cx))
                .size_full(),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displayed_bounds_fit_or_zoom_around_the_canvas_center() {
        let canvas = Bounds::new(point(px(0.), px(48.)), size(px(1200.), px(712.)));
        let fit = displayed_image_bounds(canvas, 1920., 1080., true, 1.0, point(px(50.), px(-30.)));
        assert_eq!(fit.size.width, px(1200.));
        assert_eq!(fit.size.height, px(675.));
        assert_eq!(
            fit.origin.x + fit.size.width / 2.,
            canvas.origin.x + canvas.size.width / 2.
        );
        assert_eq!(
            fit.origin.y + fit.size.height / 2.,
            canvas.origin.y + canvas.size.height / 2.
        );

        let zoomed =
            displayed_image_bounds(canvas, 1000., 500., false, 2.0, point(px(10.), px(-20.)));
        assert_eq!(zoomed.size, size(px(2000.), px(1000.)));
        assert_eq!(
            zoomed.origin.x + zoomed.size.width / 2.,
            canvas.origin.x + canvas.size.width / 2. + px(10.)
        );
        assert_eq!(
            zoomed.origin.y + zoomed.size.height / 2.,
            canvas.origin.y + canvas.size.height / 2. - px(20.)
        );
    }
}
