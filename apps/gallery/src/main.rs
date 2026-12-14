use gpui::{
    AnimationExt as _, AnyElement, App, Bounds, Context, ElementId, Entity, FontWeight,
    IntoElement, ParentElement, Pixels, Render, Role, ScrollEvent, ScrollHandle, Subscription,
    Window, WindowBounds, WindowOptions, div, linear_color_stop, linear_gradient, point,
    prelude::*, px, size,
};
use gpui_platform::application;
use vitral_ui::motion;
use vitral_ui::prelude::*;
use vitral_ui::theme;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    AllControls,
    Design,
    About,
    Buttons,
    CheckBox,
    ToggleSwitch,
    Slider,
    TextBox,
    SelectorBar,
    Card,
    InfoBadge,
    Progress,
    Navigation,
    TitleBar,
    IconButton,
    DropDown,
    FontIcon,
}

impl Page {
    /// The samples listed under the pane's "Controles" header, in display order.
    const CONTROLS: [Page; 14] = [
        Page::Buttons,
        Page::CheckBox,
        Page::ToggleSwitch,
        Page::Slider,
        Page::TextBox,
        Page::SelectorBar,
        Page::Card,
        Page::InfoBadge,
        Page::Progress,
        Page::Navigation,
        Page::TitleBar,
        Page::IconButton,
        Page::DropDown,
        Page::FontIcon,
    ];

    const BASIC_INPUT: [Page; 5] = [
        Page::Buttons,
        Page::CheckBox,
        Page::ToggleSwitch,
        Page::Slider,
        Page::IconButton,
    ];
    const TEXT: [Page; 2] = [Page::TextBox, Page::FontIcon];
    const STATUS: [Page; 2] = [Page::InfoBadge, Page::Progress];
    const NAVIGATION: [Page; 2] = [Page::Navigation, Page::SelectorBar];
    const FLYOUTS: [Page; 1] = [Page::DropDown];
    const WINDOW_LAYOUT: [Page; 2] = [Page::Card, Page::TitleBar];

    fn index(self) -> usize {
        self as usize
    }

