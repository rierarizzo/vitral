//! Chat avatar built on Vitral's PersonPicture with a presence indicator.

use gpui::{Div, div, prelude::*, px, rgb, rgba};
use vitral_ui::prelude::*;

use crate::infrastructure::theme::{GreenChatColors, hex};

pub(crate) fn avatar(
    initials: &str,
    color: &str,
    diameter: f32,
    online: bool,
    colors: &GreenChatColors,
) -> Div {
    let mut root = div().relative().flex_none().size(px(diameter)).child(
        PersonPicture::new(initials)
            .initials(initials)
            .size(px(diameter))
            .bg(hex(color))
            .text_color(rgb(0xffffff))
            .border_color(rgba(0x00000000)),
    );
    if online {
        let ring = diameter * 0.42;
        let dot = diameter * 0.28;
        root = root.child(
            div()
                .absolute()
                .right(px(0.))
                .bottom(px(0.))
                .size(px(ring))
                .rounded(radius::PILL)
                .bg(colors.avatar_ring)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .size(px(dot))
                        .rounded(radius::PILL)
                        .bg(colors.presence_online),
                ),
        );
    }
    root
}
