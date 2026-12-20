//! The wrapping grid of control tiles on the Home and All controls pages.

use gpui::{IntoElement, Role, WeakEntity, div, prelude::*, px};
use vitral_ui::prelude::*;
use vitral_ui::theme::{self, Theme};

use crate::application::Gallery;
use crate::domain::Page;

// 220 keeps three columns at the expanded pane width and lets the fourth
// column join early during collapse, matching WinUI Gallery's card ratio.
const TILE_WIDTH: f32 = 220.;
const TILE_HEIGHT: f32 = 142.;

pub(crate) fn control_grid(theme: &Theme, gallery: WeakEntity<Gallery>) -> impl IntoElement {
    let mut grid = div().flex().flex_wrap().gap(spacing::M);
    for page in Page::CONTROLS {
        grid = grid.child(control_tile(theme, page, &gallery));
    }
    grid
}

fn control_tile(
    theme: &Theme,
    page: Page,
    gallery: &WeakEntity<Gallery>,
) -> gpui::Stateful<gpui::Div> {
    let gallery = gallery.clone();
    div()
        .id(("tile", page.index()))
        .role(Role::Button)
        .aria_label(page.title())
        .focusable()
        .tab_stop(true)
        .focus_visible(move |style| style.shadow(vec![theme::focus_ring(theme)]))
        .flex()
        .flex_col()
        .justify_between()
        .gap(spacing::M)
        .w(px(TILE_WIDTH))
        .h(px(TILE_HEIGHT))
        .p(spacing::L)
        .rounded(radius::OVERLAY)
        .border_1()
        .border_color(theme.line)
        .bg(theme.card)
        .cursor_pointer()
        .hover(move |tile| tile.bg(theme.wash_strong).border_color(theme.line_strong))
        .on_click(move |_, window, cx| {
            let _ = gallery.update(cx, |this, cx| this.show_page(page, window, cx));
        })
        .child(
            div()
                .text_color(theme.accent)
                .child(FontIcon::new(page.icon()).size(px(20.))),
        )
        .child(
            StackPanel::vertical()
                .spacing(Space::Xs)
                .child(TextBlock::new(page.title()).variant(TextVariant::BodyStrong))
                .child(
                    TextBlock::new(page.summary())
                        .variant(TextVariant::Caption)
                        .color(TextColor::Muted),
                ),
        )
}
