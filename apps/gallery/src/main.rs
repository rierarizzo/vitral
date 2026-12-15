use std::time::Instant;

use gpui::{
    AnimationExt as _, AnyElement, App, Bounds, ClickEvent, Context, ElementId, Entity, FontWeight,
    IntoElement, ParentElement, Pixels, Point, Render, Role, ScrollHandle, SharedString,
    Subscription, Window, WindowBounds, WindowOptions, div, linear_color_stop, linear_gradient,
    point, prelude::*, px, size,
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
    Settings,
    Buttons,
    CheckBox,
    ToggleSwitch,
    Slider,
    TextBox,
    AutoSuggestBox,
    ListView,
    GridView,
    ItemsRepeater,
    ScrollViewer,
    SelectorBar,
    Card,
    InfoBadge,
    Progress,
    Navigation,
    TitleBar,
    IconButton,
    DropDown,
    MenuFlyout,
    ContextFlyout,
    Flyout,
    ContentDialog,
    FontIcon,
    RadioButton,
    ToggleButton,
    HyperlinkButton,
    ComboBox,
    InfoBar,
    ProgressRing,
    PipsPager,
    BreadcrumbBar,
    SpinButton,
    Expander,
    PersonPicture,
}

impl Page {
    /// The samples listed under the pane's "Controles" header, in display order.
    const CONTROLS: [Page; 34] = [
        Page::Buttons,
        Page::CheckBox,
        Page::RadioButton,
        Page::ToggleSwitch,
        Page::ToggleButton,
        Page::HyperlinkButton,
        Page::Slider,
        Page::SpinButton,
        Page::TextBox,
        Page::AutoSuggestBox,
        Page::ComboBox,
        Page::SelectorBar,
        Page::PipsPager,
        Page::BreadcrumbBar,
        Page::Expander,
        Page::Card,
        Page::ListView,
        Page::GridView,
        Page::ItemsRepeater,
        Page::ScrollViewer,
        Page::InfoBadge,
        Page::InfoBar,
        Page::Progress,
        Page::ProgressRing,
        Page::PersonPicture,
        Page::Navigation,
        Page::TitleBar,
        Page::IconButton,
        Page::DropDown,
        Page::MenuFlyout,
        Page::ContextFlyout,
        Page::Flyout,
        Page::ContentDialog,
        Page::FontIcon,
    ];

    const BASIC_INPUT: [Page; 9] = [
        Page::Buttons,
        Page::CheckBox,
        Page::RadioButton,
        Page::ToggleSwitch,
        Page::ToggleButton,
        Page::HyperlinkButton,
        Page::Slider,
        Page::SpinButton,
        Page::IconButton,
    ];
    const TEXT: [Page; 4] = [
        Page::TextBox,
        Page::AutoSuggestBox,
        Page::ComboBox,
        Page::FontIcon,
    ];
    const STATUS: [Page; 4] = [
        Page::InfoBadge,
        Page::InfoBar,
        Page::Progress,
        Page::ProgressRing,
    ];
    const NAVIGATION: [Page; 5] = [
        Page::Navigation,
        Page::SelectorBar,
        Page::PipsPager,
        Page::BreadcrumbBar,
        Page::Expander,
    ];
    const LISTS: [Page; 4] = [
        Page::ListView,
        Page::GridView,
        Page::ItemsRepeater,
        Page::ScrollViewer,
    ];
    const FLYOUTS: [Page; 5] = [
        Page::DropDown,
        Page::MenuFlyout,
        Page::ContextFlyout,
        Page::Flyout,
        Page::ContentDialog,
    ];
    const WINDOW_LAYOUT: [Page; 3] = [Page::Card, Page::PersonPicture, Page::TitleBar];

    fn index(self) -> usize {
        self as usize
    }

