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

use unicode_segmentation::UnicodeSegmentation;

use gpui::{
    App, Bounds, ClipboardItem, Context, ElementInputHandler, EntityInputHandler, FocusHandle,
    Font, FontWeight, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, Pixels, Point, Render, Rgba, Role, ShapedLine, SharedString, Task,
    TextAlign, TextRun, UTF16Selection, Window, WrappedLine, canvas, div, fill, hsla, point,
    prelude::*, px, size,
};

use crate::components::FontIcon;
use crate::metrics;
use crate::motion;
use crate::radius;
use crate::spacing;
use crate::theme::{self, Theme, TypeScale, UiFont};

/// The field's horizontal padding; text starts at this x.
const PADDING: Pixels = spacing::M_NUDGE;
/// The leading icon glyph size.
const ICON_SIZE: Pixels = px(16.);
/// The gap between the leading icon and the text.
const ICON_GAP: Pixels = spacing::S_NUDGE;
/// The line height used by multiline fields.
const LINE_HEIGHT: f32 = 20.;
/// The top and bottom padding used by multiline fields.
const MULTILINE_PAD: Pixels = spacing::S;
/// How long the caret stays visible or hidden before switching.
const CARET_BLINK_INTERVAL: Duration = Duration::from_millis(530);

/// Called when typing, pasting or deleting changes the field text.
pub type TextChangedHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;
/// Called when Enter is pressed in a field with a submit handler.
pub type TextSubmitHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;

