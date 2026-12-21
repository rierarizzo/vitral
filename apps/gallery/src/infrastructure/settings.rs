//! Small persistent settings for Gallery.
//!
//! Stored as a plain `key=value` file under the user's config directory so the
//! app keeps no extra dependencies.

use std::path::PathBuf;

const GRADIENT_KEY: &str = "gradient=";

fn settings_path() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("vitral-gallery").join("settings.txt"))
}

/// Reads the gradient toggle; defaults to on when the file is missing or invalid.
pub fn load_gradient_enabled() -> bool {
    settings_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| parse_gradient_enabled(&text))
        .unwrap_or(true)
}

/// Writes the gradient toggle; errors are ignored because settings are best-effort.
pub fn save_gradient_enabled(enabled: bool) {
    let Some(path) = settings_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, format!("{GRADIENT_KEY}{enabled}\n"));
}

fn parse_gradient_enabled(text: &str) -> Option<bool> {
    text.lines().find_map(|line| {
        let value = line.trim().strip_prefix(GRADIENT_KEY)?;
        match value.trim() {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradient_setting_parses_known_values_and_ignores_the_rest() {
        assert_eq!(parse_gradient_enabled("gradient=true\n"), Some(true));
        assert_eq!(
            parse_gradient_enabled("theme=dark\ngradient=false\n"),
            Some(false)
        );
        assert_eq!(parse_gradient_enabled("gradient=maybe\n"), None);
        assert_eq!(parse_gradient_enabled(""), None);
    }
}
