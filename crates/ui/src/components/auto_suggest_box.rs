//! A search text box with a query icon and submit event, like WinUI's `AutoSuggestBox`.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    App, Context, Entity, IntoElement, KeyDownEvent, Render, SharedString, Window, div, prelude::*,
};

use crate::components::TextBox;

type SuggestHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;

#[derive(Default)]
struct SuggestHandlers {
    text_changed: Option<SuggestHandler>,
    query_submitted: Option<SuggestHandler>,
}

/// A text field with a search icon, text-change notifications and a query submit.
///
/// ```no_run
/// use vitral_ui::prelude::*;
///
/// struct Demo;
///
/// fn build(cx: &mut Context<Demo>) -> Entity<AutoSuggestBox> {
///     cx.new(|cx| {
///         AutoSuggestBox::new(cx, "Search")
///             .on_text_changed(|_query, _, _| {})
///             .on_query_submitted(|_query, _, _| {})
///     })
/// }
/// ```
pub struct AutoSuggestBox {
    input: Entity<TextBox>,
    handlers: Rc<RefCell<SuggestHandlers>>,
    query_icon: SharedString,
    applied_icon: SharedString,
}

impl AutoSuggestBox {
    pub fn new(cx: &mut Context<Self>, placeholder: impl Into<SharedString>) -> Self {
        Self::new_with_query_icon(cx, placeholder, "\u{E721}")
    }

    pub fn new_with_query_icon(
        cx: &mut Context<Self>,
        placeholder: impl Into<SharedString>,
        query_icon: impl Into<SharedString>,
    ) -> Self {
        let handlers = Rc::new(RefCell::new(SuggestHandlers::default()));
        let callback_handlers = handlers.clone();
        let query_icon = query_icon.into();
        let input = cx.new(|cx| {
            TextBox::new(cx, placeholder)
                .leading_icon(query_icon.clone())
                .on_text_changed(move |text, window, cx| {
                    let handler = callback_handlers.borrow().text_changed.clone();
                    if let Some(handler) = handler {
                        handler(text, window, cx);
                    }
                })
        });
        Self {
            input,
            handlers,
            applied_icon: query_icon.clone(),
            query_icon,
        }
    }

    /// Changes the glyph drawn before the text. The default is the Search glyph.
    pub fn query_icon(mut self, glyph: impl Into<SharedString>) -> Self {
        self.query_icon = glyph.into();
        self
    }

    pub fn on_text_changed(self, handler: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.handlers.borrow_mut().text_changed = Some(Rc::new(handler));
        self
    }

    /// Runs when Enter is pressed in the field.
    pub fn on_query_submitted(
        self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.handlers.borrow_mut().query_submitted = Some(Rc::new(handler));
        self
    }

    pub fn text(&self, cx: &App) -> String {
        self.input.read(cx).text().to_string()
    }

    pub fn set_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| {
            input.set_text(text);
            cx.notify();
        });
    }

    /// The inner text field, for focus and programmatic access.
    pub fn input(&self) -> &Entity<TextBox> {
        &self.input
    }
}

impl Render for AutoSuggestBox {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.applied_icon != self.query_icon {
            let icon = self.query_icon.clone();
            self.applied_icon = icon.clone();
            self.input.update(cx, |input, cx| {
                input.set_leading_icon(Some(icon));
                cx.notify();
            });
        }
        let handlers = self.handlers.clone();
        let input = self.input.clone();
        let entity_id = cx.entity_id();
        div()
            .id(("auto-suggest-box", entity_id))
            .w_full()
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key != "enter" {
                    return;
                }
                let handler = handlers.borrow().query_submitted.clone();
                if let Some(handler) = handler {
                    let text = input.read(cx).text().to_string();
                    handler(&text, window, cx);
                }
            })
            .child(self.input.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handlers_start_empty() {
        let handlers = SuggestHandlers::default();
        assert!(handlers.text_changed.is_none());
        assert!(handlers.query_submitted.is_none());
    }
}