/// A text field. Build it with `cx.new(|cx| TextBox::new(cx, "Placeholder"))`.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// struct Demo;
///
/// fn build(cx: &mut Context<Demo>) -> Entity<TextBox> {
///     cx.new(|cx| {
///         TextBox::new(cx, "Search notes")
///             .on_text_changed(|_text, _, _| {})
///             .on_submit(|_text, _, _| {})
///     })
/// }
/// ```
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
    /// An optional glyph drawn before the text.
    leading_icon: Option<SharedString>,
    /// Whether Enter inserts a line break, like WinUI's `AcceptsReturn`.
    accepts_return: bool,
    /// The tallest the field may grow in multiline mode.
    max_height: Option<Pixels>,
    /// Called when text changes.
    on_text_changed: Option<TextChangedHandler>,
    /// Called on Enter when set; Shift+Enter still inserts a line break.
    on_submit: Option<TextSubmitHandler>,
    /// Set during paint; the platform asks for text geometry by window position.
    bounds: Rc<Cell<Option<Bounds<Pixels>>>>,
    /// How far the text scrolls left to keep the caret in view.
    scroll_x: Pixels,
    /// How far multiline text scrolls up to keep the caret in view.
    scroll_y: Pixels,
    /// The selection anchor while the mouse drags; `Some` also means dragging.
    drag_anchor: Option<usize>,
    /// Whether the caret is visible during the current blink phase.
    caret_visible: bool,
    /// Restart the blink cycle on the next render after text or selection activity.
    caret_blink_reset: bool,
    /// Timer that flips the caret while focused; dropped when the field loses focus.
    blink_task: Option<Task<()>>,
    /// Focus ring blend, 0 unfocused to 1 focused, eased over `FAST`.
    focus_progress: motion::Transition,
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
            height: metrics::CONTROL_HEIGHT,
            leading_icon: None,
            accepts_return: false,
            max_height: None,
            on_text_changed: None,
            on_submit: None,
            bounds: Rc::new(Cell::new(None)),
            scroll_x: px(0.),
            scroll_y: px(0.),
            drag_anchor: None,
            caret_visible: true,
            caret_blink_reset: false,
            blink_task: None,
            focus_progress: motion::Transition::new(0.),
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

    /// Draws a glyph before the text, like an AutoSuggestBox search icon.
    pub fn leading_icon(mut self, glyph: impl Into<SharedString>) -> Self {
        self.leading_icon = Some(glyph.into());
        self
    }

    pub fn set_leading_icon(&mut self, glyph: Option<SharedString>) {
        self.leading_icon = glyph;
    }

    /// Lets Enter insert line breaks and wraps text, like WinUI's `AcceptsReturn`.
    pub fn accepts_return(mut self, accepts: bool) -> Self {
        self.accepts_return = accepts;
        self
    }

    /// Caps the field height in multiline mode; extra text scrolls vertically.
    pub fn max_height(mut self, height: Pixels) -> Self {
        self.max_height = Some(height);
        self
    }

    pub fn on_text_changed(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_text_changed = Some(Rc::new(handler));
        self
    }

    /// Runs on Enter. With this set, Shift+Enter inserts a line break.
    pub fn on_submit(mut self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_submit = Some(Rc::new(handler));
        self
    }

    pub fn set_text(&mut self, text: impl Into<String>) {
        self.text = sanitize_text(&text.into(), self.accepts_return);
        let end = utf16_len(&self.text);
        self.selection = end..end;
        self.reversed = false;
        self.marked = None;
        self.scroll_x = px(0.);
        self.scroll_y = px(0.);
        self.drag_anchor = None;
        self.caret_visible = true;
        self.caret_blink_reset = true;
    }

    fn content_left(&self) -> f32 {
        PADDING.as_f32()
            + if self.leading_icon.is_some() {
                ICON_SIZE.as_f32() + ICON_GAP.as_f32()
            } else {
                0.
            }
    }

    fn wrap_width(&self, _window: &Window) -> Pixels {
        let width = self
            .bounds
            .get()
            .map(|bounds| bounds.size.width)
            .unwrap_or(px(320.));
        (width - px(self.content_left()) - PADDING).max(px(24.))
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

    fn notify_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.caret_visible = true;
        self.caret_blink_reset = true;
        window.notify_text_input_changed(&self.focus);
        window.notify_text_selection_changed(&self.focus);
        if let Some(handler) = self.on_text_changed.clone() {
            handler(&self.text, window, cx);
        }
        cx.notify();
    }

    fn notify_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
        let replacement = sanitize_text(replacement, self.accepts_return);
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
        let replacement = sanitize_text(replacement, self.accepts_return);
        self.text.replace_range(start..end, &replacement);
        let inserted = utf16_len(&replacement);
        self.marked = Some(range.start..range.start + inserted);
        self.set_range(selection_after(range.start, inserted, new_selected), false);
        self.notify_text(window, cx);
    }

    fn set_caret(&mut self, utf16: usize, window: &mut Window, cx: &mut Context<Self>) {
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

    fn move_left(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let caret = if self.selection.is_empty() {
            prev_boundary(&self.text, self.selection.start)
        } else {
            self.selection.start
        };
        self.set_caret(caret, window, cx);
    }

    fn move_right(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let caret = if self.selection.is_empty() {
            next_boundary(&self.text, self.selection.start)
        } else {
            self.selection.end
        };
        self.set_caret(caret, window, cx);
    }

    fn extend_left(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = prev_boundary(&self.text, self.caret());
        self.extend_to(target, window, cx);
    }

    fn extend_right(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let target = next_boundary(&self.text, self.caret());
        self.extend_to(target, window, cx);
    }

    fn extend_to(&mut self, target: usize, window: &mut Window, cx: &mut Context<Self>) {
        let (selection, reversed) = extended_selection(self.selection_anchor(), target);
        self.set_range(selection, reversed);
        self.marked = None;
        self.notify_selection(window, cx);
    }

    fn select_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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

    fn wrapped_lines(&self, window: &Window) -> Vec<HardLine> {
        shape_hard_lines(
            &self.text,
            window,
            self.wrap_width(window),
            hsla(0., 0., 0., 1.),
        )
    }

    fn index_for_x(&self, position: Point<Pixels>, window: &Window) -> Option<usize> {
        let bounds = self.bounds.get()?;
        let local = bounds.localize(&position)?;
        let x = (local.x - px(self.content_left()) + self.scroll_x).max(px(0.));
        Some(match self.shape_line(window) {
            Some(line) => utf16_len(&self.text[..line.closest_index_for_x(x)]),
            None => 0,
        })
    }

    fn index_for_point(&self, position: Point<Pixels>, window: &Window) -> Option<usize> {
        if !self.accepts_return {
            return self.index_for_x(position, window);
        }
        let bounds = self.bounds.get()?;
        let local = bounds.localize(&position)?;
        let lines = self.wrapped_lines(window);
        let local_text = point(
            local.x - px(self.content_left()),
            local.y - MULTILINE_PAD + self.scroll_y,
        );
        Some(index_for_hard_point(&lines, local_text, px(LINE_HEIGHT)))
    }

    fn vertical_target(&self, delta: i32, window: &Window) -> Option<usize> {
        let lines = self.wrapped_lines(window);
        let (x, y) = caret_in_lines(&lines, self.caret(), px(LINE_HEIGHT));
        let max_y = px(total_rows(&lines) as f32 * LINE_HEIGHT);
        let target_y = (y + px(LINE_HEIGHT * delta as f32)).clamp(px(0.), max_y);
        Some(index_for_hard_point(
            &lines,
            point(x, target_y),
            px(LINE_HEIGHT),
        ))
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
        let m = motion::Motion::from_app(cx);
        let now = Instant::now();
        if m.reduced {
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
        let show_caret = focused && (m.reduced || self.caret_visible);

        let focus_target = if focused { 1. } else { 0. };
        let (focus_t, focus_animating) =
            self.focus_progress
                .update(focus_target, m.fast, motion::ease_in_out, now, m.reduced);
        motion::request_frame(window, focus_animating);

        let entity = cx.entity();
        let entity_id = cx.entity_id();
        let focus_for_input = self.focus.clone();
        let bounds_slot = self.bounds.clone();

        let multiline = self.accepts_return;
        let wrap_width = self.wrap_width(window);
        let field_height;
        let content_left = self.content_left();
        if multiline {
            let lines = shape_hard_lines(&self.text, window, wrap_width, theme.text);
            let rows = total_rows(&lines);
            let content_height = px(rows as f32 * LINE_HEIGHT) + MULTILINE_PAD * 2.;
            field_height = match self.max_height {
                Some(max) => self.height.max(content_height.min(max.max(self.height))),
                None => self.height.max(content_height),
            };
            let (_, caret_y) = caret_in_lines(&lines, self.caret(), px(LINE_HEIGHT));
            let viewport_height = (field_height - MULTILINE_PAD * 2.).max(px(LINE_HEIGHT));
            let max_scroll = (content_height - field_height).max(px(0.));
            self.scroll_y = vertical_scroll_offset(
                caret_y,
                px(LINE_HEIGHT),
                viewport_height,
                self.scroll_y,
                max_scroll,
            );
        } else {
            field_height = self.height;
            self.scroll_y = px(0.);
        }

        let line = if multiline {
            None
        } else {
            self.shape_line(window)
        };
        let caret_x = line
            .as_ref()
            .map(|line| line.x_for_index(byte_for_utf16(&self.text, self.caret())))
            .unwrap_or(px(0.));
        let line_width = line
            .as_ref()
            .map(|line| line.x_for_index(self.text.len()))
            .unwrap_or(px(0.));
        if let Some(bounds) = self.bounds.get() {
            let available = bounds.size.width - px(content_left) - PADDING;
            self.scroll_x = scroll_offset(caret_x, line_width, available, self.scroll_x);
        }
        let scroll = self.scroll_x;
        let selection = if !multiline && focused && !self.selection.is_empty() {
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

        let mut field = div()
            .id(("text-field", entity_id))
            .role(if multiline {
                Role::MultilineTextInput
            } else {
                Role::TextInput
            })
            .aria_label(self.placeholder.clone())
            .aria_placeholder(self.placeholder.clone())
            .aria_value(self.text.clone())
            .relative()
            .w_full()
            .overflow_hidden();
        field = if multiline {
            field
                .h(field_height)
                .pl(px(content_left))
                .pr(PADDING)
                .py(MULTILINE_PAD)
        } else {
            field
                .h(self.height)
                .pl(px(content_left))
                .pr(PADDING)
                .flex()
                .items_center()
        };
        let field = if self.framed {
            field
                .rounded(radius::CONTROL)
                .border_1()
                .bg(theme::blend(theme.wash, theme.wash_strong, focus_t))
                .border_color(theme::blend(theme.line, theme.signal_line, focus_t))
        } else {
            field
        };
        let mut field = field
            .text_body()
            .text_color(theme.text)
            .ui_font()
            .track_focus(&self.focus)
            .cursor_text()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    window.focus(&this.focus, cx);
                    let Some(index) = this.index_for_point(event.position, window) else {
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
                let Some(index) = this.index_for_point(event.position, window) else {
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
                let ctrl = event.keystroke.modifiers.control || event.keystroke.modifiers.platform;
                if ctrl {
                    let handled = match key {
                        "a" => {
                            this.select_all(window, cx);
                            true
                        }
                        "c" => {
                            this.copy(cx);
                            true
                        }
                        "x" => {
                            this.cut(window, cx);
                            true
                        }
                        "v" => {
                            this.paste(window, cx);
                            true
                        }
                        "home" if this.accepts_return => {
                            if shift {
                                this.extend_to(0, window, cx);
                            } else {
                                this.set_caret(0, window, cx);
                            }
                            true
                        }
                        "end" if this.accepts_return => {
                            let end = utf16_len(&this.text);
                            if shift {
                                this.extend_to(end, window, cx);
                            } else {
                                this.set_caret(end, window, cx);
                            }
                            true
                        }
                        _ => false,
                    };
                    if handled {
                        cx.stop_propagation();
                    }
                    return;
                }
                match key {
                    "enter" => {
                        let submit = this.on_submit.clone();
                        if !shift && let Some(handler) = submit {
                            cx.stop_propagation();
                            let text = this.text.clone();
                            handler(&text, window, cx);
                        } else if this.accepts_return {
                            cx.stop_propagation();
                            let range = this.selection.clone();
                            this.replace(range, "\n", window, cx);
                        }
                    }
                    "up" | "down" if this.accepts_return => {
                        let delta = if key == "up" { -1 } else { 1 };
                        if let Some(target) = this.vertical_target(delta, window) {
                            if shift {
                                this.extend_to(target, window, cx);
                            } else {
                                this.set_caret(target, window, cx);
                            }
                        }
                    }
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
                        let target = if this.accepts_return {
                            logical_line_bounds(&this.text, this.caret()).0
                        } else {
                            0
                        };
                        if shift {
                            this.extend_to(target, window, cx);
                        } else {
                            this.set_caret(target, window, cx);
                        }
                    }
                    "end" => {
                        let target = if this.accepts_return {
                            logical_line_bounds(&this.text, this.caret()).1
                        } else {
                            utf16_len(&this.text)
                        };
                        if shift {
                            this.extend_to(target, window, cx);
                        } else {
                            this.set_caret(target, window, cx);
                        }
                    }
                    _ => {}
                }
            }));

        if let Some(glyph) = self.leading_icon.clone() {
            field = field.child(
                div()
                    .absolute()
                    .left(PADDING)
                    .top(px(0.))
                    .h(field_height)
                    .flex()
                    .items_center()
                    .text_color(theme.text_muted)
                    .child(FontIcon::new(glyph).size(ICON_SIZE)),
            );
        }

        if multiline {
            let text_for_paint = self.text.clone();
            let placeholder = self.placeholder.clone();
            let selection_for_paint = if focused && !self.selection.is_empty() {
                Some(self.selection.clone())
            } else {
                None
            };
            let accent = theme.accent;
            let text_color = theme.text;
            let subtle_color = theme.text_subtle;
            let scroll_y = self.scroll_y;
            let caret_for_paint = self.caret();
            field = field.child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        let previous = bounds_slot.get().map(|b| b.size.width);
                        bounds_slot.set(Some(bounds));
                        if previous != Some(bounds.size.width) {
                            window.refresh();
                        }
                        window.handle_input(
                            &focus_for_input,
                            ElementInputHandler::new(bounds, entity),
                            cx,
                        );
                        let lines =
                            shape_hard_lines(&text_for_paint, window, wrap_width, text_color);
                        let origin_x = bounds.origin.x + px(content_left);
                        let origin_y = bounds.origin.y + MULTILINE_PAD - scroll_y;
                        if text_for_paint.is_empty() {
                            let placeholder_lines =
                                shape_hard_lines(&placeholder, window, wrap_width, subtle_color);
                            if let Some(layout) = placeholder_lines
                                .first()
                                .and_then(|line| line.layout.as_ref())
                            {
                                let _ = layout.paint(
                                    point(origin_x, origin_y),
                                    px(LINE_HEIGHT),
                                    TextAlign::Left,
                                    None,
                                    window,
                                    cx,
                                );
                            }
                        } else {
                            if let Some(selection) = &selection_for_paint {
                                paint_selection(
                                    &lines,
                                    selection,
                                    origin_x,
                                    origin_y,
                                    px(LINE_HEIGHT),
                                    wrap_width,
                                    accent,
                                    window,
                                );
                            }
                            let mut row_offset = 0usize;
                            for line in &lines {
                                if let Some(layout) = &line.layout {
                                    let origin = point(
                                        origin_x,
                                        origin_y + px(row_offset as f32 * LINE_HEIGHT),
                                    );
                                    let _ = layout.paint(
                                        origin,
                                        px(LINE_HEIGHT),
                                        TextAlign::Left,
                                        None,
                                        window,
                                        cx,
                                    );
                                }
                                row_offset += line.rows;
                            }
                        }
                        if show_caret {
                            let (caret_x, caret_y) =
                                caret_in_lines(&lines, caret_for_paint, px(LINE_HEIGHT));
                            let origin = point(origin_x + caret_x, origin_y + caret_y);
                            window.paint_quad(fill(
                                Bounds::new(origin, size(px(1.), px(LINE_HEIGHT))),
                                accent,
                            ));
                        }
                    },
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            );
        } else {
            field = field
                .when_some(selection, |row, (start, end)| {
                    row.child(
                        div()
                            .absolute()
                            .left(px(content_left) + start - scroll)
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
                        .when(empty, |text| text.text_color(theme.text_subtle))
                        .child(text),
                )
                .when(show_caret, |row| {
                    row.child(
                        div()
                            .absolute()
                            .left(px(content_left) + caret_x - scroll)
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
                );
        }
        field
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
        let range = resolve_input_range(range, self.marked.as_ref(), &self.selection);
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
        let range = resolve_input_range(range, self.marked.as_ref(), &self.selection);
        self.replace_and_mark(range, new_text, new_selected_range, window, cx);
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        if self.accepts_return {
            let lines = self.wrapped_lines(window);
            let (x, y) = caret_in_lines(&lines, range_utf16.start, px(LINE_HEIGHT));
            let origin = point(
                element_bounds.origin.x + px(self.content_left()) + x,
                element_bounds.origin.y + MULTILINE_PAD + y - self.scroll_y,
            );
            return Some(Bounds::new(origin, size(px(1.), px(LINE_HEIGHT))));
        }
        let x = element_bounds.origin.x
            + px(self.content_left())
            + self.x_for_utf16(range_utf16.start, window)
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
            self.index_for_point(point, window)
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

/// A single-line field drops the line breaks a paste can carry; a multiline
/// field normalizes them to `\n`.
fn sanitize_text(text: &str, accepts_return: bool) -> String {
    if accepts_return {
        text.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        text.chars()
            .filter(|ch| !matches!(ch, '\n' | '\r'))
            .collect()
    }
}

struct HardLine {
    start: usize,
    text: String,
    layout: Option<WrappedLine>,
    rows: usize,
}

fn shape_hard_lines(
    text: &str,
    window: &Window,
    wrap_width: Pixels,
    color: impl Into<gpui::Hsla>,
) -> Vec<HardLine> {
    let color = color.into();
    let mut lines = Vec::new();
    let mut start = 0usize;
    for part in text.split('\n') {
        let layout = if part.is_empty() {
            None
        } else {
            let run = TextRun {
                len: part.len(),
                font: Font {
                    family: theme::ui_font(),
                    features: theme::ui_font_features(),
                    weight: FontWeight::NORMAL,
                    ..Default::default()
                },
                color,
                ..Default::default()
            };
            window
                .text_system()
                .shape_text(
                    SharedString::from(part.to_owned()),
                    px(14.),
                    &[run],
                    Some(wrap_width),
                    None,
                )
                .ok()
                .and_then(|mut shaped| shaped.pop())
        };
        let rows = layout
            .as_ref()
            .map(|layout| layout.wrap_boundaries().len() + 1)
            .unwrap_or(1);
        lines.push(HardLine {
            start,
            text: part.to_owned(),
            layout,
            rows,
        });
        start += utf16_len(part) + 1;
    }
    lines
}

fn total_rows(lines: &[HardLine]) -> usize {
    lines.iter().map(|line| line.rows).sum::<usize>().max(1)
}

fn caret_in_lines(lines: &[HardLine], caret_utf16: usize, line_height: Pixels) -> (Pixels, Pixels) {
    if lines.is_empty() {
        return (px(0.), px(0.));
    }
    let mut chosen = lines.len() - 1;
    let mut row_offset = 0usize;
    for (ix, line) in lines.iter().enumerate() {
        let len = utf16_len(&line.text);
        if caret_utf16 <= line.start + len {
            chosen = ix;
            break;
        }
        row_offset += line.rows;
    }
    let line = &lines[chosen];
    let local = caret_utf16
        .saturating_sub(line.start)
        .min(utf16_len(&line.text));
    let base_y = px(row_offset as f32 * line_height.as_f32());
    if let Some(layout) = &line.layout {
        let byte = byte_for_utf16(&line.text, local);
        if let Some(position) = layout.position_for_index(byte, line_height) {
            return (position.x, base_y + position.y);
        }
    }
    (px(0.), base_y)
}

fn index_for_hard_point(lines: &[HardLine], position: Point<Pixels>, line_height: Pixels) -> usize {
    if lines.is_empty() {
        return 0;
    }
    let y = position.y.as_f32().max(0.);
    let x = position.x.max(px(0.));
    let mut row_offset = 0usize;
    for (ix, line) in lines.iter().enumerate() {
        let line_top = row_offset as f32 * line_height.as_f32();
        let line_bottom = (row_offset + line.rows) as f32 * line_height.as_f32();
        let last = ix + 1 == lines.len();
        if y < line_bottom || last {
            if let Some(layout) = &line.layout {
                let local_y = (y - line_top).max(0.);
                let byte =
                    match layout.closest_index_for_position(point(x, px(local_y)), line_height) {
                        Ok(byte) | Err(byte) => byte,
                    };
                let mut byte = byte.min(line.text.len());
                while !line.text.is_char_boundary(byte) {
                    byte -= 1;
                }
                return line.start + utf16_len(&line.text[..byte]);
            }
            return line.start;
        }
        row_offset += line.rows;
    }
    let last = lines.last().expect("lines checked above");
    last.start + utf16_len(&last.text)
}

#[allow(clippy::too_many_arguments)]
fn paint_selection(
    lines: &[HardLine],
    selection: &Range<usize>,
    origin_x: Pixels,
    origin_y: Pixels,
    line_height: Pixels,
    wrap_width: Pixels,
    accent: Rgba,
    window: &mut Window,
) {
    let color = Rgba { a: 0.22, ..accent };
    let mut row_offset = 0usize;
    for line in lines {
        let line_len = utf16_len(&line.text);
        let line_start = line.start;
        let line_end = line.start + line_len;
        let start = selection.start.max(line_start);
        let end = selection.end.min(line_end);
        if start < end
            && let Some(layout) = &line.layout
        {
            let local_start = start - line_start;
            let local_end = end - line_start;
            let byte_start = byte_for_utf16(&line.text, local_start);
            let byte_end = byte_for_utf16(&line.text, local_end);
            let start_pos = layout
                .position_for_index(byte_start, line_height)
                .unwrap_or_default();
            let end_pos = layout
                .position_for_index(byte_end, line_height)
                .unwrap_or_default();
            let base_y = origin_y + px(row_offset as f32 * line_height.as_f32());
            if (start_pos.y - end_pos.y).abs() < px(0.5) {
                let width = (end_pos.x - start_pos.x).max(px(0.));
                if width > px(0.) {
                    window.paint_quad(fill(
                        Bounds::new(
                            point(origin_x + start_pos.x, base_y + start_pos.y),
                            size(width, line_height),
                        ),
                        color,
                    ));
                }
            } else {
                let first_row = (start_pos.y.as_f32() / line_height.as_f32()).floor() as i32;
                let last_row = (end_pos.y.as_f32() / line_height.as_f32()).floor() as i32;
                for row in first_row..=last_row {
                    let x0 = if row == first_row {
                        start_pos.x
                    } else {
                        px(0.)
                    };
                    let x1 = if row == last_row {
                        end_pos.x
                    } else {
                        wrap_width
                    };
                    if x1 > x0 {
                        window.paint_quad(fill(
                            Bounds::new(
                                point(
                                    origin_x + x0,
                                    base_y + px(row as f32 * line_height.as_f32()),
                                ),
                                size(x1 - x0, line_height),
                            ),
                            color,
                        ));
                    }
                }
            }
        }
        row_offset += line.rows;
    }
}

fn logical_line_bounds(text: &str, caret_utf16: usize) -> (usize, usize) {
    let byte = byte_for_utf16(text, caret_utf16);
    let start_byte = text[..byte].rfind('\n').map(|ix| ix + 1).unwrap_or(0);
    let end_byte = text[byte..]
        .find('\n')
        .map(|ix| byte + ix)
        .unwrap_or(text.len());
    (utf16_len(&text[..start_byte]), utf16_len(&text[..end_byte]))
}

fn vertical_scroll_offset(
    caret_y: Pixels,
    line_height: Pixels,
    viewport: Pixels,
    current: Pixels,
    max_scroll: Pixels,
) -> Pixels {
    let mut scroll = current.max(px(0.)).min(max_scroll);
    if caret_y < scroll {
        scroll = caret_y;
    } else if caret_y + line_height > scroll + viewport {
        scroll = caret_y + line_height - viewport;
    }
    scroll.max(px(0.)).min(max_scroll)
}

fn resolve_input_range(
    range: Option<Range<usize>>,
    marked: Option<&Range<usize>>,
    selection: &Range<usize>,
) -> Range<usize> {
    range
        .or_else(|| marked.cloned())
        .unwrap_or_else(|| selection.clone())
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
    match text[..byte].grapheme_indices(true).next_back() {
        Some((start, _)) => utf16_len(&text[..start]),
        None => 0,
    }
}

fn next_boundary(text: &str, utf16: usize) -> usize {
    let byte = byte_for_utf16(text, utf16);
    match text[byte..].graphemes(true).next() {
        Some(grapheme) => utf16 + grapheme.encode_utf16().count(),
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
    fn grapheme_boundaries_keep_emoji_and_combining_marks_whole() {
        let heart = "❤️a";
        assert_eq!(next_boundary(heart, 0), 2);
        assert_eq!(prev_boundary(heart, 2), 0);
        let accented = "e\u{301}x";
        assert_eq!(next_boundary(accented, 0), 2);
        assert_eq!(prev_boundary(accented, 2), 0);
        let family = "👨‍👩‍👧";
        assert_eq!(next_boundary(family, 0), 8);
        assert_eq!(prev_boundary(family, 8), 0);
    }

    #[test]
    fn ime_selection_stays_inside_the_inserted_text() {
        assert_eq!(selection_after(3, 2, Some(0..1)), 3..4);
        assert_eq!(selection_after(3, 2, Some(1..2)), 4..5);
        assert_eq!(selection_after(3, 2, Some(1..9)), 4..5);
        assert_eq!(selection_after(3, 0, None), 3..3);
    }

    #[test]
    fn ime_updates_replace_the_existing_composition_when_no_range_is_supplied() {
        let selection = 4..4;
        let marked = 3..4;
        assert_eq!(
            resolve_input_range(Some(1..2), Some(&marked), &selection),
            1..2
        );
        assert_eq!(resolve_input_range(None, Some(&marked), &selection), 3..4);
        assert_eq!(resolve_input_range(None, None, &selection), selection);
    }

    #[test]
    fn pasted_line_breaks_stay_out_of_a_single_line_field() {
        assert_eq!(sanitize_text("a\r\nb", false), "ab");
    }

    #[test]
    fn multiline_fields_normalize_line_breaks() {
        assert_eq!(sanitize_text("a\r\nb\rc", true), "a\nb\nc");
    }

    #[test]
    fn logical_lines_surround_the_caret() {
        let text = "one\ntwo\nthree";
        assert_eq!(logical_line_bounds(text, 1), (0, 3));
        assert_eq!(logical_line_bounds(text, 4), (4, 7));
        assert_eq!(logical_line_bounds(text, 8), (8, 13));
        assert_eq!(logical_line_bounds("", 0), (0, 0));
    }

    #[test]
    fn vertical_scroll_follows_the_caret() {
        let lh = px(20.);
        let viewport = px(40.);
        let max_scroll = px(60.);
        assert_eq!(
            vertical_scroll_offset(px(0.), lh, viewport, px(0.), max_scroll),
            px(0.)
        );
        assert_eq!(
            vertical_scroll_offset(px(80.), lh, viewport, px(0.), max_scroll),
            px(60.)
        );
        assert_eq!(
            vertical_scroll_offset(px(20.), lh, viewport, px(40.), max_scroll),
            px(20.)
        );
    }

    #[test]
    fn the_focus_ring_eases_between_states() {
        let at = Instant::now();
        let mut transition = motion::Transition::new(0.);
        assert_eq!(
            transition.update(1., motion::FAST, motion::ease_in_out, at, false),
            (0., true)
        );
        let half = transition.value_at(at + motion::FAST / 2, motion::FAST, motion::ease_in_out);
        assert!(half > 0.1 && half < 1.);
        let done = transition.update(
            1.,
            motion::FAST,
            motion::ease_in_out,
            at + motion::FAST,
            false,
        );
        assert_eq!(done, (1., false));
    }
}
