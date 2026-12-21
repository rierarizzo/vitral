//! Render methods for every Gallery screen and sample page.

use gpui::{
    AnyElement, App, Context, FontWeight, IntoElement, ParentElement, SharedString, Styled, div,
    point, px,
};
use vitral_ui::patterns::Page as ContentPage;
use vitral_ui::prelude::*;
use vitral_ui::theme::{self, Theme};

use crate::application::Gallery;
use crate::domain::Page;
use crate::ui::components::{
    ALBUM_GRADIENTS, control_grid, icon_tile, light_sample, principle, progress_row, radius_sample,
    swatch, type_row,
};
use crate::ui::patterns::{example, welcome};

impl Gallery {
    fn settings_page(&mut self, _theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let appearance = SettingsGroup::new("Apariencia").child(
            SettingsCard::new("settings-theme")
                .title("Tema de la aplicación")
                .description("Sigue a Windows o elige el tema claro u oscuro. El cambio se aplica al instante.")
                .control(self.theme_combo.clone()),
        );
        let backdrop = SettingsGroup::new("Fondo de ventana")
            .child(
                SettingsCard::new("settings-backdrop")
                    .title("Mica")
                    .description("«Usar ajuste del sistema» sigue la transparencia de Windows; Mica y Mica Alt requieren Windows 11 22H2 o posterior y desactivan ClearType.")
                    .control(self.backdrop_combo.clone()),
            )
            .child(
                SettingsCard::new("settings-gradient")
                    .title("Gradiente ambiental")
                    .description("Muestra el fondo degradado en toda la app. Se recuerda entre sesiones.")
                    .control(
                        ToggleSwitch::new("settings-gradient-toggle")
                            .on(self.gradient_enabled)
                            .accessibility_label("Gradiente ambiental")
                            .on_change({
                                let gallery = cx.entity();
                                move |on, window, cx| {
                                    gallery.update(cx, |this, cx| {
                                        this.set_gradient_enabled(on, window, cx);
                                    });
                                }
                            }),
                    ),
            );
        let motion = SettingsGroup::new("Movimiento").child(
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
            .child(
                PageHeader::new("Ajustes")
                    .description("Apariencia y preferencias de Vitral Gallery."),
            )
            .child(appearance)
            .child(backdrop)
            .child(motion)
            .child(
                TextBlock::new(format!("vitral-ui {}", env!("CARGO_PKG_VERSION")))
                    .variant(TextVariant::Caption)
                    .color(TextColor::Subtle),
            )
            .into_any_element()
    }

    pub(crate) fn page_view(
        &mut self,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        if self.page != self.scroll_page {
            self.scroll_page = self.page;
            self.scroll.set_offset(point(px(0.), px(0.)));
        }
        let content = match self.page {
            Page::Home => self.home_page(theme, cx),
            Page::AllControls => self.all_controls_page(theme, cx),
            Page::Design => self.design_page(theme),
            Page::Gradient => self.gradient_page(theme, cx),
            Page::About => self.about_page(theme),
            Page::Settings => self.settings_page(theme, cx),
            page => self.control_page(page, theme, cx),
        };

        ContentPage::new(("content", self.page.index()))
            .scroll(self.scroll.clone())
            .child(content)
    }

    fn home_page(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(spacing::XXL)
            .w_full()
            .child(welcome(theme, cx))
            .child(Section::new("Controles").child(control_grid(theme, cx.entity().downgrade())))
            .into_any_element()
    }

    fn all_controls_page(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(spacing::XXL)
            .w_full()
            .child(
                PageHeader::new(Page::AllControls.title())
                    .description(Page::AllControls.description()),
            )
            .child(control_grid(theme, cx.entity().downgrade()))
            .into_any_element()
    }

    fn set_gradient_palette(&mut self, index: usize, cx: &mut Context<Self>) {
        if index == self.gradient_palette || index >= ALBUM_GRADIENTS.len() {
            return;
        }
        self.gradient_palette = index;
        cx.notify();
    }

    fn gradient_page(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let album = &ALBUM_GRADIENTS[self.gradient_palette];
        let picker = SelectorBar::new(
            "gradient-album",
            ALBUM_GRADIENTS.iter().map(|album| album.name),
        )
        .selected(self.gradient_palette)
        .on_select({
            let gallery = cx.entity();
            move |index, _, cx| {
                gallery.update(cx, |this, cx| this.set_gradient_palette(index, cx));
            }
        });
        div()
            .flex()
            .flex_col()
            .gap(spacing::XXL)
            .w_full()
            .child(
                PageHeader::new(Page::Gradient.title()).description(Page::Gradient.description()),
            )
            .child(example(
                theme,
                "Fondo de ventana",
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M)
                    .max_w(px(420.))
                    .child(
                        TextBlock::new("Álbum")
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
                    )
                    .child(picker)
                    .child(
                        Card::new()
                            .title(album.name)
                            .description(album.artist)
                            .child(
                                TextBlock::new(
                                    "El fondo llena la ventana y cambia con un fundido suave.",
                                )
                                .variant(TextVariant::Caption)
                                .color(TextColor::Muted)
                                .whitespace_normal(),
                            ),
                    ),
            ))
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
            .child(PageHeader::new(Page::Design.title()).description(Page::Design.description()))
            .child(example(
                theme,
                "Paleta",
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M)
                    .child(
                        TextBlock::new("Los colores semánticos que leen los componentes.").variant(TextVariant::Body).color(TextColor::Muted),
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
                    .child(TextBlock::new(
                        "El cobre conduce la acción; el turquesa solo aparece como reflejo.",
                    ).variant(TextVariant::Body).color(TextColor::Muted))
                    .child(light),
            ))
            .child(example(
                theme,
                "Radios",
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M)
                    .child(TextBlock::new(
                        "De los controles a las superficies: una jerarquía corta y consistente.",
                    ).variant(TextVariant::Body).color(TextColor::Muted))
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
                        TextBlock::new(
                            "Segoe UI Variable Display para titulares y Text para la interfaz.",
                        ).variant(TextVariant::Body).color(TextColor::Muted),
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
            .child(PageHeader::new(Page::About.title()).description(Page::About.description()))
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
            .child(PageHeader::new(page.title()).description(page.description()))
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
            Page::IconButton => self.icon_button_samples(theme, cx),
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
                    TextBlock::new(format!("Clics en Guardar: {}", self.clicks))
                        .variant(TextVariant::Caption)
                        .color(TextColor::Subtle),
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

        let media_slider = div()
            .flex()
            .flex_col()
            .gap(spacing::S_NUDGE)
            .w_full()
            .max_w(px(420.))
            .child(
                Slider::new("media-volume", self.gain)
                    .appearance(SliderAppearance::Media)
                    .label("Volumen")
                    .step(0.05)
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
            .child(example(theme, "Aspecto Media", media_slider))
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
                    .child(TextBlock::new(
                    "Tab mueve el foco, las flechas el cursor y Ctrl+V pega desde el portapapeles.",
                ).variant(TextVariant::Caption).color(TextColor::Muted)),
            ))
            .child(example(
                theme,
                "Campo sin marco dentro de una píldora",
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M_NUDGE)
                    .child(composer)
                    .child(TextBlock::new(
                        "TextBox::frameless().height(…) con IconButton de radio concéntrico.",
                    ).variant(TextVariant::Caption).color(TextColor::Muted)),
            ))
            .child(example(
                theme,
                "Campo multilínea",
                div()
                    .flex()
                    .flex_col()
                    .gap(spacing::M_NUDGE)
                    .child(div().w(px(380.)).child(self.multiline.clone()))
                    .child(TextBlock::new(
                        "accepts_return(true) y max_height(…) permiten crecer hasta 120 px.",
                    ).variant(TextVariant::Caption).color(TextColor::Muted)),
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
                        TextBlock::new(status)
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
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
                        TextBlock::new(status)
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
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
                    .accessibility_label(format!("Emoji {emoji}"))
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
                        TextBlock::new(status)
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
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
                        TextBlock::new(format!("{columns} columnas"))
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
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
                    .child(TextBlock::new(
                        "columns_for_width() calcula las columnas y columns() mantiene alineada la última fila.",
                    ).variant(TextVariant::Caption).color(TextColor::Muted)),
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
                        TextBlock::new("ScrollViewer conserva el desplazamiento suave global y acepta un ScrollHandle.").variant(TextVariant::Caption).color(TextColor::Muted),
                    ),
            ))
            .into_any_element()
    }

    fn menu_flyout_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let bounds_owner = cx.entity().downgrade();
        let trigger = BoundsTracker::new(move |bounds, _, cx| {
            let _ = bounds_owner.update(cx, |this, _| this.menu_flyout_bounds = bounds);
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
                        TextBlock::new("MenuFlyout se controla con open() y target(); las flechas recorren los elementos. El submenú abre al pasar el cursor tras 400 ms como WinUI, o al instante con clic/Enter/Derecha; Izquierda/Escape cierran solo el submenú. accelerator() solo muestra el atajo.").variant(TextVariant::Caption).color(TextColor::Muted),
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
                    .on_click(move |_, window, cx| {
                        let _ = settings.update(cx, |this, cx| {
                            this.show_page(Page::Settings, window, cx);
                        });
                    }),
            )
            .item(
                MenuFlyoutItem::new("Acerca de Vitral")
                    .icon("\u{E946}")
                    .accelerator("F1")
                    .on_click(move |_, window, cx| {
                        let _ = about.update(cx, |this, cx| {
                            this.show_page(Page::About, window, cx);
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
                    .child(TextBlock::new(
                    "ContextFlyout envuelve cualquier elemento y abre su menú con clic derecho.",
                ).variant(TextVariant::Caption).color(TextColor::Muted)),
            ))
            .into_any_element()
    }

    fn flyout_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let bounds_owner = cx.entity().downgrade();
        let trigger = BoundsTracker::new(move |bounds, _, cx| {
            let _ = bounds_owner.update(cx, |this, _| this.flyout_bounds = bounds);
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
                        TextBlock::new("Flyout coloca contenido arbitrario junto al elemento de apertura con FlyoutPlacementMode.").variant(TextVariant::Caption).color(TextColor::Muted),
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
                TextBlock::new("Vista")
                    .variant(TextVariant::Caption)
                    .color(TextColor::Muted),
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
                TextBlock::new("Filtro")
                    .variant(TextVariant::Caption)
                    .color(TextColor::Muted),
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
                TextBlock::new("Animación del indicador")
                    .variant(TextVariant::Caption)
                    .color(TextColor::Muted),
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
                        TextBlock::new("12 archivos · 4 colaboradores")
                            .variant(TextVariant::Body)
                            .color(TextColor::Muted),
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
        let actions = self.demo_nav_actions;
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
            if index == 1 {
                item = item.trailing_action(
                    IconButton::new("demo-nav-add", "\u{E710}", "Añadir a Documentos")
                        .tooltip("Añadir")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.demo_nav_actions += 1;
                            cx.notify();
                        })),
                );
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
                TextBlock::new("El contenido de la sección elegida aparece aquí.")
                    .variant(TextVariant::Body)
                    .color(TextColor::Muted),
            )
            .child(
                TextBlock::new(format!("Acciones de la fila: {actions}"))
                    .variant(TextVariant::Caption)
                    .color(TextColor::Muted),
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
                        TextBlock::new("Modo")
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
                    )
                    .child(mode_picker),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(spacing::S)
                    .child(
                        TextBlock::new("Toggle")
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
                    )
                    .child(placement_picker),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(spacing::S)
                    .child(
                        TextBlock::new("Indicador")
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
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
                TextBlock::new("Vista previa")
                    .variant(TextVariant::Caption)
                    .color(TextColor::Muted),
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
                        TextBlock::new("TitleBar::centered_title(true) centra el título entre los controles izquierdos y los de la derecha.").variant(TextVariant::Caption).color(TextColor::Muted),
                    ),
            )
            .into_any_element()
    }

    fn icon_button_samples(&mut self, theme: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let checked = self.icon_toggle;
        let favorite = self.icon_toggle_ghost;
        let gallery = cx.entity();
        let ghost_gallery = cx.entity();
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
            )
            .child(
                IconToggleButton::new("icon-toggle-play", "\u{E768}", "Reproducción")
                    .checked(checked)
                    .tooltip("Reproducción")
                    .on_change(move |next, _, cx| {
                        gallery.update(cx, |this, cx| {
                            this.icon_toggle = next;
                            cx.notify();
                        });
                    }),
            )
            .child(
                IconToggleButton::new("icon-toggle-ghost", "\u{E734}", "Favorito")
                    .appearance(IconToggleButtonAppearance::Ghost)
                    .checked(favorite)
                    .tooltip("Favorito")
                    .on_change(move |next, _, cx| {
                        ghost_gallery.update(cx, |this, cx| {
                            this.icon_toggle_ghost = next;
                            cx.notify();
                        });
                    }),
            )
            .child(
                IconToggleButton::new("icon-toggle-disabled", "\u{E8EE}", "Repetir")
                    .checked(true)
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
                TextBlock::new("El menú se ancla al botón y se cierra con Escape o un clic fuera.")
                    .variant(TextVariant::Caption)
                    .color(TextColor::Muted),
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
                        TextBlock::new("El diálogo aparece sobre un scrim, con tarjeta elevada, botón de cierre y animación de entrada. Haz clic fuera de la tarjeta para descartarlo.").variant(TextVariant::Body).color(TextColor::Muted).max_w(px(560.)),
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
                TextBlock::new(format!("Clics: {clicks}"))
                    .variant(TextVariant::Caption)
                    .color(TextColor::Muted),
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
                TextBlock::new(format!("Seleccionado: {selected}"))
                    .variant(TextVariant::Caption)
                    .color(TextColor::Muted),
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
                TextBlock::new("Cargando contenido…")
                    .variant(TextVariant::Caption)
                    .color(TextColor::Muted),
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
                TextBlock::new(format!("Página {} de 6", page + 1))
                    .variant(TextVariant::Caption)
                    .color(TextColor::Muted),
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
                TextBlock::new(format!("Valor: {value:.0}"))
                    .variant(TextVariant::Caption)
                    .color(TextColor::Muted),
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
                    TextBlock::new(name)
                        .variant(TextVariant::Caption)
                        .color(TextColor::Muted),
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
