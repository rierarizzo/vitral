//! Settings screen for GreenChat.

use gpui::{
    AnyElement, Context, FontWeight, ObjectFit, ParentElement, Styled, div, img, prelude::*, px,
};
use vitral_ui::prelude::*;
use vitral_ui::theme::Theme;

use crate::application::controller::GreenChat;
use crate::infrastructure::theme::GreenChatColors;
use crate::ui::components::avatar::avatar;
use crate::ui::components::pill::tech_tag;

impl GreenChat {
    pub(crate) fn render_settings(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *theme;
        let colors = *colors;
        let notice = self.notice_bar("page-notice", cx);
        let user = self.model.user.clone();
        let settings = self.model.settings.clone();

        let profile = Border::new()
            .surface(Surface::Card)
            .padding(Space::None)
            .gap(px(0.))
            .p(spacing::XL)
            .flex_row()
            .items_center()
            .gap(spacing::L)
            .child(avatar(
                &user.initials,
                &user.avatar_color,
                60.,
                false,
                &colors,
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(spacing::XXS)
                    .child(TextBlock::new(user.name.clone()).variant(TextVariant::BodyLarge))
                    .child(
                        TextBlock::new(user.about.clone())
                            .variant(TextVariant::Body)
                            .color(TextColor::Muted),
                    )
                    .child(
                        TextBlock::new(user.phone.clone())
                            .variant(TextVariant::Caption)
                            .color(TextColor::Subtle),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .px(spacing::M_NUDGE)
                    .py(spacing::XS)
                    .rounded(radius::PILL)
                    .bg(colors.brand_soft_bg)
                    .text_caption()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.brand_soft_fg)
                    .child("Cuenta de ejemplo"),
            );

        let appearance = div()
            .flex()
            .flex_col()
            .gap(spacing::S)
            .child(
                SettingsCard::new("setting-theme")
                    .title("Tema de la aplicación")
                    .description("Elige entre seguir a Windows, el tema claro o el oscuro. El cambio se aplica al instante.")
                    .control(self.theme_combo.clone()),
            )
            .child(
                SettingsCard::new("setting-backdrop")
                    .title("Fondo de ventana")
                    .description("Sigue la transparencia de Windows; Mica requiere Windows 11 22H2+.")
                    .control(self.backdrop_combo.clone()),
            )
            .child(
                SettingsCard::new("setting-accent")
                    .title("Jade de GreenChat")
                    .description("El acento de la app: botones, selección, interruptores e insignias comparten este color.")
                    .icon(
                        div()
                            .size(px(36.))
                            .rounded(radius::PILL)
                            .bg(theme.accent),
                    ),
            );

        let privacy_entity = cx.entity().downgrade();
        let privacy = StackPanel::vertical()
            .spacing(Space::S)
            .child(
                SettingsCard::new("toggle-receipts")
                    .title("Confirmaciones de lectura")
                    .description("Muestra el doble check en tus mensajes cuando se han leído.")
                    .control(
                        ToggleSwitch::new("toggle-receipts-toggle")
                            .label("Confirmaciones de lectura")
                            .on(settings.read_receipts_enabled)
                            .on_change(move |on, _, cx| {
                                let _ = privacy_entity.update(cx, |this, cx| {
                                    this.model.settings.read_receipts_enabled = on;
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .child(
                TextBlock::new(
                    "Las preferencias se aplican solo durante esta sesión de demostración.",
                )
                .variant(TextVariant::Caption)
                .color(TextColor::Subtle),
            );

        let demo_data = SettingsCard::new("setting-reset")
            .title("Volver a las conversaciones iniciales")
            .description("Restablece chats, mensajes, filtros y archivados. No cambia el tema ni estas preferencias.")
            .control(
                Button::new("reset-demo", "Restablecer chats de ejemplo")
                    .on_click(cx.listener(|this, _, _, cx| this.reset_demo(cx))),
            );

        let about = Border::new().surface(Surface::Card).padding(Space::None).gap(px(0.))
            .p(spacing::XL)
            .flex_row()
            .items_start()
            .gap(spacing::L)
            .child(
                div()
                    .flex_none()
                    .size(px(56.))
                    .rounded(radius::OVERLAY)
                    .overflow_hidden()
                    .child(img("AppIcon.png").size_full().object_fit(ObjectFit::Cover)),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(spacing::S_NUDGE)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(spacing::M_NUDGE)
                            .child(
                                div()
                                    .text_body_large()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("GreenChat"),
                            )
                            .child(
                                div()
                                    .px(spacing::S)
                                    .py(spacing::XXS)
                                    .rounded(radius::PILL)
                                    .bg(theme.wash_strong)
                                    .text_caption()
                                    .text_color(theme.text_muted)
                                    .child("Versión 1.0.0 · Demo UI"),
                            ),
                    )
                    .child(
                        TextBlock::new("Un cliente de mensajería de demostración con la calma de Fluent Design. Todo lo que ves son datos de ejemplo: no se conecta a WhatsApp ni a ningún servicio externo.").variant(TextVariant::Body).color(TextColor::Muted).whitespace_normal(),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(spacing::S)
                            .child(tech_tag("Vitral", &colors))
                            .child(tech_tag("Fluent Design", &colors))
                            .child(tech_tag("Rust · GPUI", &colors)),
                    ),
            );

        let content = div()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(984.))
            .mx_auto()
            .gap(spacing::L)
            .px(spacing::XXXL)
            .pt(spacing::XXL)
            .pb(spacing::XXXL)
            .child(
                PageHeader::new("Ajustes")
                    .description("Personaliza la apariencia y las preferencias de esta demo."),
            )
            .child(notice)
            .child(profile)
            .child(SettingsGroup::new("Apariencia").child(appearance))
            .child(SettingsGroup::new("Privacidad").child(privacy))
            .child(SettingsGroup::new("Datos de ejemplo").child(demo_data))
            .child(SettingsGroup::new("Acerca de GreenChat").child(about));
        self.render_page_scroll(&theme, cx, content)
    }
}
