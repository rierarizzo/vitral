//! Selectable status update card with gradient or photo artwork.

use gpui::{
    AnyElement, Context, FontWeight, IntoElement, ObjectFit, ParentElement, Role, Styled, div, img,
    linear_color_stop, linear_gradient, prelude::*, px, rgb, rgba,
};
use vitral_ui::prelude::*;
use vitral_ui::theme::{self as vitral_theme, Theme};

use crate::application::controller::GreenChat;
use crate::domain::model::{StatusKind, StatusUpdate};
use crate::infrastructure::theme::GreenChatColors;
use crate::ui::components::avatar::avatar;

pub(crate) fn render_status_card(
    update: &StatusUpdate,
    theme: &Theme,
    colors: &GreenChatColors,
    cx: &mut Context<GreenChat>,
) -> AnyElement {
    let theme = *theme;
    let colors = *colors;
    let is_photo = update.kind == StatusKind::Photo;
    let card_id = format!("status-card-{}", update.id);
    let update_id = update.id.clone();
    let label = format!("Ver estado de {}", update.author_name);

    let mut bg_layer = div().absolute().inset_0();
    if is_photo {
        if let Some(path) = &update.image_path {
            bg_layer = bg_layer.child(img(path.clone()).size_full().object_fit(ObjectFit::Cover));
        }
        bg_layer = bg_layer.child(div().absolute().inset_0().bg(linear_gradient(
            180.,
            linear_color_stop(rgba(0x00000000), 0.25),
            linear_color_stop(rgba(0x0a1412d9), 1.),
        )));
    } else {
        bg_layer = bg_layer
            .bg(linear_gradient(
                135.,
                linear_color_stop(rgb(0x147d6a), 0.),
                linear_color_stop(rgb(0x082f2a), 1.),
            ))
            .child(
                div()
                    .absolute()
                    .left(px(16.))
                    .top(px(0.))
                    .font_family("Georgia")
                    .text_size(px(84.))
                    .text_color(rgba(0xfff7e933))
                    .child("“"),
            );
    }

    let ring_color = if update.is_seen {
        colors.status_ring_seen
    } else {
        rgb(0xfff7e9)
    };
    let top_avatar = div()
        .flex_none()
        .size(px(45.))
        .rounded(radius::PILL)
        .border_2()
        .border_color(ring_color)
        .flex()
        .items_center()
        .justify_center()
        .child(avatar(
            &update.initials,
            &update.avatar_color,
            35.,
            false,
            &colors,
        ));

    let mut body = div()
        .relative()
        .flex()
        .flex_col()
        .size_full()
        .min_w_0()
        .p(spacing::L)
        .child(top_avatar);
    if is_photo {
        body = body.child(div().flex_1()).child(
            div()
                .flex()
                .flex_col()
                .gap(spacing::S)
                .px(spacing::XXS)
                .pb(spacing::S)
                .text_body()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(0xffffff))
                .whitespace_normal()
                .child(update.text.clone()),
        );
    } else {
        body = body.child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .justify_center()
                .px(spacing::S)
                .child(
                    div()
                        .w_full()
                        .min_w_0()
                        .font_family("Georgia")
                        .text_subtitle()
                        .text_color(rgb(0xfff7e9))
                        .whitespace_normal()
                        .child(update.text.clone()),
                ),
        );
    }
    body = body.child(
        div()
            .flex()
            .flex_col()
            .gap(spacing::XXS)
            .px(spacing::XXS)
            .child(
                div()
                    .text_body()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(0xffffff))
                    .truncate()
                    .child(update.author_name.clone()),
            )
            .child(
                div()
                    .text_caption()
                    .text_color(rgba(0xfff7e9d9))
                    .child(update.time_label.clone()),
            ),
    );

    div()
        .id(card_id)
        .role(Role::Button)
        .aria_label(label)
        .focusable()
        .tab_stop(true)
        .focus_visible(move |style| style.shadow(vec![vitral_theme::focus_ring(&theme)]))
        .relative()
        .w_full()
        .h(px(292.))
        .rounded(radius::OVERLAY)
        .overflow_hidden()
        .bg(rgb(0x173b34))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.model.mark_status_seen(&update_id);
            this.status_dialog = Some(update_id.clone());
            this.status_dialog_open = true;
            cx.notify();
        }))
        .child(bg_layer)
        .child(body)
        .into_any_element()
}
