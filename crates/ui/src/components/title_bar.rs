//! A WinUI-style title bar for client-side window decorations.
//!
//! Left to right: an optional leading control (a pane toggle), the app icon and title
//! (with an optional subtitle), a drag area, the right header (where apps put a menu or
//! account button) and the native caption buttons. The optional `content` slot (a search
//! box, a tab strip) floats in a non-interactive overlay centered horizontally over the
//! whole bar, so clicks outside the content still reach the drag areas and caption buttons.
//!
//! Interactive parts stay siblings of the drag areas, never inside them: on Windows the
//! system asks about the topmost area under the pointer, so a drag area around a control
//! would take its clicks.

use gpui::{
    AnyElement, App, Div, ElementId, IntoElement, ParentElement, RenderOnce, Rgba, Role,
    SharedString, Stateful, Window, WindowControlArea, div, prelude::*, px,
};

use crate::components::FontIcon;
use crate::spacing;
use crate::theme::{Theme, TypeScale};

/// A custom title bar. Use it with `TitlebarOptions { appears_transparent: true, .. }`.
/// `AppShell` composes it for normal apps; use `TitleBar` directly only in a
/// custom shell.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// let _bar = TitleBar::new("main", "Notes").subtitle("Home");
/// ```
#[derive(IntoElement)]
pub struct TitleBar {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    leading: Option<AnyElement>,
    icon: Option<AnyElement>,
    content: Option<AnyElement>,
    right_header: Option<AnyElement>,
    centered_title: bool,
}

impl TitleBar {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            leading: None,
            icon: None,
            content: None,
            right_header: None,
            centered_title: false,
        }
    }

    /// A quieter line beside the title, as WinUI's `TitleBar.Subtitle`.
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// A control before the app icon, outside the drag area: a pane toggle, a back button.
    pub fn leading(mut self, leading: impl IntoElement) -> Self {
        self.leading = Some(leading.into_any_element());
        self
    }

    /// The app mark before the title, as WinUI's `TitleBar.IconSource`.
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Centered horizontally over the whole bar in the default layout: a search box,
    /// a tab strip, a status badge. The caller sets its width. With `centered_title(true)`
    /// it moves next to the right header instead.
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// The right slot before the caption buttons: a menu button, an account picture.
    pub fn right_header(mut self, right_header: impl IntoElement) -> Self {
        self.right_header = Some(right_header.into_any_element());
        self
    }

    /// Centers the title between the leading and trailing controls, as some Windows apps do.
    /// When centered, the `content` slot moves next to the right header.
    pub fn centered_title(mut self, centered: bool) -> Self {
        self.centered_title = centered;
        self
    }
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let Self {
            id,
            title,
            subtitle,
            leading,
            icon,
            content,
            right_header,
            centered_title,
        } = self;
        let has_leading = leading.is_some();

        if centered_title {
            let mut left = div().h_full().flex_1().min_w_0().flex().items_center();
            left = left.children(leading.map(|leading| {
                div()
                    .h_full()
                    .flex_none()
                    .flex()
                    .items_center()
                    .pl(spacing::S)
                    .child(leading)
            }));
            left = left.child(drag_area("title-bar-drag-leading"));
            let mut right = div().h_full().flex_1().min_w_0().flex().items_center();
            right = right.child(drag_area("title-bar-drag-trailing"));
            right = right.children(content.map(|content| {
                div()
                    .h_full()
                    .flex_none()
                    .flex()
                    .items_center()
                    .px(spacing::S)
                    .child(content)
            }));
            right = right.children(right_header.map(|right_header| {
                div()
                    .h_full()
                    .flex_none()
                    .flex()
                    .items_center()
                    .px(spacing::XS)
                    .child(right_header)
            }));
            // Captions stay inside the trailing half so both halves have equal width
            // and the title centers on the whole window.
            right = right.child(caption_controls(window, &theme));
            return div()
                .id(id)
                .w_full()
                .h(px(48.))
                .flex_none()
                .flex()
                .items_center()
                .bg(theme.surface)
                .child(left)
                .child(
                    div()
                        .h_full()
                        .flex_none()
                        .flex()
                        .items_center()
                        .px(spacing::S)
                        .window_control_area(WindowControlArea::Drag)
                        // Centered titles follow Windows Photos: no app mark, only the title.
                        .child(title_group(None, title, subtitle, &theme)),
                )
                .child(right);
        }

        let mut bar = div()
            .id(id)
            .relative()
            .w_full()
            .h(px(48.))
            .flex_none()
            .flex()
            .items_center()
            .bg(theme.surface)
            .children(leading.map(|leading| {
                div()
                    .h_full()
                    .flex_none()
                    .flex()
                    .items_center()
                    .pl(spacing::S)
                    .child(leading)
            }))
            .child(
                div()
                    .id("title-bar-drag")
                    .h_full()
                    .flex_none()
                    .flex()
                    .items_center()
                    .pl(if has_leading {
                        spacing::S_NUDGE
                    } else {
                        spacing::M
                    })
                    .pr(spacing::S)
                    .window_control_area(WindowControlArea::Drag)
                    .child(title_group(icon, title, subtitle, &theme)),
            )
            .child(drag_area("title-bar-drag-fill"));

        bar = bar.children(right_header.map(|right_header| {
            div()
                .h_full()
                .flex_none()
                .flex()
                .items_center()
                .px(spacing::XS)
                .child(right_header)
        }));

        // The overlay has no handlers or occluder of its own: only the content inside
        // it takes input, and the rest falls through to the drag areas and captions.
        if let Some(content) = content {
            bar = bar.child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .h_full()
                            .flex_none()
                            .flex()
                            .items_center()
                            .px(spacing::S)
                            .child(content),
                    ),
            );
        }

        bar.child(caption_controls(window, &theme))
    }
}

