//! A single-line text field that takes real keyboard and clipboard input.
//!
//! The view implements `EntityInputHandler`; GPUI routes typed text, IME and paste
//! through it while the field has the focus. Arrow keys, Home, End, Backspace and
//! Delete are handled here; clicks place the caret using the shaped text.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;

use gpui::{
    Bounds, Context, ElementInputHandler, EntityInputHandler, FocusHandle, Font, FontWeight,
    IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, ParentElement, Pixels, Point, Render,
    ShapedLine, SharedString, TextRun, UTF16Selection, Window, canvas, div, hsla, point,
    prelude::*, px, size,
};

use crate::theme::{self, Theme};

/// A text field. Build it with `cx.new(|cx| TextField::new(cx, "Placeholder"))`.
pub struct TextField {
    text: String,
    /// The selected range in UTF-16 units; an empty range is a caret.
    selection: Range<usize>,
    /// The composing range while an IME is active, in UTF-16 units.
    marked: Option<Range<usize>>,
    placeholder: SharedString,
    focus: FocusHandle,
    /// Set during paint; the platform asks for text geometry by window position.
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl TextField {
    pub fn new(cx: &mut Context<Self>, placeholder: impl Into<SharedString>) -> Self {
        Self {
            text: String::new(),
            selection: 0..0,
            marked: None,
            placeholder: placeholder.into(),
            focus: cx.focus_handle().tab_stop(true),
            bounds: Rc::new(Cell::new(None)),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = single_line(&text.into());
        let end = utf16_len(&self.text);
        self.selection = end..end;
        self.marked = None;
    }

    fn notify_text(&self, window: &Window, cx: &mut Context<Self>) {
        window.notify_text_input_changed(&self.focus);
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn notify_selection(&self, window: &Window, cx: &mut Context<Self>) {
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn replace(
        &mut self,
        range: Range<usize>,
        replacement: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let start = byte_for_utf16(&self.text, range.start);
        let end = byte_for_utf16(&self.text, range.end);
        if start > end {
            return;
        }
        let replacement = single_line(replacement);
        self.text.replace_range(start..end, &replacement);
        let caret = range.start + utf16_len(&replacement);
        self.selection = caret..caret;
        self.marked = None;
        self.notify_text(window, cx);
    }

    fn replace_and_mark(
        &mut self,
        range: Range<usize>,
        replacement: &str,
        new_selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let start = byte_for_utf16(&self.text, range.start);
        let end = byte_for_utf16(&self.text, range.end);
        if start > end {
            return;
        }
        let replacement = single_line(replacement);
        self.text.replace_range(start..end, &replacement);
        let inserted = utf16_len(&replacement);
        self.marked = Some(range.start..range.start + inserted);
        self.selection = selection_after(range.start, inserted, new_selected);
        self.notify_text(window, cx);
    }

    fn set_caret(&mut self, utf16: usize, window: &Window, cx: &mut Context<Self>) {
        self.selection = utf16..utf16;
        self.notify_selection(window, cx);
    }

    fn backspace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selection.is_empty() {
            self.replace(self.selection.clone(), "", window, cx);
            return;
        }
        if self.selection.start == 0 {
            return;
        }
        let start = prev_boundary(&self.text, self.selection.start);
        self.replace(start..self.selection.start, "", window, cx);
    }

    fn delete(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selection.is_empty() {
            self.replace(self.selection.clone(), "", window, cx);
            return;
        }
        let end = next_boundary(&self.text, self.selection.start);
        if end == self.selection.start {
            return;
        }
        self.replace(self.selection.start..end, "", window, cx);
    }

    fn move_left(&mut self, window: &Window, cx: &mut Context<Self>) {
        let caret = if self.selection.is_empty() {
            prev_boundary(&self.text, self.selection.start)
        } else {
            self.selection.start
        };
        self.set_caret(caret, window, cx);
    }

    fn move_right(&mut self, window: &Window, cx: &mut Context<Self>) {
        let caret = if self.selection.is_empty() {
            next_boundary(&self.text, self.selection.start)
        } else {
            self.selection.end
        };
        self.set_caret(caret, window, cx);
    }

    // shortcut: measurement assumes the bundled font at 14 px; read the field's
    // own text style when apps can retheme typography.
    fn shape_line(&self, window: &Window) -> Option<ShapedLine> {
        if self.text.is_empty() {
            return None;
        }
        let run = TextRun {
            len: self.text.len(),
            font: Font {
                family: theme::ui_font(),
                features: theme::ui_font_features(),
                weight: FontWeight::NORMAL,
                ..Default::default()
            },
            color: hsla(0., 0., 0., 1.),
            ..Default::default()
        };
        Some(window.text_system().shape_line(
            SharedString::from(self.text.clone()),
            px(14.),
            &[run],
            None,
        ))
    }

    fn index_for_x(&self, position: Point<Pixels>, window: &Window) -> Option<usize> {
        let bounds = self.bounds.get()?;
        let local = bounds.localize(&position)?;
        let x = (local.x - px(10.)).max(px(0.));
        Some(match self.shape_line(window) {
            Some(line) => utf16_len(&self.text[..line.closest_index_for_x(x)]),
            None => 0,
        })
    }

    fn x_for_utf16(&self, utf16: usize, window: &Window) -> Pixels {
        match self.shape_line(window) {
            Some(line) => line.x_for_index(byte_for_utf16(&self.text, utf16)),
            None => px(0.),
        }
    }
}

impl Render for TextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let focused = self.focus.is_focused(window);
        let entity = cx.entity();
        let entity_id = cx.entity_id();
        let focus_for_input = self.focus.clone();
        let bounds_slot = self.bounds.clone();

        let cursor = byte_for_utf16(&self.text, self.selection.end);
        let (before, after) = self.text.split_at(cursor);
        let before = before.to_string();
        let after = after.to_string();
        let empty = self.text.is_empty();
        let placeholder = self.placeholder.clone();

        div()
            .id(("text-field", entity_id))
            .h(px(32.))
            .w_full()
            .px(px(10.))
            .flex()
            .items_center()
            .overflow_hidden()
            .rounded(px(8.))
            .border_1()
            .bg(if focused {
                theme.wash_strong
            } else {
                theme.wash
            })
            .border_color(if focused {
                theme.signal_line
            } else {
                theme.line
            })
            .text_size(px(14.))
            .text_color(theme.text)
            .track_focus(&self.focus)
            .cursor_text()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    window.focus(&this.focus, cx);
                    if let Some(index) = this.index_for_x(event.position, window)
                        && (this.selection.start != index || this.selection.end != index)
                    {
                        this.selection = index..index;
                        this.marked = None;
                        this.notify_selection(window, cx);
                    }
                }),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.modifiers.control || event.keystroke.modifiers.platform {
                    return;
                }
                match event.keystroke.key.as_str() {
                    "backspace" => this.backspace(window, cx),
                    "delete" => this.delete(window, cx),
                    "left" => this.move_left(window, cx),
                    "right" => this.move_right(window, cx),
                    "home" => this.set_caret(0, window, cx),
                    "end" => {
                        let end = utf16_len(&this.text);
                        this.set_caret(end, window, cx);
                    }
                    "tab" => {
                        if event.keystroke.modifiers.shift {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            }))
            .child(before)
            .when(focused, |row| {
                row.child(div().flex_none().w(px(1.)).h(px(18.)).bg(theme.accent))
            })
            .child(after)
            .when(empty, |row| {
                row.child(div().text_color(theme.text_subtle).child(placeholder))
            })
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        bounds_slot.set(Some(bounds));
                        window.handle_input(
                            &focus_for_input,
                            ElementInputHandler::new(bounds, entity),
                            cx,
                        );
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
    }
}

