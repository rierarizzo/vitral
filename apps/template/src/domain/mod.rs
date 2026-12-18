//! Pure navigation domain for the template app.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TemplatePage {
    Home,
    Archive,
    Settings,
}

impl TemplatePage {
    pub fn title(self) -> &'static str {
        match self {
            Self::Home => "Inicio",
            Self::Archive => "Archivados",
            Self::Settings => "Ajustes",
        }
    }

    pub fn index(self) -> usize {
        match self {
            Self::Home => 0,
            Self::Archive => 1,
            Self::Settings => 2,
        }
    }
}
