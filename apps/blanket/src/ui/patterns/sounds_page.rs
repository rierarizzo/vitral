//! Sounds screen: responsive header, grid and playback commands.

use gpui::{AnyElement, Context, div, prelude::*, px};
use vitral_ui::prelude::*;

use crate::application::Blanket;
use crate::domain::volume_percent;
use crate::infrastructure::theme::{slider_fill, slider_track};
use crate::ui::components::sound_card;

pub(crate) fn sounds_page(
    app: &mut Blanket,
    theme: &Theme,
    cx: &mut Context<Blanket>,
) -> AnyElement {
    let wide = app.window_width >= px(900.);
    let (hpad, top, bottom) = if wide {
        (32., 28., 48.)
    } else {
        (16., 20., 40.)
    };
    let page_width = app.window_width.min(px(1200.));
    let content_width = (page_width - px(2. * hpad)).max(px(0.));
    let layout = UniformGridLayout::new()
        .min_item_width(px(260.))
        .min_item_height(px(124.))
        .min_column_spacing(px(16.))
        .min_row_spacing(px(16.))
        .items_stretch(ItemsStretch::None);
    let columns = layout.columns_for_width(content_width);

    let heading = StackPanel::vertical()
        .spacing(Space::Xs)
        .child(TextBlock::new("Sounds").variant(TextVariant::Title))
        .child(TextBlock::new("Mix a space that helps you focus or rest.").color(TextColor::Muted));

    let commands = sound_commands(app, theme, cx);
    let header = if wide {
        StackPanel::horizontal()
            .spacing(Space::Xxl)
            .items_center()
            .justify_between()
            .child(heading)
            .child(commands)
    } else {
        StackPanel::vertical()
            .spacing(Space::M)
            .child(heading)
            .child(commands)
    };

    let mut cards = Vec::with_capacity(app.sounds.len());
    for (index, sound) in app.sounds.iter().copied().enumerate() {
        cards.push(sound_card(index, sound, theme, cx));
    }
    let grid = ItemsRepeater::new("sounds-grid")
        .layout(layout)
        .columns(columns)
        .items(cards);

    ScrollViewer::new("sounds-scroll")
        .size_full()
        .child(
            div().w_full().flex().justify_center().child(
                div()
                    .w_full()
                    .max_w(px(1200.))
                    .flex()
                    .flex_col()
                    // Leave room for the collapsed InfoBar row the WinUI grid reserves.
                    .gap(px(40.))
                    .px(px(hpad))
                    .pt(px(top))
                    .pb(px(bottom))
                    .child(header)
                    .child(grid),
            ),
        )
        .into_any_element()
}

fn sound_commands(app: &Blanket, theme: &Theme, cx: &mut Context<Blanket>) -> AnyElement {
    let has_active = app.has_active();
    let playing = app.is_playing;
    let play_entity = cx.entity().downgrade();
    let play = IconButton::new(
        "play-pause",
        if playing { "\u{E769}" } else { "\u{E768}" },
        if playing { "Pause" } else { "Play" },
    )
    .variant(ButtonVariant::Accent)
    .size(px(40.))
    .disabled(!has_active)
    .tooltip(if playing { "Pause" } else { "Play" })
    .on_click(move |_, _, cx| {
        let _ = play_entity.update(cx, |this, cx| this.toggle_playback(cx));
    });

    let master_entity = cx.entity().downgrade();
    let master = Slider::new("master-volume", app.master)
        .label("Master volume")
        .w(px(140.))
        .flex_none()
        .track_color(slider_track(theme))
        .fill_color(slider_fill(theme))
        .thumb_color(theme.overlay)
        .thumb_border_color(theme.line_strong)
        .dot_color(theme.accent)
        .on_change(move |value, _, cx| {
            let _ = master_entity.update(cx, |this, cx| this.set_master(value, cx));
        });

    let volume = StackPanel::horizontal()
        .spacing(Space::S)
        .items_center()
        .child(
            div()
                .flex_none()
                .text_color(theme.text_muted)
                .child(FontIcon::new("\u{E767}").size(px(16.))),
        )
        .child(master)
        .child(
            TextBlock::new(format!("{}%", volume_percent(app.master)))
                .variant(TextVariant::Caption)
                .color(TextColor::Muted)
                .w(px(36.))
                .text_right(),
        );

    let settings_entity = cx.entity().downgrade();
    let settings = IconButton::new("open-settings", "\u{E713}", "Settings")
        .variant(ButtonVariant::Standard)
        .size(px(40.))
        .bg(theme.card)
        .tooltip("Settings")
        .on_click(move |_, _, cx| {
            let _ = settings_entity.update(cx, |this, cx| this.open_settings(cx));
        });

    StackPanel::horizontal()
        .spacing(Space::M)
        .items_center()
        .child(play)
        .child(volume)
        .child(settings)
        .into_any_element()
}
