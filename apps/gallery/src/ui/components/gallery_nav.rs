//! Gallery's app navigation pane.

use gpui::WeakEntity;
use vitral_ui::prelude::*;

use crate::application::Gallery;
use crate::domain::Page;

pub(crate) fn gallery_nav(
    selected: Page,
    open: bool,
    gallery: WeakEntity<Gallery>,
) -> NavigationView {
    let mut nav = NavigationView::new("app-nav")
        .open(open)
        .toggle_placement(PaneTogglePlacement::TitleBar)
        .show_footer_when_collapsed(true);

    for page in [Page::Home, Page::Design, Page::About] {
        nav = nav.item(nav_item(page, selected == page, &gallery));
    }

    nav = nav.item(NavigationViewItem::header("nav-controls", "Controles"));
    nav = nav.item(nav_item(
        Page::AllControls,
        selected == Page::AllControls,
        &gallery,
    ));
    let groups: [(&str, &[Page]); 7] = [
        ("Entrada básica", &Page::BASIC_INPUT),
        ("Texto e iconos", &Page::TEXT),
        ("Estado", &Page::STATUS),
        ("Navegación", &Page::NAVIGATION),
        ("Listas", &Page::LISTS),
        ("Flyouts", &Page::FLYOUTS),
        ("Ventana y diseño", &Page::WINDOW_LAYOUT),
    ];
    for (group_ix, (title, pages)) in groups.into_iter().enumerate() {
        nav = nav.item(NavigationViewItem::header(
            ("gallery-nav-group", group_ix),
            title,
        ));
        for &page in pages {
            nav = nav.item(nav_item(page, selected == page, &gallery));
        }
    }

    nav.footer_item(nav_item(
        Page::Settings,
        selected == Page::Settings,
        &gallery,
    ))
}

fn nav_item(page: Page, selected: bool, gallery: &WeakEntity<Gallery>) -> NavigationViewItem {
    let gallery = gallery.clone();
    NavigationViewItem::new(("gallery-nav", page.index()), page.title())
        .icon(FontIcon::new(page.icon()))
        .selected(selected)
        .on_click(move |_, _, cx| {
            let _ = gallery.update(cx, |this, cx| this.show_page(page, cx));
        })
}
