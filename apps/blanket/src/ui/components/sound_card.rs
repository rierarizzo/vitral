//! Sound card: icon, title, toggle switch and volume slider.

use gpui::{AnyElement, Context, ElementId, Rgba, div, img, prelude::*, px};
use vitral_ui::prelude::*;

use crate::application::Blanket;
use crate::domain::{Sound, volume_percent};
use crate::infrastructure::theme::{control_fill, slider_fill, slider_track};

pub(crate) fn sound_card(
    index: usize,
    sound: Sound,
    theme: &Theme,
    cx: &mut Context<Blanket>,
) -> AnyElement {
    let entity = cx.entity().downgrade();
    let toggle_entity = entity.clone();
    let toggle = ToggleSwitch::new(ElementId::named_usize("sound-toggle", index))
        .on(sound.enabled)
        .accessibility_label(format!("Turn {} on or off", sound.title))
        .on_change(move |on, _, cx| {
            let _ = toggle_entity.update(cx, |this, cx| {
                this.set_sound_enabled(index, on, cx);
            });
        });

    let slider_entity = entity;
    let slider = Slider::new(ElementId::named_usize("sound-volume", index), sound.volume)
        .label(format!("{} volume", sound.title))
        .track_color(slider_track(theme))
        .fill_color(slider_fill(theme))
        .thumb_color(theme.overlay)
        .thumb_border_color(theme.line_strong)
        .dot_color(theme.accent)
        .on_change(move |value, _, cx| {
            let _ = slider_entity.update(cx, |this, cx| {
                this.set_sound_volume(index, value, cx);
            });
        });

    let icon_box = div()
        .relative()
        .size(px(44.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(radius::OVERLAY)
        .bg(control_fill(theme))
        .when(sound.enabled, |this| {
            this.child(
                div()
                    .absolute()
                    .size_full()
                    .rounded(radius::OVERLAY)
                    .bg(Rgba {
                        a: 0.12,
                        ..theme.accent
                    }),
            )
        })
        .child(
            img(sound.icon)
                .size(px(28.))
                .opacity(if sound.enabled { 1. } else { 0.7 }),
        );

    let top_row = StackPanel::horizontal()
        .h(px(44.))
        .spacing(Space::M)
        .items_center()
        .child(icon_box)
        .child(
            TextBlock::new(sound.title)
                .variant(TextVariant::BodyStrong)
                .flex_1()
                .min_w_0()
                .truncate(),
        )
        .child(toggle);

    let volume_row = StackPanel::horizontal()
        .h(px(32.))
        .spacing(Space::S)
        .items_center()
        .child(
            div()
                .flex_none()
                .text_color(theme.text_muted)
                .child(FontIcon::new("\u{E767}").size(px(14.))),
        )
        .child(div().flex_1().min_w_0().child(slider))
        .child(
            TextBlock::new(format!("{}%", volume_percent(sound.volume)))
                .variant(TextVariant::Caption)
                .color(TextColor::Muted)
                .w(px(36.))
                .text_right(),
        );

    Border::new()
        .surface(Surface::Card)
        .border_color(if sound.enabled {
            theme.accent
        } else {
            theme.line_strong
        })
        .size_full()
        .child(top_row)
        .child(volume_row)
        .into_any_element()
}
