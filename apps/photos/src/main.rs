use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{
    App, Bounds, ClipboardItem, Context, ExternalPaths, FocusHandle, Image, ImageFormat,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseUpEvent, PathPromptOptions,
    Pixels, Point, Render, RenderImage, ScrollDelta, ScrollEvent, SharedString, Subscription,
    SvgRenderer, Window, div, point, prelude::*, px, size,
};
use gpui_platform::application;
use vitral_ui::prelude::*;
use vitral_ui::theme::Theme;

const MIN_SCALE: f32 = 0.1;
const MAX_SCALE: f32 = 8.0;
const ZOOM_STEP: f32 = 1.25;
const WHEEL_ZOOM_STEP: f32 = 1.05;
const TITLE_BAR_HEIGHT: Pixels = px(48.);
const STATUS_BAR_HEIGHT: Pixels = px(40.);

struct Photo {
    path: PathBuf,
    name: SharedString,
    format: &'static str,
    size_bytes: u64,
    width: i32,
    height: i32,
    image: Arc<RenderImage>,
}

struct PhotosApp {
    photo: Option<Photo>,
    error: Option<SharedString>,
    load_token: u64,
    zoom: f32,
    fit: bool,
    pan: Point<Pixels>,
    canvas: Bounds<Pixels>,
    dragging: Option<Point<Pixels>>,
    menu_open: bool,
    menu_bounds: Bounds<Pixels>,
    focus: FocusHandle,
    window_state: WindowState,
    _window_appearance: Subscription,
    _window_bounds: Subscription,
}

