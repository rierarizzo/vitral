//! # Vitral
//!
//! A Windows-first UI toolkit for Rust built directly on GPUI. It is a small
//! design system—theme, motion, scroll, WinUI-style components, layout and
//! screen patterns—not a XAML/WinUI port.
//!
//! This crate-level page is the API entry point. The longer guides live in the
//! repository (`https://github.com/rierarizzo/vitral`):
//!
//! - [`AGENTS.md`](https://github.com/rierarizzo/vitral/blob/master/AGENTS.md):
//!   hard rules and document map for coding agents.
//! - [Agent guide](https://github.com/rierarizzo/vitral/blob/master/docs/agent-guide.md):
//!   end-to-end workflow for building an app with Vitral.
//! - [App structure](https://github.com/rierarizzo/vitral/blob/master/docs/app-structure.md):
//!   layers, files and entry point.
//! - [Components](https://github.com/rierarizzo/vitral/blob/master/docs/components.md)
//!   and [design system](https://github.com/rierarizzo/vitral/blob/master/docs/design-system.md):
//!   inventory, tokens and visual rules.
//! - [Custom components](https://github.com/rierarizzo/vitral/blob/master/docs/custom-components.md):
//!   building missing UI the Vitral way.
//! - [Usage](https://github.com/rierarizzo/vitral/blob/master/docs/usage.md):
//!   recipes for screens, state, selection, themes, windows, motion and scroll.
//!
//! ## Quick start
//!
//! Add `gpui_platform` and `vitral-ui` to the app, then:
//!
//! 1. Call [`init`] once before opening a window, or use [`window::open`],
//!    which initializes Vitral for you.
//! 2. Import `vitral_ui::prelude::*` in UI files.
//! 3. Start screens from [`patterns::AppShell`] and [`patterns::Page`], then
//!    compose [`patterns`], [`layout`], [`components`] and [`primitives`].
//! 4. Read colors from [`theme::Theme::global`] (or semantic [`components::Surface`]
//!    and [`components::TextColor`]); never hard-code palette colors.
//!
//! ```no_run
//! use vitral_ui::prelude::*;
//!
//! struct NotesApp;
//!
//! impl Render for NotesApp {
//!     fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
//!         AppShell::new("notes-shell", "Notes").content(
//!             Page::new("notes-page")
//!                 .child(PageHeader::new("Home").description("Recent notes."))
//!                 .child(
//!                     Section::new("Recent").child(Card::new().child(
//!                         StackPanel::vertical()
//!                             .spacing(Space::M)
//!                             .child(TextBlock::new("Nothing here yet.")),
//!                     )),
//!                 ),
//!         )
//!     }
//! }
//! ```
//!
//! Start a new external app from `apps/template`; with
//! [`cargo-generate`](https://cargo-generate.github.io/cargo-generate/) run:
//!
//! ```text
//! cargo generate --git https://github.com/rierarizzo/vitral.git apps/template --name my-app
//! ```
//!
//! ## Usage contract
//!
//! - **Reuse first.** Check [components] (including [`patterns`], [`layout`]
//!   and [`primitives`]) before styling raw GPUI elements. Raw `div()`,
//!   `rgb()` and pixel gaps are an escape hatch for custom artwork/media,
//!   isolated in a focused component and documented.
//! - **Tokens only.** Spacing comes from [`spacing`]/[`spacing::Space`],
//!   corners from [`radius`], typography from [`components::TextBlock`] or
//!   [`theme::TypeScale`], control heights from [`metrics`], timings from
//!   [`motion`]. WinUI component metrics stay inside components.
//! - **State.** Most controls are controlled: the app stores the value, passes
//!   it on every render and updates it in callbacks with `cx.notify()`.
//!   [`components::TextBox`], [`components::AutoSuggestBox`],
//!   [`components::ComboBox`] and [`components::DropDownButton`] are
//!   entity-backed and created with `cx.new`. List/grid/selector callbacks
//!   report visible indices; keep stable IDs in app state and translate.
//! - **Accessibility.** Preserve focus, Tab order, Enter/Space activation,
//!   arrow/Escape navigation and accessible labels. Icon-only buttons require
//!   an accessible name.
//! - **Motion.** Use `with_animation` with the public `motion::ease_*`
//!   curves for declarative transitions; respect `cx.reduce_motion()`. Never
//!   call `Window::request_animation_frame` directly from app code. Manual
//!   tween state belongs to reusable components inside `crates/ui`.
//! - **Missing UI.** Build app-local primitives/components/patterns under
//!   `src/ui/` following the same builder API, tokens, states, accessibility
//!   and file layout as Vitral. Do not restyle a `div()` tree in screen code
//!   or edit the `vitral-ui` dependency from an app.
//! - **Structure.** Keep pure models/rules in `domain/`, app state in
//!   `application/`, platform adapters in `infrastructure/` and rendering in
//!   `ui/`.
//!
//! ## Find the right API
//!
//! | Need | Start at |
//! | --- | --- |
//! | App shell, pages, sections, settings, empty states | [`patterns`] |
//! | Single-line stacks and width classes | [`layout`] |
//! | Buttons, inputs, lists, navigation, menus, dialogs, text, surfaces | [`components`] |
//! | Reusable button/toggle/range/popup behavior for custom controls | [`primitives`] |
//! | Semantic colors, fonts and type ramp | [`theme`] |
//! | Spacing ramp, radii, control heights | [`spacing`], [`radius`], [`metrics`] |
//! | Window opening, theme preference and Mica backdrop | [`window`], [`backdrop`] |
//! | Motion timings and smooth scrolling | [`motion`], [`scroll`] |
//!
//! The prelude re-exports the names needed in UI files; the modules above
//! document each public type and builder. The examples in this documentation
//! are compile-checked by `cargo test --doc`.

