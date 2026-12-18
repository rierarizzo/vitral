//! Settings screen for Blanket.

use gpui::{AnyElement, Pixels, div, prelude::*, px};
use vitral_ui::prelude::*;

use crate::application::Blanket;

pub(crate) fn settings_page(app: &Blanket) -> AnyElement {
    let general = SettingsGroup::new("General")
        .child(
            SettingsCard::new("setting-theme")
                .title("App theme")
                .description("Choose how Blanket looks on this device.")
                .control(app.theme_combo.clone()),
        )
        .child(
            SettingsCard::new("setting-backdrop")
                .title("Window background")
                .description("Follow Windows transparency settings, or choose a material.")
                .control(app.backdrop_combo.clone()),
        )
        .child(
            SettingsCard::new("setting-accent")
                .title("Accent color")
                .description("Follow the Windows accent or keep the Vitral default.")
                .control(app.accent_combo.clone()),
        );

    let about = SettingsGroup::new("About").child(
        Border::new()
            .surface(Surface::Card)
            .padding(Space::Xl)
            .flex_row()
            .items_center()
            .justify_between()
            .gap(Pixels::from(Space::L))
            .child(
                StackPanel::vertical()
                    .spacing(Space::Xs)
                    .min_w_0()
                    .child(TextBlock::new("Blanket").variant(TextVariant::BodyStrong))
                    .child(
                        TextBlock::new("Ambient sounds for focus and rest.")
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
                    ),
            )
            .child(
                StackPanel::vertical()
                    .spacing(Space::Xs)
                    .items_end()
                    .child(
                        TextBlock::new("Version")
                            .variant(TextVariant::Caption)
                            .color(TextColor::Muted),
                    )
                    .child(TextBlock::new("1.0.0.0")),
            ),
    );

    ScrollViewer::new("settings-scroll")
        .size_full()
        .child(
            div().w_full().flex().justify_center().child(
                div()
                    .w_full()
                    .max_w(px(1000.))
                    .flex()
                    .flex_col()
                    .gap(px(20.))
                    .px(px(16.))
                    .pt(px(20.))
                    .pb(px(40.))
                    .child(TextBlock::new("Settings").variant(TextVariant::Title))
                    .child(general)
                    .child(about),
            ),
        )
        .into_any_element()
}
