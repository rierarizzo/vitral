//! Message bubble component: reply quote, image/voice/text body, metadata and reaction.

use gpui::{
    AnyElement, FontWeight, IntoElement, ObjectFit, ParentElement, Styled, div, img, prelude::*, px,
};
use vitral_ui::prelude::*;
use vitral_ui::theme::Theme;

use crate::domain::model::{Chat, Message, MessageStatus};
use crate::domain::time as local_time;
use crate::infrastructure::theme::GreenChatColors;

const WAVEFORM: [f32; 18] = [
    8., 14., 20., 12., 24., 18., 10., 22., 16., 26., 14., 20., 9., 18., 12., 22., 15., 8.,
];

pub(crate) fn render_message(
    message: &Message,
    chat: &Chat,
    _theme: &Theme,
    colors: &GreenChatColors,
    _now: i64,
    read_receipts: bool,
) -> AnyElement {
    let outgoing = message.is_outgoing();
    let text_color = if outgoing {
        colors.outgoing_text
    } else {
        colors.incoming_text
    };
    let meta_color = if outgoing {
        colors.meta_out
    } else {
        colors.meta_in
    };
    let bubble_bg = if outgoing {
        colors.outgoing_bubble_bg
    } else {
        colors.incoming_bubble_bg
    };
    let bubble_border = if outgoing {
        colors.outgoing_bubble_border
    } else {
        colors.incoming_bubble_border
    };

    let mut bubble = div()
        .flex()
        .flex_col()
        .gap(spacing::S)
        .max_w(px(540.))
        .min_w_0()
        .px(spacing::M)
        .pt(spacing::S)
        .pb(spacing::S)
        .rounded(radius::OVERLAY)
        .bg(bubble_bg)
        .border_1()
        .border_color(bubble_border)
        .when(!outgoing, |b| b.rounded_tl(px(4.)))
        .when(outgoing, |b| b.rounded_br(px(4.)));

    if message.has_reply() {
        let quote_bg = if outgoing {
            colors.quote_out_bg
        } else {
            colors.quote_in_bg
        };
        bubble = bubble.child(
            div()
                .flex()
                .flex_col()
                .gap(spacing::XXS)
                .w_full()
                .px(spacing::M_NUDGE)
                .py(spacing::S_NUDGE)
                .rounded(radius::CONTROL)
                .bg(quote_bg)
                .border_l_3()
                .border_color(colors.quote_bar)
                .child(
                    div()
                        .text_caption()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(colors.brand_foreground)
                        .child(message.reply_author.clone().unwrap_or_default()),
                )
                .child(
                    div()
                        .text_caption()
                        .text_color(colors.quote_text)
                        .truncate()
                        .child(message.reply_preview.clone().unwrap_or_default()),
                ),
        );
    }

    if message.is_image() {
        let path = message.image_path.clone().unwrap_or_default();
        bubble = bubble.child(
            div()
                .w(px(316.))
                .h(px(196.))
                .max_w_full()
                .rounded(radius::CONTROL)
                .overflow_hidden()
                .bg(colors.image_placeholder)
                .child(img(path).size_full().object_fit(ObjectFit::Cover)),
        );
        if message.has_caption() {
            bubble = bubble.child(
                div()
                    .text_body()
                    .text_color(text_color)
                    .whitespace_normal()
                    .child(message.text.clone()),
            );
        }
    }

    if message.is_voice() {
        let waveform_color = if outgoing {
            colors.waveform_out
        } else {
            colors.waveform_in
        };
        let play_bg = if outgoing {
            colors.voice_play_out
        } else {
            colors.voice_play_in
        };
        let mut waveform = div().flex().items_center().gap(spacing::XXS);
        for height in WAVEFORM {
            waveform = waveform.child(
                div()
                    .w(px(3.))
                    .h(px(height))
                    .rounded(radius::PILL)
                    .bg(waveform_color),
            );
        }
        bubble = bubble.child(
            div()
                .flex()
                .items_center()
                .gap(spacing::M_NUDGE)
                .min_w(px(220.))
                .child(
                    div()
                        .flex_none()
                        .size(px(36.))
                        .rounded(radius::PILL)
                        .bg(play_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(colors.brand_foreground)
                        .child(FontIcon::new("\u{E768}").size(px(13.))),
                )
                .child(waveform)
                .child(
                    div().text_caption().text_color(meta_color).child(
                        message
                            .voice_duration
                            .clone()
                            .unwrap_or_else(|| "0:00".to_string()),
                    ),
                ),
        );
    }

    if message.is_text_message() {
        bubble = bubble.child(
            div()
                .text_body()
                .text_color(text_color)
                .whitespace_normal()
                .child(message.text.clone()),
        );
    }

    let mut meta = div()
        .flex()
        .items_center()
        .justify_end()
        .gap(spacing::XS)
        .w_full()
        .child(
            div()
                .text_caption()
                .text_color(meta_color)
                .child(local_time::clock(message.timestamp)),
        );
    if outgoing {
        let status = shown_status(message.status, read_receipts);
        let status_color = match status {
            MessageStatus::Read => colors.reaction_accent,
            _ => meta_color,
        };
        match status {
            MessageStatus::Sent => {
                meta = meta.child(
                    div()
                        .text_color(status_color)
                        .child(FontIcon::new("\u{E73E}").size(px(10.))),
                );
            }
            MessageStatus::Delivered | MessageStatus::Read => {
                meta = meta
                    .child(
                        div()
                            .text_color(status_color)
                            .child(FontIcon::new("\u{E73E}").size(px(10.))),
                    )
                    .child(
                        div()
                            .ml(px(-4.))
                            .text_color(status_color)
                            .child(FontIcon::new("\u{E73E}").size(px(10.))),
                    );
            }
        }
    }
    bubble = bubble.child(meta);

    let mut column = div()
        .flex()
        .flex_col()
        .when(outgoing, |c| c.items_end())
        .when(!outgoing, |c| c.items_start())
        .max_w_full();
    if message.show_sender_name(chat.is_group) {
        column = column.child(
            div()
                .ml(spacing::M)
                .mb(spacing::XS)
                .text_caption()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(colors.brand_foreground)
                .child(message.sender_name.clone()),
        );
    }
    column = column.child(bubble);
    if message.has_reaction() {
        column = column.child(
            div()
                .mt(px(-5.))
                .mx(spacing::M_NUDGE)
                .px(spacing::S)
                .py(spacing::XXS)
                .rounded(radius::PILL)
                .bg(colors.reaction_bg)
                .border_1()
                .border_color(colors.reaction_border)
                .text_caption()
                .text_color(colors.reaction_text)
                .child(format!(
                    "{} {}",
                    message.reaction_emoji.clone().unwrap_or_default(),
                    message.reaction_count
                )),
        );
    }

    div()
        .w_full()
        .flex()
        .py(spacing::XXS)
        .when(outgoing, |row| row.justify_end().pl(px(64.)))
        .when(!outgoing, |row| row.justify_start().pr(px(64.)))
        .child(column)
        .into_any_element()
}

pub(crate) fn shown_status(status: MessageStatus, read_receipts: bool) -> MessageStatus {
    if read_receipts || status != MessageStatus::Read {
        status
    } else {
        MessageStatus::Delivered
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hiding_read_receipts_hides_the_read_state() {
        assert_eq!(shown_status(MessageStatus::Read, true), MessageStatus::Read);
        assert_eq!(
            shown_status(MessageStatus::Read, false),
            MessageStatus::Delivered
        );
        assert_eq!(
            shown_status(MessageStatus::Sent, false),
            MessageStatus::Sent
        );
    }
}
