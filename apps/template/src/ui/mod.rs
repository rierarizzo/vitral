//! Presentation layer for the template app.

use vitral_ui::prelude::*;

use crate::application::TemplateApp;
use crate::domain::TemplatePage;

impl TemplateApp {
    fn navigation(&self, cx: &mut Context<Self>) -> NavigationView {
        let nav_owner = cx.entity().downgrade();
        let mut nav = NavigationView::new("template-nav")
            .open(self.nav_open)
            .pane_title("Vitral Template")
            .on_toggle(move |open, _, cx| {
                let _ = nav_owner.update(cx, |this, cx| {
                    this.nav_open = open;
                    cx.notify();
                });
            });

        for page in [TemplatePage::Home, TemplatePage::Archive] {
            nav = nav.item(
                NavigationViewItem::new(("template-nav-item", page.index()), page.title())
                    .icon(FontIcon::new(match page {
                        TemplatePage::Home => "\u{E80F}",
                        TemplatePage::Archive => "\u{E7B8}",
                        TemplatePage::Settings => "\u{E713}",
                    }))
                    .selected(self.page == page)
                    .on_click(cx.listener(move |this, _, _, cx| this.show_page(page, cx))),
            );
        }

        nav.footer_item(
            NavigationViewItem::new("template-nav-settings", "Ajustes")
                .icon(FontIcon::new("\u{E713}"))
                .selected(self.page == TemplatePage::Settings)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.show_page(TemplatePage::Settings, cx);
                })),
        )
    }

    fn home_page(&self, cx: &mut Context<Self>) -> Page {
        let list_owner = cx.entity().downgrade();
        let list = ListView::new("template-recent")
            .selected(self.selected)
            .items([
                ListViewItem::new()
                    .leading(FontIcon::new("\u{E8A5}"))
                    .title("Notas del proyecto")
                    .subtitle("Editado hace 2 horas"),
                ListViewItem::new()
                    .leading(FontIcon::new("\u{E8FD}"))
                    .title("Presupuesto trimestral")
                    .subtitle("Editado ayer"),
                ListViewItem::new()
                    .leading(FontIcon::new("\u{E7C3}"))
                    .title("Ideas de diseño")
                    .subtitle("Editado el lunes"),
            ])
            .on_select(move |index, _, cx| {
                let _ = list_owner.update(cx, |this, cx| {
                    this.selected = Some(index);
                    cx.notify();
                });
            });

        let clear = Button::new("template-clear-selection", "Limpiar selección")
            .disabled(self.selected.is_none())
            .on_click(cx.listener(|this, _, _, cx| {
                this.selected = None;
                cx.notify();
            }));

        Page::new(("template-page", self.page.index()))
            .child(
                PageHeader::new("Inicio")
                    .description("Bosquejo de aplicación compuesto con los patrones de Vitral."),
            )
            .child(
                Section::new("Recientes")
                    .description("Un ejemplo de lista dentro de una tarjeta.")
                    .action(clear)
                    .child(Card::new().child(list)),
            )
            .child(
                Section::new("Primeros pasos")
                    .description("Copiá este archivo y reemplazá estas secciones.")
                    .child(
                        Border::new()
                            .surface(Surface::Subtle)
                            .padding(Space::L)
                            .child(
                                StackPanel::vertical()
                                    .spacing(Space::S)
                                    .child(
                                        TextBlock::new("Patrones").variant(TextVariant::BodyStrong),
                                    )
                                    .child(
                                        TextBlock::new("AppShell, Page, PageHeader, Section, SettingsGroup y EmptyState ya fijan espaciados y jerarquía.")
                                            .color(TextColor::Muted),
                                    )
                                    .child(
                                        InfoBadge::new("Vitral")
                                            .variant(InfoBadgeVariant::Accent),
                                    ),
                            ),
                    ),
            )
    }

    fn archive_page(&self, cx: &mut Context<Self>) -> Page {
        Page::new(("template-page", self.page.index()))
            .child(
                PageHeader::new("Archivados")
                    .description("Un estado vacío centrado con la acción siguiente."),
            )
            .child(
                StackPanel::vertical()
                    .spacing(Space::L)
                    .items_center()
                    .w_full()
                    .child(
                        EmptyState::new("No hay elementos archivados")
                            .glyph("\u{E7B8}")
                            .message("Cuando archives algo aparecerá aquí sin ocupar tu lista principal.")
                            .action(
                                Button::new("template-restore", "Ver recientes")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.show_page(TemplatePage::Home, cx);
                                    })),
                            ),
                    ),
            )
    }

    fn settings_page(&self, cx: &mut Context<Self>) -> Page {
        let toggle_owner = cx.entity().downgrade();
        let notifications = ToggleSwitch::new("template-notifications")
            .on(self.notifications)
            .accessibility_label("Activar notificaciones")
            .on_change(move |on, _, cx| {
                let _ = toggle_owner.update(cx, |this, cx| {
                    this.notifications = on;
                    cx.notify();
                });
            });

        Page::new(("template-page", self.page.index()))
            .child(
                PageHeader::new("Ajustes")
                    .description("Apariencia y preferencias de la aplicación."),
            )
            .child(
                SettingsGroup::new("Apariencia")
                    .child(
                        SettingsCard::new("template-theme")
                            .title("Tema de la aplicación")
                            .description("Sigue a Windows o elige el tema claro u oscuro.")
                            .control(self.theme_combo.clone()),
                    )
                    .child(
                        SettingsCard::new("template-backdrop")
                            .title("Fondo de ventana")
                            .description("Sólido o Mica cuando Windows lo admite.")
                            .control(self.backdrop_combo.clone()),
                    ),
            )
            .child(
                SettingsGroup::new("Aplicación").child(
                    SettingsCard::new("template-notify")
                        .title("Notificaciones")
                        .description("Muestra avisos cuando termina una tarea.")
                        .control(notifications),
                ),
            )
    }
}

impl Render for TemplateApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let nav = self.navigation(cx);
        let page = match self.page {
            TemplatePage::Home => self.home_page(cx),
            TemplatePage::Archive => self.archive_page(cx),
            TemplatePage::Settings => self.settings_page(cx),
        };

        AppShell::new("template-shell", "Vitral Template")
            .window_state(self.window_state)
            .subtitle(self.page.title())
            .icon(BrandMark::new())
            .nav(nav)
            .content(page)
    }
}
