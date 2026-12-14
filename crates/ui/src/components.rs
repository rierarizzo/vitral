//! The widgets Vitral provides.

mod badge;
mod button;
mod card;
mod checkbox;
mod drop_down_button;
mod font_icon;
mod icon_button;
mod navigation_view;
mod progress;
mod segmented;
mod slider;
mod switch;
mod text_field;
mod title_bar;

pub use badge::{Badge, BadgeVariant};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use card::Card;
pub use checkbox::Checkbox;
pub use drop_down_button::{DropDownButton, MenuFlyoutItem};
pub use font_icon::FontIcon;
pub use icon_button::IconButton;
pub use navigation_view::{NavigationView, NavigationViewItem};
pub use progress::ProgressBar;
pub use segmented::Segmented;
pub use slider::Slider;
pub use switch::Switch;
pub use text_field::TextField;
pub use title_bar::TitleBar;