    fn title(self) -> &'static str {
        match self {
            Page::Home => "Inicio",
            Page::AllControls => "Todos los controles",
            Page::Design => "Diseño",
            Page::About => "Acerca de",
            Page::Buttons => "Button",
            Page::CheckBox => "CheckBox",
            Page::ToggleSwitch => "ToggleSwitch",
            Page::Slider => "Slider",
            Page::TextBox => "TextBox",
            Page::SelectorBar => "SelectorBar",
            Page::Card => "Card",
            Page::InfoBadge => "InfoBadge",
            Page::Progress => "ProgressBar",
            Page::Navigation => "NavigationView",
            Page::TitleBar => "TitleBar",
            Page::IconButton => "IconButton",
            Page::DropDown => "DropDownButton",
            Page::FontIcon => "FontIcon",
        }
    }

    /// One line for a tile on the home and all-controls grids.
    fn summary(self) -> &'static str {
        match self {
            Page::Home => "La galería de componentes.",
            Page::AllControls => "Todos los controles disponibles.",
            Page::Design => "Color, luz, forma y voz.",
            Page::About => "El carácter de Vitral.",
            Page::Buttons => "Inician una acción; cinco estilos.",
            Page::CheckBox => "Eligen varias opciones de una lista.",
            Page::ToggleSwitch => "Activan o desactivan un ajuste.",
            Page::Slider => "Ajustan un valor dentro de un rango.",
            Page::TextBox => "Entrada de texto real, de una línea.",
            Page::SelectorBar => "Elige una opción entre pocas.",
            Page::Card => "Agrupan contenido relacionado.",
            Page::InfoBadge => "Comunican un estado breve.",
            Page::Progress => "Muestran el avance de una tarea.",
            Page::Navigation => "Organizan las secciones de la app.",
            Page::TitleBar => "El nombre y los controles de ventana.",
            Page::IconButton => "Acciones compactas de 32 px.",
            Page::DropDown => "Acciones dentro de un menú.",
            Page::FontIcon => "Símbolos de Segoe Fluent Icons.",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Page::Home => "Componentes para GPUI con el vocabulario visual de Windows 11.",
            Page::AllControls => {
                "Cada control de Vitral UI, con una página de muestras y su estado real."
            }
            Page::Design => "Los tokens que sostienen el carácter: superficie, luz, forma y voz.",
            Page::About => {
                "Un sistema de componentes para GPUI, hecho para Windows y con opiniones propias."
            }
            Page::Buttons => {
                "Los botones inician una acción inmediata. La variante de acento marca la acción principal; el resto se mantiene en calma."
            }
            Page::CheckBox => {
                "Las casillas permiten elegir varias opciones de forma independiente y muestran su estado con una marca que se desvanece."
            }
            Page::ToggleSwitch => {
                "Los interruptores cambian un ajuste al instante. El pulgar se desliza y el color acompaña el cambio."
            }
            Page::Slider => {
                "Los deslizadores ajustan un valor continuo. La pista se llena con el color de acento hasta el valor elegido."
            }
            Page::TextBox => {
                "Campos de una línea con teclado, IME, selección y portapapeles; el foco dibuja un borde de acento."
            }
            Page::SelectorBar => {
                "Un selector segmentado reparte pocas opciones en una fila y eleva la elegida sobre una pista hundida."
            }
            Page::Card => {
                "Las tarjetas reúnen contenido relacionado en una superficie con título, descripción y acciones."
            }
            Page::InfoBadge => {
                "Las insignias etiquetan estados con color semántico: neutral, acento, éxito o peligro."
            }
            Page::Progress => {
                "Las barras de progreso muestran cuánto falta para una tarea determinada o esperan sin un valor fijo."
            }
            Page::Navigation => {
                "El panel de navegación reúne las secciones de la app; se pliega a un raíl de 48 px cuando falta espacio."
            }
            Page::TitleBar => {
                "La barra de título aloja la identidad de la app, acciones y los botones nativos de la ventana."
            }
            Page::IconButton => {
                "Botones cuadrados de 32 px para acciones frecuentes; incluyen etiqueta accesible, foco y una breve compresión al pulsar."
            }
            Page::DropDown => {
                "Un botón que abre un menú anclado. Los elementos se eligen con el puntero o el teclado; Escape lo cierra."
            }
            Page::FontIcon => {
                "FontIcon dibuja los símbolos de Segoe Fluent Icons que Windows 11 usa en toda la interfaz."
            }
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Page::Home => "\u{E80F}",
            Page::AllControls => "\u{E71D}",
            Page::Design => "\u{EB3C}",
            Page::About => "\u{E946}",
            Page::Buttons => "\u{EDE3}",
            Page::CheckBox => "\u{E73A}",
            Page::ToggleSwitch => "\u{EC12}",
            Page::Slider => "\u{EC13}",
            Page::TextBox => "\u{E70F}",
            Page::SelectorBar => "\u{E8A9}",
            Page::Card => "\u{ECA5}",
            Page::InfoBadge => "\u{EC1B}",
            Page::Progress => "\u{E895}",
            Page::Navigation => "\u{E700}",
            Page::TitleBar => "\u{E8BA}",
            Page::IconButton => "\u{EECA}",
            Page::DropDown => "\u{E70D}",
            Page::FontIcon => "\u{E8D2}",
        }
    }
}

