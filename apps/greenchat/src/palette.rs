//! GreenChat's jade palette mapped onto Vitral's theme tokens, plus the
//! messaging-specific colors that Vitral does not define.

use gpui::{Rgba, rgb, rgba};
use vitral_ui::theme::{Theme, ThemeBuilder, ThemeMode, ThemeSet};

pub fn greenchat_theme_set() -> ThemeSet {
    ThemeBuilder::new()
        .light(|theme| *theme = greenchat_theme(ThemeMode::Light))
        .dark(|theme| *theme = greenchat_theme(ThemeMode::Dark))
        .build()
}

fn greenchat_theme(mode: ThemeMode) -> Theme {
    match mode {
        ThemeMode::Light => Theme {
            mode: ThemeMode::Light,
            background: rgb(0xf6f2ea),
            backdrop_base: rgba(0xf6f2eaa6),
            surface: rgba(0x00000000),
            layer: rgba(0xffffff70),
            card: rgba(0xffffffd9),
            scrim: rgba(0x00000066),
            overlay: rgb(0xfbfdfc),
            text: rgb(0x1b1f1e),
            text_muted: rgba(0x1b1f1ec2),
            text_subtle: rgba(0x1b1f1ea3),
            text_disabled: rgba(0x1b1f1e5c),
            line: rgba(0x1b2b2714),
            line_strong: rgba(0x1b2b2729),
            wash: rgba(0x10231e0d),
            wash_strong: rgba(0x10231e14),
            accent: rgb(0x0c7a63),
            accent_hover: rgb(0x0a6b57),
            accent_pressed: rgb(0x085c4b),
            on_accent: rgb(0xffffff),
            signal_line: rgba(0x0c7a6399),
            danger: rgb(0xc42b1c),
            danger_hover: rgb(0xd13a2b),
            danger_pressed: rgb(0xa82417),
            danger_text: rgb(0xb3261e),
            on_danger: rgb(0xffffff),
            success: rgb(0x12a06b),
            warning: rgb(0x8a5300),
            fill_disabled: rgba(0x0c7a6326),
            segment_track: rgba(0x0c7a630f),
            segment_thumb: rgba(0x0c7a6324),
        },
        ThemeMode::Dark => Theme {
            mode: ThemeMode::Dark,
            background: rgb(0x161a18),
            backdrop_base: rgba(0x161a18b3),
            surface: rgba(0x00000000),
            layer: rgba(0xffffff0a),
            card: rgba(0xffffff12),
            scrim: rgba(0x00000066),
            overlay: rgb(0x2a322f),
            text: rgb(0xf1f4f3),
            text_muted: rgba(0xf1f4f3c7),
            text_subtle: rgba(0xf1f4f3a3),
            text_disabled: rgba(0xf1f4f35c),
            line: rgba(0xffffff14),
            line_strong: rgba(0xffffff29),
            wash: rgba(0xffffff0a),
            wash_strong: rgba(0xffffff12),
            accent: rgb(0x0d7c66),
            accent_hover: rgb(0x0a6b57),
            accent_pressed: rgb(0x085c4b),
            on_accent: rgb(0xffffff),
            signal_line: rgba(0x6ad9bf99),
            danger: rgb(0xc42b1c),
            danger_hover: rgb(0xd13a2b),
            danger_pressed: rgb(0xa82417),
            danger_text: rgb(0xff99a4),
            on_danger: rgb(0xffffff),
            success: rgb(0x4fd1a5),
            warning: rgb(0xf7be67),
            fill_disabled: rgba(0xffffff14),
            segment_track: rgba(0x00000040),
            segment_thumb: rgba(0x36b89b33),
        },
    }
}

#[derive(Clone, Copy)]
pub struct GreenChatColors {
    pub brand_foreground: Rgba,
    pub brand_soft_bg: Rgba,
    pub brand_soft_fg: Rgba,
    pub chat_list_bg: Rgba,
    pub conversation_bg: Rgba,
    pub conversation_header_bg: Rgba,
    pub composer_bg: Rgba,
    pub composer_border: Rgba,
    pub chat_divider: Rgba,
    pub incoming_bubble_bg: Rgba,
    pub incoming_bubble_border: Rgba,
    pub outgoing_bubble_bg: Rgba,
    pub outgoing_bubble_border: Rgba,
    pub incoming_text: Rgba,
    pub outgoing_text: Rgba,
    pub meta_in: Rgba,
    pub meta_out: Rgba,
    pub quote_in_bg: Rgba,
    pub quote_out_bg: Rgba,
    pub quote_bar: Rgba,
    pub quote_text: Rgba,
    pub reaction_bg: Rgba,
    pub reaction_border: Rgba,
    pub reaction_text: Rgba,
    pub reaction_accent: Rgba,
    pub chat_hover: Rgba,
    pub chat_selected: Rgba,
    pub avatar_ring: Rgba,
    pub presence_online: Rgba,
    pub muted_badge_bg: Rgba,
    pub muted_badge_fg: Rgba,
    pub empty_bg: Rgba,
    pub empty_fg: Rgba,
    pub missed: Rgba,
    pub image_placeholder: Rgba,
    pub status_ring_seen: Rgba,
    pub waveform_in: Rgba,
    pub waveform_out: Rgba,
    pub voice_play_in: Rgba,
    pub voice_play_out: Rgba,
}

