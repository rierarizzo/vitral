use gpui::{
    App, Bounds, Context, FontWeight, IntoElement, ParentElement, Render, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use vitral_ui::prelude::*;

struct Mirador {
    clicks: usize,
}

impl Render for Mirador {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let clicks = self.clicks;

        div()
            .flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.text)
            .ui_font()
            .child(sidebar(&theme))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .h_full()
                    .p(px(32.))
                    .gap(px(24.))
                    .child(
                        div()
                            .text_size(px(24.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Mirador"),
                    )
                    .child(
                        div()
                            .text_size(px(14.))
                            .text_color(theme.text_muted)
                            .child("Tus fotos. Nada más."),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(16.))
                            .p(px(20.))
                            .rounded(px(12.))
                            .bg(theme.card)
                            .border_1()
                            .border_color(theme.line)
                            .child(
                                div()
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("Vitral UI"),
                            )
                            .child(div().text_size(px(13.)).text_color(theme.text_muted).child(
                                "Esqueleto del design system: tokens, tema global y un botón.",
                            ))
                            .child(
                                div()
                                    .flex()
                                    .gap(px(8.))
                                    .child(
                                        Button::new("open", "Abrir carpeta")
                                            .variant(ButtonVariant::Accent)
                                            .size(ButtonSize::Regular)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.clicks += 1;
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        Button::new("settings", "Ajustes")
                                            .size(ButtonSize::Regular)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.clicks += 1;
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(theme.text_subtle)
                                    .child(format!("Clics: {clicks}")),
                            ),
                    ),
            )
    }
}

fn sidebar(theme: &Theme) -> impl IntoElement {
    div()
        .w(px(220.))
        .h_full()
        .flex()
        .flex_col()
        .p(px(12.))
        .gap(px(2.))
        .bg(theme.surface)
        .child(sidebar_item(theme, "Biblioteca", true))
        .child(sidebar_item(theme, "Favoritos", false))
        .child(sidebar_item(theme, "Recientes", false))
}

fn sidebar_item(theme: &Theme, label: &'static str, selected: bool) -> impl IntoElement {
    div()
        .h(px(32.))
        .px(px(10.))
        .flex()
        .items_center()
        .rounded(px(8.))
        .when(selected, |item| item.bg(theme.wash_strong))
        .text_size(px(14.))
        .text_color(if selected {
            theme.text
        } else {
            theme.text_muted
        })
        .child(label)
}

fn main() {
    application().run(|cx: &mut App| {
        vitral_ui::init(cx);

        let bounds = Bounds::centered(None, size(px(1040.), px(680.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Mirador".into()),
                    ..Default::default()
                }),
                window_background: gpui::WindowBackgroundAppearance::Opaque,
                ..Default::default()
            },
            |_window, cx| cx.new(|_| Mirador { clicks: 0 }),
        )
        .detach_and_log_err(cx);

        cx.activate(true);
    });
}