struct Gallery {
    page: Page,
    mode: ThemeMode,
    nav_open: bool,
    window_width: Pixels,
    _window_bounds: Subscription,
    menu: Entity<DropDownButton>,
    demo_menu: Entity<DropDownButton>,
    clicks: usize,
    thumbnails: bool,
    animations: bool,
    auto_save: bool,
    opacity: f32,
    view: usize,
    name: Entity<TextBox>,
    search: Entity<TextBox>,
    scroll: ScrollHandle,
    smooth_scroll: SmoothScroll,
    scroll_page: Page,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| {
            let mut field = TextBox::new(cx, "Tu nombre");
            field.set_text("Ada Lovelace");
            field
        });
        let search = cx.new(|cx| TextBox::new(cx, "Buscar componentes"));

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

        let demo_menu = cx.new(|cx| {
            DropDownButton::new(cx)
                .label("Abrir menú")
                .item(MenuFlyoutItem::new("Nueva ventana"))
                .item(MenuFlyoutItem::new("Abrir carpeta"))
                .item(MenuFlyoutItem::separator())
                .item(MenuFlyoutItem::new("Propiedades"))
        });

        let window_width = window.bounds().size.width;
        let window_bounds = cx.observe_window_bounds(window, |this: &mut Self, window, cx| {
            let width = window.bounds().size.width;
            if this.window_width != width {
                this.window_width = width;
                cx.notify();
            }
        });

        Self {
            page: Page::Home,
            mode: cx.global::<Theme>().mode,
            nav_open: true,
            window_width,
            _window_bounds: window_bounds,
            menu,
            demo_menu,
            clicks: 0,
            thumbnails: true,
            animations: true,
            auto_save: false,
            opacity: 0.72,
            view: 0,
            name,
            search,
            scroll: ScrollHandle::new(),
            smooth_scroll: SmoothScroll::new(),
            scroll_page: Page::Home,
        }
    }

    fn nav_item(page: Page, selected: bool, cx: &mut Context<Self>) -> NavigationViewItem {
        let id = ElementId::Name(format!("nav-{}", page.title()).into());
        NavigationViewItem::new(id, page.title())
            .icon(FontIcon::new(page.icon()))
            .selected(selected)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.page = page;
                cx.notify();
            }))
    }

    fn navigation(&mut self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = self.mode == ThemeMode::Dark;
        let selected_page = self.page;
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
                            .child(ToggleSwitch::new("theme", dark).on_change({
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

        for page in [Page::Home, Page::Design, Page::About] {
            nav = nav.item(Self::nav_item(page, selected_page == page, cx));
        }

        nav = nav.item(NavigationViewItem::header("nav-controls", "Controles"));
        nav = nav.item(Self::nav_item(
            Page::AllControls,
            selected_page == Page::AllControls,
            cx,
        ));
        let groups: [(&str, &[Page]); 6] = [
            ("Entrada básica", &Page::BASIC_INPUT),
            ("Texto e iconos", &Page::TEXT),
            ("Estado", &Page::STATUS),
            ("Navegación", &Page::NAVIGATION),
            ("Flyouts", &Page::FLYOUTS),
            ("Ventana y diseño", &Page::WINDOW_LAYOUT),
        ];
        for (title, pages) in groups {
            nav = nav.item(NavigationViewItem::header(
                format!("nav-group-{title}"),
                title,
            ));
            for &page in pages {
                nav = nav.item(Self::nav_item(page, selected_page == page, cx));
            }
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
        let columns = grid_columns(window.bounds().size.width.as_f32(), self.nav_open);
        let content = match self.page {
            Page::Home => self.home_page(theme, columns, cx),
            Page::AllControls => self.all_controls_page(theme, columns, cx),
            Page::Design => self.design_page(theme),
            Page::About => self.about_page(theme),
            page => self.control_page(page, theme, cx),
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
            .p(px(36.))
            .child(div().id("page").w_full().child(content).with_animation(
                ("page-enter", self.page.index()),
                motion::enter(),
                |el, t| el.opacity(t).relative().top(px((1. - t) * 6.)),
            ))
    }

    fn scroll_wheel(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.smooth_scroll.on_wheel(&self.scroll, event, window, cx) {
            cx.notify();
        }
    }

    fn animate_scroll(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != self.scroll_page {
            self.scroll_page = self.page;
            self.smooth_scroll.reset();
            self.scroll.set_offset(point(px(0.), px(0.)));
        }
        self.smooth_scroll.advance(&self.scroll, window, cx);
    }

    fn home_page(&mut self, theme: &Theme, columns: u16, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .w_full()
            .child(welcome(theme, cx))
            .child(section_title("Controles"))
            .child(controls_grid(theme, columns, cx))
            .into_any_element()
    }

    fn all_controls_page(
        &mut self,
        theme: &Theme,
        columns: u16,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .w_full()
            .child(page_header(
                theme,
                Page::AllControls.title(),
                Page::AllControls.description(),
            ))
            .child(controls_grid(theme, columns, cx))
            .into_any_element()
    }

    fn design_page(&mut self, theme: &Theme) -> AnyElement {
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
                Page::Design.title(),
                Page::Design.description(),
            ))
            .child(example(
                theme,
                "Paleta",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(theme.text_muted)
                            .child("Los colores semánticos que leen los componentes."),
                    )
                    .child(palette),
            ))
            .child(example(
                theme,
                "Luz",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(div().text_size(px(13.)).text_color(theme.text_muted).child(
                        "El cobre conduce la acción; el turquesa solo aparece como reflejo.",
                    ))
                    .child(light),
            ))
            .child(example(
                theme,
                "Radios",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(div().text_size(px(13.)).text_color(theme.text_muted).child(
                        "De los controles a las superficies: una jerarquía corta y consistente.",
                    ))
                    .child(radii),
            ))
            .child(example(
                theme,
                "Tipografía",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(
                        div().text_size(px(13.)).text_color(theme.text_muted).child(
                            "Segoe UI Variable Display para titulares y Text para la interfaz.",
                        ),
                    )
                    .child(type_scale),
            ))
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
                Page::About.title(),
                Page::About.description(),
            ))
            .child(example(
                theme,
                "Principios",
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
            ))
            .child(example(
                theme,
                "La luz es un acento, no un efecto",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .max_w(px(680.))
                    .text_size(px(14.))
                    .line_height(px(22.))
                    .text_color(theme.text_muted)
                    .child("Vitral parte de la claridad de Fluent y la reinterpreta con una identidad inspirada en vidrio y luz. Las superficies permanecen opacas y legibles; el color aparece donde ayuda a decidir.")
                    .child("Los tokens semánticos mantienen coherentes los componentes y permiten cambiar de claro a oscuro con una sola llamada. Cada pieza se construye con la misma API fluida de GPUI.")
            ))
            .into_any_element()
    }

    fn control_page(&mut self, page: Page, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .w_full()
            .child(page_header(theme, page.title(), page.description()))
            .child(self.samples(page, theme, cx))
            .into_any_element()
    }

    fn samples(&mut self, page: Page, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        match page {
            Page::Buttons => self.button_samples(theme, cx),
            Page::CheckBox => self.check_box_samples(theme, cx),
            Page::ToggleSwitch => self.toggle_switch_samples(theme, cx),
            Page::Slider => self.slider_samples(theme, cx),
            Page::TextBox => self.text_box_samples(theme),
            Page::SelectorBar => self.selector_bar_samples(theme, cx),
            Page::Card => self.card_samples(theme),
            Page::InfoBadge => self.info_badge_samples(theme),
            Page::Progress => self.progress_samples(theme),
            Page::Navigation => self.navigation_samples(theme),
            Page::TitleBar => self.title_bar_samples(theme),
            Page::IconButton => self.icon_button_samples(theme),
            Page::DropDown => self.drop_down_samples(theme),
            Page::FontIcon => self.font_icon_samples(theme),
            _ => div().into_any_element(),
        }
    }

    fn button_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let styles = div()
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
            );

        let sizes = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(Button::new("small-standard", "Pequeño").size(ButtonSize::Small))
            .child(
                Button::new("small-accent", "Pequeño acento")
                    .variant(ButtonVariant::Accent)
                    .size(ButtonSize::Small),
            )
            .child(Button::new("regular-standard", "Regular").size(ButtonSize::Regular))
            .child(
                Button::new("disabled", "Deshabilitado")
                    .variant(ButtonVariant::Accent)
                    .disabled(true),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .child(example(
                theme,
                "Estilos",
                div().flex().flex_col().gap(px(12.)).child(styles).child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme.text_subtle)
                        .child(format!("Clics en Guardar: {}", self.clicks)),
                ),
            ))
            .child(example(theme, "Tamaños y estado", sizes))
            .into_any_element()
    }

    fn check_box_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let checks = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                CheckBox::new("thumbnails", "Mostrar miniaturas")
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
            .child(CheckBox::new("hidden", "Elementos ocultos").disabled(true));

        div()
            .child(example(theme, "Estados", checks))
            .into_any_element()
    }

    fn toggle_switch_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let switches = div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                ToggleSwitch::new("animations", self.animations)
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
                ToggleSwitch::new("autosave", self.auto_save)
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

        div()
            .child(example(theme, "Interruptores", switches))
            .into_any_element()
    }

    fn slider_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let percent = (self.opacity * 100.).round() as i32;
        let slider = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .w_full()
            .max_w(px(420.))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_size(px(12.))
                    .text_color(theme.text_muted)
                    .child("Opacidad del fondo")
                    .child(div().text_color(theme.accent).child(format!("{percent}%"))),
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

        div()
            .child(example(theme, "Deslizador", slider))
            .into_any_element()
    }

    fn text_box_samples(&mut self, theme: &Theme) -> AnyElement {
        let fields = div()
            .flex()
            .flex_wrap()
            .gap(px(12.))
            .child(div().w(px(260.)).child(self.name.clone()))
            .child(div().w(px(260.)).child(self.search.clone()));

        div()
            .child(example(
                theme,
                "Campos de una línea",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(fields)
                    .child(div().text_size(px(12.)).text_color(theme.text_muted).child(
                    "Tab mueve el foco, las flechas el cursor y Ctrl+V pega desde el portapapeles.",
                )),
            ))
            .into_any_element()
    }

    fn selector_bar_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let view = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.text_muted)
                    .child("Vista"),
            )
            .child(
                SelectorBar::new("view", ["Detalles", "Mosaico", "Columnas"])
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

        div()
            .child(example(theme, "Selector", view))
            .into_any_element()
    }

    fn card_samples(&mut self, theme: &Theme) -> AnyElement {
        let card = Card::new()
            .title("Proyecto Aurora")
            .description(
                "Una tarjeta reúne título, descripción y contenido en una superficie elevada.",
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(InfoBadge::new("Activo").variant(InfoBadgeVariant::Success))
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(theme.text_muted)
                            .child("12 archivos · 4 colaboradores"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(px(8.))
                    .child(
                        Button::new("card-open", "Abrir")
                            .variant(ButtonVariant::Accent)
                            .size(ButtonSize::Regular),
                    )
                    .child(Button::new("card-share", "Compartir").size(ButtonSize::Regular)),
            );

        div()
            .child(example(theme, "Tarjeta", div().max_w(px(520.)).child(card)))
            .into_any_element()
    }

    fn info_badge_samples(&mut self, theme: &Theme) -> AnyElement {
        let badges = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(InfoBadge::new("Borrador"))
            .child(InfoBadge::new("Actualizado").variant(InfoBadgeVariant::Accent))
            .child(InfoBadge::new("Sincronizado").variant(InfoBadgeVariant::Success))
            .child(InfoBadge::new("Error").variant(InfoBadgeVariant::Danger));

        div()
            .child(example(theme, "Estados", badges))
            .into_any_element()
    }

    fn progress_samples(&mut self, theme: &Theme) -> AnyElement {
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

        let indeterminate = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .w_full()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_size(px(12.))
                    .text_color(theme.text_muted)
                    .child("Sincronizando"),
            )
            .child(ProgressBar::indeterminate("progress-sync"));

        div()
            .child(example(theme, "Progreso determinado", progress))
            .child(example(theme, "Progreso indeterminado", indeterminate))
            .into_any_element()
    }

    fn navigation_samples(&mut self, theme: &Theme) -> AnyElement {
        let nav = NavigationView::new("nav-demo")
            .open(true)
            .pane_toggle(false)
            .pane_title("Navegación")
            .width(px(200.))
            .item(
                NavigationViewItem::new("demo-home", "Inicio")
                    .icon(FontIcon::new("\u{E80F}"))
                    .selected(true),
            )
            .item(
                NavigationViewItem::new("demo-files", "Documentos").icon(FontIcon::new("\u{E8A5}")),
            )
            .item(
                NavigationViewItem::new("demo-settings", "Ajustes").icon(FontIcon::new("\u{E713}")),
            );

        let preview = div()
            .flex()
            .h(px(300.))
            .rounded(px(8.))
            .border_1()
            .border_color(theme.line)
            .overflow_hidden()
            .bg(theme.card)
            .child(nav)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(px(8.))
                    .p(px(24.))
                    .child(
                        div()
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Inicio"),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(theme.text_muted)
                            .child("El contenido de la sección elegida aparece aquí."),
                    ),
            );

        div()
            .child(example(theme, "Panel de navegación", preview))
            .into_any_element()
    }

    fn title_bar_samples(&mut self, theme: &Theme) -> AnyElement {
        let preview = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(48.))
            .px(px(12.))
            .rounded(px(8.))
            .border_1()
            .border_color(theme.line)
            .bg(theme.card)
            .child(app_mark(theme))
            .child(
                div()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Vitral Gallery"),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.text_muted)
                    .child("Vista previa"),
            )
            .child(div().flex_1())
            .child(IconButton::new("preview-menu", "\u{E712}").label("Más opciones"));

        div()
            .child(example(theme, "Barra de título", preview))
            .into_any_element()
    }

    fn icon_button_samples(&mut self, theme: &Theme) -> AnyElement {
        let buttons = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(IconButton::new("icon-nav", "\u{E700}").label("Navegación"))
            .child(IconButton::new("icon-more", "\u{E712}").label("Más opciones"))
            .child(IconButton::new("icon-save", "\u{E74E}").label("Guardar"))
            .child(IconButton::new("icon-download", "\u{E896}").label("Descargar"))
            .child(
                IconButton::new("icon-disabled", "\u{E74E}")
                    .label("Guardar")
                    .disabled(true),
            );

        div()
            .child(example(theme, "Botones de icono", buttons))
            .into_any_element()
    }

    fn drop_down_samples(&mut self, theme: &Theme) -> AnyElement {
        let menu = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(self.demo_menu.clone())
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.text_muted)
                    .child("El menú se ancla al botón y se cierra con Escape o un clic fuera."),
            );

        div()
            .child(example(theme, "Menú de acciones", menu))
            .into_any_element()
    }

    fn font_icon_samples(&mut self, theme: &Theme) -> AnyElement {
        let icons = div()
            .flex()
            .flex_wrap()
            .gap(px(24.))
            .child(icon_tile(theme, "\u{E700}", "GlobalNavButton"))
            .child(icon_tile(theme, "\u{E70F}", "Edit"))
            .child(icon_tile(theme, "\u{E713}", "Settings"))
            .child(icon_tile(theme, "\u{E80F}", "Home"))
            .child(icon_tile(theme, "\u{E896}", "Download"))
            .child(icon_tile(theme, "\u{E946}", "Info"));

        div()
            .child(example(theme, "Segoe Fluent Icons", icons))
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
                    .subtitle(self.page.title())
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

fn welcome(theme: &Theme, cx: &mut Context<Gallery>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(18.))
        .p(px(32.))
        .rounded(px(12.))
        .border_1()
        .border_color(theme.line_strong)
        .bg(linear_gradient(
            115.,
            linear_color_stop(theme.card, 0.),
            linear_color_stop(theme::blend(theme.card, theme::refraction(theme), 0.10), 1.),
        ))
        .child(
            div()
                .display_font()
                .text_size(px(34.))
                .line_height(px(42.))
                .font_weight(FontWeight::SEMIBOLD)
                .child("Bienvenido a Vitral Gallery"),
        )
        .child(
            div()
                .max_w(px(640.))
                .text_size(px(14.))
                .line_height(px(21.))
                .text_color(theme.text_muted)
                .child("Explora los controles de Vitral UI, los tokens que los sostienen y las decisiones de diseño detrás de cada estado. Todo se ejecuta con GPUI sobre Windows."),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.))
                .child(
                    Button::new("welcome-controls", "Explorar controles")
                        .variant(ButtonVariant::Accent)
                        .size(ButtonSize::Regular)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.page = Page::AllControls;
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("welcome-design", "Ver fundamentos")
                        .size(ButtonSize::Regular)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.page = Page::Design;
                            cx.notify();
                        })),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .child(InfoBadge::new("Fluent 2"))
                .child(InfoBadge::new("Windows 11"))
                .child(InfoBadge::new("GPUI 0.3")),
        )
}

