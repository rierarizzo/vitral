//! Gallery navigation pages and their presentation metadata.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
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
    Gradient,
}

impl Page {
    /// The samples listed under the pane's "Controles" header, in display order.
    pub const CONTROLS: [Page; 34] = [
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

    pub const BASIC_INPUT: [Page; 9] = [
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
    pub const TEXT: [Page; 4] = [
        Page::TextBox,
        Page::AutoSuggestBox,
        Page::ComboBox,
        Page::FontIcon,
    ];
    pub const STATUS: [Page; 4] = [
        Page::InfoBadge,
        Page::InfoBar,
        Page::Progress,
        Page::ProgressRing,
    ];
    pub const NAVIGATION: [Page; 5] = [
        Page::Navigation,
        Page::SelectorBar,
        Page::PipsPager,
        Page::BreadcrumbBar,
        Page::Expander,
    ];
    pub const LISTS: [Page; 4] = [
        Page::ListView,
        Page::GridView,
        Page::ItemsRepeater,
        Page::ScrollViewer,
    ];
    pub const FLYOUTS: [Page; 5] = [
        Page::DropDown,
        Page::MenuFlyout,
        Page::ContextFlyout,
        Page::Flyout,
        Page::ContentDialog,
    ];
    pub const WINDOW_LAYOUT: [Page; 3] = [Page::Card, Page::PersonPicture, Page::TitleBar];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn title(self) -> &'static str {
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
            Page::Gradient => "Fondo degradado",
        }
    }

    /// One line for a tile on the home and all-controls grids.
    pub fn summary(self) -> &'static str {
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
            Page::Gradient => "Degradado animado que sigue al álbum.",
        }
    }

    pub fn description(self) -> &'static str {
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
            Page::Gradient => {
                "Un fondo que toma los colores del álbum en reproducción y los cambia con un fundido suave."
            }
        }
    }

    pub fn icon(self) -> &'static str {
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
            Page::Gradient => "\u{E790}",
        }
    }
}
