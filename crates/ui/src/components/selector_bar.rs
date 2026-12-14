//! A segmented control: a recessed track with the chosen segment raised.

use std::rc::Rc;

use gpui::{
    AnimationExt as _, App, ElementId, FontWeight, IntoElement, ParentElement, RenderOnce, Role,
    SharedString, StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::motion;
use crate::theme::{self, Theme};

/// What a segmented control runs when another segment is picked.
pub type SelectorBarHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// A segmented control.
#[derive(IntoElement)]
pub struct SelectorBar {
    id: ElementId,
    items: Vec<SharedString>,
    selected: usize,
    on_select: Option<SelectorBarHandler>,
    refine: StyleRefinement,
}

impl SelectorBar {
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            items: items.into_iter().map(Into::into).collect(),
            selected: 0,
            on_select: None,
            refine: StyleRefinement::default(),
        }
    }

    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }

    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl Styled for SelectorBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for SelectorBar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let selected = self.selected;
        let count = self.items.len();
        let on_key_select = self.on_select.clone();

        let mut track = div()
            .id(self.id)
            .role(Role::RadioGroup)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
            .on_key_down(move |event, window, cx| {
                let Some(next) = segment_for_key(&event.keystroke.key, selected, count) else {
                    return;
                };
                cx.stop_propagation();
                if next != selected
                    && let Some(handler) = &on_key_select
                {
                    handler(next, window, cx);
                }
            })
            .flex()
            .gap(px(2.))
            .p(px(2.))
            .rounded(px(10.))
            .bg(theme.segment_track);

        for (ix, item) in self.items.into_iter().enumerate() {
            let is_selected = ix == selected;
            let on_select = self.on_select.clone();
            let segment = div()
                .id(ElementId::named_usize("segment", ix))
                .role(Role::RadioButton)
                .aria_toggled(is_selected.into())
                .flex_none()
                .h(px(28.))
                .px(px(12.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(8.))
                .text_size(px(13.))
                .text_color(if is_selected {
                    theme.text
                } else {
                    theme.text_muted
                })
                .when(is_selected, |segment| {
                    segment.font_weight(FontWeight::SEMIBOLD)
                })
                .when(!is_selected, |segment| {
                    segment
                        .cursor_pointer()
                        .hover(|style| style.bg(theme.wash).text_color(theme.text))
                        .active(|style| style.bg(theme.wash_strong))
                })
                .when_some(on_select, |segment, handler| {
                    segment.on_click(move |_, window, cx| handler(ix, window, cx))
                })
                .child(item);
            let segment = if is_selected {
                segment
                    .with_animation(("segment-thumb", selected), motion::fast(), move |el, t| {
                        el.bg(theme::blend(theme.segment_track, theme.segment_thumb, t))
                    })
                    .into_any_element()
            } else {
                segment.into_any_element()
            };

            track = track.child(segment);
        }

        track.style().refine(&self.refine);
        track
    }
}

/// The segment a key selects, or None for other keys.
fn segment_for_key(key: &str, selected: usize, count: usize) -> Option<usize> {
    let last = count.checked_sub(1)?;
    Some(match key {
        "left" | "up" => selected.saturating_sub(1),
        "right" | "down" => (selected + 1).min(last),
        "home" => 0,
        "end" => last,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrow_keys_stay_inside_the_segment_range() {
        assert_eq!(segment_for_key("right", 0, 3), Some(1));
        assert_eq!(segment_for_key("right", 2, 3), Some(2));
        assert_eq!(segment_for_key("left", 0, 3), Some(0));
        assert_eq!(segment_for_key("end", 0, 3), Some(2));
        assert_eq!(segment_for_key("home", 2, 3), Some(0));
        assert_eq!(segment_for_key("a", 0, 3), None);
        assert_eq!(segment_for_key("right", 0, 0), None);
    }
}
