//! Application pages and their navigation metadata.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Chats,
    Calls,
    Updates,
    Saved,
    Archived,
    Settings,
}

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Self::Chats => "Chats",
            Self::Calls => "Llamadas",
            Self::Updates => "Novedades",
            Self::Saved => "Guardados",
            Self::Archived => "Archivados",
            Self::Settings => "Ajustes",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Chats => "\u{E8BD}",
            Self::Calls => "\u{E717}",
            Self::Updates => "\u{E91B}",
            Self::Saved => "\u{E734}",
            Self::Archived => "\u{E7B8}",
            Self::Settings => "\u{E713}",
        }
    }
}
