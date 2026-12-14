use gpui::{
    App, Bounds, Context, FontWeight, IntoElement, ParentElement, Render, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, size,
};
use gpui_platform::application;
use vitral_ui::prelude::*;

struct Mirador {
    clicks: usize,
    nav_open: bool,
    page: usize,
}

impl Render for Mirador {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.global::<Theme>();
        let clicks = self.clicks;
        let page = match self.page {
            0 => "Biblioteca",
            1 => "Favoritos",
            _ => "Recientes",
        };
        let gallery = cx.entity();

        div()
            .flex()
            .size_full()
            .bg(theme.background)
            .text_color(theme.text)
            .ui_font()
            .child(
                NavigationView::new("mirador-nav")
                    .pane_title("Mirador")
                    .open(self.nav_open)
                    .on_toggle(move |open, _, cx| {
                        gallery.update(cx, |this, cx| {
                            this.nav_open = open;
                            cx.notify();
                        });
                    })
                    .item(
                        NavigationViewItem::new("library", "Biblioteca")
                            .icon(FontIcon::new("\u{E8F1}"))
                            .selected(self.page == 0)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.page = 0;
                                cx.notify();
                            })),
                    )
                    .item(
                        NavigationViewItem::new("favorites", "Favoritos")
                            .icon(FontIcon::new("\u{E734}"))
                            .selected(self.page == 1)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.page = 1;
                                cx.notify();
                            })),
                    )
                    .item(
                        NavigationViewItem::new("recent", "Recientes")
                            .icon(FontIcon::new("\u{E823}"))
                            .selected(self.page == 2)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.page = 2;
                                cx.notify();
                            })),
                    ),
            )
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
                            .child(format!("{page} · Tus fotos. Nada más.")),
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
            |_window, cx| {
                cx.new(|_| Mirador {
                    clicks: 0,
                    nav_open: true,
                    page: 0,
                })
            },
        )
        .detach_and_log_err(cx);

        cx.activate(true);
    });
}
