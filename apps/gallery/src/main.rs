use gpui::{
    AnyElement, App, Bounds, Context, Entity, FontWeight, IntoElement, ParentElement, Render,
    Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use vitral_ui::prelude::*;
use vitral_ui::theme;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Components,
    Foundations,
    About,
}

impl Page {
    fn subtitle(self) -> &'static str {
        match self {
            Page::Components => "Componentes",
            Page::Foundations => "Fundamentos",
            Page::About => "Acerca de Vitral",
        }
    }
}

struct Gallery {
    page: Page,
    mode: ThemeMode,
    nav_open: bool,
    menu: Entity<DropDownButton>,
    clicks: usize,
    thumbnails: bool,
    animations: bool,
    auto_save: bool,
    opacity: f32,
    view: usize,
    name: Entity<TextField>,
    search: Entity<TextField>,
}

impl Gallery {
    fn new(cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| {
            let mut field = TextField::new(cx, "Tu nombre");
            field.set_text("Ada Lovelace");
            field
        });
        let search = cx.new(|cx| TextField::new(cx, "Buscar componentes"));

        let gallery = cx.entity().downgrade();
        let menu = cx.new(|cx| {
            let toggle_nav = gallery.clone();
            let toggle_theme = gallery.clone();
            let about = gallery;
            DropDownButton::new(cx)
                .item(
                    MenuFlyoutItem::new("Alternar navegación").on_click(move |_, _, cx| {
                        let _ = toggle_nav.update(cx, |this, cx| {
                            this.nav_open = !this.nav_open;
                            cx.notify();
                        });
                    }),
                )
                .item(
                    MenuFlyoutItem::new("Cambiar tema").on_click(move |_, _, cx| {
                        let _ = toggle_theme.update(cx, |this, cx| {
                            this.mode = if this.mode == ThemeMode::Dark {
                                ThemeMode::Light
                            } else {
                                ThemeMode::Dark
                            };
                            theme::set_mode(cx, this.mode);
                            cx.notify();
                        });
                    }),
                )
                .item(MenuFlyoutItem::separator())
                .item(
                    MenuFlyoutItem::new("Acerca de Vitral").on_click(move |_, _, cx| {
                        let _ = about.update(cx, |this, cx| {
                            this.page = Page::About;
                            cx.notify();
                        });
                    }),
                )
                .item(MenuFlyoutItem::separator())
                .item(
                    MenuFlyoutItem::new("Salir")
                        .danger(true)
                        .on_click(|_, window, _| window.remove_window()),
                )
        });

