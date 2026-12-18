//! Screen-level compositions built from Vitral controls and tokens.
//!
//! Patterns bundle Vitral's spacing, hierarchy and window conventions so app
//! screens stay consistent without choosing paddings or colors. Style overrides
//! are intentionally absent.

mod app_shell;
mod empty_state;
mod page;
mod page_header;
mod section;
mod settings_group;

pub use app_shell::AppShell;
pub use empty_state::EmptyState;
pub use page::Page;
pub use page_header::PageHeader;
pub use section::Section;
pub use settings_group::SettingsGroup;
