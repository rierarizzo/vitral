//! Reusable behavior primitives, analogous to WinUI's Controls.Primitives.
//!
//! Primitives own interaction, focus and accessibility semantics. Visual style
//! stays in the components that compose them.

mod bounds_tracker;
mod button_base;
mod popup;
mod range_base;
pub(crate) mod scrollbar;
mod toggle_button;

pub use bounds_tracker::{BoundsHandler, BoundsTracker};
pub use button_base::ButtonBase;
pub use popup::{Popup, PopupMotion};
pub use range_base::{RangeBase, RangeBaseHandler};
pub use toggle_button::ToggleButton;