pub use gpui;

pub mod backdrop;
pub mod components;
pub mod layout;
pub mod metrics;
pub mod motion;
pub mod patterns;
pub mod primitives;
pub mod radius;
mod roving;
pub mod scroll;
pub mod spacing;
pub mod theme;
pub mod window;

mod windows;

struct Initialized;

impl gpui::Global for Initialized {}

/// Installs Vitral's global theme and wires Tab / Shift-Tab to focus traversal.
/// Call once, before opening a window; later calls are no-ops.
pub fn init(cx: &mut gpui::App) {
    if cx.has_global::<Initialized>() {
        return;
    }
    cx.set_global(Initialized);
    theme::init(cx);
    motion::init(cx);
    scroll::init(cx);
    cx.observe_keystrokes(|event, window, cx| {
        if event.action.is_some() {
            return;
        }
        match tab_direction(&event.keystroke) {
            Some(true) => window.focus_prev(cx),
            Some(false) => window.focus_next(cx),
            None => {}
        }
    })
    .detach();
}

/// Shift-Tab is `Some(true)`, Tab is `Some(false)`, anything else is `None`.
fn tab_direction(keystroke: &gpui::Keystroke) -> Option<bool> {
    if keystroke.key != "tab"
        || keystroke.modifiers.control
        || keystroke.modifiers.alt
        || keystroke.modifiers.platform
    {
        return None;
    }
    Some(keystroke.modifiers.shift)
}

/// The names an app needs in every file that builds UI.
pub mod prelude {
    pub use crate::backdrop::{self, BackdropChoice};
    pub use crate::components::{
        AutoSuggestBox, Border, BrandMark, BreadcrumbBar, Button, ButtonSize, ButtonVariant, Card,
        CheckBox, ComboBox, ContentDialog, ContentDialogButton, ContextFlyout, CornerRadius,
        DropDownButton, Expander, Flyout, FlyoutPlacementMode, FontIcon, GradientBackdrop,
        GradientPalette, GridView, GridViewItem, HyperlinkButton, IconButton, IconToggleButton,
        IconToggleButtonAppearance, InfoBadge, InfoBadgeVariant, InfoBar, InfoBarSeverity,
        ItemsRepeater, ItemsStretch, ListView, ListViewItem, ListViewSelectionMode, MenuFlyout,
        MenuFlyoutItem, MenuFlyoutSeparator, NavigationView, NavigationViewItem, PaneDisplayMode,
        PaneTogglePlacement, PersonPicture, PipsPager, ProgressBar, ProgressRing, RadioButton,
        ScrollViewer, SelectionIndicatorAnimation, SelectorBar, SelectorBarAppearance,
        SelectorBarItem, SettingsCard, Slider, SliderAppearance, SpinButton, Surface, TextBlock,
        TextBox, TextColor, TextVariant, TitleBar, ToggleButton, ToggleSwitch, Tooltip,
        UniformGridLayout,
    };
    pub use crate::layout::{self, SizeClass, StackPanel, size_class};
    pub use crate::metrics;
    pub use crate::motion::MotionConfig;
    pub use crate::patterns::{AppShell, EmptyState, Page, PageHeader, Section, SettingsGroup};
    pub use crate::primitives::{BoundsTracker, PopupMotion};
    pub use crate::radius;
    pub use crate::scroll::{ScrollConfig, SmoothScroll};
    pub use crate::spacing::{self, Space};
    pub use crate::theme::{
        DisplayFont, Theme, ThemeBuilder, ThemeMode, ThemePreference, ThemeSet, TypeScale, UiFont,
    };
    pub use crate::window::{self, WindowConfig, WindowState};
    pub use gpui::prelude::*;
    pub use gpui::{App, Entity, ScrollHandle, Subscription, Window};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_tab_moves_focus() {
        let tab = gpui::Keystroke::parse("tab").unwrap();
        let shift_tab = gpui::Keystroke::parse("shift-tab").unwrap();
        let control_tab = gpui::Keystroke::parse("ctrl-tab").unwrap();
        assert_eq!(tab_direction(&tab), Some(false));
        assert_eq!(tab_direction(&shift_tab), Some(true));
        assert_eq!(tab_direction(&control_tab), None);
    }
}