fn page_header(theme: &Theme, title: &'static str, description: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .max_w(px(820.))
        .child(
            div()
                .display_font()
                .text_size(px(28.))
                .line_height(px(36.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(
            div()
                .text_size(px(14.))
                .line_height(px(20.))
                .text_color(theme.text_muted)
                .child(description),
        )
}

fn section_title(title: &'static str) -> impl IntoElement {
    div()
        .text_size(px(16.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(title)
}

fn example(theme: &Theme, title: &'static str, content: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .w_full()
        .child(
            div()
                .text_size(px(14.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(
            div()
                .w_full()
                .p(px(24.))
                .rounded(px(8.))
                .border_1()
                .border_color(theme.line_strong)
                .bg(theme.card)
                .child(content),
        )
}

fn controls_grid(theme: &Theme, columns: u16, cx: &mut Context<Gallery>) -> impl IntoElement {
    let mut grid = div().grid().grid_cols(columns).gap(px(12.));
    for page in Page::CONTROLS {
        grid = grid.child(control_tile(theme, page, cx));
    }
    grid
}

fn control_tile(theme: &Theme, page: Page, cx: &mut Context<Gallery>) -> impl IntoElement {
    div()
        .id(ElementId::Name(format!("tile-{}", page.title()).into()))
        .role(Role::Button)
        .aria_label(page.title())
        .focusable()
        .tab_stop(true)
        .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
        .flex()
        .flex_col()
        .justify_between()
        .gap(px(12.))
        .w_full()
        .h(px(142.))
        .p(px(16.))
        .rounded(px(8.))
        .border_1()
        .border_color(theme.line)
        .bg(theme.card)
        .cursor_pointer()
        .hover(move |tile| tile.bg(theme.wash_strong).border_color(theme.line_strong))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.page = page;
            cx.notify();
        }))
        .child(
            div()
                .text_color(theme.accent)
                .child(FontIcon::new(page.icon()).size(px(20.))),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(page.title()),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .line_height(px(17.))
                        .text_color(theme.text_muted)
                        .child(page.summary()),
                ),
        )
}

fn icon_tile(theme: &Theme, glyph: &'static str, name: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.))
        .w(px(96.))
        .child(
            div()
                .size(px(44.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .bg(theme.wash_strong)
                .child(FontIcon::new(glyph).size(px(20.))),
        )
        .child(
            div()
                .text_size(px(10.))
                .text_color(theme.text_subtle)
                .child(name),
        )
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
        .gap(px(6.))
        .flex_1()
        .min_w(px(220.))
        .child(
            div()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.accent)
                .child(index),
        )
        .child(
            div()
                .text_size(px(15.))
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

/// How many 220 px minimum tiles fit in the page width, including 36 px page padding.
fn grid_columns(window_width: f32, nav_open: bool) -> u16 {
    let nav_width = if nav_open { 248. } else { 48. };
    let available = (window_width - nav_width - 72.).max(0.);
    (((available + 12.) / (220. + 12.)).floor() as i32).clamp(1, 6) as u16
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
            |window, cx| cx.new(|cx| Gallery::new(window, cx)),
        )
        .detach_and_log_err(cx);

        cx.activate(true);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_control_grid_adds_columns_with_the_window() {
        assert_eq!(grid_columns(700., true), 1);
        assert_eq!(grid_columns(1408., true), 4);
        assert_eq!(grid_columns(1568., true), 5);
        assert_eq!(grid_columns(700., false), 2);
    }
}
