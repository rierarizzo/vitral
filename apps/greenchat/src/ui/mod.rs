//! Presentation layer for GreenChat.

pub(crate) mod components;
pub(crate) mod patterns;

use gpui::{
    AnimationExt as _, Context, IntoElement, KeyDownEvent, ObjectFit, ParentElement, Render,
    Styled, StyledImage, Window, div, img, prelude::*, px,
};
use vitral_ui::motion;
use vitral_ui::prelude::*;
use vitral_ui::theme::Theme;

use crate::application::controller::GreenChat;
use crate::domain::page::Page;
use crate::infrastructure::theme::GreenChatColors;

const TITLE_SUBTITLE: &str = "Modo demo · datos de ejemplo";

impl Render for GreenChat {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let colors = GreenChatColors::from_theme(&theme);

        let main_content = match self.page {
            Page::Chats => self.render_chats(&theme, &colors, window, cx),
            Page::Calls => self.render_calls(&theme, &colors, cx),
            Page::Updates => self.render_updates(&theme, &colors, window, cx),
            Page::Saved => self.render_saved(&theme, &colors, cx),
            Page::Archived => self.render_archived(&theme, &colors, cx),
            Page::Settings => self.render_settings(&theme, &colors, cx),
        };
        let base = self.window_state.base_color(&theme);
        let main_bg = match self.page {
            Page::Chats => colors.conversation_bg,
            _ => base,
        };
        let page = div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .child(main_content);
        let page_enter = page
            .with_animation(
                ("greenchat-page-enter", self.page as usize),
                motion::MotionConfig::global(cx).enter_animation(),
                |el, t| el.opacity(t).relative().top(px((1. - t) * 6.)),
            )
            .into_any_element();

        let mut root = div()
            .id("greenchat-root")
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(base)
            .text_color(theme.text)
            .ui_font()
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.modifiers.control
                    && !event.keystroke.modifiers.shift
                    && event.keystroke.key.to_lowercase() == "n"
                {
                    cx.stop_propagation();
                    this.new_chat_dialog = true;
                    cx.notify();
                }
            }))
            .child(
                TitleBar::new("greenchat-title-bar", "GreenChat")
                    .subtitle(TITLE_SUBTITLE)
                    .icon(
                        div()
                            .size(px(20.))
                            .rounded(radius::CONTROL)
                            .overflow_hidden()
                            .child(img("AppIcon.png").size_full().object_fit(ObjectFit::Cover)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.navigation(cx))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_hidden()
                            .rounded_tl(px(8.))
                            .border_t_1()
                            .border_l_1()
                            .border_color(theme.line)
                            .bg(main_bg)
                            .child(page_enter),
                    ),
            );

        for overlay in self.render_overlays(&theme, &colors, cx) {
            root = root.child(overlay);
        }
        root
    }
}