    fn title(self) -> &'static str {
        match self {
            Page::Home => "Inicio",
            Page::AllControls => "Todos los controles",
            Page::Design => "Diseño",
            Page::About => "Acerca de",
            Page::Settings => "Ajustes",
            Page::Buttons => "Button",
            Page::CheckBox => "CheckBox",
            Page::ToggleSwitch => "ToggleSwitch",
            Page::Slider => "Slider",
            Page::TextBox => "TextBox",
            Page::AutoSuggestBox => "AutoSuggestBox",
            Page::SelectorBar => "SelectorBar",
            Page::Card => "Card",
            Page::ListView => "ListView",
            Page::GridView => "GridView",
            Page::ItemsRepeater => "ItemsRepeater",
            Page::ScrollViewer => "ScrollViewer",
            Page::InfoBadge => "InfoBadge",
            Page::Progress => "ProgressBar",
            Page::Navigation => "NavigationView",
            Page::TitleBar => "TitleBar",
            Page::IconButton => "IconButton",
            Page::DropDown => "DropDownButton",
            Page::MenuFlyout => "MenuFlyout",
            Page::ContextFlyout => "ContextFlyout",
            Page::Flyout => "Flyout",
            Page::ContentDialog => "ContentDialog",
            Page::FontIcon => "FontIcon",
            Page::RadioButton => "RadioButton",
            Page::ToggleButton => "ToggleButton",
            Page::HyperlinkButton => "HyperlinkButton",
            Page::ComboBox => "ComboBox",
            Page::InfoBar => "InfoBar",
            Page::ProgressRing => "ProgressRing",
            Page::PipsPager => "PipsPager",
            Page::BreadcrumbBar => "BreadcrumbBar",
            Page::SpinButton => "SpinButton",
            Page::Expander => "Expander",
            Page::PersonPicture => "PersonPicture",
        }
    }

    /// One line for a tile on the home and all-controls grids.
    fn summary(self) -> &'static str {
        match self {
            Page::Home => "La galería de componentes.",
            Page::AllControls => "Todos los controles disponibles.",
            Page::Design => "Color, luz, forma y voz.",
            Page::About => "El carácter de Vitral.",
            Page::Settings => "Tema y preferencias de la galería.",
            Page::Buttons => "Inician una acción; cinco estilos.",
            Page::CheckBox => "Eligen varias opciones de una lista.",
            Page::ToggleSwitch => "Activan o desactivan un ajuste.",
            Page::Slider => "Ajustan un valor dentro de un rango.",
            Page::TextBox => "Entrada de texto con modo multilínea real.",
            Page::AutoSuggestBox => "Búsqueda con icono, eventos y envío.",
            Page::SelectorBar => "Elige una opción entre pocas.",
            Page::Card => "Agrupan contenido relacionado.",
            Page::ListView => "Lista vertical con selección y clic.",
            Page::GridView => "Cuadrícula de mosaicos seleccionables.",
            Page::ItemsRepeater => "Repite hijos con una cuadrícula uniforme.",
            Page::ScrollViewer => "Viewport con scroll suave.",
            Page::InfoBadge => "Comunican un estado breve.",
            Page::Progress => "Muestran el avance de una tarea.",
            Page::Navigation => "Organizan las secciones de la app.",
            Page::TitleBar => "El nombre y los controles de ventana.",
            Page::IconButton => "Acciones compactas de 32 px.",
            Page::DropDown => "Acciones dentro de un menú.",
            Page::MenuFlyout => "Menú anclado con teclado y separadores.",
            Page::ContextFlyout => "Menú contextual al clic derecho.",
            Page::Flyout => "Superficie anclada con contenido libre.",
            Page::ContentDialog => "Diálogo modal con acciones primaria y secundaria.",
            Page::FontIcon => "Símbolos de Segoe Fluent Icons.",
            Page::RadioButton => "Elige una opción entre varias.",
            Page::ToggleButton => "Un botón que queda activado.",
            Page::HyperlinkButton => "Enlaces de texto con foco y teclado.",
            Page::ComboBox => "Una lista desplegable de opciones.",
            Page::InfoBar => "Avisos de estado con acción y cierre.",
            Page::ProgressRing => "Un indicador circular de espera.",
            Page::PipsPager => "Puntos para recorrer pocas páginas.",
            Page::BreadcrumbBar => "La ruta hasta la ubicación actual.",
            Page::SpinButton => "Un número con botones de paso.",
            Page::Expander => "Una sección plegable con contenido.",
            Page::PersonPicture => "Un avatar circular con iniciales.",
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
            Page::Settings => {
                "Tema de la aplicación y preferencias de movimiento, reunidos en una sola pantalla."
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
                "Campos de una o varias líneas con teclado, IME, selección y portapapeles; el foco dibuja un borde de acento."
            }
            Page::AutoSuggestBox => {
                "Un campo de búsqueda con icono de consulta, aviso de cambio de texto y evento al pulsar Intro."
            }
            Page::SelectorBar => {
                "Un selector segmentado reparte pocas opciones en una fila y eleva la elegida sobre una pista hundida."
            }
            Page::Card => {
                "Las tarjetas reúnen contenido relacionado en una superficie con título, descripción y acciones."
            }
            Page::ListView => {
                "Una lista vertical con filas de título y subtítulo, selección controlada y eventos de clic."
            }
            Page::GridView => {
                "Una cuadrícula que envuelve mosaicos seleccionables, como el selector de emojis de WinUI."
            }
            Page::ItemsRepeater => {
                "Repite elementos en filas uniformes con un UniformGridLayout configurable."
            }
            Page::ScrollViewer => {
                "Un viewport que encapsula el ScrollHandle y el desplazamiento suave."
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
            Page::MenuFlyout => {
                "Un menú controlado con elementos, iconos, separadores y navegación por teclado."
            }
            Page::ContextFlyout => {
                "Un elemento cualquiera abre un menú contextual con clic derecho."
            }
            Page::Flyout => {
                "Una superficie anclada que contiene cualquier elemento, con colocación configurable."
            }
            Page::ContentDialog => {
                "Un diálogo modal pinta un scrim, una tarjeta elevada y botones primario, secundario y de cierre."
            }
            Page::FontIcon => {
                "FontIcon dibuja los símbolos de Segoe Fluent Icons que Windows 11 usa en toda la interfaz."
            }
            Page::RadioButton => {
                "Los botones de opción permiten elegir una sola alternativa de un grupo; el punto crece con una transición corta."
            }
            Page::ToggleButton => {
                "Un botón alternable conserva su estado activo y lo comunica con color, texto y foco."
            }
            Page::HyperlinkButton => {
                "Los enlaces de texto inician una acción con apariencia discreta, foco visible y respuesta al pulsar."
            }
            Page::ComboBox => {
                "Un selector desplegable de una sola opción, navegable con las flechas y con cierre ligero."
            }
            Page::InfoBar => {
                "Las barras informativas comunican estados importantes con un mensaje, una acción opcional y cierre."
            }
            Page::ProgressRing => {
                "El anillo de progreso indica espera indeterminada con un giro suave de puntos."
            }
            Page::PipsPager => {
                "Los indicadores de página muestran en qué punto de una serie pequeña estás y permiten saltar entre páginas."
            }
            Page::BreadcrumbBar => {
                "La barra de ruta muestra la jerarquía actual y permite volver a cualquiera de sus ancestros."
            }
            Page::SpinButton => {
                "El botón de giro ajusta un número con incrementos, botones y teclas de dirección."
            }
            Page::Expander => {
                "Un expansor muestra u oculta contenido secundario bajo una cabecera con chevron animado."
            }
            Page::PersonPicture => {
                "La imagen de persona resume una identidad con un avatar circular y sus iniciales."
            }
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Page::Home => "\u{E80F}",
            Page::AllControls => "\u{E71D}",
            Page::Design => "\u{EB3C}",
            Page::About => "\u{E946}",
            Page::Settings => "\u{E713}",
            Page::Buttons => "\u{EDE3}",
            Page::CheckBox => "\u{E73A}",
            Page::ToggleSwitch => "\u{EC12}",
            Page::Slider => "\u{EC13}",
            Page::TextBox => "\u{E70F}",
            Page::AutoSuggestBox => "\u{E721}",
            Page::SelectorBar => "\u{E8A9}",
            Page::Card => "\u{ECA5}",
            Page::ListView => "\u{E8FD}",
            Page::GridView => "\u{F0E2}",
            Page::ItemsRepeater => "\u{E8A9}",
            Page::ScrollViewer => "\u{E7C8}",
            Page::InfoBadge => "\u{EC1B}",
            Page::Progress => "\u{E895}",
            Page::Navigation => "\u{E700}",
            Page::TitleBar => "\u{E8BA}",
            Page::IconButton => "\u{EECA}",
            Page::DropDown => "\u{E70D}",
            Page::MenuFlyout => "\u{E712}",
            Page::ContextFlyout => "\u{E8A1}",
            Page::Flyout => "\u{E8A1}",
            Page::ContentDialog => "\u{E8BD}",
            Page::FontIcon => "\u{E8D2}",
            Page::RadioButton => "\u{ECCA}",
            Page::ToggleButton => "\u{E7E6}",
            Page::HyperlinkButton => "\u{E71B}",
            Page::ComboBox => "\u{E70D}",
            Page::InfoBar => "\u{E7BA}",
            Page::ProgressRing => "\u{E9D9}",
            Page::PipsPager => "\u{E71C}",
            Page::BreadcrumbBar => "\u{E76C}",
            Page::SpinButton => "\u{E70E}",
            Page::Expander => "\u{E70D}",
            Page::PersonPicture => "\u{E77B}",
        }
    }
}

