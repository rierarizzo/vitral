use std::time::Instant;

use gpui::{
    AnimationExt as _, AnyElement, App, Bounds, Context, Entity, FontWeight, IntoElement,
    ParentElement, PathBuilder, Pixels, Point, Render, ScrollEvent, ScrollHandle, Window,
    WindowBounds, WindowOptions, canvas, div, linear_color_stop, linear_gradient, point,
    prelude::*, px, size, solid_background,
};
use gpui_platform::application;
use vitral_ui::motion;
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

#[derive(Clone, Copy)]
struct ScrollTween {
    from: Pixels,
    to: Pixels,
    at: Instant,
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
    scroll: ScrollHandle,
    scroll_tween: Option<ScrollTween>,
    scroll_target: Pixels,
    scroll_visual: Pixels,
    scroll_page: Page,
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
            mode: cx.global::<Theme>().mode,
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
            scroll: ScrollHandle::new(),
            scroll_tween: None,
            scroll_target: px(0.),
            scroll_visual: px(0.),
            scroll_page: Page::Components,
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

    fn page_view(
        &mut self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.animate_scroll(window, cx);
        let content = match self.page {
            Page::Components => self.components_page(theme, cx),
            Page::Foundations => self.foundations_page(theme),
            Page::About => self.about_page(theme),
        };

        div()
            .id("content")
            .track_scroll(&self.scroll)
            .on_scroll(cx.listener(|this, event: &ScrollEvent, window, cx| {
                this.scroll_wheel(event, window, cx);
            }))
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .overflow_y_scroll()
            .bg(theme.layer)
            .p(px(32.))
            .child(div().id("page").w_full().child(content).with_animation(
                ("page-enter", self.page as usize),
                motion::enter(),
                |el, t| el.opacity(t).relative().top(px((1. - t) * 6.)),
            ))
    }

    fn scroll_wheel(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        let delta = event.delta.pixel_delta(window.line_height());
        let max = self.scroll.max_offset().y.max(px(0.));
        let target = (self.scroll_target + delta.y).clamp(-max, px(0.));
        // Undo GPUI's instant wheel step and ease from where we are.
        self.scroll.set_offset(point(px(0.), self.scroll_visual));
        if target == self.scroll_target {
            return;
        }
        self.scroll_target = target;
        if cx.reduce_motion() {
            self.scroll_visual = target;
            self.scroll_tween = None;
            self.scroll.set_offset(point(px(0.), target));
        } else {
            self.scroll_tween = Some(ScrollTween {
                from: self.scroll_visual,
                to: target,
                at: Instant::now(),
            });
        }
        cx.notify();
    }

