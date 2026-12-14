//! The WinUI-style components Vitral provides.

mod button;
mod card;
mod check_box;
mod drop_down_button;
mod font_icon;
mod icon_button;
mod info_badge;
mod navigation_view;
mod progress;
mod selector_bar;
mod slider;
mod text_box;
mod title_bar;
mod toggle_switch;

pub use button::{Button, ButtonSize, ButtonVariant};
pub use card::Card;
pub use check_box::CheckBox;
pub use drop_down_button::{DropDownButton, MenuFlyoutItem};
pub use font_icon::FontIcon;
pub use icon_button::IconButton;
pub use info_badge::{InfoBadge, InfoBadgeVariant};
pub use navigation_view::{NavigationView, NavigationViewItem};
pub use progress::ProgressBar;
pub use selector_bar::SelectorBar;
pub use slider::Slider;
pub use text_box::TextBox;
pub use title_bar::TitleBar;
pub use toggle_switch::ToggleSwitch;