struct Gallery {
    page: Page,
    theme_combo: Entity<ComboBox>,
    nav_open: bool,
    nav_fraction: f32,
    nav_from: f32,
    nav_to: f32,
    nav_at: Instant,
    window_width: Pixels,
    _window_bounds: Subscription,
    menu: Entity<DropDownButton>,
    demo_menu: Entity<DropDownButton>,
    combo: Entity<ComboBox>,
    clicks: usize,
    link_clicks: usize,
    thumbnails: bool,
    radio: usize,
    toggle_button: bool,
    animations: bool,
    auto_save: bool,
    info_bar_open: bool,
    pips_page: usize,
    breadcrumb: usize,
    spin_value: f64,
    expander_open: bool,
    opacity: f32,
    view: usize,
    name: Entity<TextBox>,
    search: Entity<TextBox>,
    frameless: Entity<TextBox>,
    multiline: Entity<TextBox>,
    auto_suggest: Entity<AutoSuggestBox>,
    auto_suggest_text: String,
    list_selected: Option<usize>,
    grid_selected: Option<usize>,
    menu_flyout_open: bool,
    menu_flyout_at: Point<Pixels>,
    flyout_open: bool,
    flyout_at: Point<Pixels>,
    selector_tab: usize,
    selector_animation: SelectionIndicatorAnimation,
    demo_nav_open: bool,
    demo_nav_selected: usize,
    demo_nav_placement: PaneTogglePlacement,
    demo_nav_animation: SelectionIndicatorAnimation,
    demo_nav_compact: bool,
    dialog_open: bool,
    scroll: ScrollHandle,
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
        let frameless = cx.new(|cx| {
            TextBox::new(cx, "Escribe un mensaje…")
                .frameless()
                .height(px(38.))
        });
        let multiline = cx.new(|cx| {
            TextBox::new(cx, "Escribe una nota…")
                .accepts_return(true)
                .max_height(px(120.))
        });
        let suggest_gallery = cx.entity().downgrade();
        let auto_suggest = cx.new(|cx| {
            AutoSuggestBox::new(cx, "Buscar componentes").on_text_changed(move |text, _, cx| {
                let _ = suggest_gallery.update(cx, |this, cx| {
                    this.auto_suggest_text = text.to_string();
                    cx.notify();
                });
            })
        });

