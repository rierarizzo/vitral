//! An on/off switch, composed from the ToggleButton primitive.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnimationExt as _, App, ElementId, IntoElement, ParentElement, RenderOnce, Rgba, Role,
    SharedString, StyleRefinement, Styled, Window, div, prelude::*, px,
};

use crate::motion::{self, Recent};
use crate::primitives::ToggleButton;
use crate::theme::{self, Theme};

thread_local! {
    /// The switch toggled moments ago, with a serial per toggle. Only it animates, and only
    /// while the toggle is fresh, so mounting the page again later doesn't replay it.
    static LAST_TOGGLE: RefCell<Recent> = const { RefCell::new(Recent::new()) };
}

/// How far the thumb moves between off and on: track width less border, padding and thumb.
const TRAVEL: f32 = 18.;

/// What a switch runs when its state changes.
pub type ToggleSwitchHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// A switch with an optional label.
#[derive(IntoElement)]
pub struct ToggleSwitch {
    id: ElementId,
    on: bool,
    label: Option<SharedString>,
    disabled: bool,
    on_change: Option<ToggleSwitchHandler>,
    refine: StyleRefinement,
}

impl ToggleSwitch {
    pub fn new(id: impl Into<ElementId>, on: bool) -> Self {
        Self {
            id: id.into(),
            on,
            label: None,
            disabled: false,
            on_change: None,
            refine: StyleRefinement::default(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for ToggleSwitch {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.refine
    }
}

impl RenderOnce for ToggleSwitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = *Theme::global(cx);
        let id = self.id;
        let on = self.on;
        let disabled = self.disabled;
        let on_change = self.on_change;
        let window_id = window.window_handle().window_id();

        let playing = if cx.reduce_motion() {
            None
        } else {
            LAST_TOGGLE.with_borrow(|last| {
                last.serial(window_id, &id, motion::FAST + Duration::from_millis(50))
            })
        };
        let toggle_id = id.clone();

        let track = div()
            .flex_none()
            .w(px(40.))
            .h(px(20.))
            .flex()
            .items_center()
            .px(px(3.))
            .rounded(px(999.))
            .border_1();
        let thumb = div().flex_none().size(px(14.)).rounded(px(999.));

        let track = match playing {
            Some(serial) => {
                let thumb =
                    thumb.with_animation(("switch-thumb", serial), motion::fast(), move |el, t| {
                        let at = if on { t } else { 1. - t };
                        el.ml(px(TRAVEL * at)).bg(theme::blend(
                            thumb_color(!on, disabled, &theme),
                            thumb_color(on, disabled, &theme),
                            t,
                        ))
                    });
                track
                    .child(thumb)
                    .with_animation(("switch-track", serial), motion::fast(), move |el, t| {
                        el.bg(theme::blend(
                            track_color(!on, disabled, &theme),
                            track_color(on, disabled, &theme),
                            t,
                        ))
                        .border_color(theme::blend(
                            track_border(!on, disabled, &theme),
                            track_border(on, disabled, &theme),
                            t,
                        ))
                    })
                    .into_any_element()
            }
            None => track
                .bg(track_color(on, disabled, &theme))
                .border_color(track_border(on, disabled, &theme))
                .child(
                    thumb
                        .ml(px(if on { TRAVEL } else { 0. }))
                        .bg(thumb_color(on, disabled, &theme)),
                )
                .into_any_element(),
        };

        let label = self.label;
        let mut row = ToggleButton::new(id, on)
            .role(Role::Switch)
            .disabled(disabled)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .text_size(px(14.))
            .text_color(if disabled {
                theme.text_disabled
            } else {
                theme.text
            });
        if let Some(label) = label.clone() {
            row = row.accessibility_label(label);
        }
        row = row.children(label).child(track);

        if !disabled {
            row = row
                .focus_visible(move |style| style.shadow(vec![theme::focus_ring(&theme)]))
                .cursor_pointer();
        }
        row = row.on_change(move |next, window, cx| {
            LAST_TOGGLE.with_borrow_mut(|last| {
                last.note(window.window_handle().window_id(), &toggle_id);
            });
            if let Some(handler) = &on_change {
                handler(next, window, cx);
            }
        });

        row.style().refine(&self.refine);
        row
    }
}

/// The track's fill for a state.
fn track_color(on: bool, disabled: bool, theme: &Theme) -> Rgba {
    match (on, disabled) {
        (true, false) => theme.accent,
        (false, false) => theme.wash_strong,
        (true, true) => theme.fill_disabled,
        (false, true) => theme.wash,
    }
}

/// The track's edge for a state.
fn track_border(on: bool, disabled: bool, theme: &Theme) -> Rgba {
    match (on, disabled) {
        (true, false) => theme.accent,
        (false, false) => theme.line_strong,
        _ => theme.line,
    }
}

/// The thumb's fill for a state.
fn thumb_color(on: bool, disabled: bool, theme: &Theme) -> Rgba {
    match (on, disabled) {
        (true, false) => theme.on_accent,
        (false, false) => theme.text_muted,
        (_, true) => theme.text_disabled,
    }
}