        Self {
            page: Page::Components,
            mode: ThemeMode::Dark,
            nav_open: true,
            menu,
            clicks: 0,
            thumbnails: true,
            animations: true,
            auto_save: false,
            opacity: 0.72,
            view: 0,
            name,
            search,
        }
    }

    fn navigation(&mut self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let pages = [
            (
                Page::Components,
                "nav-components",
                "Componentes",
                "\u{E80F}",
            ),
            (
                Page::Foundations,
                "nav-foundations",
                "Fundamentos",
                "\u{E790}",
            ),
            (Page::About, "nav-about", "Acerca de", "\u{E946}"),
        ];
        let dark = self.mode == ThemeMode::Dark;
        let mut nav = NavigationView::new("app-nav")
            .open(self.nav_open)
            .pane_toggle(false)
            .footer(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .text_color(theme.text_muted)
                                    .child("Tema oscuro"),
                            )
                            .child(Switch::new("theme", dark).on_change({
                                let gallery = cx.entity();
                                move |on, _, cx| {
                                    gallery.update(cx, |this, cx| {
                                        this.mode = if on {
                                            ThemeMode::Dark
                                        } else {
                                            ThemeMode::Light
                                        };
                                        theme::set_mode(cx, this.mode);
                                        cx.notify();
                                    });
                                }
                            })),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme.text_subtle)
                            .child("vitral-ui 0.1.0"),
                    ),
            );

        for (page, id, label, icon) in pages {
            nav = nav.item(
                NavigationViewItem::new(id, label)
                    .icon(FontIcon::new(icon))
                    .selected(self.page == page)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = page;
                        cx.notify();
                    })),
            );
        }

        nav
    }

    fn page_view(&mut self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.page {
            Page::Components => self.components_page(theme, cx),
            Page::Foundations => self.foundations_page(theme),
            Page::About => self.about_page(theme),
        };

        div()
            .id("content")
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .overflow_y_scroll()
            .bg(theme.layer)
            .p(px(32.))
            .child(content)
    }

    fn components_page(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let muted = theme.text_muted;
        let subtles = theme.text_subtle;
        let accent = theme.accent;
        let row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(
                Button::new("save", "Guardar")
                    .variant(ButtonVariant::Accent)
                    .size(ButtonSize::Regular)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
            )
            .child(Button::new("cancel", "Cancelar").size(ButtonSize::Regular))
            .child(
                Button::new("more", "Más opciones")
                    .variant(ButtonVariant::Subtle)
                    .size(ButtonSize::Regular),
            )
            .child(
                Button::new("delete", "Eliminar")
                    .variant(ButtonVariant::Danger)
                    .size(ButtonSize::Regular),
            )
            .child(
                Button::new("reset", "Restablecer")
                    .variant(ButtonVariant::DangerOutline)
                    .size(ButtonSize::Regular),
            )
            .child(
                Button::new("disabled", "Deshabilitado")
                    .variant(ButtonVariant::Accent)
                    .disabled(true),
            );

        let selection = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(
                Checkbox::new("thumbnails", "Mostrar miniaturas")
                    .checked(self.thumbnails)
                    .on_change({
                        let gallery = cx.entity();
                        move |on, _, cx| {
                            gallery.update(cx, |this, cx| {
                                this.thumbnails = on;
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(Checkbox::new("hidden", "Elementos ocultos").disabled(true))
            .child(div().h(px(4.)))
            .child(
                Switch::new("animations", self.animations)
                    .label("Animaciones")
                    .on_change({
                        let gallery = cx.entity();
                        move |on, _, cx| {
                            gallery.update(cx, |this, cx| {
                                this.animations = on;
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                Switch::new("autosave", self.auto_save)
                    .label("Guardado automático")
                    .on_change({
                        let gallery = cx.entity();
                        move |on, _, cx| {
                            gallery.update(cx, |this, cx| {
                                this.auto_save = on;
                                cx.notify();
                            });
                        }
                    }),
            );

        let fields = div()
            .flex()
            .flex_wrap()
            .gap(px(12.))
            .child(div().w(px(260.)).child(self.name.clone()))
            .child(div().w(px(260.)).child(self.search.clone()));

        let percent = (self.opacity * 100.).round() as i32;
        let slider = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .w(px(360.))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_size(px(12.))
                    .text_color(muted)
                    .child("Opacidad del fondo")
                    .child(div().text_color(accent).child(format!("{percent}%"))),
            )
            .child(Slider::new("opacity", self.opacity).on_change({
                let gallery = cx.entity();
                move |value, _, cx| {
                    gallery.update(cx, |this, cx| {
                        this.opacity = value;
                        cx.notify();
                    });
                }
            }));

        let view = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(div().text_size(px(12.)).text_color(muted).child("Vista"))
            .child(
                Segmented::new("view", ["Detalles", "Mosaico", "Columnas"])
                    .selected(self.view)
                    .on_select({
                        let gallery = cx.entity();
                        move |ix, _, cx| {
                            gallery.update(cx, |this, cx| {
                                this.view = ix;
                                cx.notify();
                            });
                        }
                    }),
            );

        let badges = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(Badge::new("Borrador"))
            .child(Badge::new("Actualizado").variant(BadgeVariant::Accent))
            .child(Badge::new("Sincronizado").variant(BadgeVariant::Success))
            .child(Badge::new("Error").variant(BadgeVariant::Danger));

        let progress = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(360.))
            .child(progress_row(theme, "Importando fotos", 0.64))
            .child(progress_row(theme, "Subiendo a la nube", 0.18));

        div()
            .flex()
            .flex_col()
            .gap(px(20.))
            .w_full()
            .child(header(
                theme,
                "Componentes",
                "Todo lo que Vitral dibuja hoy, en un solo lugar.",
            ))
            .child(
                Card::new()
                    .title("Botones")
                    .description("Cinco variantes y dos tamaños. El acento es la acción principal.")
                    .child(row)
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(subtles)
                            .child(format!("Clics en Guardar: {}", self.clicks)),
                    ),
            )
            .child(
                Card::new()
                    .title("Selección")
                    .description("Casillas y conmutadores, con su estado deshabilitado.")
                    .child(selection),
            )
            .child(
                Card::new()
                    .title("Entrada")
                    .description("Campos de texto reales, un deslizador y un control segmentado.")
                    .child(fields)
                    .child(slider)
                    .child(view),
            )
            .child(
                Card::new()
                    .title("Estado")
                    .description("Etiquetas para estados cortos y barras para el progreso.")
                    .child(badges)
                    .child(progress),
            )
            .into_any_element()
    }

    fn foundations_page(&mut self, theme: &Theme) -> AnyElement {
        let palette = div()
            .flex()
            .flex_wrap()
            .gap(px(12.))
            .child(swatch(theme, "Fondo", theme.background))
            .child(swatch(theme, "Capa", theme.layer))
            .child(swatch(theme, "Tarjeta", theme.card))
            .child(swatch(theme, "Superposición", theme.overlay))
            .child(swatch(theme, "Acento", theme.accent))
            .child(swatch(theme, "Peligro", theme.danger))
            .child(swatch(theme, "Éxito", theme.success));

        let radii = div()
            .flex()
            .items_end()
            .gap(px(16.))
            .child(radius_sample(theme, "4", px(4.)))
            .child(radius_sample(theme, "8", px(8.)))
            .child(radius_sample(theme, "12", px(12.)));

        let type_scale = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(type_row(theme, "24 semibold", 24., FontWeight::SEMIBOLD))
            .child(type_row(theme, "20 semibold", 20., FontWeight::SEMIBOLD))
            .child(type_row(theme, "15 semibold", 15., FontWeight::SEMIBOLD))
            .child(type_row(theme, "14 regular", 14., FontWeight::NORMAL))
            .child(type_row(theme, "12 regular", 12., FontWeight::NORMAL));

        div()
            .flex()
            .flex_col()
            .gap(px(20.))
            .w_full()
            .child(header(
                theme,
                "Fundamentos",
                "La paleta, los radios y la escala tipográfica detrás de cada componente.",
            ))
            .child(
                Card::new()
                    .title("Paleta")
                    .description("Los colores semánticos que leen los componentes.")
                    .child(palette),
            )
            .child(
                Card::new()
                    .title("Radios")
                    .description("De los controles a las superficies.")
                    .child(radii),
            )
            .child(
                Card::new()
                    .title("Tipografía")
                    .description("Segoe UI Variable Text del sistema; Inter incluida como alternativa (SIL OFL 1.1).")
                    .child(type_scale),
            )
            .into_any_element()
    }

    fn about_page(&mut self, theme: &Theme) -> AnyElement {
        let body = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .text_size(px(14.))
            .text_color(theme.text_muted)
            .child(
                div().child(
                    "Vitral es un sistema de diseño pequeño para GPUI, pensado primero para Windows.                      Toma la claridad de WinUI 3 y la calma visual de Arke: superficies planas,                      líneas finas y un naranja cálido como única señal.",
                ),
            )
            .child(
                div().child(
                    "Los tokens viven en un Theme global. Un componente nunca escribe un color ni                      un radio a mano: los lee del tema, así que cambiar de claro a oscuro es una                      sola llamada.",
                ),
            )
            .child(
                div().child(
                    "La galería que estás viendo importa vitral_ui::prelude::* y construye cada                      pieza con la misma API fluida de GPUI.",
                ),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(20.))
            .w_full()
            .child(header(
                theme,
                "Acerca de Vitral",
                "Un toolkit de UI Rust para Windows.",
            ))
            .child(Card::new().title("Qué es").child(body))
            .into_any_element()
    }
}

impl Render for Gallery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *Theme::global(cx);
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.background)
            .text_color(theme.text)
            .ui_font()
            .child(
                TitleBar::new("app-title-bar", "Vitral Gallery")
                    .subtitle(self.page.subtitle())
                    .leading(
                        IconButton::new("nav-toggle", "\u{E700}")
                            .label("Alternar navegación")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.nav_open = !this.nav_open;
                                cx.notify();
                            })),
                    )
                    .icon(app_mark(&theme))
                    .right_header(self.menu.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.navigation(&theme, cx))
                    .child(self.page_view(&theme, cx)),
            )
    }
}

fn app_mark(theme: &Theme) -> impl IntoElement {
    div()
        .size(px(18.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .bg(theme.accent)
        .text_size(px(9.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.on_accent)
        .child("V")
}

fn header(theme: &Theme, title: &'static str, subtitle: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(
            div()
                .text_size(px(24.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(
            div()
                .text_size(px(14.))
                .text_color(theme.text_muted)
                .child(subtitle),
        )
}

fn progress_row(theme: &Theme, label: &'static str, value: f32) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            div()
                .flex()
                .justify_between()
                .text_size(px(12.))
                .text_color(theme.text_muted)
                .child(label)
                .child(format!("{}%", (value * 100.).round() as i32)),
        )
        .child(ProgressBar::new(value))
}

fn swatch(theme: &Theme, name: &'static str, color: gpui::Rgba) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .w(px(120.))
        .child(
            div()
                .h(px(48.))
                .rounded(px(8.))
                .bg(color)
                .border_1()
                .border_color(theme.line),
        )
        .child(div().text_size(px(12.)).child(name))
}

fn radius_sample(theme: &Theme, label: &'static str, radius: gpui::Pixels) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.))
        .child(
            div()
                .size(px(56.))
                .rounded(radius)
                .bg(theme.wash_strong)
                .border_1()
                .border_color(theme.line_strong),
        )
        .child(
            div()
                .text_size(px(12.))
                .text_color(theme.text_muted)
                .child(label),
        )
}

fn type_row(theme: &Theme, label: &'static str, size: f32, weight: FontWeight) -> impl IntoElement {
    div()
        .flex()
        .items_baseline()
        .gap(px(12.))
        .child(
            div()
                .text_size(px(size))
                .font_weight(weight)
                .child("Vitral UI"),
        )
        .child(
            div()
                .text_size(px(11.))
                .text_color(theme.text_subtle)
                .child(label),
        )
}

fn main() {
    application().run(|cx: &mut App| {
        vitral_ui::init(cx);

        let bounds = Bounds::centered(None, size(px(1120.), px(760.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Vitral Gallery".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                window_background: gpui::WindowBackgroundAppearance::Opaque,
                ..Default::default()
            },
            |_window, cx| cx.new(Gallery::new),
        )
        .detach_and_log_err(cx);

        cx.activate(true);
    });
}
