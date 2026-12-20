//! The app frame: root surface, title bar, optional navigation pane and content.

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Window, div,
    prelude::*,
};

use crate::components::TitleBar;
use crate::radius;
use crate::theme::{Theme, UiFont as _};
use crate::window::WindowState;

/// The root of a Vitral app: resolves the backdrop base color, paints the UI
/// font and title bar, lays out an optional navigation pane beside the content
/// layer and owns the content surface. `background()` paints a full-window
/// layer (a gradient or image) behind the transparent title bar and navigation
/// pane, showing through the content layer's translucent theme fill.
/// `title_content()` places content centered in the title bar; extra children are
/// appended after the content area (overlays).
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _shell = AppShell::new("notes-shell", "Notes")
///     .subtitle("Home")
///     .icon(BrandMark::new())
///     .content(PageHeader::new("Home"));
/// ```
#[derive(IntoElement)]
pub struct AppShell {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    icon: Option<AnyElement>,
    leading: Option<AnyElement>,
    title_content: Option<AnyElement>,
    right_header: Option<AnyElement>,
    nav: Option<AnyElement>,
    content: Option<AnyElement>,
    background: Option<AnyElement>,
    window_state: Option<WindowState>,
    children: Vec<AnyElement>,
}

impl AppShell {
    /// Creates the shell with the title bar title and its element identity.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            icon: None,
            leading: None,
            title_content: None,
            right_header: None,
            nav: None,
            content: None,
            background: None,
            window_state: None,
            children: Vec::new(),
        }
    }

    /// Uses the window's theme preference and backdrop for the root color.
    pub fn window_state(mut self, state: WindowState) -> Self {
        self.window_state = Some(state);
        self
    }

    /// The title-bar subtitle.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// The app icon shown before the title.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// A leading title-bar control, such as a navigation toggle.
    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    /// Centered title-bar content, such as a search box or status badge.
    pub fn title_content(mut self, content: impl IntoElement) -> Self {
        self.title_content = Some(content.into_any_element());
        self
    }

    /// A trailing title-bar control.
    pub fn right_header(mut self, right_header: impl IntoElement) -> Self {
        self.right_header = Some(right_header.into_any_element());
        self
    }

    /// The navigation pane (`NavigationView`) shown on the left.
    pub fn nav(mut self, nav: impl IntoElement) -> Self {
        self.nav = Some(nav.into_any_element());
        self
    }

    /// The main content area.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// A full-window layer painted over the root color and behind the title
    /// bar, navigation pane and content: a gradient, a photo or a video frame.
    ///
    /// The chrome (`theme.surface`) is already transparent, so the layer shows
    /// through it and through the translucent content layer (`theme.layer`);
    /// cards and controls stay on their own theme fills. Keep the root color as
    /// the fallback for opaque or slow-to-load layers.
    pub fn background(mut self, background: impl IntoElement) -> Self {
        self.background = Some(background.into_any_element());
        self
    }
}

impl ParentElement for AppShell {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for AppShell {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            title,
            subtitle,
            icon,
            leading,
            title_content,
            right_header,
            nav,
            content,
            background,
            window_state,
            children,
        } = self;
        let base = window_state
            .map(|state| state.base_color(&theme))
            .unwrap_or(theme.background);
        let has_nav = nav.is_some();

        let mut title_bar = TitleBar::new(id, title);
        if let Some(subtitle) = subtitle {
            title_bar = title_bar.subtitle(subtitle);
        }
        if let Some(icon) = icon {
            title_bar = title_bar.icon(icon);
        }
        if let Some(leading) = leading {
            title_bar = title_bar.leading(leading);
        }
        if let Some(title_content) = title_content {
            title_bar = title_bar.content(title_content);
        }
        if let Some(right_header) = right_header {
            title_bar = title_bar.right_header(right_header);
        }

        let mut body = div().flex().flex_1().min_h_0();
        if let Some(nav) = nav {
            body = body.child(div().flex().flex_none().h_full().child(nav));
        }
        if let Some(content) = content {
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_hidden()
                    .bg(theme.layer)
                    .when(has_nav, |content| {
                        content
                            .rounded_tl(radius::OVERLAY)
                            .border_t_1()
                            .border_l_1()
                            .border_color(theme.line)
                    })
                    .child(content),
            );
        }

        let mut root = div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(base)
            .text_color(theme.text)
            .ui_font();
        if let Some(background) = background {
            root = root.child(div().absolute().inset_0().child(background));
        }
        root.child(title_bar).child(body).children(children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_shell_stores_its_builders() {
        let state = WindowState::new(
            crate::theme::ThemePreference::System,
            crate::backdrop::BackdropChoice::Solid,
        );
        let shell = AppShell::new("app", "Demo")
            .window_state(state)
            .subtitle("Home")
            .icon(div())
            .leading(div())
            .title_content(div())
            .right_header(div())
            .nav(div())
            .content(div())
            .background(div());
        assert_eq!(shell.title.as_ref(), "Demo");
        assert_eq!(shell.subtitle.as_deref(), Some("Home"));
        assert_eq!(shell.window_state.unwrap().backdrop(), state.backdrop());
        assert!(shell.icon.is_some());
        assert!(shell.leading.is_some());
        assert!(shell.title_content.is_some());
        assert!(shell.right_header.is_some());
        assert!(shell.nav.is_some());
        assert!(shell.content.is_some());
        assert!(shell.background.is_some());
        assert!(shell.children.is_empty());
    }
}