    fn animate_scroll(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != self.scroll_page {
            self.scroll_page = self.page;
            self.scroll_target = px(0.);
            self.scroll_visual = px(0.);
            self.scroll_tween = None;
        }
        let max = self.scroll.max_offset().y.max(px(0.));
        if let Some(tween) = self.scroll_tween {
            let t = tween.at.elapsed().as_secs_f32() / motion::BASE.as_secs_f32();
            self.scroll_visual = scroll_step(tween.from, tween.to, t, max);
            if cx.reduce_motion() || t >= 1. {
                self.scroll_tween = None;
            } else {
                window.request_animation_frame();
            }
        } else {
            self.scroll_target = self.scroll_target.clamp(-max, px(0.));
            self.scroll_visual = self.scroll_visual.clamp(-max, px(0.));
        }
        self.scroll.set_offset(point(px(0.), self.scroll_visual));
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
                            cx.set_reduce_motion(!on);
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
            .w_full()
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
            .w_full()
            .child(progress_row(
                theme,
                "progress-import",
                "Importando fotos",
                0.64,
            ))
            .child(progress_row(
                theme,
                "progress-upload",
                "Subiendo a la nube",
                0.18,
            ));

        div()
            .flex()
            .flex_col()
            .gap(px(28.))
            .w_full()
            .child(hero(theme))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap(px(24.))
                    .w_full()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(320.))
                            .gap(px(24.))
                            .child(section(
                                theme,
                                "01",
                                "Acciones",
                                "5 variantes",
                                Card::new()
                                    .description("El cobre se reserva para la acción principal; el resto mantiene la calma.")
                                    .child(row)
                                    .child(
                                        div()
                                            .text_size(px(12.))
                                            .text_color(subtles)
                                            .child(format!("Clics en Guardar: {}", self.clicks)),
                                    ),
                            ))
                            .child(section(
                                theme,
                                "03",
                                "Selección",
                                "teclado + puntero",
                                Card::new()
                                    .description("Estados claros, movimiento breve y foco siempre visible.")
                                    .child(selection),
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w(px(320.))
                            .gap(px(24.))
                            .child(section(
                                theme,
                                "02",
                                "Estado",
                                "etiquetas + progreso",
                                Card::new()
                                    .description("Etiquetas suaves y progreso legible, sin ruido visual.")
                                    .child(badges)
                                    .child(progress),
                            ))
                            .child(section(
                                theme,
                                "04",
                                "Entrada",
                                "campos reales",
                                Card::new()
                                    .description("Controles compactos con suficiente aire para trabajar con precisión.")
                                    .child(fields)
                                    .child(slider)
                                    .child(view),
                            )),
                    ),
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

        let light = div()
            .flex()
            .flex_wrap()
            .gap(px(16.))
            .child(light_sample(theme, "Cobre · acción", theme.accent))
            .child(light_sample(
                theme,
                "Turquesa · reflejo",
                theme::refraction(theme),
            ))
            .child(light_sample(
                theme,
                "Cobre suave · selección",
                theme::accent_soft(theme),
            ));

        let radii = div()
            .flex()
            .items_end()
            .gap(px(16.))
            .child(radius_sample(theme, "4", px(4.)))
            .child(radius_sample(theme, "8", px(8.)))
            .child(radius_sample(theme, "12", px(12.)))
            .child(radius_sample(theme, "16", px(16.)));

        let type_scale = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(type_row(
                theme,
                "Display · 32 semibold",
                32.,
                FontWeight::SEMIBOLD,
                true,
            ))
            .child(type_row(
                theme,
                "Título · 16 semibold",
                16.,
                FontWeight::SEMIBOLD,
                false,
            ))
            .child(type_row(
                theme,
                "Cuerpo · 14 regular",
                14.,
                FontWeight::NORMAL,
                false,
            ))
            .child(type_row(
                theme,
                "Apoyo · 12 regular",
                12.,
                FontWeight::NORMAL,
                false,
            ))
            .child(type_row(
                theme,
                "Metadatos · 11 medium",
                11.,
                FontWeight::MEDIUM,
                false,
            ));

        div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .w_full()
            .child(page_header(
                theme,
                "Fundamentos",
                "Los tokens que sostienen el carácter: superficie, luz, forma y voz.",
            ))
            .child(
                Card::new()
                    .title("Paleta")
                    .description("Los colores semánticos que leen los componentes.")
                    .child(palette),
            )
            .child(
                Card::new()
                    .title("Luz")
                    .description(
                        "El cobre conduce la acción; el turquesa solo aparece como reflejo.",
                    )
                    .child(light),
            )
            .child(
                Card::new()
                    .title("Radios")
                    .description(
                        "De los controles a las superficies: una jerarquía corta y consistente.",
                    )
                    .child(radii),
            )
            .child(
                Card::new()
                    .title("Tipografía")
                    .description(
                        "Segoe UI Variable Display para titulares y Text para la interfaz.",
                    )
                    .child(type_scale),
            )
            .into_any_element()
    }

    fn about_page(&mut self, theme: &Theme) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .w_full()
            .child(page_header(
                theme,
                "Acerca de Vitral",
                "Un sistema de componentes para GPUI, hecho para Windows y con opiniones propias.",
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(16.))
                    .child(principle(
                        theme,
                        "01",
                        "Precisión",
                        "Controles nativos de Windows, foco visible y estados que no mienten.",
                    ))
                    .child(principle(
                        theme,
                        "02",
                        "Calma",
                        "Una sola señal de color a la vez; el resto sostiene la lectura.",
                    ))
                    .child(principle(
                        theme,
                        "03",
                        "Carácter",
                        "Cobre, turquesa y geometría de vitral, aplicados con moderación.",
                    )),
            )
            .child(
                Card::new()
                    .child(
                        div()
                            .display_font()
                            .text_size(px(24.))
                            .line_height(px(32.))
                            .child("La luz es un acento, no un efecto."),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(12.))
                            .max_w(px(660.))
                            .text_size(px(14.))
                            .line_height(px(22.))
                            .text_color(theme.text_muted)
                            .child("Vitral parte de la claridad de Fluent y la reinterpreta con una identidad inspirada en vidrio y luz. Las superficies permanecen opacas y legibles; el color aparece donde ayuda a decidir.")
                            .child("Los tokens semánticos mantienen coherentes los componentes y permiten cambiar de claro a oscuro con una sola llamada. Cada pieza se construye con la misma API fluida de GPUI."),
                    ),
            )
            .into_any_element()
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
                    .child(self.page_view(&theme, window, cx)),
            )
    }
}

