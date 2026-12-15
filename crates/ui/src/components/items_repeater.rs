//! A lightweight repeated layout, like WinUI's `ItemsRepeater` with `UniformGridLayout`.

use gpui::{
    AnyElement, App, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, StyleRefinement,
    Styled, Window, div, prelude::*, px,
};

/// How items fill the space assigned by a [`UniformGridLayout`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemsStretch {
    #[default]
    None,
    Fill,
    Uniform,
}

/// Uniform wrapping layout for [`ItemsRepeater`].
#[derive(Clone, Copy, Debug)]
pub struct UniformGridLayout {
    min_item_width: Pixels,
    min_item_height: Pixels,
    min_column_spacing: Pixels,
    min_row_spacing: Pixels,
    items_stretch: ItemsStretch,
}

impl Default for UniformGridLayout {
    fn default() -> Self {
        Self {
            min_item_width: px(120.),
            min_item_height: px(80.),
            min_column_spacing: px(12.),
            min_row_spacing: px(12.),
            items_stretch: ItemsStretch::None,
        }
    }
}

impl UniformGridLayout {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn min_item_width(mut self, width: Pixels) -> Self {
        self.min_item_width = width;
        self
    }

    pub fn min_item_height(mut self, height: Pixels) -> Self {
        self.min_item_height = height;
        self
    }

    pub fn min_column_spacing(mut self, spacing: Pixels) -> Self {
        self.min_column_spacing = spacing;
        self
    }

    pub fn min_row_spacing(mut self, spacing: Pixels) -> Self {
        self.min_row_spacing = spacing;
        self
    }

    pub fn items_stretch(mut self, stretch: ItemsStretch) -> Self {
        self.items_stretch = stretch;
        self
    }
}

/// Repeats arbitrary children in a wrapping layout.
#[derive(IntoElement)]
pub struct ItemsRepeater {
    id: ElementId,
    layout: UniformGridLayout,
    items: Vec<AnyElement>,
    refine: StyleRefinement,
}

impl ItemsRepeater {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            layout: UniformGridLayout::default(),
            items: Vec::new(),
            refine: StyleRefinement::default(),
        }
    }

    pub fn layout(mut self, layout: UniformGridLayout) -> Self {
        self.layout = layout;
        self
    }

    pub fn item(mut self, item: impl IntoElement) -> Self {
        self.items.push(item.into_any_element());
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.items
            .extend(items.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl Styled for ItemsRepeater {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for ItemsRepeater {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            layout,
            items,
            refine,
        } = self;
        let mut root = div()
            .id(id)
            .flex()
            .flex_wrap()
            .gap_x(layout.min_column_spacing)
            .gap_y(layout.min_row_spacing);
        for item in items {
            let mut cell = div()
                .flex_none()
                .w(layout.min_item_width)
                .h(layout.min_item_height)
                .child(item);
            match layout.items_stretch {
                ItemsStretch::None => {}
                ItemsStretch::Fill => {
                    cell = cell.flex_grow(1.);
                }
                ItemsStretch::Uniform => {
                    cell = cell.flex_grow(1.).flex_basis(layout.min_item_width);
                }
            }
            root = root.child(cell);
        }
        root.style().refine(&refine);
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniform_grid_layout_keeps_its_spacing() {
        let layout = UniformGridLayout::new()
            .min_item_width(px(212.))
            .min_item_height(px(292.))
            .min_column_spacing(px(16.))
            .min_row_spacing(px(16.))
            .items_stretch(ItemsStretch::Fill);
        assert_eq!(layout.min_item_width, px(212.));
        assert_eq!(layout.min_item_height, px(292.));
        assert_eq!(layout.min_column_spacing, px(16.));
        assert_eq!(layout.items_stretch, ItemsStretch::Fill);
    }
}
