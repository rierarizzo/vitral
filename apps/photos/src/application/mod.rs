//! Photos application state and state transitions.

use std::path::PathBuf;

use gpui::{
    Bounds, Context, FocusHandle, PathPromptOptions, Pixels, Point, SharedString, Subscription,
    Window, point, px,
};
use vitral_ui::prelude::*;

use crate::domain::{MAX_SCALE, MIN_SCALE, fit_scale_for};
use crate::infrastructure::image_loader::{LoadedPhoto, load_photo};
use crate::infrastructure::palette::default_palette;
use crate::infrastructure::system;
use crate::ui::components::photo_canvas::canvas_rect;

pub struct PhotosApp {
    pub(crate) photo: Option<LoadedPhoto>,
    pub(crate) error: Option<SharedString>,
    pub(crate) load_token: u64,
    pub(crate) zoom: f32,
    pub(crate) fit: bool,
    pub(crate) pan: Point<Pixels>,
    pub(crate) canvas: Bounds<Pixels>,
    pub(crate) dragging: Option<Point<Pixels>>,
    pub(crate) menu_open: bool,
    pub(crate) menu_bounds: Bounds<Pixels>,
    pub(crate) focus: FocusHandle,
    pub(crate) palette: GradientPalette,
    pub(crate) window_state: WindowState,
    pub(crate) _window_appearance: Subscription,
    pub(crate) _window_bounds: Subscription,
}

impl PhotosApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut window_state = WindowState::new(ThemePreference::Dark, BackdropChoice::Solid);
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
            palette: default_palette(),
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

    pub(crate) fn fit_scale(&self) -> f32 {
        let Some(photo) = &self.photo else {
            return 1.0;
        };
        fit_scale_for(
            self.canvas.size.width / px(1.),
            self.canvas.size.height / px(1.),
            photo.info.width as f32,
            photo.info.height as f32,
        )
    }

    pub(crate) fn scale(&self) -> f32 {
        if self.fit {
            self.fit_scale()
        } else {
            self.zoom
        }
    }

    pub(crate) fn open_path(&mut self, path: PathBuf, cx: &mut Context<Self>) {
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
                        this.palette = photo.palette;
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

    pub(crate) fn pick_file(&mut self, cx: &mut Context<Self>) {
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

    pub(crate) fn copy_path(&mut self, cx: &mut Context<Self>) {
        if let Some(photo) = &self.photo {
            system::copy_path(cx, &photo.info.path);
        }
        self.menu_open = false;
        cx.notify();
    }

    pub(crate) fn fit_to_window(&mut self, cx: &mut Context<Self>) {
        self.fit = true;
        self.pan = point(px(0.), px(0.));
        self.dragging = None;
        self.menu_open = false;
        cx.notify();
    }

    pub(crate) fn open_button(cx: &mut Context<Self>) -> Button {
        Button::new("photos-empty-open", "Abrir imagen")
            .variant(ButtonVariant::Accent)
            .icon("\u{E8E5}")
            .on_click(cx.listener(|this, _, _, cx| this.pick_file(cx)))
    }

    pub(crate) fn set_scale(&mut self, scale: f32, cx: &mut Context<Self>) {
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

    pub(crate) fn zoom_by(&mut self, factor: f32, cx: &mut Context<Self>) {
        self.set_scale(self.scale() * factor, cx);
    }

    pub(crate) fn zoom_at(&mut self, factor: f32, position: Point<Pixels>, cx: &mut Context<Self>) {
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
}

pub(crate) fn should_apply_load(current: u64, request: u64) -> bool {
    current == request
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_image_loads_are_ignored() {
        assert!(should_apply_load(3, 3));
        assert!(!should_apply_load(4, 3));
    }
}
