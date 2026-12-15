//! A single-line text field that takes real keyboard and clipboard input.
//!
//! The view implements `EntityInputHandler`; GPUI routes typed text and IME
//! through it while the field has the focus. Arrow keys, Home, End, Backspace,
//! Delete, Shift-selection and Ctrl+A/C/X/V are handled here; clicks place the
//! caret and a drag selects using the shaped text.

use std::cell::Cell;
use std::ops::Range;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    Bounds, ClipboardItem, Context, ElementInputHandler, EntityInputHandler, FocusHandle, Font,
    FontWeight, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Point, Render, Rgba, ShapedLine, SharedString, Task,
    TextRun, UTF16Selection, Window, canvas, div, hsla, point, prelude::*, px, size,
};

use crate::motion;
use crate::theme::{self, Theme, UiFont};

/// The field's horizontal padding; text starts at this x.
const PADDING: f32 = 10.;
/// How long the caret stays visible or hidden before switching.
const CARET_BLINK_INTERVAL: Duration = Duration::from_millis(530);

/// A text field. Build it with `cx.new(|cx| TextBox::new(cx, "Placeholder"))`.
pub struct TextBox {
    text: String,
    /// The selected range in UTF-16 units; an empty range is a caret.
    selection: Range<usize>,
    /// When true, the caret sits at the start of `selection`.
    reversed: bool,
    /// The composing range while an IME is active, in UTF-16 units.
    marked: Option<Range<usize>>,
    placeholder: SharedString,
    focus: FocusHandle,
    /// Whether to draw the outer frame, fill and focus border.
    framed: bool,
    /// The field height; the default matches WinUI's 32 px control height.
    height: Pixels,
    /// Set during paint; the platform asks for text geometry by window position.
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// How far the text scrolls left to keep the caret in view.
    scroll_x: Pixels,
    /// The selection anchor while the mouse drags; `Some` also means dragging.
    drag_anchor: Option<usize>,
    /// Whether the caret is visible during the current blink phase.
    caret_visible: bool,
    /// Restart the blink cycle on the next render after text or selection activity.
    caret_blink_reset: bool,
    /// Timer that flips the caret while focused; dropped when the field loses focus.
    blink_task: Option<Task<()>>,
    /// Focus ring blend, 0 unfocused to 1 focused, eased over `FAST`.
    focus_from: f32,
    focus_to: f32,
    focus_at: Instant,
}

