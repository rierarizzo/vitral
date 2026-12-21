//! Presentation layer for Gallery.

pub(crate) mod components;
mod patterns;
mod screens;

use gpui::{Context, FontWeight, IntoElement, ParentElement, Window, div, px};
use vitral_ui::prelude::*;

use crate::application::Gallery;
use crate::domain::Page;
use crate::ui::components::ALBUM_GRADIENTS;

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(feature = "profiler")]
        crate::infrastructure::profiling::log_profile(&mut self.profile_next, window, cx);
        let theme = *Theme::global(cx);
        self.tick_gradient_backdrop(window, &theme, cx.reduce_motion());
        let menu = self.menu.clone();
        let nav = components::gallery_nav(self.page, self.nav_open, cx.entity().downgrade());
        let subtitle = self.page.title();
        let content = self.page_view(&theme, cx);
        let mut root = AppShell::new("app-title-bar", "Vitral Gallery")
            .window_state(self.window_state)
            .subtitle(subtitle)
            .leading(
                IconButton::new("nav-toggle", "\u{E700}", "Alternar navegación").on_click(
                    cx.listener(|this, _, _, cx| {
                        this.toggle_nav(cx);
                    }),
                ),
            )
            .icon(BrandMark::new())
            .right_header(menu)
            .nav(nav)
            .content(content);
        let album = &ALBUM_GRADIENTS[self.gradient_palette];
        root = root.background(
            GradientBackdrop::new("gallery-gradient", album.dark, album.light)
                .visible(self.gradient_enabled),
        );
        {
            let primary = cx.entity().downgrade();
            let secondary = cx.entity().downgrade();
            let close = cx.entity().downgrade();
            root = root.child(
                ContentDialog::new("gallery-dialog", "Nuevo proyecto")
                    .open(self.dialog_open)
                    .width(px(420.))
                    .primary_label("Crear")
                    .secondary_label("Descartar")
                    .close_label("Cancelar")
                    .default_button(ContentDialogButton::Primary)
                    .on_primary(move |_, cx| {
                        let _ = primary.update(cx, |this, cx| {
                            this.dialog_open = false;
                            cx.notify();
                        });
                    })
                    .on_secondary(move |_, cx| {
                        let _ = secondary.update(cx, |this, cx| {
                            this.dialog_open = false;
                            cx.notify();
                        });
                    })
                    .on_dismiss(move |_, cx| {
                        let _ = close.update(cx, |this, cx| {
                            this.dialog_open = false;
                            cx.notify();
                        });
                    })
                    .child(
                        TextBlock::new("ContentDialog comparte el tema global, la tipografía de la app y el movimiento del sistema. El scrim descarta el diálogo al pulsar fuera.").variant(TextVariant::Body).color(TextColor::Muted).whitespace_normal(),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(spacing::S)
                            .child(InfoBadge::new("Modal").variant(InfoBadgeVariant::Accent))
                            .child(InfoBadge::new("Animado").variant(InfoBadgeVariant::Success)),
                    ),
            );
        }
        {
            let settings = cx.entity().downgrade();
            let about = cx.entity().downgrade();
            let close = cx.entity().downgrade();
            let menu = MenuFlyout::new("gallery-menu-flyout")
                .open(self.menu_flyout_open)
                .target(self.menu_flyout_bounds)
                .item(
                    MenuFlyoutItem::new("Abrir ajustes")
                        .icon("\u{E713}")
                        .accelerator("Ctrl+,")
                        .on_click(move |_, window, cx| {
                            let _ = settings.update(cx, |this, cx| {
                                this.menu_flyout_open = false;
                                this.show_page(Page::Settings, window, cx);
                            });
                        }),
                )
                .item(
                    MenuFlyoutItem::new("Establecer como")
                        .icon("\u{E91B}")
                        .submenu([
                            MenuFlyoutItem::new("Fondo de escritorio"),
                            MenuFlyoutItem::new("Pantalla de bloqueo"),
                        ]),
                )
                .item(MenuFlyoutItem::new("Compartir").icon("\u{E72D}").submenu([
                    MenuFlyoutItem::new("Chat"),
                    MenuFlyoutItem::new("Correo electrónico"),
                ]))
                .item(
                    MenuFlyoutItem::new("Acerca de Vitral")
                        .icon("\u{E946}")
                        .accelerator("F1")
                        .on_click(move |_, window, cx| {
                            let _ = about.update(cx, |this, cx| {
                                this.menu_flyout_open = false;
                                this.show_page(Page::About, window, cx);
                            });
                        }),
                )
                .separator()
                .item(
                    MenuFlyoutItem::new("Cerrar menú")
                        .icon("\u{E711}")
                        .accelerator("Esc"),
                )
                .on_dismiss(move |_, cx| {
                    let _ = close.update(cx, |this, cx| {
                        this.menu_flyout_open = false;
                        cx.notify();
                    });
                });
            root = root.child(menu);
        }
        {
            let close = cx.entity().downgrade();
            let flyout = Flyout::new("gallery-flyout")
                .open(self.flyout_open)
                .target(self.flyout_bounds)
                .placement(FlyoutPlacementMode::BottomEdgeAlignedRight)
                .on_dismiss(move |_, cx| {
                    let _ = close.update(cx, |this, cx| {
                        this.flyout_open = false;
                        cx.notify();
                    });
                })
                .content(
                    div()
                        .p(spacing::L)
                        .flex()
                        .flex_col()
                        .gap(spacing::S_NUDGE)
                        .child(
                            div()
                                .text_body()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Flyout"),
                        )
                        .child(
                            TextBlock::new(
                                "Contenido libre anclado al botón, con cierre ligero y Escape.",
                            )
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted)
                            .max_w(px(240.))
                            .whitespace_normal(),
                        ),
                );
            root = root.child(flyout);
        }
        root
    }
}