fn app_mark(theme: &Theme) -> impl IntoElement {
    let refracted = theme::refraction(theme);
    let pane = |color: gpui::Rgba| div().size(px(8.)).rounded(px(2.)).bg(color);

    div()
        .size(px(18.))
        .flex_none()
        .flex()
        .flex_wrap()
        .gap(px(2.))
        .children([
            pane(theme.accent),
            pane(gpui::Rgba {
                a: 0.55,
                ..refracted
            }),
            pane(gpui::Rgba {
                a: 0.45,
                ..theme.accent
            }),
            pane(refracted),
        ])
}

fn eyebrow(theme: &Theme, label: &'static str) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .w(px(18.))
                .h(px(3.))
                .rounded(px(999.))
                .bg(theme.accent),
        )
        .child(
            div()
                .w(px(8.))
                .h(px(3.))
                .rounded(px(999.))
                .bg(theme::refraction(theme)),
        )
        .child(
            div()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.accent)
                .child(label),
        )
}

fn chip(theme: &Theme, label: &'static str, dot: gpui::Rgba) -> impl IntoElement {
    div()
        .h(px(24.))
        .px(px(10.))
        .flex()
        .items_center()
        .gap(px(6.))
        .rounded(px(999.))
        .border_1()
        .border_color(theme.line)
        .text_size(px(11.))
        .text_color(theme.text_muted)
        .child(div().size(px(5.)).rounded(px(999.)).bg(dot))
        .child(label)
}

fn hero(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_wrap()
        .items_end()
        .justify_between()
        .gap(px(28.))
        .w_full()
        .pb(px(4.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .flex_1()
                .min_w(px(340.))
                .child(eyebrow(theme, "VITRAL / PRISM · 01"))
                .child(
                    div()
                        .display_font()
                        .text_size(px(42.))
                        .line_height(px(46.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Un sistema con luz propia"),
                )
                .child(
                    div()
                        .max_w(px(540.))
                        .text_size(px(15.))
                        .line_height(px(22.))
                        .text_color(theme.text_muted)
                        .child("La claridad de Fluent, la calma de Windows y el carácter de un taller de vidrio. Componentes para GPUI con una sola señal de color a la vez."),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(6.))
                        .child(chip(theme, "Fluent 2", theme.accent))
                        .child(chip(theme, "Windows 11", theme::refraction(theme)))
                        .child(chip(theme, "GPUI 0.3", theme.text_subtle)),
                ),
        )
        .child(glass_study(theme))
}

fn page_header(theme: &Theme, title: &'static str, subtitle: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .pb(px(4.))
        .child(eyebrow(theme, "VITRAL / PRISM"))
        .child(
            div()
                .display_font()
                .text_size(px(32.))
                .line_height(px(38.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(
            div()
                .max_w(px(620.))
                .text_size(px(15.))
                .line_height(px(22.))
                .text_color(theme.text_muted)
                .child(subtitle),
        )
}

fn section(
    theme: &Theme,
    index: &'static str,
    title: &'static str,
    note: &'static str,
    content: impl IntoElement,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(10.))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .text_size(px(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.accent)
                        .child(index),
                )
                .child(div().w(px(16.)).h(px(1.)).bg(gpui::Rgba {
                    a: 0.35,
                    ..theme.accent
                }))
                .child(
                    div()
                        .text_size(px(15.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .child(div().flex_1().h(px(1.)).bg(theme.line))
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme.text_subtle)
                        .child(note),
                ),
        )
        .child(content)
}

fn glass_study(theme: &Theme) -> impl IntoElement {
    let copper = theme.accent;
    let teal = theme::refraction(theme);
    let seam = theme.background;
    let lit = [
        copper,
        gpui::Rgba { a: 0.82, ..teal },
        theme.wash_strong,
        theme::accent_soft(theme),
    ];
    let cool = gpui::Rgba { a: 0.30, ..teal };
    let warm = gpui::Rgba { a: 0.28, ..copper };

    div()
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(8.))
        .w(px(252.))
        .child(
            div()
                .h(px(150.))
                .rounded(px(18.))
                .overflow_hidden()
                .bg(linear_gradient(
                    135.,
                    linear_color_stop(theme.overlay, 0.),
                    linear_color_stop(theme::blend(theme.overlay, copper, 0.08), 1.),
                ))
                .border_1()
                .border_color(theme.line_strong)
                .shadow(vec![theme::overlay_shadow(theme)])
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let x = bounds.origin.x;
                            let y = bounds.origin.y;
                            let width = bounds.size.width;
                            let height = bounds.size.height;

                            diamond(
                                window,
                                point(x + width * 0.63, y + height * 0.5),
                                60.,
                                46.,
                                lit,
                                seam,
                            );
                            diamond(
                                window,
                                point(x + width * 0.18, y + height * 0.32),
                                23.,
                                18.,
                                [cool; 4],
                                seam,
                            );
                            diamond(
                                window,
                                point(x + width * 0.24, y + height * 0.78),
                                14.,
                                11.,
                                [warm; 4],
                                seam,
                            );
                        },
                    )
                    .size_full(),
                ),
        )
        .child(
            div()
                .flex()
                .justify_between()
                .text_size(px(10.))
                .text_color(theme.text_subtle)
                .child("ESTUDIO DE LUZ")
                .child("01 / 03"),
        )
}

