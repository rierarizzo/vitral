//! Calls screen for GreenChat.

use gpui::{AnyElement, Context, ElementId, FontWeight, ParentElement, Styled, div, px};
use vitral_ui::prelude::*;
use vitral_ui::theme::Theme;

use crate::application::controller::{GreenChat, MenuAnchor, MenuKind};
use crate::domain::model::*;
use crate::domain::time as local_time;
use crate::infrastructure::clock;
use crate::infrastructure::theme::GreenChatColors;
use crate::ui::components::avatar::avatar;
use crate::ui::components::tracked_trigger;

impl GreenChat {
    pub(crate) fn render_calls(
        &mut self,
        theme: &Theme,
        colors: &GreenChatColors,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = *theme;
        let colors = *colors;
        let notice = self.notice_bar("page-notice", cx);
        let visible = self.model.visible_calls();
        let missed_only = self.model.calls_missed_only;
        let missed_summary = self.model.missed_summary();

        let mut rows = div().flex().flex_col();
        if visible.is_empty() {
            rows =
                rows.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .p(spacing::XXL)
                        .child(EmptyState::new("Todo al día").glyph("\u{E717}").message(
                            "No tienes llamadas perdidas. Buen momento para devolver una.",
                        )),
                );
        }
        for call in visible {
            let call = call.clone();
            let row_id = format!("call-{}", call.id);
            let call_name = call.name.clone();
            let call_name2 = call.name.clone();
            let row = div()
                .flex()
                .items_center()
                .gap(spacing::L)
                .px(spacing::M)
                .py(spacing::M_NUDGE)
                .child(avatar(
                    &call.initials,
                    &call.avatar_color,
                    44.,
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
                        .child(
                            div()
                                .text_body()
                                .font_weight(FontWeight::SEMIBOLD)
                                .truncate()
                                .child(call.name.clone()),
                        )
                        .child(
                            div()
                                .text_caption()
                                .text_color(if call.direction == CallDirection::Missed {
                                    colors.missed
                                } else {
                                    theme.text_muted
                                })
                                .child(call.detail_text()),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .min_w(px(112.))
                        .items_end()
                        .child(
                            TextBlock::new(local_time::list_time(call.timestamp, clock::now_minutes())).variant(TextVariant::Caption).color(TextColor::Muted),
                        )
                        .child(
                            TextBlock::new(call.duration_text()).variant(TextVariant::Caption).color(TextColor::Subtle),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(spacing::XXS)
                        .child(
                            IconButton::new(ElementId::Name(format!("{row_id}-voice").into()), "\u{E717}", format!("Llamar a {}", call.name))
                                .tooltip(format!("Llamar a {}", call.name))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.show_notice(
                                        "Modo demo",
                                        format!("Llamada de voz simulada con {call_name}. Esta demo no se conecta a ningún servicio."),
                                        cx,
                                    );
                                })),
                        )
                        .child(
                            IconButton::new(ElementId::Name(format!("{row_id}-video").into()), "\u{E714}", format!("Videollamar a {}", call.name))
                                .tooltip(format!("Videollamar a {}", call.name))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.show_notice(
                                        "Modo demo",
                                        format!("Videollamada simulada con {call_name2}. Esta demo no se conecta a ningún servicio."),
                                        cx,
                                    );
                                })),
                        ),
                );
            rows = rows.child(row);
        }

        let new_call_button = tracked_trigger(
            cx.entity().downgrade(),
            "new-call",
            Button::new("new-call", "Nueva llamada")
                .variant(ButtonVariant::Accent)
                .on_click(cx.listener(|this, _, _, cx| {
                    let bounds = this.bounds_for("new-call");
                    this.open_menu(MenuKind::NewCall, MenuAnchor::Bounds(bounds), cx);
                })),
        );

        let calls_entity = cx.entity().downgrade();
        let content = div()
            .flex()
            .flex_col()
            .w_full()
            .max_w(px(1104.))
            .mx_auto()
            .gap(spacing::L)
            .px(spacing::XXXL)
            .pt(spacing::XXL)
            .pb(spacing::XXXL)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(spacing::L)
                    .child(
                        PageHeader::new("Llamadas")
                            .description("Tu historial reciente de llamadas de ejemplo."),
                    )
                    .child(new_call_button),
            )
            .child(notice)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(spacing::M)
                    .child(
                        SelectorBar::new("calls-filter", ["Todas", "Perdidas"])
                            .appearance(SelectorBarAppearance::Tabs)
                            .selected(if missed_only { 1 } else { 0 })
                            .on_select(move |index, _, cx| {
                                let _ = calls_entity.update(cx, |this, cx| {
                                    this.model.calls_missed_only = index == 1;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(spacing::S_NUDGE)
                            .child(div().size(px(7.)).rounded(radius::PILL).bg(colors.missed))
                            .child(
                                TextBlock::new(missed_summary)
                                    .variant(TextVariant::Caption)
                                    .color(TextColor::Muted),
                            ),
                    ),
            )
            .child(
                Border::new()
                    .surface(Surface::Card)
                    .padding(Space::None)
                    .gap(px(0.))
                    .p(spacing::S)
                    .child(rows),
            );
        self.render_page_scroll(&theme, cx, content)
    }
}
