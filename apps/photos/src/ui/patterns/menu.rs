//! Context and title-bar menus for Photos.

use gpui::{ClickEvent, Context, Window, point, px};
use vitral_ui::prelude::*;

use crate::application::PhotosApp;

pub(crate) fn menu_items(app: &PhotosApp, cx: &mut Context<PhotosApp>) -> Vec<MenuFlyoutItem> {
    let owner = cx.entity().downgrade();
    let item = |owner: gpui::WeakEntity<PhotosApp>,
                action: fn(&mut PhotosApp, &mut Context<PhotosApp>)| {
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            let _ = owner.update(cx, action);
        }
    };
    let no_photo = app.photo.is_none();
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
            .disabled(no_photo)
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

pub(crate) fn render_menu(app: &PhotosApp, cx: &mut Context<PhotosApp>) -> MenuFlyout {
    let owner = cx.entity().downgrade();
    MenuFlyout::new("photos-menu")
        .open(app.menu_open)
        .target(app.menu_bounds)
        .offset(point(px(0.), px(8.)))
        .motion(PopupMotion::SlideDown)
        .width(px(260.))
        .items(menu_items(app, cx))
        .on_dismiss(move |_, cx| {
            let _ = owner.update(cx, |this, cx| {
                this.menu_open = false;
                cx.notify();
            });
        })
}