impl TextBox {
    pub fn new(cx: &mut Context<Self>, placeholder: impl Into<SharedString>) -> Self {
        Self {
            text: String::new(),
            selection: 0..0,
            reversed: false,
            marked: None,
            placeholder: placeholder.into(),
            focus: cx.focus_handle().tab_stop(true),
            framed: true,
            height: px(32.),
            bounds: Rc::new(Cell::new(None)),
            scroll_x: px(0.),
            drag_anchor: None,
            caret_visible: true,
            caret_blink_reset: false,
            blink_task: None,
            focus_from: 0.,
            focus_to: 0.,
            focus_at: Instant::now(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Removes the frame and fill so the field can sit inside a custom container.
    pub fn frameless(mut self) -> Self {
        self.framed = false;
        self
    }

    /// Sets the field height.
    pub fn height(mut self, height: Pixels) -> Self {
        self.height = height;
        self
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = single_line(&text.into());
        let end = utf16_len(&self.text);
        self.selection = end..end;
        self.reversed = false;
        self.marked = None;
        self.scroll_x = px(0.);
        self.drag_anchor = None;
        self.caret_visible = true;
        self.caret_blink_reset = true;
    }

    /// The caret position, which is the start of the range while reversed.
    fn caret(&self) -> usize {
        if self.reversed {
            self.selection.start
        } else {
            self.selection.end
        }
    }

    /// The fixed end a Shift-selection grows from.
    fn selection_anchor(&self) -> usize {
        if self.reversed {
            self.selection.end
        } else {
            self.selection.start
        }
    }

    fn set_range(&mut self, selection: Range<usize>, reversed: bool) {
        self.reversed = reversed && selection.start != selection.end;
        self.selection = selection;
    }

    fn notify_text(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.caret_visible = true;
        self.caret_blink_reset = true;
        window.notify_text_input_changed(&self.focus);
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn notify_selection(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.caret_visible = true;
        self.caret_blink_reset = true;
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
        self.set_range(caret..caret, false);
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
        self.set_range(selection_after(range.start, inserted, new_selected), false);
        self.notify_text(window, cx);
    }

    fn set_caret(&mut self, utf16: usize, window: &Window, cx: &mut Context<Self>) {
        self.set_range(utf16..utf16, false);
        self.marked = None;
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

    fn extend_left(&mut self, window: &Window, cx: &mut Context<Self>) {
        let target = prev_boundary(&self.text, self.caret());
        self.extend_to(target, window, cx);
    }

    fn extend_right(&mut self, window: &Window, cx: &mut Context<Self>) {
        let target = next_boundary(&self.text, self.caret());
        self.extend_to(target, window, cx);
    }

    fn extend_to(&mut self, target: usize, window: &Window, cx: &mut Context<Self>) {
        let (selection, reversed) = extended_selection(self.selection_anchor(), target);
        self.set_range(selection, reversed);
        self.marked = None;
        self.notify_selection(window, cx);
    }

    fn select_all(&mut self, window: &Window, cx: &mut Context<Self>) {
        let end = utf16_len(&self.text);
        self.set_range(0..end, false);
        self.marked = None;
        self.notify_selection(window, cx);
    }

    fn selected_text(&self) -> Option<String> {
        if self.selection.is_empty() {
            return None;
        }
        let start = byte_for_utf16(&self.text, self.selection.start);
        let end = byte_for_utf16(&self.text, self.selection.end);
        Some(self.text[start..end].to_string())
    }

    fn copy(&self, cx: &mut Context<Self>) {
        if let Some(text) = self.selected_text() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    fn cut(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.selection.is_empty() {
            return;
        }
        self.copy(cx);
        let range = self.selection.clone();
        self.replace(range, "", window, cx);
    }

    fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        let range = self.selection.clone();
        self.replace(range, &text, window, cx);
    }

    // shortcut: measurement assumes the UI font at 14 px; read the field's own
    // text style when apps can retheme typography.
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
        let x = (local.x - px(PADDING) + self.scroll_x).max(px(0.));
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

impl Render for TextBox {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let focused = self.focus.is_focused(window);
        let now = Instant::now();
        let reduce_motion = cx.reduce_motion();
        if reduce_motion {
            self.blink_task = None;
            self.caret_visible = true;
            self.caret_blink_reset = false;
        } else if focused {
            if self.caret_blink_reset || self.blink_task.is_none() {
                self.caret_visible = true;
                self.caret_blink_reset = false;
                self.blink_task = Some(spawn_caret_blink(window, cx));
            }
        } else {
            self.blink_task = None;
            self.caret_blink_reset = false;
        }
        let show_caret = focused && (reduce_motion || self.caret_visible);

        let focus_target = if focused { 1. } else { 0. };
        if (self.focus_to - focus_target).abs() > f32::EPSILON {
            self.focus_from = focus_blend(self.focus_from, self.focus_to, self.focus_at, now);
            self.focus_to = focus_target;
            self.focus_at = now;
        }
        let focus_t = if reduce_motion {
            self.focus_from = focus_target;
            self.focus_to = focus_target;
            self.focus_at = now;
            focus_target
        } else {
            let value = focus_blend(self.focus_from, self.focus_to, self.focus_at, now);
            if self.focus_from != self.focus_to
                && now.saturating_duration_since(self.focus_at) < motion::FAST
            {
                window.request_animation_frame();
            }
            value
        };

        let entity = cx.entity();
        let entity_id = cx.entity_id();
        let focus_for_input = self.focus.clone();
        let bounds_slot = self.bounds.clone();

        let line = self.shape_line(window);
        let caret_x = line
            .as_ref()
            .map(|line| line.x_for_index(byte_for_utf16(&self.text, self.caret())))
            .unwrap_or(px(0.));
        let line_width = line
            .as_ref()
            .map(|line| line.x_for_index(self.text.len()))
            .unwrap_or(px(0.));
        if let Some(bounds) = self.bounds.get() {
            let available = bounds.size.width - px(PADDING * 2.);
            self.scroll_x = scroll_offset(caret_x, line_width, available, self.scroll_x);
        }
        let scroll = self.scroll_x;
        let selection = if focused && !self.selection.is_empty() {
            line.as_ref().map(|line| {
                let start = line.x_for_index(byte_for_utf16(&self.text, self.selection.start));
                let end = line.x_for_index(byte_for_utf16(&self.text, self.selection.end));
                (start, end)
            })
        } else {
            None
        };
        let empty = self.text.is_empty();
        let content_top = px((self.height.as_f32() - 18.) / 2.);
        let text: SharedString = if empty {
            self.placeholder.clone()
        } else {
            self.text.clone().into()
        };

        let field = div()
            .id(("text-field", entity_id))
            .relative()
            .h(self.height)
            .w_full()
            .px(px(PADDING))
            .flex()
            .items_center()
            .overflow_hidden();
        let field = if self.framed {
            field
                .rounded(px(8.))
                .border_1()
                .bg(theme::blend(theme.wash, theme.wash_strong, focus_t))
                .border_color(theme::blend(theme.line, theme.signal_line, focus_t))
        } else {
            field
        };
        field
            .text_size(px(14.))
            .text_color(theme.text)
            .ui_font()
            .track_focus(&self.focus)
            .cursor_text()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    window.focus(&this.focus, cx);
                    let Some(index) = this.index_for_x(event.position, window) else {
                        return;
                    };
                    let anchor = if event.modifiers.shift {
                        this.extend_to(index, window, cx);
                        this.selection_anchor()
                    } else {
                        this.set_caret(index, window, cx);
                        index
                    };
                    this.drag_anchor = Some(anchor);
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, window, cx| {
                let Some(anchor) = this.drag_anchor else {
                    return;
                };
                if event.pressed_button != Some(MouseButton::Left) {
                    this.drag_anchor = None;
                    return;
                }
                let Some(index) = this.index_for_x(event.position, window) else {
                    return;
                };
                let (selection, reversed) = extended_selection(anchor, index);
                let reversed = reversed && !selection.is_empty();
                if this.selection != selection || this.reversed != reversed {
                    this.set_range(selection, reversed);
                    this.marked = None;
                    this.notify_selection(window, cx);
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, _| {
                    this.drag_anchor = None;
                }),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                let shift = event.keystroke.modifiers.shift;
                if event.keystroke.modifiers.control || event.keystroke.modifiers.platform {
                    match key {
                        "a" => this.select_all(window, cx),
                        "c" => this.copy(cx),
                        "x" => this.cut(window, cx),
                        "v" => this.paste(window, cx),
                        _ => {}
                    }
                    return;
                }
                match key {
                    "backspace" => this.backspace(window, cx),
                    "delete" => this.delete(window, cx),
                    "left" => {
                        if shift {
                            this.extend_left(window, cx);
                        } else {
                            this.move_left(window, cx);
                        }
                    }
                    "right" => {
                        if shift {
                            this.extend_right(window, cx);
                        } else {
                            this.move_right(window, cx);
                        }
                    }
                    "home" => {
                        if shift {
                            this.extend_to(0, window, cx);
                        } else {
                            this.set_caret(0, window, cx);
                        }
                    }
                    "end" => {
                        let end = utf16_len(&this.text);
                        if shift {
                            this.extend_to(end, window, cx);
                        } else {
                            this.set_caret(end, window, cx);
                        }
                    }
                    "tab" => {
                        if shift {
                            window.focus_prev(cx);
                        } else {
                            window.focus_next(cx);
                        }
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            }))
            .when_some(selection, |row, (start, end)| {
                row.child(
                    div()
                        .absolute()
                        .left(px(PADDING) + start - scroll)
                        .top(content_top)
                        .w(end - start)
                        .h(px(18.))
                        .rounded(px(3.))
                        .bg(Rgba {
                            a: 0.22,
                            ..theme.accent
                        }),
                )
            })
            .child(
                div()
                    .flex_none()
                    .whitespace_nowrap()
                    .ml(px(-scroll.as_f32()))
                    .when(empty, |text| text.text_color(theme.text_subtle).ml(px(2.)))
                    .child(text),
            )
            .when(show_caret, |row| {
                row.child(
                    div()
                        .absolute()
                        .left(px(PADDING) + caret_x - scroll)
                        .top(content_top)
                        .w(px(1.))
                        .h(px(18.))
                        .bg(theme.accent),
                )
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

/// Flips the caret while the field is focused. Dropping the task stops the timer.
fn spawn_caret_blink(window: &Window, cx: &mut Context<TextBox>) -> Task<()> {
    cx.spawn_in(window, async move |this, cx| {
        loop {
            cx.background_executor().timer(CARET_BLINK_INTERVAL).await;
            let alive = this
                .update(cx, |this, cx| {
                    this.caret_visible = !this.caret_visible;
                    cx.notify();
                })
                .is_ok();
            if !alive {
                break;
            }
        }
    })
}

/// The eased focus-ring blend at `now`.
fn focus_blend(from: f32, to: f32, at: Instant, now: Instant) -> f32 {
    if from == to {
        return to;
    }
    let elapsed = now.saturating_duration_since(at).as_secs_f32();
    let t = (elapsed / motion::FAST.as_secs_f32()).clamp(0., 1.);
    from + (to - from) * motion::ease_out(t)
}

impl EntityInputHandler for TextBox {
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
            reversed: self.reversed,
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
        let x = element_bounds.origin.x + px(PADDING) + self.x_for_utf16(range_utf16.start, window)
            - self.scroll_x;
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

/// The range and direction after moving the caret to `target` from `anchor`.
fn extended_selection(anchor: usize, target: usize) -> (Range<usize>, bool) {
    if target < anchor {
        (target..anchor, true)
    } else {
        (anchor..target, false)
    }
}

/// The offset that keeps `caret` inside `available`, moving `current` as little as possible.
fn scroll_offset(caret: Pixels, line: Pixels, available: Pixels, current: Pixels) -> Pixels {
    if available <= px(0.) {
        return px(0.);
    }
    let max_scroll = (line - available).max(px(0.));
    let mut scroll = current.max(px(0.)).min(max_scroll);
    if caret - scroll > available {
        scroll = caret - available;
    } else if caret < scroll {
        scroll = caret;
    }
    scroll.max(px(0.)).min(max_scroll)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_grows_from_its_anchor() {
        assert_eq!(extended_selection(5, 5), (5..5, false));
        assert_eq!(extended_selection(5, 8), (5..8, false));
        assert_eq!(extended_selection(5, 3), (3..5, true));
        assert_eq!(extended_selection(0, 0), (0..0, false));
    }

    #[test]
    fn scrolling_keeps_the_caret_in_view() {
        assert_eq!(scroll_offset(px(0.), px(0.), px(100.), px(0.)), px(0.));
        assert_eq!(scroll_offset(px(50.), px(50.), px(100.), px(0.)), px(0.));
        assert_eq!(scroll_offset(px(150.), px(150.), px(100.), px(0.)), px(50.));
        assert_eq!(scroll_offset(px(0.), px(150.), px(100.), px(50.)), px(0.));
        assert_eq!(
            scroll_offset(px(140.), px(150.), px(100.), px(200.)),
            px(50.)
        );
    }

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

    #[test]
    fn the_focus_ring_eases_between_states() {
        let at = Instant::now();
        assert_eq!(focus_blend(0., 1., at, at), 0.);
        let half = focus_blend(0., 1., at, at + motion::FAST / 2);
        assert!(half > 0.5 && half < 1.);
        assert!((focus_blend(0., 1., at, at + motion::FAST) - 1.).abs() < 1e-6);
    }
}