impl PhotosApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut window_state = WindowState::new(ThemePreference::System, BackdropChoice::MicaAlt);
        window_state.apply(window, cx);
        let window_appearance = cx.observe_window_appearance(window, |this, window, cx| {
            this.window_state.apply(window, cx);
            cx.notify();
        });
        let window_bounds = cx.observe_window_bounds(window, |this, window, cx| {
            let canvas = canvas_rect(window);
            if this.canvas != canvas {
                this.canvas = canvas;
                cx.notify();
            }
        });
        let focus = cx.focus_handle();
        let mut app = Self {
            photo: None,
            error: None,
            load_token: 0,
            zoom: 1.0,
            fit: true,
            pan: point(px(0.), px(0.)),
            canvas: canvas_rect(window),
            dragging: None,
            menu_open: false,
            menu_bounds: Bounds::default(),
            focus: focus.clone(),
            window_state,
            _window_appearance: window_appearance,
            _window_bounds: window_bounds,
        };
        if let Some(path) = std::env::args().nth(1).map(PathBuf::from) {
            app.open_path(path, cx);
        }
        window.focus(&focus, cx);
        app
    }

    fn fit_scale(&self) -> f32 {
        let Some(photo) = &self.photo else {
            return 1.0;
        };
        fit_scale_for(
            self.canvas.size.width / px(1.),
            self.canvas.size.height / px(1.),
            photo.width as f32,
            photo.height as f32,
        )
    }

    fn scale(&self) -> f32 {
        if self.fit {
            self.fit_scale()
        } else {
            self.zoom
        }
    }

    fn open_path(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.load_token = self.load_token.wrapping_add(1);
        let token = self.load_token;
        let owner = cx.entity().downgrade();
        let svg_renderer = cx.svg_renderer();
        cx.spawn(async move |_, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { load_photo(&path, svg_renderer) })
                .await;
            let _ = owner.update(cx, |this, cx| {
                if !should_apply_load(this.load_token, token) {
                    return;
                }
                match result {
                    Ok(photo) => {
                        this.photo = Some(photo);
                        this.error = None;
                        this.fit = true;
                        this.zoom = 1.0;
                        this.pan = point(px(0.), px(0.));
                        this.dragging = None;
                        this.menu_open = false;
                    }
                    Err(message) => {
                        this.photo = None;
                        this.error = Some(message.into());
                        this.fit = true;
                        this.zoom = 1.0;
                        this.pan = point(px(0.), px(0.));
                        this.dragging = None;
                        this.menu_open = false;
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn pick_file(&mut self, cx: &mut Context<Self>) {
        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Abrir imagen".into()),
        });
        let owner = cx.entity().downgrade();
        cx.spawn(async move |_, cx| {
            if let Ok(Ok(Some(paths))) = receiver.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = owner.update(cx, |this, cx| this.open_path(path, cx));
            }
        })
        .detach();
    }

    fn copy_path(&mut self, cx: &mut Context<Self>) {
        if let Some(photo) = &self.photo {
            cx.write_to_clipboard(ClipboardItem::new_string(
                photo.path.to_string_lossy().into_owned(),
            ));
        }
        self.menu_open = false;
        cx.notify();
    }

    fn fit_to_window(&mut self, cx: &mut Context<Self>) {
        self.fit = true;
        self.pan = point(px(0.), px(0.));
        self.dragging = None;
        self.menu_open = false;
        cx.notify();
    }

    fn open_button(cx: &mut Context<Self>) -> Button {
        Button::new("photos-empty-open", "Abrir imagen")
            .variant(ButtonVariant::Accent)
            .icon("\u{E8E5}")
            .on_click(cx.listener(|this, _, _, cx| this.pick_file(cx)))
    }

    fn set_scale(&mut self, scale: f32, cx: &mut Context<Self>) {
        let old = self.scale();
        let new = scale.clamp(MIN_SCALE, MAX_SCALE);
        let ratio = new / old;
        self.zoom = new;
        self.fit = false;
        self.pan.x *= ratio;
        self.pan.y *= ratio;
        self.menu_open = false;
        cx.notify();
    }

    fn zoom_by(&mut self, factor: f32, cx: &mut Context<Self>) {
        self.set_scale(self.scale() * factor, cx);
    }

    fn zoom_at(&mut self, factor: f32, position: Point<Pixels>, cx: &mut Context<Self>) {
        if self.photo.is_none() {
            return;
        }
        let old = self.scale();
        let new = (old * factor).clamp(MIN_SCALE, MAX_SCALE);
        let ratio = new / old;
        let center_x = self.canvas.origin.x + self.canvas.size.width / 2.;
        let center_y = self.canvas.origin.y + self.canvas.size.height / 2.;
        let rel_x = position.x - center_x - self.pan.x;
        let rel_y = position.y - center_y - self.pan.y;
        self.zoom = new;
        self.fit = false;
        self.pan.x = (position.x - center_x) - rel_x * ratio;
        self.pan.y = (position.y - center_y) - rel_y * ratio;
        cx.notify();
    }

    fn menu_items(&self, cx: &mut Context<Self>) -> Vec<MenuFlyoutItem> {
        let owner = cx.entity().downgrade();
        let item = |owner: gpui::WeakEntity<Self>, action: fn(&mut Self, &mut Context<Self>)| {
            move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut App| {
                let _ = owner.update(cx, action);
            }
        };
        vec![
            MenuFlyoutItem::new("Abrir…")
                .icon("\u{E8E5}")
                .accelerator("Ctrl+O")
                .on_click(item(owner.clone(), |this, cx| {
                    this.menu_open = false;
                    this.pick_file(cx);
                })),
            MenuFlyoutItem::new("Copiar ruta")
                .icon("\u{E8C8}")
                .accelerator("Ctrl+Shift+C")
                .disabled(self.photo.is_none())
                .on_click(item(owner.clone(), |this, cx| this.copy_path(cx))),
            MenuFlyoutSeparator::new().into(),
            MenuFlyoutItem::new("Zoom").icon("\u{E8A3}").submenu([
                MenuFlyoutItem::new("Ajustar a la ventana")
                    .accelerator("Ctrl+0")
                    .on_click(item(owner.clone(), |this, cx| this.fit_to_window(cx))),
                MenuFlyoutItem::new("50%")
                    .on_click(item(owner.clone(), |this, cx| this.set_scale(0.5, cx))),
                MenuFlyoutItem::new("100%")
                    .on_click(item(owner.clone(), |this, cx| this.set_scale(1.0, cx))),
                MenuFlyoutItem::new("200%")
                    .on_click(item(owner.clone(), |this, cx| this.set_scale(2.0, cx))),
            ]),
            MenuFlyoutSeparator::new().into(),
            MenuFlyoutItem::new("Cerrar")
                .icon("\u{E711}")
                .accelerator("Alt+F4")
                .on_click(|_, window, _| window.remove_window()),
        ]
    }

    fn render_menu(&self, cx: &mut Context<Self>) -> MenuFlyout {
        let owner = cx.entity().downgrade();
        MenuFlyout::new("photos-menu")
            .open(self.menu_open)
            .target(self.menu_bounds)
            .offset(point(px(0.), px(8.)))
            .motion(PopupMotion::SlideDown)
            .width(px(260.))
            .items(self.menu_items(cx))
            .on_dismiss(move |_, cx| {
                let _ = owner.update(cx, |this, cx| {
                    this.menu_open = false;
                    cx.notify();
                });
            })
    }

    fn render_canvas(&self, theme: &Theme, cx: &mut Context<Self>) -> gpui::AnyElement {
        let mut canvas = div()
            .id("photos-canvas")
            .size_full()
            .relative()
            .track_focus(&self.focus)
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
                    this.zoom_at(WHEEL_ZOOM_STEP.powf(dy.clamp(-3., 3.)), event.position, cx);
                }
            }));

        if let Some(photo) = &self.photo {
            let bounds_owner = cx.entity().downgrade();
            let image = photo.image.clone();
            let image_w = photo.width as f32;
            let image_h = photo.height as f32;
            let fit = self.fit;
            let zoom = self.zoom;
            let pan = self.pan;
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
            let content = if let Some(error) = self.error.clone() {
                let owner = cx.entity().downgrade();
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(spacing::M)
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
                    .child(Self::open_button(cx))
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(spacing::M)
                    .child(Self::open_button(cx))
                    .child(
                        div()
                            .text_caption()
                            .text_color(theme.text_muted)
                            .child("O arrastra una imagen a la ventana"),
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

        div()
            .flex_1()
            .min_h_0()
            .relative()
            .overflow_hidden()
            .child(
                ContextFlyout::new("photos-canvas-menu", canvas)
                    .items(self.menu_items(cx))
                    .size_full(),
            )
            .into_any_element()
    }

    fn render_status_bar(&self, theme: &Theme, cx: &mut Context<Self>) -> gpui::AnyElement {
        let divider = || div().w(px(1.)).h(px(16.)).bg(theme.line);
        let mut bar = div()
            .flex()
            .flex_none()
            .items_center()
            .gap(spacing::S)
            .h(STATUS_BAR_HEIGHT)
            .px(spacing::M)
            .border_t_1()
            .border_color(theme.line)
            .bg(theme.surface)
            .text_caption()
            .text_color(theme.text_muted);
        if let Some(photo) = &self.photo {
            bar = bar
                .child(photo.format)
                .child(divider())
                .child(format!("{} × {}", photo.width, photo.height))
                .child(divider())
                .child(format_size(photo.size_bytes));
        } else {
            bar = bar.child("Sin imagen");
        }
        bar = bar.child(div().flex_1());
        if self.photo.is_some() {
            let percent = format!("{}%", (self.scale() * 100.).round() as i32);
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
                    Slider::new("photos-zoom", scale_to_slider(self.scale()))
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
                .child(div().w(px(48.)).text_right().child(percent));
        }
        bar.into_any_element()
    }
}

impl Render for PhotosApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let base = self.window_state.base_color(&theme);
        let title: SharedString = self
            .photo
            .as_ref()
            .map(|photo| photo.name.clone())
            .unwrap_or_else(|| "Fotos".into());

        let overflow = div()
            .on_children_prepainted({
                let owner = cx.entity().downgrade();
                move |bounds: Vec<Bounds<Pixels>>, _, cx| {
                    if let Some(bounds) = bounds.first().copied() {
                        let _ = owner.update(cx, |this, _| this.menu_bounds = bounds);
                    }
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
        let canvas = self.render_canvas(&theme, cx);
        let status = self.render_status_bar(&theme, cx);
        let menu = self.render_menu(cx);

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
                TitleBar::new("photos-title-bar", title)
                    .centered_title(true)
                    .leading(leading),
            )
            .child(canvas)
            .child(status)
            .child(menu)
    }
}

fn displayed_image_bounds(
    canvas: Bounds<Pixels>,
    image_w: f32,
    image_h: f32,
    fit: bool,
    zoom: f32,
    pan: Point<Pixels>,
) -> Bounds<Pixels> {
    let scale = if fit {
        fit_scale_for(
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

fn canvas_rect(window: &Window) -> Bounds<Pixels> {
    let viewport = window.viewport_size();
    let height = viewport.height - TITLE_BAR_HEIGHT - STATUS_BAR_HEIGHT;
    let height = if height < px(1.) { px(1.) } else { height };
    Bounds::new(
        point(px(0.), TITLE_BAR_HEIGHT),
        size(viewport.width, height),
    )
}

fn fit_scale_for(viewport_w: f32, viewport_h: f32, width: f32, height: f32) -> f32 {
    if viewport_w <= 1. || viewport_h <= 1. || width <= 0. || height <= 0. {
        return 1.0;
    }
    (viewport_w / width).min(viewport_h / height).min(MAX_SCALE)
}

fn should_apply_load(current: u64, request: u64) -> bool {
    current == request
}

fn load_photo(path: &Path, svg_renderer: SvgRenderer) -> Result<Photo, String> {
    let (format, label) = validate_image_path(path)?;
    let bytes =
        std::fs::read(path).map_err(|error| format!("No se pudo leer la imagen: {error}"))?;
    let size_bytes = bytes.len() as u64;
    let image = Image::from_bytes(format, bytes);
    let render = image
        .to_image_data(svg_renderer)
        .map_err(|error| format!("No se pudo decodificar la imagen: {error}"))?;
    let dimensions = render.size(0);
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned());
    Ok(Photo {
        path: path.to_path_buf(),
        name: name.into(),
        format: label,
        size_bytes,
        width: dimensions.width.0.max(1),
        height: dimensions.height.0.max(1),
        image: render,
    })
}

fn validate_image_path(path: &Path) -> Result<(ImageFormat, &'static str), String> {
    image_format(path).ok_or_else(|| {
        format!(
            "Formato no compatible: {}",
            path.extension()
                .map(|ext| ext.to_string_lossy().into_owned())
                .unwrap_or_else(|| "desconocido".into())
        )
    })
}

fn image_format(path: &Path) -> Option<(ImageFormat, &'static str)> {
    let ext = path.extension()?.to_string_lossy().to_ascii_lowercase();
    Some(match ext.as_str() {
        "png" => (ImageFormat::Png, "PNG"),
        "jpg" | "jpeg" => (ImageFormat::Jpeg, "JPG"),
        "webp" => (ImageFormat::Webp, "WEBP"),
        "gif" => (ImageFormat::Gif, "GIF"),
        "bmp" => (ImageFormat::Bmp, "BMP"),
        "tif" | "tiff" => (ImageFormat::Tiff, "TIFF"),
        "ico" => (ImageFormat::Ico, "ICO"),
        _ => return None,
    })
}

fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.;
    const MB: f64 = KB * 1024.;
    let bytes = bytes as f64;
    if bytes < KB {
        format!("{} B", bytes as u64)
    } else if bytes < MB {
        format!("{:.1} KB", bytes / KB)
    } else {
        format!("{:.1} MB", bytes / MB)
    }
}

fn slider_to_scale(value: f32) -> f32 {
    MIN_SCALE * (MAX_SCALE / MIN_SCALE).powf(value.clamp(0., 1.))
}

fn scale_to_slider(scale: f32) -> f32 {
    ((scale.clamp(MIN_SCALE, MAX_SCALE) / MIN_SCALE).ln() / (MAX_SCALE / MIN_SCALE).ln())
        .clamp(0., 1.)
}

fn main() {
    application().run(|cx: &mut App| {
        window::open(
            cx,
            WindowConfig::new("Fotos")
                .size(px(1200.), px(800.))
                .min_size(px(640.), px(480.))
                .backdrop(BackdropChoice::MicaAlt),
            PhotosApp::new,
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_image_loads_are_ignored() {
        assert!(should_apply_load(3, 3));
        assert!(!should_apply_load(4, 3));
    }

    #[test]
    fn zoom_slider_round_trips_log_scale() {
        for scale in [0.1, 0.25, 1.0, 2.0, 8.0] {
            let round_trip = slider_to_scale(scale_to_slider(scale));
            assert!(
                (round_trip - scale).abs() < 0.001,
                "{scale} -> {round_trip}"
            );
        }
        assert_eq!(slider_to_scale(0.), MIN_SCALE);
        assert_eq!(slider_to_scale(1.), MAX_SCALE);
    }

    #[test]
    fn fit_scale_fills_the_canvas_without_distorting() {
        let landscape = fit_scale_for(1200., 712., 1920., 1080.);
        assert!((landscape - 1200. / 1920.).abs() < 0.0001);
        let square = fit_scale_for(1200., 712., 1000., 1000.);
        assert!((square - 0.712).abs() < 0.0001);
        assert_eq!(fit_scale_for(0., 0., 1000., 1000.), 1.0);
        assert_eq!(fit_scale_for(100000., 100000., 10., 10.), MAX_SCALE);
        let wide = fit_scale_for(1200., 712., 20000., 10000.);
        assert!((wide - 0.06).abs() < 0.0001);
        assert_eq!(
            wide,
            displayed_image_bounds(
                Bounds::new(point(px(0.), px(0.)), size(px(1200.), px(712.))),
                20000.,
                10000.,
                true,
                1.0,
                point(px(0.), px(0.)),
            )
            .size
            .width
                / px(20000.)
        );
    }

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

    #[test]
    fn formats_and_sizes_are_readable() {
        assert_eq!(
            image_format(Path::new("a.JPG")),
            Some((ImageFormat::Jpeg, "JPG"))
        );
        assert_eq!(
            image_format(Path::new("a.png")),
            Some((ImageFormat::Png, "PNG"))
        );
        assert_eq!(image_format(Path::new("a.exe")), None);
        assert_eq!(
            validate_image_path(Path::new("missing.exe")),
            Err("Formato no compatible: exe".to_string())
        );
        assert_eq!(format_size(512), "512 B");
        assert_eq!(format_size(292 * 1024), "292.0 KB");
        assert_eq!(format_size(3 * 1024 * 1024), "3.0 MB");
    }
}