fn title_group(
    icon: Option<AnyElement>,
    title: SharedString,
    subtitle: Option<SharedString>,
    theme: &Theme,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap(spacing::S)
        .children(icon)
        .child(
            div()
                // WinUI 3 TitleBar title uses CaptionTextBlockStyle (12 px, normal).
                .text_caption()
                .text_color(theme.text)
                .child(title),
        )
        .children(subtitle.map(|subtitle| {
            div()
                .text_caption()
                .text_color(theme.text_muted)
                .child(subtitle)
        }))
}

fn drag_area(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .h_full()
        .flex_1()
        .window_control_area(WindowControlArea::Drag)
}

// Windows acts on the control areas natively (minimize, maximize/restore, close).
// shortcut: other platforms need on_click fallbacks, add them when one matters.
fn caption_controls(window: &Window, theme: &Theme) -> Div {
    let restore = window.is_maximized();
    div()
        .h_full()
        .flex_none()
        .flex()
        .items_center()
        .child(control(
            "title-bar-min",
            "Minimize",
            "\u{E921}",
            12.,
            WindowControlArea::Min,
            theme.wash,
            theme.wash_strong,
            theme.text,
            theme.text,
        ))
        .child(control(
            "title-bar-max",
            if restore { "Restore" } else { "Maximize" },
            if restore { "\u{E923}" } else { "\u{E922}" },
            11.,
            WindowControlArea::Max,
            theme.wash,
            theme.wash_strong,
            theme.text,
            theme.text,
        ))
        .child(control(
            "title-bar-close",
            "Close",
            "\u{E8BB}",
            11.,
            WindowControlArea::Close,
            theme.danger,
            theme.danger_pressed,
            theme.text,
            theme.on_danger,
        ))
}

#[allow(clippy::too_many_arguments)]
fn control(
    id: &'static str,
    label: &'static str,
    glyph: &'static str,
    glyph_size: f32,
    area: WindowControlArea,
    hover: Rgba,
    pressed: Rgba,
    text: Rgba,
    hover_text: Rgba,
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .w(px(46.))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .text_color(text)
        .hover(move |this| this.bg(hover).text_color(hover_text))
        .active(move |this| this.bg(pressed).text_color(hover_text))
        .window_control_area(area)
        .child(FontIcon::new(glyph).size(px(glyph_size)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centered_title_is_opt_in() {
        assert!(!TitleBar::new("bar", "Title").centered_title);
        let bar = TitleBar::new("bar", "Title")
            .subtitle("sub")
            .centered_title(true);
        assert!(bar.centered_title);
        assert_eq!(bar.subtitle.as_deref(), Some("sub"));
    }

    #[test]
    fn title_bar_stores_content() {
        let bar = TitleBar::new("bar", "Title").content(div());
        assert!(bar.content.is_some());
    }
}