impl GreenChatColors {
    pub fn from_theme(theme: &Theme) -> Self {
        match theme.mode {
            ThemeMode::Light => Self {
                brand_foreground: rgb(0x0a6b57),
                brand_soft_bg: rgb(0xe3f4ee),
                brand_soft_fg: rgb(0x0a6b57),
                chat_list_bg: rgba(0xf6f2ead9),
                conversation_bg: rgba(0xf1f6f2e6),
                conversation_header_bg: rgba(0xfbfdfccc),
                composer_bg: rgba(0xfffffff2),
                composer_border: rgba(0x1b2b271f),
                chat_divider: rgba(0x00000014),
                incoming_bubble_bg: rgb(0xffffff),
                incoming_bubble_border: rgba(0x00000012),
                outgoing_bubble_bg: rgb(0xd8f1e8),
                outgoing_bubble_border: rgba(0x0c7a631f),
                incoming_text: rgb(0x1b1f1e),
                outgoing_text: rgb(0x0c2b24),
                meta_in: rgb(0x65706d),
                meta_out: rgb(0x3d6b5f),
                quote_in_bg: rgb(0xeff4f1),
                quote_out_bg: rgb(0xc4e7dc),
                quote_bar: rgb(0x0c7a63),
                quote_text: rgb(0x43514d),
                reaction_bg: rgb(0xffffff),
                reaction_border: rgba(0x0000001a),
                reaction_text: rgb(0x263330),
                reaction_accent: rgb(0x0c7a63),
                chat_hover: rgba(0x10231e0d),
                chat_selected: rgba(0x0c7a6326),
                avatar_ring: rgb(0xf3efe7),
                presence_online: rgb(0x12a06b),
                muted_badge_bg: rgb(0xe2e7e5),
                muted_badge_fg: rgb(0x43514d),
                empty_bg: rgba(0x0c7a6314),
                empty_fg: rgb(0x0c7a63),
                missed: rgb(0xb3261e),
                image_placeholder: rgb(0xe7eeeb),
                status_ring_seen: rgba(0xfff7e980),
                waveform_in: rgb(0x7c8c88),
                waveform_out: rgb(0x4e7d70),
                voice_play_in: rgb(0xe3f4ee),
                voice_play_out: rgb(0xffffff),
            },
            ThemeMode::Dark => Self {
                brand_foreground: rgb(0x6ad9bf),
                brand_soft_bg: rgb(0x173f36),
                brand_soft_fg: rgb(0x7adcc4),
                chat_list_bg: rgba(0x1b201ecc),
                conversation_bg: rgba(0x141918e6),
                conversation_header_bg: rgba(0x1b211fd9),
                composer_bg: rgba(0x242a28f2),
                composer_border: rgba(0xffffff24),
                chat_divider: rgba(0xffffff1f),
                incoming_bubble_bg: rgb(0x242b29),
                incoming_bubble_border: rgba(0xffffff14),
                outgoing_bubble_bg: rgb(0x124a3e),
                outgoing_bubble_border: rgba(0x3fb89c33),
                incoming_text: rgb(0xf1f4f3),
                outgoing_text: rgb(0xeaf8f3),
                meta_in: rgb(0x9ba7a3),
                meta_out: rgb(0x9ccfc0),
                quote_in_bg: rgb(0x1a201e),
                quote_out_bg: rgb(0x0e3c32),
                quote_bar: rgb(0x5bd1b4),
                quote_text: rgb(0xb4c1bd),
                reaction_bg: rgb(0x2b3330),
                reaction_border: rgba(0xffffff26),
                reaction_text: rgb(0xe8efec),
                reaction_accent: rgb(0x6ad9bf),
                chat_hover: rgba(0xffffff14),
                chat_selected: rgba(0x36b89b33),
                avatar_ring: rgb(0x1b201e),
                presence_online: rgb(0x4fd1a5),
                muted_badge_bg: rgb(0x3a4340),
                muted_badge_fg: rgb(0xc8d2cf),
                empty_bg: rgba(0x36b89b26),
                empty_fg: rgb(0x6ad9bf),
                missed: rgb(0xff99a4),
                image_placeholder: rgb(0x26302d),
                status_ring_seen: rgba(0xfff7e980),
                waveform_in: rgb(0x8d9b97),
                waveform_out: rgb(0x6c9d8e),
                voice_play_in: rgb(0x173f36),
                voice_play_out: rgb(0xeaf8f3),
            },
        }
    }
}

/// Parses `#RRGGBB` colors from the sample dataset.
pub fn hex(value: &str) -> Rgba {
    let value = value.trim_start_matches('#');
    let parse = |range: std::ops::Range<usize>| u8::from_str_radix(&value[range], 16).unwrap_or(0);
    if value.len() >= 6 && value.as_bytes()[..6].iter().all(u8::is_ascii_hexdigit) {
        rgb(((parse(0..2) as u32) << 16) | ((parse(2..4) as u32) << 8) | parse(4..6) as u32)
    } else {
        rgb(0x0e7a64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sample_avatar_colors() {
        assert_eq!(hex("#0E7A64"), rgb(0x0e7a64));
        assert_eq!(hex("B5654A"), rgb(0xb5654a));
        assert_eq!(hex("#😀abcde"), rgb(0x0e7a64));
        assert_eq!(hex("#GGGGGG"), rgb(0x0e7a64));
    }
}
