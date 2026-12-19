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

    /// The number of columns that fit in `available` without going below
    /// [`min_item_width`](Self::min_item_width), including column spacing.
    pub fn columns_for_width(self, available: Pixels) -> usize {
        let width = available.as_f32().max(0.);
        let gap = self.min_column_spacing.as_f32();
        let minimum = self.min_item_width.as_f32().max(1.);
        (((width + gap) / (minimum + gap)).floor() as usize).max(1)
    }

    /// The uniform cell width for `columns` in `available`, including gaps. The
    /// result is never narrower than [`min_item_width`](Self::min_item_width).
    pub fn item_width(self, available: Pixels, columns: usize) -> Pixels {
        let columns = columns.max(1) as f32;
        let gap = self.min_column_spacing.as_f32();
        let width = (available.as_f32() - gap * (columns - 1.)).max(0.) / columns;
        px(width.max(self.min_item_width.as_f32()))
    }
}

/// Repeats arbitrary children in a wrapping layout. Compute `columns` from the
/// available width with [`UniformGridLayout::columns_for_width`] for equal
/// columns.
///
/// ```no_run
/// use vitral_ui::gpui::px;
/// use vitral_ui::prelude::*;
///
/// let layout = UniformGridLayout::new().min_item_width(px(160.));
/// let columns = layout.columns_for_width(px(640.));
/// let _grid = ItemsRepeater::new("tiles")
///     .layout(layout)
///     .columns(columns)
///     .item(TextBlock::new("One"));
/// ```
#[derive(IntoElement)]
pub struct ItemsRepeater {
    id: ElementId,
    layout: UniformGridLayout,
    columns: Option<usize>,
    items: Vec<AnyElement>,
    refine: StyleRefinement,
}

impl ItemsRepeater {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            layout: UniformGridLayout::default(),
            columns: None,
            items: Vec::new(),
            refine: StyleRefinement::default(),
        }
    }

    pub fn layout(mut self, layout: UniformGridLayout) -> Self {
        self.layout = layout;
        self
    }

    /// Uses a CSS-style grid with this many equal columns. Cells stretch to fill
    /// their column and the last row stays aligned; when omitted, the repeater
    /// keeps its wrapping flex layout.
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = Some(columns.max(1));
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
            columns,
            items,
            refine,
        } = self;
        let mut root = div()
            .id(id)
            .gap_x(layout.min_column_spacing)
            .gap_y(layout.min_row_spacing);
        if let Some(columns) = columns {
            root = root.grid().grid_cols(columns.min(u16::MAX as usize) as u16);
        } else {
            root = root.flex().flex_wrap();
        }
        for item in items {
            let cell = if columns.is_some() {
                div()
                    .w_full()
                    .min_w_0()
                    .h(layout.min_item_height)
                    .child(item)
            } else {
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
                cell
            };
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
    #[test]
    fn columns_follow_the_available_width() {
        let layout = UniformGridLayout::new()
            .min_item_width(px(260.))
            .min_column_spacing(px(16.));
        assert_eq!(layout.columns_for_width(px(879.)), 3);
        assert_eq!(layout.columns_for_width(px(688.)), 2);
        assert_eq!(layout.columns_for_width(px(250.)), 1);
        assert!((layout.item_width(px(879.), 3).as_f32() - 282.33).abs() < 0.1);
        assert_eq!(layout.item_width(px(688.), 2), px(336.));
        assert_eq!(layout.item_width(px(200.), 1), px(260.));
    }

    #[test]
    fn explicit_columns_are_kept() {
        let repeater = ItemsRepeater::new("grid").columns(3);
        assert_eq!(repeater.columns, Some(3));
        assert_eq!(ItemsRepeater::new("grid").columns(0).columns, Some(1));
    }
}
