#[cfg(feature = "profiler")]
use std::time::Instant;

use gpui::{
    AnimationExt as _, AnyElement, App, Bounds, Context, Entity, FontWeight, IntoElement,
    ParentElement, Pixels, Render, Role, ScrollHandle, SharedString, Subscription, WeakEntity,
    Window, WindowBackgroundAppearance, WindowBounds, WindowOptions, div, linear_color_stop,
    linear_gradient, point, prelude::*, px, size,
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

struct GalleryNav {
    selected: Page,
    open: bool,
    gallery: WeakEntity<Gallery>,
}

impl Render for GalleryNav {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let selected_page = self.selected;
        let mut nav = NavigationView::new("app-nav")
            .open(self.open)
            .toggle_placement(PaneTogglePlacement::TitleBar)
            .show_footer_when_collapsed(true);

        for page in [Page::Home, Page::Design, Page::About] {
            nav = nav.item(nav_item(page, selected_page == page, &self.gallery));
        }

        nav = nav.item(NavigationViewItem::header("nav-controls", "Controles"));
        nav = nav.item(nav_item(
            Page::AllControls,
            selected_page == Page::AllControls,
            &self.gallery,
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
        for (group_ix, (title, pages)) in groups.into_iter().enumerate() {
            nav = nav.item(NavigationViewItem::header(
                ("gallery-nav-group", group_ix),
                title,
            ));
            for &page in pages {
                nav = nav.item(nav_item(page, selected_page == page, &self.gallery));
            }
        }

        nav.footer_item(nav_item(
            Page::Settings,
            selected_page == Page::Settings,
            &self.gallery,
        ))
    }
}

fn nav_item(page: Page, selected: bool, gallery: &WeakEntity<Gallery>) -> NavigationViewItem {
    let gallery = gallery.clone();
    NavigationViewItem::new(("gallery-nav", page.index()), page.title())
        .icon(FontIcon::new(page.icon()))
        .selected(selected)
        .on_click(move |_, _, cx| {
            let _ = gallery.update(cx, |this, cx| this.show_page(page, cx));
        })
}

// 220 keeps three columns at the expanded pane width and lets the fourth
// column join early during collapse, matching WinUI Gallery's card ratio.
const TILE_WIDTH: f32 = 220.;
const TILE_HEIGHT: f32 = 142.;

struct ControlGrid {
    gallery: WeakEntity<Gallery>,
}

impl ControlGrid {
    fn new(gallery: WeakEntity<Gallery>) -> Self {
        Self { gallery }
    }
}

impl Render for ControlGrid {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let mut grid = div().flex().flex_wrap().gap(spacing::M);
        for page in Page::CONTROLS {
            grid = grid.child(control_tile(&theme, page, &self.gallery));
        }
        grid
    }
}

struct Gallery {
    page: Page,
    nav: Entity<GalleryNav>,
    controls_grid: Entity<ControlGrid>,
    theme_combo: Entity<ComboBox>,
    backdrop_combo: Entity<ComboBox>,
    system_backdrop: WindowBackgroundAppearance,
    nav_open: bool,
    window_width: Pixels,
    theme_choice: usize,
    backdrop_choice: usize,
    _window_bounds: Subscription,
    _window_appearance: Subscription,
    menu: Entity<DropDownButton>,
    demo_menu: Entity<DropDownButton>,
    combo: Entity<ComboBox>,
    clicks: usize,
    link_clicks: usize,
    thumbnails: bool,
    radio: usize,
    toggle_button: bool,
    auto_save: bool,
    info_bar_open: bool,
    pips_page: usize,
    breadcrumb: usize,
    spin_value: f64,
    expander_open: bool,
    opacity: f32,
    gain: f32,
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
    menu_flyout_bounds: Bounds<Pixels>,
    flyout_open: bool,
    flyout_bounds: Bounds<Pixels>,
    selector_tab: usize,
    selector_animation: SelectionIndicatorAnimation,
    demo_nav_open: bool,
    demo_nav_selected: usize,
    demo_nav_mode: PaneDisplayMode,
    demo_nav_placement: PaneTogglePlacement,
    demo_nav_animation: SelectionIndicatorAnimation,
    demo_nav_compact: bool,
    dialog_open: bool,
    scroll: ScrollHandle,
    scroll_page: Page,
    #[cfg(feature = "profiler")]
    profile_next: Option<Instant>,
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
        let nav = cx.new(|_| GalleryNav {
            selected: Page::Home,
            open: true,
            gallery: gallery.clone(),
        });
        let window_width = window.bounds().size.width;
        let controls_grid = cx.new(|_| ControlGrid::new(gallery.clone()));
        let menu = cx.new(|cx| {
            let toggle_nav = gallery.clone();
            let settings = gallery.clone();
            let about = gallery;
            DropDownButton::new(cx)
                .item(
                    MenuFlyoutItem::new("Alternar navegación")
                        .accelerator("Ctrl+B")
                        .on_click(move |_, _, cx| {
                            let _ = toggle_nav.update(cx, |this, cx| {
                                this.toggle_nav(cx);
                            });
                        }),
                )
                .item(
                    MenuFlyoutItem::new("Ajustes")
                        .accelerator("Ctrl+,")
                        .on_click(move |_, _, cx| {
                            let _ = settings.update(cx, |this, cx| {
                                this.show_page(Page::Settings, cx);
                            });
                        }),
                )
                .item(MenuFlyoutSeparator)
                .item(
                    MenuFlyoutItem::new("Acerca de Vitral")
                        .accelerator("F1")
                        .on_click(move |_, _, cx| {
                            let _ = about.update(cx, |this, cx| {
                                this.show_page(Page::About, cx);
                            });
                        }),
                )
                .item(MenuFlyoutSeparator)
                .item(
                    MenuFlyoutItem::new("Salir")
                        .accelerator("Alt+F4")
                        .danger(true)
                        .on_click(|_, window, _| window.remove_window()),
                )
        });

        let demo_menu = cx.new(|cx| {
            DropDownButton::new(cx)
                .label("Abrir menú")
                .item(MenuFlyoutItem::new("Nueva ventana").accelerator("Ctrl+N"))
                .item(MenuFlyoutItem::new("Abrir carpeta").accelerator("Ctrl+O"))
                .item(MenuFlyoutSeparator)
                .item(MenuFlyoutItem::new("Propiedades").accelerator("Alt+Enter"))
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
                .on_select(move |index, window, cx| {
                    let _ = theme_gallery.update(cx, |this, cx| {
                        this.apply_theme_choice(index, window, cx);
                    });
                })
        });

        let backdrop_gallery = cx.entity().downgrade();
        let backdrop_combo = cx.new(|cx| {
            ComboBox::new(cx)
                .label("Fondo de ventana")
                .items(["Usar ajuste del sistema", "Sólido", "Mica", "Mica Alt"])
                .initial_selected(Some(1))
                .width(px(236.))
                .on_select(move |index, window, cx| {
                    let _ = backdrop_gallery.update(cx, |this, cx| {
                        this.apply_backdrop_choice(index, window, cx);
                    });
                })
        });

        let window_bounds = cx.observe_window_bounds(window, |this: &mut Self, window, cx| {
            let width = window.bounds().size.width;
            if this.window_width != width {
                this.window_width = width;
                cx.notify();
            }
        });
        let window_appearance =
            cx.observe_window_appearance(window, |this: &mut Self, window, cx| {
                if this.theme_choice == 0 {
                    this.apply_theme_choice(0, window, cx);
                } else {
                    this.sync_backdrop(window, cx);
                }
            });
        #[cfg(feature = "profiler")]
        let profile_next = if std::env::var_os("VITRAL_PROFILE").is_some() {
            window.set_debug_frame_overlay_mode(gpui::DebugFrameOverlayMode::Full);
            Some(Instant::now() + std::time::Duration::from_secs(1))
        } else {
            None
        };
        #[cfg(feature = "profiler")]
        let profile_auto = std::env::var_os("VITRAL_PROFILE_AUTO").is_some();
        #[cfg(feature = "profiler")]
        let initial_page = if profile_auto {
            Page::AllControls
        } else {
            Page::Home
        };
        #[cfg(not(feature = "profiler"))]
        let initial_page = Page::Home;

        let system_backdrop = backdrop::system_backdrop();
        let gallery = Self {
            page: initial_page,
            nav,
            controls_grid,
            theme_combo,
            nav_open: true,
            window_width,
            theme_choice: 0,
            backdrop_combo,
            backdrop_choice: 1,
            system_backdrop,
            _window_bounds: window_bounds,
            _window_appearance: window_appearance,
            menu,
            demo_menu,
            combo,
            clicks: 0,
            link_clicks: 0,
            thumbnails: true,
            radio: 0,
            toggle_button: false,
            auto_save: false,
            info_bar_open: true,
            pips_page: 1,
            breadcrumb: 2,
            spin_value: 12.,
            expander_open: true,
            opacity: 0.72,
            gain: 0.35,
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
            menu_flyout_bounds: Bounds::default(),
            flyout_open: false,
            flyout_bounds: Bounds::default(),
            selector_tab: 0,
            selector_animation: SelectionIndicatorAnimation::Slide,
            demo_nav_open: true,
            demo_nav_selected: 0,
            demo_nav_mode: PaneDisplayMode::LeftCompact,
            demo_nav_placement: PaneTogglePlacement::Pane,
            demo_nav_animation: SelectionIndicatorAnimation::Slide,
            demo_nav_compact: true,
            dialog_open: false,
            scroll: ScrollHandle::new(),
            scroll_page: Page::Home,
            #[cfg(feature = "profiler")]
            profile_next,
        };
        #[cfg(feature = "profiler")]
        if profile_auto {
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(std::time::Duration::from_millis(1200))
                        .await;
                    if this
                        .update(cx, |this, cx| {
                            this.toggle_nav(cx);
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        gallery
    }

    fn apply_theme_choice(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.theme_choice = index;
        let mode = match index {
            1 => ThemeMode::Light,
            2 => ThemeMode::Dark,
            _ => Theme::for_appearance(cx.window_appearance()).mode,
        };
        theme::set_mode(cx, mode);
        self.sync_backdrop(window, cx);
        cx.notify();
    }

    fn apply_backdrop_choice(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        self.backdrop_choice = index;
        self.sync_backdrop(window, cx);
        cx.notify();
    }

    fn resolved_backdrop(&self) -> WindowBackgroundAppearance {
        backdrop::BackdropChoice::from_index(self.backdrop_choice).appearance(self.system_backdrop)
    }

    fn sync_backdrop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if backdrop::BackdropChoice::from_index(self.backdrop_choice).follows_system() {
            self.system_backdrop = backdrop::system_backdrop();
        }
        backdrop::apply(window, self.resolved_backdrop(), Theme::global(cx).mode);
    }

    fn settings_page(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let appearance = settings_section(
            "Apariencia",
            SettingsCard::new("settings-theme")
                .title("Tema de la aplicación")
                .description("Sigue a Windows o elige el tema claro u oscuro. El cambio se aplica al instante.")
                .control(self.theme_combo.clone()),
        );
        let backdrop = settings_section(
            "Fondo de ventana",
            SettingsCard::new("settings-backdrop")
                .title("Mica")
                .description("«Usar ajuste del sistema» sigue la transparencia de Windows; Mica y Mica Alt requieren Windows 11 22H2 o posterior y desactivan ClearType.")
                .control(self.backdrop_combo.clone()),
        );
        let motion = settings_section(
            "Movimiento",
            SettingsCard::new("settings-motion")
                .title("Animaciones y transiciones")
                .description("Activa o reduce las animaciones de controles, menús y navegación.")
                .control(
                    ToggleSwitch::new("settings-animations")
                        .on(!cx.reduce_motion())
                        .accessibility_label("Animaciones y transiciones")
                        .on_change(move |on, _, cx| {
                            cx.set_reduce_motion(!on);
                        }),
                ),
        );

        div()
            .flex()
            .flex_col()
            .gap(spacing::XXL)
            .w_full()
            .child(page_header(
                theme,
                "Ajustes",
                "Apariencia y preferencias de Vitral Gallery.",
            ))
            .child(appearance)
            .child(backdrop)
            .child(motion)
            .child(
                div()
                    .text_caption()
                    .text_color(theme.text_subtle)
                    .child(format!("vitral-ui {}", env!("CARGO_PKG_VERSION"))),
            )
            .into_any_element()
    }

    fn show_page(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.menu_flyout_open = false;
        self.flyout_open = false;
        self.nav.update(cx, |nav, cx| {
            nav.selected = page;
            cx.notify();
        });
        cx.notify();
    }

    fn toggle_nav(&mut self, cx: &mut Context<Self>) {
        self.nav_open = !self.nav_open;
        let open = self.nav_open;
        self.nav.update(cx, |nav, cx| {
            nav.open = open;
            cx.notify();
        });
        cx.notify();
    }

    fn page_view(&mut self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        if self.page != self.scroll_page {
            self.scroll_page = self.page;
            self.scroll.set_offset(point(px(0.), px(0.)));
        }
        let content = match self.page {
            Page::Home => self.home_page(theme, cx),
            Page::AllControls => self.all_controls_page(theme),
            Page::Design => self.design_page(theme),
            Page::About => self.about_page(theme),
            Page::Settings => self.settings_page(theme, cx),
            page => self.control_page(page, theme, cx),
        };

        let config = motion::MotionConfig::global(cx);
        let page = div()
            .id("page")
            .w_full()
            .child(content)
            .with_animation(
                ("page-enter", self.page.index()),
                config.enter_animation(),
                |el, t| el.opacity(t).relative().top(px((1. - t) * 6.)),
            )
            .into_any_element();

        ScrollViewer::new("content")
            .handle(self.scroll.clone())
            .flex_1()
            .h_full()
            .bg(theme.layer)
            .p(spacing::XXL)
            .child(page)
    }

    fn home_page(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(spacing::XXL)
            .w_full()
            .child(welcome(theme, cx))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M)
                    .child(section_title("Controles"))
                    .child(self.controls_grid.clone()),
            )
            .into_any_element()
    }

    fn all_controls_page(&mut self, theme: &Theme) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(spacing::XXL)
            .w_full()
            .child(page_header(
                theme,
                Page::AllControls.title(),
                Page::AllControls.description(),
            ))
            .child(self.controls_grid.clone())
            .into_any_element()
    }

    fn design_page(&mut self, theme: &Theme) -> AnyElement {
        let palette = div()
            .flex()
            .flex_wrap()
            .gap(spacing::M)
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
            .gap(spacing::L)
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
            .gap(spacing::L)
            .child(radius_sample(theme, "4", px(4.)))
            .child(radius_sample(theme, "8", px(8.)))
            .child(radius_sample(theme, "12", px(12.)))
            .child(radius_sample(theme, "16", px(16.)));

        let type_scale = div()
            .flex()
            .flex_col()
            .gap(spacing::M_NUDGE)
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
            .gap(spacing::XXL)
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
                    .gap(spacing::M)
                    .child(
                        div()
                            .text_body()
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
                    .gap(spacing::M)
                    .child(div().text_body().text_color(theme.text_muted).child(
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
                    .gap(spacing::M)
                    .child(div().text_body().text_color(theme.text_muted).child(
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
                    .gap(spacing::M)
                    .child(
                        div().text_body().text_color(theme.text_muted).child(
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
            .gap(spacing::XXL)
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
                    .gap(spacing::L)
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
                    .gap(spacing::M)
                    .max_w(px(680.))
                    .text_body()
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
            .gap(spacing::XXL)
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
            .gap(spacing::S)
            .child(
                Button::new("save", "Guardar")
                    .variant(ButtonVariant::Accent)
                    .tooltip("Guardar cambios")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
            )
            .child(Button::new("cancel", "Cancelar"))
            .child(Button::new("save-icon", "Guardar copia").icon("\u{E74E}"))
            .child(Button::new("more", "Más opciones").variant(ButtonVariant::Subtle))
            .child(Button::new("delete", "Eliminar").variant(ButtonVariant::Danger))
            .child(Button::new("reset", "Restablecer").variant(ButtonVariant::DangerOutline));

        let sizes = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(spacing::S)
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
            .gap(spacing::XXL)
            .child(example(
                theme,
                "Estilos",
                div().flex().flex_col().gap(spacing::M).child(styles).child(
                    div()
                        .text_caption()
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
            .gap(spacing::S)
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
            .gap(spacing::M)
            .child(
                ToggleSwitch::new("animations")
                    .on(!cx.reduce_motion())
                    .label("Animaciones")
                    .on_change(move |on, _, cx| {
                        cx.set_reduce_motion(!on);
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
            .gap(spacing::S_NUDGE)
            .w_full()
            .max_w(px(420.))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_caption()
                    .text_color(theme.text_muted)
                    .child("Opacidad del fondo")
                    .child(div().text_color(theme.accent).child(format!("{percent}%"))),
            )
            .child(
                Slider::new("opacity", self.opacity)
                    .label("Opacidad del fondo")
                    .on_change({
                        let gallery = cx.entity();
                        move |value, _, cx| {
                            gallery.update(cx, |this, cx| {
                                this.opacity = value;
                                cx.notify();
                            });
                        }
                    }),
            );

        let gain_percent = (self.gain * 100.).round() as i32;
        let styled_slider = div()
            .flex()
            .flex_col()
            .gap(spacing::S_NUDGE)
            .w_full()
            .max_w(px(420.))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_caption()
                    .text_color(theme.text_muted)
                    .child("Ganancia (paso 0.1)")
                    .child(
                        div()
                            .text_color(theme.success)
                            .child(format!("{gain_percent}%")),
                    ),
            )
            .child(
                Slider::new("gain", self.gain)
                    .label("Ganancia")
                    .step(0.1)
                    .track_color(theme.line_strong)
                    .fill_color(theme.success)
                    .thumb_color(theme.overlay)
                    .thumb_border_color(theme.success)
                    .dot_color(theme.success)
                    .on_change({
                        let gallery = cx.entity();
                        move |value, _, cx| {
                            gallery.update(cx, |this, cx| {
                                this.gain = value;
                                cx.notify();
                            });
                        }
                    }),
            );

        div()
            .flex()
            .flex_col()
            .gap(spacing::XXL)
            .child(example(theme, "Deslizador", slider))
            .child(example(
                theme,
                "Colores y paso personalizados",
                styled_slider,
            ))
            .into_any_element()
    }

    fn text_box_samples(&mut self, theme: &Theme) -> AnyElement {
        let fields = div()
            .flex()
            .flex_wrap()
            .gap(spacing::M)
            .child(div().w(px(260.)).child(self.name.clone()))
            .child(div().w(px(260.)).child(self.search.clone()));

        let composer = div()
            .flex()
            .items_center()
            .gap(spacing::XXS)
            .w(px(360.))
            .h(px(44.))
            .px(spacing::S_NUDGE)
            .rounded(radius::PILL)
            .border_1()
            .border_color(theme.line_strong)
            .bg(theme.card)
            .child(
                IconButton::new("textbox-attach", "\u{E723}", "Adjuntar")
                    .rounded(radius::PILL)
                    .on_click(|_, _, _| {}),
            )
            .child(div().flex_1().min_w_0().child(self.frameless.clone()))
            .child(
                IconButton::new("textbox-emoji", "\u{E76E}", "Insertar emoji")
                    .rounded(radius::PILL)
                    .on_click(|_, _, _| {}),
            );

        div()
            .flex()
            .flex_col()
            .gap(spacing::XXL)
            .w_full()
            .child(example(
                theme,
                "Campos de una línea",
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M_NUDGE)
                    .child(fields)
                    .child(div().text_caption().text_color(theme.text_muted).child(
                    "Tab mueve el foco, las flechas el cursor y Ctrl+V pega desde el portapapeles.",
                )),
            ))
            .child(example(
                theme,
                "Campo sin marco dentro de una píldora",
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M_NUDGE)
                    .child(composer)
                    .child(div().text_caption().text_color(theme.text_muted).child(
                        "TextBox::frameless().height(…) con IconButton de radio concéntrico.",
                    )),
            ))
            .child(example(
                theme,
                "Campo multilínea",
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M_NUDGE)
                    .child(div().w(px(380.)).child(self.multiline.clone()))
                    .child(div().text_caption().text_color(theme.text_muted).child(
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
                    .gap(spacing::M_NUDGE)
                    .child(div().w(px(360.)).child(self.auto_suggest.clone()))
                    .child(
                        div()
                            .text_caption()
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
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M_NUDGE)
                    .child(list)
                    .child(
                        div()
                            .text_caption()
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
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M_NUDGE)
                    .child(grid)
                    .child(
                        div()
                            .text_caption()
                            .text_color(theme.text_muted)
                            .child(status),
                    ),
            ))
            .into_any_element()
    }

    fn items_repeater_samples(&mut self, theme: &Theme) -> AnyElement {
        let layout = UniformGridLayout::new()
            .min_item_width(px(170.))
            .min_item_height(px(80.))
            .min_column_spacing(px(12.))
            .min_row_spacing(px(12.));
        let columns = layout.columns_for_width(px(560.));
        let repeater = ItemsRepeater::new("gallery-repeater")
            .w(px(560.))
            .layout(layout)
            .columns(columns)
            .items((1..=5).map(|n| {
                div()
                    .size_full()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(spacing::XXS)
                    .px(spacing::L)
                    .rounded(radius::OVERLAY)
                    .border_1()
                    .border_color(theme.line)
                    .bg(theme.card)
                    .child(
                        div()
                            .text_body()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("Elemento {n}")),
                    )
                    .child(
                        div()
                            .text_caption()
                            .text_color(theme.text_muted)
                            .child(format!("{columns} columnas")),
                    )
            }));
        div()
            .child(example(
                theme,
                "Repetición uniforme",
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M_NUDGE)
                    .child(repeater)
                    .child(div().text_caption().text_color(theme.text_muted).child(
                        "columns_for_width() calcula las columnas y columns() mantiene alineada la última fila.",
                    )),
            ))
            .into_any_element()
    }

    fn scroll_viewer_samples(&mut self, theme: &Theme) -> AnyElement {
        let rows = div()
            .flex()
            .flex_col()
            .gap(spacing::S_NUDGE)
            .children((1..=12).map(|n| {
                div()
                    .flex_none()
                    .h(px(30.))
                    .px(spacing::M)
                    .rounded(radius::CONTROL)
                    .bg(theme.wash)
                    .flex()
                    .items_center()
                    .text_body()
                    .child(format!("Fila {n}"))
            }));
        let viewer = ScrollViewer::new("gallery-scroll-demo")
            .w(px(340.))
            .h(px(190.))
            .rounded(radius::OVERLAY)
            .border_1()
            .border_color(theme.line)
            .p(spacing::M_NUDGE)
            .child(rows);
        div()
            .child(example(
                theme,
                "Viewport con scroll suave",
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M_NUDGE)
                    .child(viewer)
                    .child(
                        div()
                            .text_caption()
                            .text_color(theme.text_muted)
                            .child("ScrollViewer conserva el desplazamiento suave global y acepta un ScrollHandle."),
                    ),
            ))
            .into_any_element()
    }

    fn menu_flyout_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let bounds_owner = cx.entity().downgrade();
        let trigger = div()
            .on_children_prepainted(move |bounds: Vec<Bounds<Pixels>>, _, cx| {
                if let Some(bounds) = bounds.first().copied() {
                    let _ = bounds_owner.update(cx, |this, _| this.menu_flyout_bounds = bounds);
                }
            })
            .child(
                Button::new("open-menu-flyout", "Abrir menú")
                    .variant(ButtonVariant::Accent)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.menu_flyout_open = !this.menu_flyout_open;
                        cx.notify();
                    })),
            );
        div()
            .child(example(
                theme,
                "Menú de acciones",
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M_NUDGE)
                    .child(trigger)
                    .child(
                        div()
                            .text_caption()
                            .text_color(theme.text_muted)
                            .child("MenuFlyout se controla con open() y target(); las flechas recorren los elementos. El submenú abre al pasar el cursor tras 400 ms como WinUI, o al instante con clic/Enter/Derecha; Izquierda/Escape cierran solo el submenú. accelerator() solo muestra el atajo."),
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
            .rounded(radius::OVERLAY)
            .border_1()
            .border_color(theme.line_strong)
            .bg(theme.card)
            .text_body()
            .text_color(theme.text_muted)
            .child("Haz clic derecho aquí");
        let menu = ContextFlyout::new("gallery-context-menu", target)
            .item(
                MenuFlyoutItem::new("Abrir ajustes")
                    .icon("\u{E713}")
                    .accelerator("Ctrl+,")
                    .on_click(move |_, _, cx| {
                        let _ = settings.update(cx, |this, cx| {
                            this.show_page(Page::Settings, cx);
                        });
                    }),
            )
            .item(
                MenuFlyoutItem::new("Acerca de Vitral")
                    .icon("\u{E946}")
                    .accelerator("F1")
                    .on_click(move |_, _, cx| {
                        let _ = about.update(cx, |this, cx| {
                            this.show_page(Page::About, cx);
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
                    .gap(spacing::M_NUDGE)
                    .child(menu)
                    .child(div().text_caption().text_color(theme.text_muted).child(
                    "ContextFlyout envuelve cualquier elemento y abre su menú con clic derecho.",
                )),
            ))
            .into_any_element()
    }

    fn flyout_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let bounds_owner = cx.entity().downgrade();
        let trigger = div()
            .on_children_prepainted(move |bounds: Vec<Bounds<Pixels>>, _, cx| {
                if let Some(bounds) = bounds.first().copied() {
                    let _ = bounds_owner.update(cx, |this, _| this.flyout_bounds = bounds);
                }
            })
            .child(
                Button::new("open-flyout", "Abrir flyout")
                    .variant(ButtonVariant::Accent)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.flyout_open = true;
                        cx.notify();
                    })),
            );
        div()
            .child(example(
                theme,
                "Contenido libre",
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M_NUDGE)
                    .child(trigger)
                    .child(
                        div()
                            .text_caption()
                            .text_color(theme.text_muted)
                            .child("Flyout coloca contenido arbitrario junto al elemento de apertura con FlyoutPlacementMode."),
                    ),
            ))
            .into_any_element()
    }
    fn selector_bar_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let animation = self.selector_animation;
        let view = div()
            .flex()
            .items_center()
            .gap(spacing::M)
            .child(
                div()
                    .text_caption()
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
            .gap(spacing::M)
            .child(
                div()
                    .text_caption()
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
            .gap(spacing::M)
            .child(
                div()
                    .text_caption()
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
            .flex()
            .flex_col()
            .gap(spacing::XXL)
            .w_full()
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
                    .gap(spacing::S)
                    .child(InfoBadge::new("Activo").variant(InfoBadgeVariant::Success))
                    .child(
                        div()
                            .text_body()
                            .text_color(theme.text_muted)
                            .child("12 archivos · 4 colaboradores"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(spacing::S)
                    .child(Button::new("card-open", "Abrir").variant(ButtonVariant::Accent))
                    .child(Button::new("card-share", "Compartir")),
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
            .gap(spacing::S)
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
            .gap(spacing::M)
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
            .gap(spacing::S_NUDGE)
            .w_full()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .text_caption()
                    .text_color(theme.text_muted)
                    .child("Sincronizando"),
            )
            .child(ProgressBar::indeterminate("progress-sync"));

        div()
            .flex()
            .flex_col()
            .gap(spacing::XXL)
            .w_full()
            .child(example(theme, "Progreso determinado", progress))
            .child(example(theme, "Progreso indeterminado", indeterminate))
            .into_any_element()
    }

    fn navigation_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let open = self.demo_nav_open;
        let selected = self.demo_nav_selected;
        let mode = self.demo_nav_mode;
        let placement = self.demo_nav_placement;
        let animation = self.demo_nav_animation;
        let compact = self.demo_nav_compact;

        let toggle_gallery = cx.entity();
        let mut nav = NavigationView::new("nav-demo")
            .display_mode(mode)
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
        nav = nav.item(NavigationViewItem::separator("demo-sep")).item(
            NavigationViewItem::new("demo-archive", "Archivados")
                .icon(FontIcon::new("\u{E81C}"))
                .disabled(true),
        );
        let settings = NavigationViewItem::new("demo-settings", "Ajustes")
            .icon(FontIcon::new("\u{E713}"))
            .selected(selected == 3)
            .on_click(cx.listener(|this, _, _, cx| {
                this.demo_nav_selected = 3;
                cx.notify();
            }));
        let help = NavigationViewItem::new("demo-help", "Ayuda")
            .icon(FontIcon::new("\u{E897}"))
            .selected(selected == 4)
            .on_click(cx.listener(|this, _, _, cx| {
                this.demo_nav_selected = 4;
                cx.notify();
            }));
        nav = nav.footer_item(settings).footer_item(help);

        let page_title = match selected {
            0 => "Inicio",
            1 => "Documentos",
            2 => "Novedades",
            3 => "Ajustes",
            _ => "Ayuda",
        };
        let content = div()
            .flex()
            .flex_col()
            .flex_1()
            .gap(spacing::S)
            .p(spacing::XXL)
            .child(
                div()
                    .text_body_large()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(page_title),
            )
            .child(
                div()
                    .text_body()
                    .text_color(theme.text_muted)
                    .child("El contenido de la sección elegida aparece aquí."),
            );
        let mut preview = div()
            .flex()
            .flex_col()
            .h(px(330.))
            .rounded(radius::OVERLAY)
            .border_1()
            .border_color(theme.line)
            .overflow_hidden()
            .bg(theme.card);
        let show_strip = mode == PaneDisplayMode::LeftMinimal
            || (placement == PaneTogglePlacement::TitleBar
                && !matches!(mode, PaneDisplayMode::Top | PaneDisplayMode::Left));
        if show_strip {
            preview = preview.child(
                div()
                    .flex()
                    .items_center()
                    .gap(spacing::S)
                    .h(px(44.))
                    .px(spacing::S)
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
                            .text_body()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Vista previa"),
                    ),
            );
        }
        if mode == PaneDisplayMode::Top {
            preview = preview
                .child(nav)
                .child(div().flex_1().min_h_0().child(content));
        } else {
            preview = preview.child(div().flex().flex_1().min_h_0().child(nav).child(content));
        }

        let mode_picker =
            SelectorBar::new("nav-mode", ["Left", "LeftCompact", "LeftMinimal", "Top"])
                .selected(match mode {
                    PaneDisplayMode::Left => 0,
                    PaneDisplayMode::LeftCompact => 1,
                    PaneDisplayMode::LeftMinimal => 2,
                    PaneDisplayMode::Top => 3,
                })
                .on_select({
                    let gallery = cx.entity();
                    move |ix, _, cx| {
                        gallery.update(cx, |this, cx| {
                            this.demo_nav_mode = match ix {
                                0 => PaneDisplayMode::Left,
                                1 => PaneDisplayMode::LeftCompact,
                                2 => PaneDisplayMode::LeftMinimal,
                                _ => PaneDisplayMode::Top,
                            };
                            cx.notify();
                        });
                    }
                });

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
            .gap(spacing::L)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(spacing::S)
                    .child(
                        div()
                            .text_caption()
                            .text_color(theme.text_muted)
                            .child("Modo"),
                    )
                    .child(mode_picker),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(spacing::S)
                    .child(
                        div()
                            .text_caption()
                            .text_color(theme.text_muted)
                            .child("Toggle"),
                    )
                    .child(placement_picker),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(spacing::S)
                    .child(
                        div()
                            .text_caption()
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
                    .gap(spacing::L)
                    .child(controls)
                    .child(preview),
            ))
            .into_any_element()
    }

    fn title_bar_samples(&mut self, theme: &Theme) -> AnyElement {
        let preview = div()
            .flex()
            .items_center()
            .gap(spacing::S)
            .h(px(48.))
            .px(spacing::M)
            .rounded(radius::OVERLAY)
            .border_1()
            .border_color(theme.line)
            .bg(theme.card)
            .child(BrandMark::new())
            .child(
                div()
                    .text_body()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Vitral Gallery"),
            )
            .child(
                div()
                    .text_caption()
                    .text_color(theme.text_muted)
                    .child("Vista previa"),
            )
            .child(div().flex_1())
            .child(IconButton::new("preview-menu", "\u{E712}", "Más opciones"));

        let centered_preview = div()
            .relative()
            .flex()
            .items_center()
            .h(px(48.))
            .px(spacing::M)
            .rounded(radius::OVERLAY)
            .border_1()
            .border_color(theme.line)
            .bg(theme.card)
            .child(IconButton::new("preview-back", "\u{E72B}", "Volver"))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .text_body()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Vitral Gallery"),
                    ),
            )
            .child(div().flex_1())
            .child(IconButton::new("preview-more", "\u{E712}", "Más opciones"));

        div()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::L)
                    .child(example(theme, "Barra de título", preview))
                    .child(example(theme, "Título centrado", centered_preview))
                    .child(
                        div()
                            .text_caption()
                            .text_color(theme.text_muted)
                            .child("TitleBar::centered_title(true) centra el título entre los controles izquierdos y los de la derecha."),
                    ),
            )
            .into_any_element()
    }

    fn icon_button_samples(&mut self, theme: &Theme) -> AnyElement {
        let buttons = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(spacing::S)
            .child(IconButton::new("icon-nav", "\u{E700}", "Navegación").tooltip("Navegación"))
            .child(IconButton::new("icon-more", "\u{E712}", "Más opciones").tooltip("Más opciones"))
            .child(
                IconButton::new("icon-save", "\u{E74E}", "Guardar")
                    .variant(ButtonVariant::Accent)
                    .size(px(40.))
                    .tooltip("Guardar"),
            )
            .child(
                IconButton::new("icon-download", "\u{E896}", "Descargar")
                    .variant(ButtonVariant::Standard)
                    .size(px(40.))
                    .tooltip("Descargar"),
            )
            .child(
                IconButton::new("icon-delete", "\u{E74D}", "Eliminar")
                    .variant(ButtonVariant::Danger)
                    .size(px(40.))
                    .tooltip("Eliminar"),
            )
            .child(
                IconButton::new("icon-disabled", "\u{E74E}", "Guardar")
                    .variant(ButtonVariant::Accent)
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
            .gap(spacing::M_NUDGE)
            .child(self.demo_menu.clone())
            .child(
                div()
                    .text_caption()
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
                    .gap(spacing::M_NUDGE)
                    .child(
                        div()
                            .max_w(px(560.))
                            .text_body()
                            .text_color(theme.text_muted)
                            .child("El diálogo aparece sobre un scrim, con tarjeta elevada, botón de cierre y animación de entrada. Haz clic fuera de la tarjeta para descartarlo."),
                    )
                    .child(
                        Button::new("open-dialog", "Abrir diálogo")
                            .variant(ButtonVariant::Accent)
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
            .gap(spacing::XXL)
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
        let mut options = div().flex().flex_col().gap(spacing::S);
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
                    .gap(spacing::M)
                    .child(options)
                    .child(div().flex().gap(spacing::M).child(disabled)),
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
            .gap(spacing::S)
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
            .gap(spacing::M)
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
                    .text_caption()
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
            .gap(spacing::M_NUDGE)
            .max_w(px(320.))
            .child(self.combo.clone())
            .child(
                div()
                    .text_caption()
                    .text_color(theme.text_muted)
                    .child(format!("Seleccionado: {selected}")),
            );
        div()
            .child(example(theme, "Lista desplegable", content))
            .into_any_element()
    }

    fn info_bar_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let close_gallery = cx.entity();
        let show_gallery = cx.entity();
        let mut stack = div().flex().flex_col().gap(spacing::M_NUDGE).w_full();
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
        let mut example_col = div()
            .flex()
            .flex_col()
            .gap(spacing::M)
            .w_full()
            .child(stack);
        example_col = example_col.child(
            InfoBar::new("infobar-success", "Proyecto guardado")
                .open(self.info_bar_open)
                .severity(InfoBarSeverity::Success)
                .message("Los cambios se sincronizaron correctamente.")
                .on_close(move |_, cx| {
                    close_gallery.update(cx, |this, cx| {
                        this.info_bar_open = false;
                        cx.notify();
                    });
                }),
        );
        if !self.info_bar_open {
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
            .gap(spacing::XXL)
            .child(ProgressRing::new("ring-small").size(px(24.)))
            .child(ProgressRing::new("ring-default"))
            .child(ProgressRing::new("ring-large").size(px(48.)))
            .child(
                div()
                    .text_caption()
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
            .gap(spacing::M_NUDGE)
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
                    .text_caption()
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
            .gap(spacing::M_NUDGE)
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
            .gap(spacing::M_NUDGE)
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
                    .text_caption()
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
                    .gap(spacing::S)
                    .text_body()
                    .text_color(theme.text_muted)
                    .child("Opciones secundarias del panel, ocultas hasta que se necesitan.")
                    .child(
                        div()
                            .flex()
                            .gap(spacing::S)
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
                .gap(spacing::S_NUDGE)
                .child(avatar)
                .child(
                    div()
                        .text_caption()
                        .text_color(theme.text_muted)
                        .child(name),
                )
        };
        let row = div()
            .flex()
            .flex_wrap()
            .items_end()
            .gap(spacing::XL)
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

#[cfg(feature = "profiler")]
macro_rules! profile_summary {
    ($label:expr, $hist:expr) => {{
        let histogram = &$hist;
        if histogram.len() == 0 {
            String::new()
        } else {
            format!(
                "{} p50={:.2} p95={:.2} p99={:.2} max={:.2} mean={:.2} ",
                $label,
                histogram.value_at_quantile(0.5) as f64 / 1_000_000.,
                histogram.value_at_quantile(0.95) as f64 / 1_000_000.,
                histogram.value_at_quantile(0.99) as f64 / 1_000_000.,
                histogram.max() as f64 / 1_000_000.,
                histogram.mean() / 1_000_000.,
            )
        }
    }};
}

impl Gallery {
    #[cfg(feature = "profiler")]
    fn log_profile(&mut self, window: &mut Window, cx: &App) {
        let Some(next) = self.profile_next else {
            return;
        };
        let now = Instant::now();
        if now < next {
            return;
        }
        self.profile_next = Some(now + std::time::Duration::from_secs(1));
        let frame = window.frame_duration_snapshot();
        let input = window.input_latency_snapshot();
        let refresh = window
            .refresh_interval(cx)
            .map(|duration| format!("{:.2}ms", duration.as_secs_f64() * 1000.))
            .unwrap_or_else(|| "unknown".into());
        let mut line = format!("REFRESH={refresh} ");
        line.push_str(&profile_summary!(
            "DIRTY_TO_PRESENT",
            frame.dirty_to_present_histogram
        ));
        line.push_str(&profile_summary!("DRAW", frame.draw_duration_histogram));
        line.push_str(&profile_summary!(
            "PRESENT_INTERVAL",
            frame.present_interval_histogram
        ));
        line.push_str(&profile_summary!("INPUT_LATENCY", input.latency_histogram));
        line.push_str(&format!(
            "MID_DRAW_DROPPED={} ",
            input.mid_draw_events_dropped
        ));
        for refresh_frames in &frame.by_refresh_interval {
            let refresh = refresh_frames
                .refresh_interval
                .map(|duration| format!("{:.2}ms", duration.as_secs_f64() * 1000.))
                .unwrap_or_else(|| "unknown".into());
            line.push_str(&format!(
                "| HZ={refresh} DRAWN={} ON_TIME={} LATE={} MISSED={} ",
                refresh_frames.frames_drawn,
                refresh_frames.frames_on_time,
                refresh_frames.frames_late,
                refresh_frames.missed_refreshes,
            ));
            line.push_str(&profile_summary!("WORK", refresh_frames.work));
            line.push_str(&profile_summary!("INPUT_WORK", refresh_frames.input_work));
        }
        let path = std::env::var("VITRAL_PROFILE_LOG")
            .unwrap_or_else(|_| "gallery-profile.log".to_string());
        use std::io::Write as _;
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = writeln!(file, "{line}");
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(feature = "profiler")]
        self.log_profile(_window, cx);
        let theme = *Theme::global(cx);
        let base = match self.resolved_backdrop() {
            WindowBackgroundAppearance::MicaBackdrop
            | WindowBackgroundAppearance::MicaAltBackdrop => theme.backdrop_base,
            _ => theme.background,
        };
        let mut root = div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(base)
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
                    .icon(BrandMark::new())
                    .right_header(self.menu.clone()),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .h_full()
                            .bg(base)
                            .child(self.nav.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_hidden()
                            .child(self.page_view(&theme, cx)),
                    ),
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
                        div()
                            .text_body()
                            .text_color(theme.text_muted)
                            .whitespace_normal()
                            .child("ContentDialog comparte el tema global, la tipografía de la app y el movimiento del sistema. El scrim descarta el diálogo al pulsar fuera."),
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
                        .on_click(move |_, _, cx| {
                            let _ = settings.update(cx, |this, cx| {
                                this.menu_flyout_open = false;
                                this.show_page(Page::Settings, cx);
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
                        .on_click(move |_, _, cx| {
                            let _ = about.update(cx, |this, cx| {
                                this.menu_flyout_open = false;
                                this.show_page(Page::About, cx);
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
                            div()
                                .max_w(px(240.))
                                .text_caption()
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
fn welcome(theme: &Theme, cx: &mut Context<Gallery>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(spacing::L)
        .p(spacing::XXL)
        .rounded(radius::OVERLAY)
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
                .text_title_large()
                .font_weight(FontWeight::SEMIBOLD)
                .child("Bienvenido a Vitral Gallery"),
        )
        .child(
            div()
                .max_w(px(640.))
                .text_body()
                .text_color(theme.text_muted)
                .child("Explora los controles de Vitral UI, los tokens que los sostienen y las decisiones de diseño detrás de cada estado. Todo se ejecuta con GPUI sobre Windows."),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(spacing::S)
                .child(
                    Button::new("welcome-controls", "Explorar controles")
                        .variant(ButtonVariant::Accent)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.show_page(Page::AllControls, cx);
                        })),
                )
                .child(
                    Button::new("welcome-design", "Ver fundamentos")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.show_page(Page::Design, cx);
                        })),
                ),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(spacing::S)
                .child(InfoBadge::new("Fluent 2"))
                .child(InfoBadge::new("Windows 11"))
                .child(InfoBadge::new("GPUI 0.3")),
        )
}

fn page_header(theme: &Theme, title: &'static str, description: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(spacing::S)
        .max_w(px(820.))
        .child(
            div()
                .display_font()
                .text_title()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(
            div()
                .text_body()
                .text_color(theme.text_muted)
                .child(description),
        )
}

fn section_title(title: &'static str) -> impl IntoElement {
    div()
        .text_body_large()
        .font_weight(FontWeight::SEMIBOLD)
        .child(title)
}

fn settings_section(title: &'static str, card: SettingsCard) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(spacing::S)
        .w_full()
        .child(
            div()
                .text_body()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(card)
}

fn example(theme: &Theme, title: &'static str, content: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(spacing::S)
        .w_full()
        .child(
            div()
                .text_body()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(
            div()
                .w_full()
                .p(spacing::L)
                .rounded(radius::OVERLAY)
                .border_1()
                .border_color(theme.line_strong)
                .bg(theme.card)
                .child(content),
        )
}

fn control_tile(
    theme: &Theme,
    page: Page,
    gallery: &WeakEntity<Gallery>,
) -> gpui::Stateful<gpui::Div> {
    let gallery = gallery.clone();
    div()
        .id(("tile", page.index()))
        .role(Role::Button)
        .aria_label(page.title())
        .focusable()
        .tab_stop(true)
        .focus_visible(move |style| style.shadow(vec![theme::focus_ring(theme)]))
        .flex()
        .flex_col()
        .justify_between()
        .gap(spacing::M)
        .w(px(TILE_WIDTH))
        .h(px(TILE_HEIGHT))
        .p(spacing::L)
        .rounded(radius::OVERLAY)
        .border_1()
        .border_color(theme.line)
        .bg(theme.card)
        .cursor_pointer()
        .hover(move |tile| tile.bg(theme.wash_strong).border_color(theme.line_strong))
        .on_click(move |_, _, cx| {
            let _ = gallery.update(cx, |this, cx| this.show_page(page, cx));
        })
        .child(
            div()
                .text_color(theme.accent)
                .child(FontIcon::new(page.icon()).size(px(20.))),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(spacing::XS)
                .child(
                    div()
                        .text_body()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(page.title()),
                )
                .child(
                    div()
                        .text_caption()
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
        .gap(spacing::S_NUDGE)
        .w(px(96.))
        .child(
            div()
                .size(px(44.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(radius::OVERLAY)
                .bg(theme.wash_strong)
                .child(FontIcon::new(glyph).size(px(20.))),
        )
        .child(
            div()
                .text_caption()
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
        .gap(spacing::S_NUDGE)
        .flex_1()
        .min_w(px(220.))
        .child(
            div()
                .text_caption()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.accent)
                .child(index),
        )
        .child(
            div()
                .text_body()
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(div().text_body().text_color(theme.text_muted).child(body))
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
        .gap(spacing::S_NUDGE)
        .child(
            div()
                .flex()
                .justify_between()
                .text_caption()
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
        .gap(spacing::S_NUDGE)
        .w(px(120.))
        .child(
            div()
                .h(px(48.))
                .rounded(radius::OVERLAY)
                .bg(color)
                .border_1()
                .border_color(theme.line),
        )
        .child(div().text_caption().child(name))
}

fn radius_sample(theme: &Theme, label: &'static str, radius: gpui::Pixels) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(spacing::S_NUDGE)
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
                .text_caption()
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
        .gap(spacing::M)
        .child(if display {
            sample.display_font().into_any_element()
        } else {
            sample.into_any_element()
        })
        .child(
            div()
                .text_caption()
                .text_color(theme.text_subtle)
                .child(label),
        )
}

fn light_sample(theme: &Theme, label: &'static str, color: gpui::Rgba) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(spacing::S_NUDGE)
        .w(px(150.))
        .child(
            div()
                .h(px(64.))
                .rounded(radius::OVERLAY)
                .bg(color)
                .border_1()
                .border_color(theme.line),
        )
        .child(div().text_caption().child(label))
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
