//! The `keylex.toml` file format. See `examples/keylex.toml` for a tour.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::keys::Layout;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Layout for targets that bind characters instead of key positions.
    #[serde(default)]
    pub layout: Layout,
    /// Other files whose `[[bind]]`s are added, relative to this file.
    #[serde(default)]
    pub include: Vec<String>,
    #[serde(default, rename = "bind")]
    pub binds: Vec<Bind>,
    /// Every file read, the main one first. Empty for [`Config::parse`].
    #[serde(skip)]
    pub files: Vec<PathBuf>,
}

/// An included file: bindings and more includes, nothing global.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Part {
    #[serde(default)]
    include: Vec<String>,
    #[serde(default, rename = "bind")]
    binds: Vec<Bind>,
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
    /// Which of [`Config::files`] it's in.
    #[serde(skip)]
    pub file: usize,
    /// Its position among that file's `[[bind]]`s, from 0.
    #[serde(skip)]
    pub pos: usize,
    /// Where it is, for messages: `bind #3`, or `vscode.toml bind #3`.
    #[serde(skip)]
    pub loc: String,
}

/// Reads a file; [`Config::load_with`] takes one so the web page can pass
/// unsaved edits.
pub type Read<'a> = &'a dyn Fn(&Path) -> std::io::Result<String>;

impl Config {
    /// One config's text on its own; `include` needs [`Config::load`].
    pub fn parse(text: &str) -> Result<Config, String> {
        let mut config: Config = toml::from_str(text).map_err(|e| e.to_string())?;
        if !config.include.is_empty() {
            return Err("`include` only works in a config file".to_string());
        }
        number(&mut config.binds, 0, "");
        Ok(config)
    }

    pub fn load(path: &Path) -> Result<Config, String> {
        Config::load_with(path, &|p| std::fs::read_to_string(p))
    }

    /// Loads `path` and everything it includes, reading files with `read`.
    pub fn load_with(path: &Path, read: Read) -> Result<Config, String> {
        let text = read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let mut config: Config =
            toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        number(&mut config.binds, 0, "");
        config.files.push(path.to_path_buf());
        let include = std::mem::take(&mut config.include);
        config.add(path, &include, read)?;
        Ok(config)
    }

    fn add(&mut self, from: &Path, include: &[String], read: Read) -> Result<(), String> {
        let dir = from.parent().unwrap_or(Path::new(""));
        for name in include {
            let here = format!("{}: include `{name}`", from.display());
            if !name.ends_with(".toml") {
                return Err(format!("{here}: only .toml files can be included"));
            }
            let path = dir.join(name);
            if self.files.contains(&path) {
                return Err(format!("{here}: already included"));
            }
            let text = read(&path).map_err(|e| format!("{here}: {e}"))?;
            let part: Part =
                toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
            let mut binds = part.binds;
            let main_dir = self.files[0].parent().unwrap_or(Path::new(""));
            let shown = path
                .strip_prefix(main_dir)
                .unwrap_or(&path)
                .display()
                .to_string();
            number(&mut binds, self.files.len(), &shown);
            self.files.push(path.clone());
            self.binds.extend(binds);
            self.add(&path, &part.include, read)?;
        }
        Ok(())
    }
}

fn number(binds: &mut [Bind], file: usize, name: &str) {
    for (pos, bind) in binds.iter_mut().enumerate() {
        bind.file = file;
        bind.pos = pos;
        bind.loc = if name.is_empty() {
            format!("bind #{}", pos + 1)
        } else {
            format!("{name} bind #{}", pos + 1)
        };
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

    fn files<'a>(list: &'a [(&'a str, &'a str)]) -> impl Fn(&Path) -> std::io::Result<String> + 'a {
        move |p| {
            list.iter()
                .find(|(name, _)| Path::new(name) == p)
                .map(|(_, text)| text.to_string())
                .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))
        }
    }

    #[test]
    fn includes_add_binds_with_their_file_in_messages() {
        let read = files(&[
            (
                "c/keylex.toml",
                "include = [\"apps/vscode.toml\"]\n[[bind]]\nkeys = \"f1\"\naction = \"x\"",
            ),
            (
                "c/apps/vscode.toml",
                "include = [\"more.toml\"]\n[[bind]]\nkeys = \"f2\"\naction = \"y\"",
            ),
            (
                "c/apps/more.toml",
                "[[bind]]\nkeys = \"f3\"\naction = \"z\"",
            ),
        ]);
        let cfg = Config::load_with(Path::new("c/keylex.toml"), &read).unwrap();
        let locs: Vec<_> = cfg
            .binds
            .iter()
            .map(|b| (b.loc.as_str(), b.file, b.pos))
            .collect();
        assert_eq!(
            locs,
            [
                ("bind #1", 0, 0),
                ("apps/vscode.toml bind #1", 1, 0),
                ("apps/more.toml bind #1", 2, 0)
            ]
        );
    }

    #[test]
    fn included_files_cannot_set_layout_or_loop() {
        let read = files(&[
            ("keylex.toml", "include = [\"a.toml\"]"),
            ("a.toml", "layout = \"de\""),
        ]);
        let err = Config::load_with(Path::new("keylex.toml"), &read).unwrap_err();
        assert!(err.contains("layout"), "{err}");
        let read = files(&[
            ("keylex.toml", "include = [\"a.toml\"]"),
            ("a.toml", "include = [\"a.toml\"]"),
        ]);
        let err = Config::load_with(Path::new("keylex.toml"), &read).unwrap_err();
        assert!(err.contains("already included"), "{err}");
    }
}