impl EntityInputHandler for TextField {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let start = byte_for_utf16(&self.text, range.start);
        let end = byte_for_utf16(&self.text, range.end);
        if start > end {
            return None;
        }
        *adjusted_range = Some(range);
        Some(self.text[start..end].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.selection.clone(),
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked.clone()
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.marked = None;
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range.unwrap_or(self.selection.clone());
        self.replace(range, text, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        new_selected_range: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range.unwrap_or(self.selection.clone());
        self.replace_and_mark(range, new_text, new_selected_range, window, cx);
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let x = element_bounds.origin.x + px(10.) + self.x_for_utf16(range_utf16.start, window);
        Some(Bounds::new(
            point(x, element_bounds.origin.y),
            size(px(1.), element_bounds.size.height),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: gpui::Point<Pixels>,
        window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(
            self.index_for_x(point, window)
                .unwrap_or(self.selection.end),
        )
    }

    fn text_length_utf16(
        &mut self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(utf16_len(&self.text))
    }
}

/// The selection left by an IME update; the range is relative to the inserted text.
fn selection_after(
    insert_at: usize,
    inserted_len: usize,
    new_selected: Option<Range<usize>>,
) -> Range<usize> {
    match new_selected {
        Some(selected) => {
            let start = insert_at + selected.start.min(inserted_len);
            let end = insert_at + selected.end.min(inserted_len);
            start.min(end)..start.max(end)
        }
        None => {
            let caret = insert_at + inserted_len;
            caret..caret
        }
    }
}

/// A single-line field drops the line breaks a paste can carry.
fn single_line(text: &str) -> String {
    text.chars()
        .filter(|ch| !matches!(ch, '\n' | '\r'))
        .collect()
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn byte_for_utf16(text: &str, utf16: usize) -> usize {
    let mut units = 0;
    for (byte, ch) in text.char_indices() {
        if units >= utf16 {
            return byte;
        }
        units += ch.len_utf16();
    }
    text.len()
}

fn prev_boundary(text: &str, utf16: usize) -> usize {
    let byte = byte_for_utf16(text, utf16);
    match text[..byte].char_indices().next_back() {
        Some((start, _)) => utf16_len(&text[..start]),
        None => 0,
    }
}

fn next_boundary(text: &str, utf16: usize) -> usize {
    let byte = byte_for_utf16(text, utf16);
    match text[byte..].chars().next() {
        Some(ch) => utf16 + ch.len_utf16(),
        None => utf16_len(text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf16_indices_map_to_char_boundaries() {
        let text = "aé😀b";
        assert_eq!(utf16_len(text), 5);
        assert_eq!(byte_for_utf16(text, 0), 0);
        assert_eq!(byte_for_utf16(text, 1), 1);
        assert_eq!(byte_for_utf16(text, 2), 3);
        assert_eq!(byte_for_utf16(text, 4), 7);
        assert_eq!(byte_for_utf16(text, 5), 8);
        assert_eq!(prev_boundary(text, 5), 4);
        assert_eq!(next_boundary(text, 0), 1);
        assert_eq!(next_boundary(text, 1), 2);
    }

    #[test]
    fn ime_selection_stays_inside_the_inserted_text() {
        assert_eq!(selection_after(3, 2, Some(0..1)), 3..4);
        assert_eq!(selection_after(3, 2, Some(1..2)), 4..5);
        assert_eq!(selection_after(3, 2, Some(1..9)), 4..5);
        assert_eq!(selection_after(3, 0, None), 3..3);
    }

    #[test]
    fn pasted_line_breaks_stay_out_of_a_single_line_field() {
        assert_eq!(single_line("a\r\nb"), "ab");
    }
}
