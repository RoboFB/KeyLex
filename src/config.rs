//! The `keylex.toml` file format. See `examples/keylex.toml` for a tour.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use crate::keys::Layout;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Layout for targets that bind characters instead of key positions.
    #[serde(default)]
    pub layout: Layout,
    #[serde(default, rename = "bind")]
    pub binds: Vec<Bind>,
}

/// One `[[bind]]` entry: a chord and what it should do.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bind {
    /// The chord, e.g. `"ctrl+w"`.
    pub keys: String,
    /// A shared action id (`tab.close`), translated by every target that knows it.
    pub action: Option<String>,
    /// A program to launch, for desktop targets (Hyprland, GNOME, Windows).
    pub run: Option<String>,
    /// Per-target native commands. They replace `action`/`run` for that
    /// target, or stand alone for a target-specific binding.
    #[serde(default)]
    pub native: BTreeMap<String, String>,
    /// Limit this binding to these targets.
    pub only: Option<Vec<String>>,
}

impl Config {
    pub fn parse(text: &str) -> Result<Config, String> {
        toml::from_str(text).map_err(|e| e.to_string())
    }

    pub fn load(path: &Path) -> Result<Config, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        Config::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unknown_fields() {
        let err = Config::parse("[[bind]]\nkeys = \"ctrl+w\"\nactoin = \"tab.close\"").unwrap_err();
        assert!(err.contains("actoin"), "{err}");
    }

    #[test]
    fn parses_native_table() {
        let cfg =
            Config::parse("layout = \"de\"\n[[bind]]\nkeys = \"f5\"\nnative = { vscode = \"x\" }")
                .unwrap();
        assert_eq!(cfg.layout, Layout::De);
        assert_eq!(cfg.binds[0].native["vscode"], "x");
    }
}