        let gallery = cx.entity().downgrade();
        let menu = cx.new(|cx| {
            let toggle_nav = gallery.clone();
            let settings = gallery.clone();
            let about = gallery;
            DropDownButton::new(cx)
                .item(
                    MenuFlyoutItem::new("Alternar navegación").on_click(move |_, _, cx| {
                        let _ = toggle_nav.update(cx, |this, cx| {
                            this.toggle_nav(cx);
                        });
                    }),
                )
                .item(MenuFlyoutItem::new("Ajustes").on_click(move |_, _, cx| {
                    let _ = settings.update(cx, |this, cx| {
                        this.page = Page::Settings;
                        cx.notify();
                    });
                }))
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

        let combo_gallery = cx.entity().downgrade();
        let combo = cx.new(|cx| {
            ComboBox::new(cx)
                .label("Framework")
                .placeholder("Elige un framework")
                .items(["WinUI 3", "Fluent 2", "GPUI", "Rust"])
                .initial_selected(Some(0))
                .on_select(move |_, _, cx| {
                    let _ = combo_gallery.update(cx, |_, cx| cx.notify());
                })
        });

        let theme_gallery = cx.entity().downgrade();
        let theme_combo = cx.new(|cx| {
            ComboBox::new(cx)
                .label("Tema de la aplicación")
                .items(["Usar el tema del sistema", "Claro", "Oscuro"])
                .initial_selected(Some(0))
                .width(px(236.))
                .on_select(move |index, _, cx| {
                    let _ = theme_gallery.update(cx, |this, cx| {
                        this.apply_theme_choice(index, cx);
                    });
                })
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
            theme_combo,
            nav_open: true,
            nav_fraction: 1.,
            nav_from: 1.,
            nav_to: 1.,
            nav_at: Instant::now(),
            window_width,
            _window_bounds: window_bounds,
            menu,
            demo_menu,
            combo,
            clicks: 0,
            link_clicks: 0,
            thumbnails: true,
            radio: 0,
            toggle_button: false,
            animations: true,
            auto_save: false,
            info_bar_open: true,
            pips_page: 1,
            breadcrumb: 2,
            spin_value: 12.,
            expander_open: true,
            opacity: 0.72,
            view: 0,
            name,
            search,
            frameless,
            multiline,
            auto_suggest,
            auto_suggest_text: String::new(),
            list_selected: Some(0),
            grid_selected: Some(3),
            menu_flyout_open: false,
            menu_flyout_at: point(px(0.), px(0.)),
            flyout_open: false,
            flyout_at: point(px(0.), px(0.)),
            selector_tab: 0,
            selector_animation: SelectionIndicatorAnimation::Slide,
            demo_nav_open: true,
            demo_nav_selected: 0,
            demo_nav_placement: PaneTogglePlacement::Pane,
            demo_nav_animation: SelectionIndicatorAnimation::Slide,
            demo_nav_compact: true,
            dialog_open: false,
            scroll: ScrollHandle::new(),
            scroll_page: Page::Home,
        }
    }

    fn apply_theme_choice(&mut self, index: usize, cx: &mut Context<Self>) {
        let mode = match index {
            1 => ThemeMode::Light,
            2 => ThemeMode::Dark,
            _ => Theme::for_appearance(cx.window_appearance()).mode,
        };
        theme::set_mode(cx, mode);
        cx.notify();
    }

    fn settings_page(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let appearance = example(
            theme,
            "Apariencia",
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .gap(px(3.))
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Tema de la aplicación"),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(theme.text_muted)
                                .whitespace_normal()
                                .child("Sigue a Windows o elige el tema claro u oscuro. El cambio se aplica al instante."),
                        ),
                )
                .child(self.theme_combo.clone()),
        );
        let motion = example(
            theme,
            "Movimiento",
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .gap(px(3.))
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Animaciones y transiciones"),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(theme.text_muted)
                                .whitespace_normal()
                                .child("Activa o reduce las animaciones de controles, menús y navegación."),
                        ),
                )
                .child(
                    ToggleSwitch::new("settings-animations").on(self.animations).on_change({
                        let gallery = cx.entity();
                        move |on, _, cx| {
                            motion::set_enabled(cx, on);
                            gallery.update(cx, |this, cx| {
                                this.animations = on;
                                cx.notify();
                            });
                        }
                    }),
                ),
        );

        div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .w_full()
            .child(page_header(
                theme,
                "Ajustes",
                "Apariencia y preferencias de Vitral Gallery.",
            ))
            .child(appearance)
            .child(motion)
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.text_subtle)
                    .child(format!("vitral-ui {}", env!("CARGO_PKG_VERSION"))),
            )
            .into_any_element()
    }

    fn nav_fraction_at(&self, now: Instant, duration: std::time::Duration) -> f32 {
        let elapsed = now.saturating_duration_since(self.nav_at).as_secs_f32();
        let total = duration.as_secs_f32();
        let t = if total <= 0. {
            1.
        } else {
            (elapsed / total).clamp(0., 1.)
        };
        self.nav_from + (self.nav_to - self.nav_from) * motion::ease_out_soft(t)
    }

    fn set_nav_open(&mut self, open: bool, cx: &mut Context<Self>) {
        let now = Instant::now();
        let duration = motion::MotionConfig::global(cx).base;
        let current = self.nav_fraction_at(now, duration);
        self.nav_open = open;
        self.nav_from = current;
        self.nav_to = if open { 1. } else { 0. };
        self.nav_at = now;
        cx.notify();
    }

    fn toggle_nav(&mut self, cx: &mut Context<Self>) {
        self.set_nav_open(!self.nav_open, cx);
    }

    fn advance_nav_fraction(
        &mut self,
        window: &mut Window,
        reduce_motion: bool,
        duration: std::time::Duration,
    ) {
        let now = Instant::now();
        if reduce_motion {
            self.nav_fraction = self.nav_to;
            return;
        }
        self.nav_fraction = self.nav_fraction_at(now, duration);
        if now.saturating_duration_since(self.nav_at) < duration {
            window.request_animation_frame();
        }
    }

    fn nav_item(page: Page, selected: bool, cx: &mut Context<Self>) -> NavigationViewItem {
        let id = ElementId::Name(format!("nav-{}", page.title()).into());
        NavigationViewItem::new(id, page.title())
            .icon(FontIcon::new(page.icon()))
            .selected(selected)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.page = page;
                this.menu_flyout_open = false;
                this.flyout_open = false;
                cx.notify();
            }))
    }

    fn navigation(&mut self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let _ = theme;
        let selected_page = self.page;
        let mut nav = NavigationView::new("app-nav")
            .open(self.nav_open)
            .toggle_placement(PaneTogglePlacement::TitleBar)
            .show_footer_when_collapsed(true);

        for page in [Page::Home, Page::Design, Page::About] {
            nav = nav.item(Self::nav_item(page, selected_page == page, cx));
        }

        nav = nav.item(NavigationViewItem::header("nav-controls", "Controles"));
        nav = nav.item(Self::nav_item(
            Page::AllControls,
            selected_page == Page::AllControls,
            cx,
        ));
        let groups: [(&str, &[Page]); 7] = [
            ("Entrada básica", &Page::BASIC_INPUT),
            ("Texto e iconos", &Page::TEXT),
            ("Estado", &Page::STATUS),
            ("Navegación", &Page::NAVIGATION),
            ("Listas", &Page::LISTS),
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

        nav.footer_item(Self::nav_item(
            Page::Settings,
            selected_page == Page::Settings,
            cx,
        ))
    }

    fn page_view(
        &mut self,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        if self.page != self.scroll_page {
            self.scroll_page = self.page;
            self.scroll.set_offset(point(px(0.), px(0.)));
        }
        let nav_width = if self.nav_open { 248. } else { 48. };
        let available = (window.bounds().size.width.as_f32() - nav_width - 72.).max(0.);
        let columns = grid_columns(available);
        let content = match self.page {
            Page::Home => self.home_page(theme, columns, cx),
            Page::AllControls => self.all_controls_page(theme, columns, cx),
            Page::Design => self.design_page(theme),
            Page::About => self.about_page(theme),
            Page::Settings => self.settings_page(theme, cx),
            page => self.control_page(page, theme, cx),
        };

        ScrollViewer::new("content")
            .handle(self.scroll.clone())
            .flex_1()
            .h_full()
            .bg(theme.layer)
            .p(px(36.))
            .child(div().id("page").w_full().child(content).with_animation(
                ("page-enter", self.page.index()),
                motion::MotionConfig::global(cx).enter_animation(),
                |el, t| el.opacity(t).relative().top(px((1. - t) * 6.)),
            ))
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
            Page::AutoSuggestBox => self.auto_suggest_box_samples(theme),
            Page::SelectorBar => self.selector_bar_samples(theme, cx),
            Page::Card => self.card_samples(theme),
            Page::ListView => self.list_view_samples(theme, cx),
            Page::GridView => self.grid_view_samples(theme, cx),
            Page::ItemsRepeater => self.items_repeater_samples(theme),
            Page::ScrollViewer => self.scroll_viewer_samples(theme),
            Page::InfoBadge => self.info_badge_samples(theme),
            Page::Progress => self.progress_samples(theme),
            Page::Navigation => self.navigation_samples(theme, cx),
            Page::TitleBar => self.title_bar_samples(theme),
            Page::IconButton => self.icon_button_samples(theme),
            Page::DropDown => self.drop_down_samples(theme),
            Page::MenuFlyout => self.menu_flyout_samples(theme, cx),
            Page::ContextFlyout => self.context_flyout_samples(theme, cx),
            Page::Flyout => self.flyout_samples(theme, cx),
            Page::ContentDialog => self.dialog_samples(theme, cx),
            Page::FontIcon => self.font_icon_samples(theme),
            Page::RadioButton => self.radio_button_samples(theme, cx),
            Page::ToggleButton => self.toggle_button_samples(theme, cx),
            Page::HyperlinkButton => self.hyperlink_button_samples(theme, cx),
            Page::ComboBox => self.combo_box_samples(theme, cx),
            Page::InfoBar => self.info_bar_samples(theme, cx),
            Page::ProgressRing => self.progress_ring_samples(theme),
            Page::PipsPager => self.pips_pager_samples(theme, cx),
            Page::BreadcrumbBar => self.breadcrumb_bar_samples(theme, cx),
            Page::SpinButton => self.spin_button_samples(theme, cx),
            Page::Expander => self.expander_samples(theme, cx),
            Page::PersonPicture => self.person_picture_samples(theme),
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
                Button::new("save-icon", "Guardar copia")
                    .icon("\u{E74E}")
                    .size(ButtonSize::Regular),
            )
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
                ToggleSwitch::new("animations")
                    .on(self.animations)
                    .label("Animaciones")
                    .on_change({
                        let gallery = cx.entity();
                        move |on, _, cx| {
                            motion::set_enabled(cx, on);
                            gallery.update(cx, |this, cx| {
                                this.animations = on;
                                cx.notify();
                            });
                        }
                    }),
            )
            .child(
                ToggleSwitch::new("autosave")
                    .on(self.auto_save)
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

        let composer = div()
            .flex()
            .items_center()
            .gap(px(2.))
            .w(px(360.))
            .h(px(44.))
            .px(px(6.))
            .rounded(px(22.))
            .border_1()
            .border_color(theme.line_strong)
            .bg(theme.card)
            .child(
                IconButton::new("textbox-attach", "\u{E723}", "Adjuntar")
                    .rounded(px(16.))
                    .on_click(|_, _, _| {}),
            )
            .child(div().flex_1().min_w_0().child(self.frameless.clone()))
            .child(
                IconButton::new("textbox-emoji", "\u{E76E}", "Insertar emoji")
                    .rounded(px(16.))
                    .on_click(|_, _, _| {}),
            );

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
            .child(example(
                theme,
                "Campo sin marco dentro de una píldora",
                div().flex().flex_col().gap(px(10.)).child(composer).child(
                    div().text_size(px(12.)).text_color(theme.text_muted).child(
                        "TextBox::frameless().height(…) con IconButton de radio concéntrico.",
                    ),
                ),
            ))
            .child(example(
                theme,
                "Campo multilínea",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(div().w(px(380.)).child(self.multiline.clone()))
                    .child(div().text_size(px(12.)).text_color(theme.text_muted).child(
                        "accepts_return(true) y max_height(…) permiten crecer hasta 120 px.",
                    )),
            ))
            .into_any_element()
    }

    fn auto_suggest_box_samples(&mut self, theme: &Theme) -> AnyElement {
        let status = if self.auto_suggest_text.is_empty() {
            "Sin texto todavía".to_string()
        } else {
            format!("Texto actual: {}", self.auto_suggest_text)
        };
        div()
            .child(example(
                theme,
                "Búsqueda",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(div().w(px(360.)).child(self.auto_suggest.clone()))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_muted)
                            .child(status),
                    ),
            ))
            .into_any_element()
    }

    fn list_view_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let selected = self.list_selected;
        let gallery = cx.entity().downgrade();
        let list = ListView::new("gallery-list")
            .w(px(380.))
            .h(px(240.))
            .selected(selected)
            .items([
                ListViewItem::new()
                    .leading(FontIcon::new("\u{E8BD}"))
                    .title("Chats")
                    .subtitle("12 conversaciones"),
                ListViewItem::new()
                    .leading(FontIcon::new("\u{E717}"))
                    .title("Llamadas")
                    .subtitle("3 perdidas esta semana"),
                ListViewItem::new()
                    .leading(FontIcon::new("\u{E734}"))
                    .title("Guardados")
                    .subtitle("Mensajes para volver después"),
                ListViewItem::new()
                    .leading(FontIcon::new("\u{E7B8}"))
                    .title("Archivados")
                    .subtitle("Chats fuera de la lista principal")
                    .disabled(true),
            ])
            .on_select(move |index, _, cx| {
                let _ = gallery.update(cx, |this, cx| {
                    this.list_selected = Some(index);
                    cx.notify();
                });
            });
        let status = selected
            .map(|index| format!("Seleccionado: fila {}", index + 1))
            .unwrap_or_else(|| "Sin selección".to_string());
        div()
            .child(example(
                theme,
                "Lista con selección",
                div().flex().flex_col().gap(px(10.)).child(list).child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme.text_muted)
                        .child(status),
                ),
            ))
            .into_any_element()
    }

    fn grid_view_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let selected = self.grid_selected;
        let gallery = cx.entity().downgrade();
        let emojis = [
            "😀", "😄", "😊", "😍", "😂", "🎉", "🌿", "❤️", "🔥", "👍", "✨", "✅",
        ];
        let grid = GridView::new("gallery-grid")
            .w(px(326.))
            .h(px(146.))
            .selected(selected)
            .items(emojis.iter().map(|emoji| {
                GridViewItem::new()
                    .size(px(50.))
                    .child(div().text_size(px(24.)).child(*emoji))
            }))
            .on_select(move |index, _, cx| {
                let _ = gallery.update(cx, |this, cx| {
                    this.grid_selected = Some(index);
                    cx.notify();
                });
            });
        let status = selected
            .map(|index| format!("Mosaico seleccionado: {}", emojis[index]))
            .unwrap_or_else(|| "Sin selección".to_string());
        div()
            .child(example(
                theme,
                "Cuadrícula de mosaicos",
                div().flex().flex_col().gap(px(10.)).child(grid).child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme.text_muted)
                        .child(status),
                ),
            ))
            .into_any_element()
    }

    fn items_repeater_samples(&mut self, theme: &Theme) -> AnyElement {
        let layout = UniformGridLayout::new()
            .min_item_width(px(128.))
            .min_item_height(px(80.))
            .min_column_spacing(px(12.))
            .min_row_spacing(px(12.))
            .items_stretch(ItemsStretch::Fill);
        let repeater = ItemsRepeater::new("gallery-repeater")
            .w(px(560.))
            .layout(layout)
            .items((1..=4).map(|n| {
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(px(2.))
                    .px(px(14.))
                    .rounded(px(10.))
                    .border_1()
                    .border_color(theme.line)
                    .bg(theme.card)
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("Elemento {n}")),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .text_color(theme.text_muted)
                            .child("UniformGridLayout"),
                    )
            }));
        div()
            .child(example(
                theme,
                "Repetición uniforme",
                div().flex().flex_col().gap(px(10.)).child(repeater).child(
                    div().text_size(px(12.)).text_color(theme.text_muted).child(
                        "ItemsRepeater coloca los hijos en filas con MinItemWidth y MinItemHeight.",
                    ),
                ),
            ))
            .into_any_element()
    }

    fn scroll_viewer_samples(&mut self, theme: &Theme) -> AnyElement {
        let rows = div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .children((1..=12).map(|n| {
                div()
                    .flex_none()
                    .h(px(30.))
                    .px(px(12.))
                    .rounded(px(6.))
                    .bg(theme.wash)
                    .flex()
                    .items_center()
                    .text_size(px(13.))
                    .child(format!("Fila {n}"))
            }));
        let viewer = ScrollViewer::new("gallery-scroll-demo")
            .w(px(340.))
            .h(px(190.))
            .rounded(px(10.))
            .border_1()
            .border_color(theme.line)
            .p(px(10.))
            .child(rows);
        div()
            .child(example(
                theme,
                "Viewport con scroll suave",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(viewer)
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_muted)
                            .child("ScrollViewer conserva el desplazamiento suave global y acepta un ScrollHandle."),
                    ),
            ))
            .into_any_element()
    }

    fn menu_flyout_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .child(example(
                theme,
                "Menú de acciones",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        Button::new("open-menu-flyout", "Abrir menú")
                            .variant(ButtonVariant::Accent)
                            .size(ButtonSize::Regular)
                            .on_click(cx.listener(|this, event, _, cx| {
                                this.menu_flyout_at = click_point(event);
                                this.menu_flyout_open = !this.menu_flyout_open;
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_muted)
                            .child("MenuFlyout se controla con open() y at(); las flechas recorren los elementos y Escape lo cierra."),
                    ),
            ))
            .into_any_element()
    }

    fn context_flyout_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let settings = cx.entity().downgrade();
        let about = cx.entity().downgrade();
        let target = div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(300.))
            .h(px(112.))
            .rounded(px(10.))
            .border_1()
            .border_color(theme.line_strong)
            .bg(theme.card)
            .text_size(px(13.))
            .text_color(theme.text_muted)
            .child("Haz clic derecho aquí");
        let menu = ContextFlyout::new("gallery-context-menu", target)
            .item(
                MenuFlyoutItem::new("Abrir ajustes")
                    .icon("\u{E713}")
                    .on_click(move |_, _, cx| {
                        let _ = settings.update(cx, |this, cx| {
                            this.page = Page::Settings;
                            cx.notify();
                        });
                    }),
            )
            .item(
                MenuFlyoutItem::new("Acerca de Vitral")
                    .icon("\u{E946}")
                    .on_click(move |_, _, cx| {
                        let _ = about.update(cx, |this, cx| {
                            this.page = Page::About;
                            cx.notify();
                        });
                    }),
            )
            .separator()
            .item(MenuFlyoutItem::new("Elemento deshabilitado").disabled(true));
        div()
            .child(example(
                theme,
                "Menú contextual",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(menu)
                    .child(div().text_size(px(12.)).text_color(theme.text_muted).child(
                    "ContextFlyout envuelve cualquier elemento y abre su menú con clic derecho.",
                )),
            ))
            .into_any_element()
    }

    fn flyout_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .child(example(
                theme,
                "Contenido libre",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        Button::new("open-flyout", "Abrir flyout")
                            .variant(ButtonVariant::Accent)
                            .size(ButtonSize::Regular)
                            .on_click(cx.listener(|this, event, _, cx| {
                                this.flyout_at = click_point(event);
                                this.flyout_open = true;
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_muted)
                            .child("Flyout coloca contenido arbitrario junto al punto de apertura con FlyoutPlacementMode."),
                    ),
            ))
            .into_any_element()
    }
    fn selector_bar_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let animation = self.selector_animation;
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
                SelectorBar::new(
                    "view",
                    [
                        SelectorBarItem::new("Detalles").tag("details"),
                        SelectorBarItem::new("Mosaico").tag("grid"),
                        SelectorBarItem::new("Columnas").tag("columns"),
                    ],
                )
                .selected(self.view)
                .indicator_animation(animation)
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

        let tabs = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.text_muted)
                    .child("Filtro"),
            )
            .child(
                SelectorBar::new("view-tabs", ["Todos", "No leídos", "Fijados", "Grupos"])
                    .appearance(SelectorBarAppearance::Tabs)
                    .selected(self.selector_tab)
                    .indicator_animation(animation)
                    .on_select({
                        let gallery = cx.entity();
                        move |ix, _, cx| {
                            gallery.update(cx, |this, cx| {
                                this.selector_tab = ix;
                                cx.notify();
                            });
                        }
                    }),
            );

        let animation_picker = div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.text_muted)
                    .child("Animación del indicador"),
            )
            .child(
                SelectorBar::new("selector-animation", ["Slide", "Fade"])
                    .selected(
                        if self.selector_animation == SelectionIndicatorAnimation::Slide {
                            0
                        } else {
                            1
                        },
                    )
                    .on_select({
                        let gallery = cx.entity();
                        move |ix, _, cx| {
                            gallery.update(cx, |this, cx| {
                                this.selector_animation = if ix == 0 {
                                    SelectionIndicatorAnimation::Slide
                                } else {
                                    SelectionIndicatorAnimation::Fade
                                };
                                cx.notify();
                            });
                        }
                    }),
            );

        div()
            .child(example(theme, "Animación del indicador", animation_picker))
            .child(example(theme, "Selector segmentado", view))
            .child(example(theme, "Tabs (WinUI)", tabs))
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

    fn navigation_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let open = self.demo_nav_open;
        let selected = self.demo_nav_selected;
        let placement = self.demo_nav_placement;
        let animation = self.demo_nav_animation;
        let compact = self.demo_nav_compact;

        let toggle_gallery = cx.entity();
        let mut nav = NavigationView::new("nav-demo")
            .open(open)
            .toggle_placement(placement)
            .pane_title("Navegación")
            .width(px(220.))
            .compact_width(if compact { px(56.) } else { px(48.) })
            .show_footer_when_collapsed(true)
            .indicator_animation(animation)
            .on_toggle(move |next, _, cx| {
                toggle_gallery.update(cx, |this, cx| {
                    this.demo_nav_open = next;
                    cx.notify();
                });
            });
        let items = [
            ("demo-home", "Inicio", "\u{E80F}"),
            ("demo-files", "Documentos", "\u{E8A5}"),
            ("demo-updates", "Novedades", "\u{E91B}"),
        ];
        for (index, (id, label, glyph)) in items.into_iter().enumerate() {
            let mut item = NavigationViewItem::new(id, label)
                .icon(FontIcon::new(glyph))
                .selected(selected == index)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.demo_nav_selected = index;
                    cx.notify();
                }));
            if index == 0 {
                item = item.badge("3");
            }
            nav = nav.item(item);
        }
        let settings = NavigationViewItem::new("demo-settings", "Ajustes")
            .icon(FontIcon::new("\u{E713}"))
            .selected(selected == 3)
            .on_click(cx.listener(|this, _, _, cx| {
                this.demo_nav_selected = 3;
                cx.notify();
            }));
        nav = nav.footer_item(settings);

        let page_title = match selected {
            0 => "Inicio",
            1 => "Documentos",
            2 => "Novedades",
            _ => "Ajustes",
        };
        let mut preview = div()
            .flex()
            .flex_col()
            .h(px(330.))
            .rounded(px(8.))
            .border_1()
            .border_color(theme.line)
            .overflow_hidden()
            .bg(theme.card);
        if placement == PaneTogglePlacement::TitleBar {
            preview = preview.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .h(px(44.))
                    .px(px(8.))
                    .border_b_1()
                    .border_color(theme.line)
                    .child(
                        IconButton::new("demo-titlebar-toggle", "\u{E700}", "Alternar navegación")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.demo_nav_open = !this.demo_nav_open;
                                cx.notify();
                            })),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Vista previa"),
                    ),
            );
        }
        preview = preview.child(
            div().flex().flex_1().min_h_0().child(nav).child(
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
                            .child(page_title),
                    )
                    .child(
                        div()
                            .text_size(px(13.))
                            .text_color(theme.text_muted)
                            .child("El contenido de la sección elegida aparece aquí."),
                    ),
            ),
        );

        let placement_picker = SelectorBar::new("nav-placement", ["Pane", "TitleBar"])
            .selected(if placement == PaneTogglePlacement::Pane {
                0
            } else {
                1
            })
            .on_select({
                let gallery = cx.entity();
                move |ix, _, cx| {
                    gallery.update(cx, |this, cx| {
                        this.demo_nav_placement = if ix == 0 {
                            PaneTogglePlacement::Pane
                        } else {
                            PaneTogglePlacement::TitleBar
                        };
                        cx.notify();
                    });
                }
            });
        let animation_picker = SelectorBar::new("nav-animation", ["Slide", "Fade"])
            .selected(if animation == SelectionIndicatorAnimation::Slide {
                0
            } else {
                1
            })
            .on_select({
                let gallery = cx.entity();
                move |ix, _, cx| {
                    gallery.update(cx, |this, cx| {
                        this.demo_nav_animation = if ix == 0 {
                            SelectionIndicatorAnimation::Slide
                        } else {
                            SelectionIndicatorAnimation::Fade
                        };
                        cx.notify();
                    });
                }
            });
        let compact_toggle = ToggleSwitch::new("nav-compact")
            .on(compact)
            .label("Raíl 56 px")
            .on_change({
                let gallery = cx.entity();
                move |on, _, cx| {
                    gallery.update(cx, |this, cx| {
                        this.demo_nav_compact = on;
                        cx.notify();
                    });
                }
            });
        let controls = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(14.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_muted)
                            .child("Toggle"),
                    )
                    .child(placement_picker),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(theme.text_muted)
                            .child("Indicador"),
                    )
                    .child(animation_picker),
            )
            .child(compact_toggle);

        div()
            .child(example(
                theme,
                "Panel de navegación",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(controls)
                    .child(preview),
            ))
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
            .child(IconButton::new("preview-menu", "\u{E712}", "Más opciones"));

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
            .child(IconButton::new("icon-nav", "\u{E700}", "Navegación"))
            .child(IconButton::new("icon-more", "\u{E712}", "Más opciones"))
            .child(IconButton::new("icon-save", "\u{E74E}", "Guardar"))
            .child(IconButton::new("icon-download", "\u{E896}", "Descargar"))
            .child(IconButton::new("icon-disabled", "\u{E74E}", "Guardar").disabled(true));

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

    fn dialog_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .child(example(
                theme,
                "Diálogo modal",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(
                        div()
                            .max_w(px(560.))
                            .text_size(px(13.))
                            .line_height(px(20.))
                            .text_color(theme.text_muted)
                            .child("El diálogo aparece sobre un scrim, con tarjeta elevada, botón de cierre y animación de entrada. Haz clic fuera de la tarjeta para descartarlo."),
                    )
                    .child(
                        Button::new("open-dialog", "Abrir diálogo")
                            .variant(ButtonVariant::Accent)
                            .size(ButtonSize::Regular)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.dialog_open = true;
                                cx.notify();
                            })),
                    ),
            ))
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

    fn radio_button_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let selected = self.radio;
        let gallery = cx.entity();
        let mut options = div().flex().flex_col().gap(px(8.));
        for (ix, label) in ["Compacto", "Cómodo", "Amplio"].into_iter().enumerate() {
            let gallery = gallery.clone();
            options = options.child(
                RadioButton::new(format!("density-{ix}"), label)
                    .checked(selected == ix)
                    .on_change(move |on, _, cx| {
                        if on {
                            gallery.update(cx, |this, cx| {
                                this.radio = ix;
                                cx.notify();
                            });
                        }
                    }),
            );
        }
        let disabled = RadioButton::new("density-disabled", "Deshabilitado")
            .checked(true)
            .disabled(true);
        div()
            .child(example(
                theme,
                "Opciones",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .child(options)
                    .child(div().flex().gap(px(12.)).child(disabled)),
            ))
            .into_any_element()
    }

    fn toggle_button_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let checked = self.toggle_button;
        let gallery = cx.entity();
        let row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(
                ToggleButton::new("toggle-button-demo", "Negrita")
                    .checked(checked)
                    .on_change(move |next, _, cx| {
                        gallery.update(cx, |this, cx| {
                            this.toggle_button = next;
                            cx.notify();
                        });
                    }),
            )
            .child(ToggleButton::new("toggle-button-on", "Activado").checked(true))
            .child(
                ToggleButton::new("toggle-button-disabled", "Deshabilitado")
                    .checked(true)
                    .disabled(true),
            );
        div()
            .child(example(theme, "Botones alternables", row))
            .into_any_element()
    }

    fn hyperlink_button_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let clicks = self.link_clicks;
        let gallery = cx.entity();
        let row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.))
            .child(
                HyperlinkButton::new("link-docs", "Abrir documentación").on_click(
                    move |_, _, cx| {
                        gallery.update(cx, |this, cx| {
                            this.link_clicks += 1;
                            cx.notify();
                        });
                    },
                ),
            )
            .child(HyperlinkButton::new("link-disabled", "Enlace deshabilitado").disabled(true))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.text_muted)
                    .child(format!("Clics: {clicks}")),
            );
        div()
            .child(example(theme, "Enlaces", row))
            .into_any_element()
    }

    fn combo_box_samples(&mut self, theme: &Theme, cx: &App) -> AnyElement {
        let labels = ["WinUI 3", "Fluent 2", "GPUI", "Rust"];
        let selected = self
            .combo
            .read(cx)
            .selected()
            .and_then(|index| labels.get(index))
            .copied()
            .unwrap_or("—");
        let content = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .max_w(px(320.))
            .child(self.combo.clone())
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.text_muted)
                    .child(format!("Seleccionado: {selected}")),
            );
        div()
            .child(example(theme, "Lista desplegable", content))
            .into_any_element()
    }

    fn info_bar_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let open = self.info_bar_open;
        let close_gallery = cx.entity();
        let show_gallery = cx.entity();
        let mut stack = div().flex().flex_col().gap(px(10.)).w_full();
        stack = stack
            .child(
                InfoBar::new("infobar-info", "Sugerencia")
                    .message("Puedes cambiar el tema desde la barra de título.")
                    .action(
                        Button::new("infobar-action", "Ver detalles")
                            .variant(ButtonVariant::Subtle)
                            .size(ButtonSize::Small),
                    ),
            )
            .child(
                InfoBar::new("infobar-warning", "Almacenamiento bajo")
                    .severity(InfoBarSeverity::Warning)
                    .message("Quedan menos de 500 MB libres en el disco."),
            )
            .child(
                InfoBar::new("infobar-error", "No se pudo guardar")
                    .severity(InfoBarSeverity::Error)
                    .message("Revisa la conexión e inténtalo de nuevo."),
            );
        let mut example_col = div().flex().flex_col().gap(px(12.)).w_full().child(stack);
        if open {
            example_col = example_col.child(
                InfoBar::new("infobar-success", "Proyecto guardado")
                    .severity(InfoBarSeverity::Success)
                    .message("Los cambios se sincronizaron correctamente.")
                    .on_close(move |_, cx| {
                        close_gallery.update(cx, |this, cx| {
                            this.info_bar_open = false;
                            cx.notify();
                        });
                    }),
            );
        } else {
            example_col = example_col.child(
                Button::new("infobar-restore", "Mostrar aviso")
                    .size(ButtonSize::Small)
                    .on_click(move |_, _, cx| {
                        show_gallery.update(cx, |this, cx| {
                            this.info_bar_open = true;
                            cx.notify();
                        });
                    }),
            );
        }
        div()
            .child(example(theme, "Avisos", example_col))
            .into_any_element()
    }

    fn progress_ring_samples(&mut self, theme: &Theme) -> AnyElement {
        let row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(24.))
            .child(ProgressRing::new("ring-small").size(px(24.)))
            .child(ProgressRing::new("ring-default"))
            .child(ProgressRing::new("ring-large").size(px(48.)))
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.text_muted)
                    .child("Cargando contenido…"),
            );
        div()
            .child(example(theme, "Progreso indeterminado", row))
            .into_any_element()
    }

    fn pips_pager_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let page = self.pips_page;
        let gallery = cx.entity();
        let content = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                PipsPager::new("pips-demo", 6)
                    .selected(page)
                    .on_select(move |ix, _, cx| {
                        gallery.update(cx, |this, cx| {
                            this.pips_page = ix;
                            cx.notify();
                        });
                    }),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.text_muted)
                    .child(format!("Página {} de 6", page + 1)),
            );
        div()
            .child(example(theme, "Indicador de páginas", content))
            .into_any_element()
    }

    fn breadcrumb_bar_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let path = ["Inicio", "Biblioteca", "Componentes", "BreadcrumbBar"];
        let count = (self.breadcrumb + 1).clamp(1, path.len());
        let items: Vec<SharedString> = path[..count]
            .iter()
            .map(|item| SharedString::from(*item))
            .collect();
        let click_gallery = cx.entity();
        let reset_gallery = cx.entity();
        let content = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                BreadcrumbBar::new("breadcrumb-demo", items).on_click(move |ix, _, cx| {
                    click_gallery.update(cx, |this, cx| {
                        this.breadcrumb = ix;
                        cx.notify();
                    });
                }),
            )
            .child(
                Button::new("breadcrumb-reset", "Ir al final")
                    .variant(ButtonVariant::Subtle)
                    .size(ButtonSize::Small)
                    .on_click(move |_, _, cx| {
                        reset_gallery.update(cx, |this, cx| {
                            this.breadcrumb = path.len() - 1;
                            cx.notify();
                        });
                    }),
            );
        div()
            .child(example(theme, "Ruta de navegación", content))
            .into_any_element()
    }

    fn spin_button_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let value = self.spin_value;
        let gallery = cx.entity();
        let content = div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                SpinButton::new("spin-demo", value)
                    .min(0.)
                    .max(100.)
                    .step(1.)
                    .label("Cantidad")
                    .on_change(move |next, _, cx| {
                        gallery.update(cx, |this, cx| {
                            this.spin_value = next;
                            cx.notify();
                        });
                    }),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(theme.text_muted)
                    .child(format!("Valor: {value:.0}")),
            );
        div()
            .child(example(theme, "Número con pasos", content))
            .into_any_element()
    }

    fn expander_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let open = self.expander_open;
        let gallery = cx.entity();
        let content = Expander::new("expander-demo", "Detalles avanzados")
            .open(open)
            .on_toggle(move |next, _, cx| {
                gallery.update(cx, |this, cx| {
                    this.expander_open = next;
                    cx.notify();
                });
            })
            .content(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .text_size(px(13.))
                    .text_color(theme.text_muted)
                    .child("Opciones secundarias del panel, ocultas hasta que se necesitan.")
                    .child(
                        div()
                            .flex()
                            .gap(px(8.))
                            .child(
                                Button::new("expander-action", "Aplicar")
                                    .variant(ButtonVariant::Accent)
                                    .size(ButtonSize::Small),
                            )
                            .child(
                                Button::new("expander-cancel", "Cancelar")
                                    .variant(ButtonVariant::Subtle)
                                    .size(ButtonSize::Small),
                            ),
                    ),
            );
        div()
            .child(example(theme, "Sección plegable", content))
            .into_any_element()
    }

    fn person_picture_samples(&mut self, theme: &Theme) -> AnyElement {
        let person = |avatar: PersonPicture, name: &'static str| {
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.))
                .child(avatar)
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme.text_muted)
                        .child(name),
                )
        };
        let row = div()
            .flex()
            .flex_wrap()
            .items_end()
            .gap(px(20.))
            .child(person(
                PersonPicture::new("Ada Lovelace").size(px(56.)),
                "Ada Lovelace",
            ))
            .child(person(
                PersonPicture::new("Grace Hopper")
                    .size(px(40.))
                    .badge_glyph("\u{E73E}"),
                "Grace Hopper · BadgeGlyph",
            ))
            .child(person(
                PersonPicture::new("Margaret Hamilton")
                    .size(px(48.))
                    .badge_number(3),
                "BadgeNumber 3",
            ))
            .child(person(
                PersonPicture::new("Katherine Johnson")
                    .size(px(48.))
                    .badge_number(120),
                "BadgeNumber 99+",
            ))
            .child(person(
                PersonPicture::new("Vitral").initials("VT").size(px(32.)),
                "Vitral",
            ));
        div()
            .child(example(theme, "Imágenes de persona", row))
            .into_any_element()
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *Theme::global(cx);
        // The content takes its final width at once; only the pane slides over it like a drawer,
        // so the controls grid lays out once per toggle instead of reflowing every frame.
        let motion_config = motion::MotionConfig::global(cx);
        self.advance_nav_fraction(window, !motion_config.active(cx), motion_config.base);
        let nav_target_width = if self.nav_open { 248. } else { 48. };
        let nav_animated_width = 48. + (248. - 48.) * self.nav_fraction.clamp(0., 1.);
        let mut root = div()
            .relative()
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
                        IconButton::new("nav-toggle", "\u{E700}", "Alternar navegación").on_click(
                            cx.listener(|this, _, _, cx| {
                                this.toggle_nav(cx);
                            }),
                        ),
                    )
                    .icon(app_mark(&theme))
                    .right_header(self.menu.clone()),
            )
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .absolute()
                            .left(px(nav_target_width))
                            .right_0()
                            .top_0()
                            .bottom_0()
                            .flex()
                            .flex_col()
                            .child(self.page_view(&theme, window, cx)),
                    )
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .bottom_0()
                            .w(px(nav_animated_width))
                            .bg(theme.background)
                            .overflow_hidden()
                            .child(self.navigation(&theme, cx)),
                    ),
            );
        if self.dialog_open {
            let primary = cx.entity().downgrade();
            let secondary = cx.entity().downgrade();
            let close = cx.entity().downgrade();
            root = root.child(
                ContentDialog::new("gallery-dialog", "Nuevo proyecto")
                    .open(true)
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
                        div()
                            .text_size(px(13.))
                            .line_height(px(20.))
                            .text_color(theme.text_muted)
                            .whitespace_normal()
                            .child("ContentDialog comparte el tema global, la tipografía de la app y el movimiento del sistema. El scrim descarta el diálogo al pulsar fuera."),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.))
                            .child(InfoBadge::new("Modal").variant(InfoBadgeVariant::Accent))
                            .child(InfoBadge::new("Animado").variant(InfoBadgeVariant::Success)),
                    ),
            );
        }
        if self.menu_flyout_open {
            let settings = cx.entity().downgrade();
            let about = cx.entity().downgrade();
            let close = cx.entity().downgrade();
            let menu = MenuFlyout::new("gallery-menu-flyout")
                .open(true)
                .at(self.menu_flyout_at)
                .item(
                    MenuFlyoutItem::new("Abrir ajustes")
                        .icon("\u{E713}")
                        .on_click(move |_, _, cx| {
                            let _ = settings.update(cx, |this, cx| {
                                this.menu_flyout_open = false;
                                this.page = Page::Settings;
                                cx.notify();
                            });
                        }),
                )
                .item(
                    MenuFlyoutItem::new("Acerca de Vitral")
                        .icon("\u{E946}")
                        .on_click(move |_, _, cx| {
                            let _ = about.update(cx, |this, cx| {
                                this.menu_flyout_open = false;
                                this.page = Page::About;
                                cx.notify();
                            });
                        }),
                )
                .separator()
                .item(MenuFlyoutItem::new("Cerrar menú").icon("\u{E711}"))
                .on_dismiss(move |_, cx| {
                    let _ = close.update(cx, |this, cx| {
                        this.menu_flyout_open = false;
                        cx.notify();
                    });
                });
            root = root.child(menu);
        }
        if self.flyout_open {
            let close = cx.entity().downgrade();
            let flyout = Flyout::new("gallery-flyout")
                .open(true)
                .at(self.flyout_at)
                .placement(FlyoutPlacementMode::BottomEdgeAlignedRight)
                .on_dismiss(move |_, cx| {
                    let _ = close.update(cx, |this, cx| {
                        this.flyout_open = false;
                        cx.notify();
                    });
                })
                .content(
                    div()
                        .p(px(16.))
                        .flex()
                        .flex_col()
                        .gap(px(6.))
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("Flyout"),
                        )
                        .child(
                            div()
                                .max_w(px(240.))
                                .text_size(px(12.))
                                .text_color(theme.text_muted)
                                .whitespace_normal()
                                .child(
                                    "Contenido libre anclado al botón, con cierre ligero y Escape.",
                                ),
                        ),
                );
            root = root.child(flyout);
        }
        root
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
        .focus_visible(move |style| style.shadow(vec![theme::focus_ring(theme)]))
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

/// How many 220 px minimum tiles fit in the available page width.
fn click_point(event: &ClickEvent) -> Point<Pixels> {
    match event {
        ClickEvent::Mouse(mouse) => mouse.down.position,
        ClickEvent::Keyboard(keyboard) => keyboard.bounds.bottom_right(),
        _ => point(px(0.), px(0.)),
    }
}

fn grid_columns(available: f32) -> u16 {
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
        assert_eq!(grid_columns(700. - 248. - 72.), 1);
        assert_eq!(grid_columns(1408. - 248. - 72.), 4);
        assert_eq!(grid_columns(1568. - 248. - 72.), 5);
        assert_eq!(grid_columns(700. - 48. - 72.), 2);
    }
}