fn diamond(
    window: &mut Window,
    center: Point<gpui::Pixels>,
    half_width: f32,
    half_height: f32,
    colors: [gpui::Rgba; 4],
    seam: gpui::Rgba,
) {
    let top = point(center.x, center.y - px(half_height));
    let right = point(center.x + px(half_width), center.y);
    let bottom = point(center.x, center.y + px(half_height));
    let left = point(center.x - px(half_width), center.y);

    for (corners, color) in [
        ([top, right, center], colors[0]),
        ([right, bottom, center], colors[1]),
        ([bottom, left, center], colors[2]),
        ([left, top, center], colors[3]),
    ] {
        facet(window, corners, color);
    }
    seam_line(window, left, right, seam);
    seam_line(window, top, bottom, seam);
}

fn facet(window: &mut Window, corners: [Point<gpui::Pixels>; 3], color: gpui::Rgba) {
    let [a, b, c] = corners;
    let mut builder = PathBuilder::fill();
    builder.move_to(a);
    builder.line_to(b);
    builder.line_to(c);
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, solid_background(color));
    }
}

fn seam_line(
    window: &mut Window,
    from: Point<gpui::Pixels>,
    to: Point<gpui::Pixels>,
    color: gpui::Rgba,
) {
    let mut builder = PathBuilder::stroke(px(1.5));
    builder.move_to(from);
    builder.line_to(to);
    if let Ok(path) = builder.build() {
        window.paint_path(path, solid_background(color));
    }
}

fn principle(
    theme: &Theme,
    index: &'static str,
    title: &'static str,
    body: &'static str,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .flex_1()
        .min_w(px(220.))
        .p(px(18.))
        .rounded(px(14.))
        .bg(theme.card)
        .border_1()
        .border_color(theme.line)
        .child(
            div()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.accent)
                .child(index),
        )
        .child(
            div()
                .text_size(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(
            div()
                .text_size(px(13.))
                .line_height(px(19.))
                .text_color(theme.text_muted)
                .child(body),
        )
}

fn progress_row(
    theme: &Theme,
    id: &'static str,
    label: &'static str,
    value: f32,
) -> impl IntoElement {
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
        .child(ProgressBar::new(id, value))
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

fn type_row(
    theme: &Theme,
    label: &'static str,
    size: f32,
    weight: FontWeight,
    display: bool,
) -> impl IntoElement {
    let sample = div()
        .text_size(px(size))
        .font_weight(weight)
        .child("Vitral");
    div()
        .flex()
        .items_baseline()
        .gap(px(12.))
        .child(if display {
            sample.display_font().into_any_element()
        } else {
            sample.into_any_element()
        })
        .child(
            div()
                .text_size(px(11.))
                .text_color(theme.text_subtle)
                .child(label),
        )
}

fn light_sample(theme: &Theme, label: &'static str, color: gpui::Rgba) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .w(px(150.))
        .child(
            div()
                .h(px(64.))
                .rounded(px(12.))
                .bg(color)
                .border_1()
                .border_color(theme.line),
        )
        .child(div().text_size(px(12.)).child(label))
}

/// The eased scroll offset between `from` and `to`, clamped to the content.
fn scroll_step(from: Pixels, to: Pixels, t: f32, max: Pixels) -> Pixels {
    let t = t.clamp(0., 1.);
    (from + (to - from) * motion::ease_out_soft(t)).clamp(-max, px(0.))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scroll_step_lands_at_the_clamped_target() {
        let max = px(80.);
        assert_eq!(scroll_step(px(0.), px(-100.), 0., max), px(0.));
        assert_eq!(scroll_step(px(0.), px(-100.), 1., max), px(-80.));
        assert_eq!(scroll_step(px(-70.), px(-100.), 1., max), px(-80.));
        assert!(scroll_step(px(0.), px(-100.), 0.5, px(200.)) < px(0.));
        assert!(scroll_step(px(0.), px(-100.), 0.5, px(200.)) > px(-100.));
    }
}
