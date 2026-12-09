//! tmux: writes `~/.config/tmux/keylex.conf`, loaded from `tmux.conf` with
//! `source-file -q ~/.config/tmux/keylex.conf`.
//!
//! Bindings go into the root table (`bind-key -n`), so they work without
//! the prefix. tmux sees every key before the shell inside it, so a chord
//! bound here never reaches fish; `keylex check` warns about that. For that
//! reason only pane and window actions are translated; tab.close/tab.new
//! stay with the shell (Ctrl+W deletes a word there).

use std::path::{Path, PathBuf};
use std::process::Command;

use super::{describe, terminal_char, xdg_config, Scope, Target, MARKER};
use crate::compile::Binding;
use crate::keys::{Chord, Layout};

pub struct Tmux;

impl Target for Tmux {
    fn name(&self) -> &'static str {
        "tmux"
    }

    fn scope(&self) -> Scope {
        Scope::App
    }

    fn os(&self) -> Option<&'static str> {
        None
    }

    fn actions(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("tab.next", "next-window"),
            ("tab.prev", "previous-window"),
            ("pane.split", "split-window -h"),
            ("pane.focus_left", "select-pane -L"),
            ("pane.focus_right", "select-pane -R"),
            ("pane.focus_up", "select-pane -U"),
            ("pane.focus_down", "select-pane -D"),
        ]
    }

    fn check_chord(&self, chord: &Chord, layout: Layout) -> Result<(), String> {
        key_name(chord, layout).map(|_| ())
    }

    fn render(&self, binds: &[Binding], layout: Layout, _os: &str) -> String {
        let mut text = format!(
            "# {MARKER} from keylex.toml. Edit that file and run `keylex apply`.\n\
             # Load it from tmux.conf with: source-file -q ~/.config/tmux/keylex.conf\n"
        );
        for b in binds {
            let key = key_name(&b.chord, layout).expect("compile rejected unbindable chords");
            text.push_str(&format!(
                "bind-key -n {} {} # {}\n",
                quote(&key),
                b.command,
                describe(b)
            ));
        }
        text
    }

    fn file_name(&self) -> &'static str {
        "tmux/keylex.conf"
    }

    fn install_path(&self) -> Option<PathBuf> {
        Some(xdg_config()?.join("tmux").join("keylex.conf"))
    }

    fn setup_hint(&self) -> Option<&'static str> {
        Some("add `source-file -q ~/.config/tmux/keylex.conf` to your tmux.conf once")
    }

    /// Reload right away when `apply` runs inside tmux; otherwise tmux picks
    /// the file up when it next starts.
    fn activate(&self, path: &Path) -> Option<Command> {
        std::env::var_os("TMUX")?;
        let mut command = Command::new("tmux");
        command.arg("source-file").arg(path);
        Some(command)
    }

    fn wraps(&self) -> &'static [&'static str] {
        &["fish"]
    }
}

/// tmux key notation, e.g. `C-M-h`, `M-Left`, `C-NPage`.
fn key_name(chord: &Chord, layout: Layout) -> Result<String, String> {
    let m = chord.mods;
    let base = match terminal_char(chord, layout)? {
        Some(c) => c.to_string(),
        None => named(chord.key().name),
    };
    let mut name = String::new();
    for (on, prefix) in [(m.ctrl, "C-"), (m.alt, "M-"), (m.shift, "S-")] {
        if on {
            name.push_str(prefix);
        }
    }
    name.push_str(&base);
    Ok(name)
}

fn named(name: &str) -> String {
    match name {
        "escape" => "Escape",
        "tab" => "Tab",
        "enter" => "Enter",
        "space" => "Space",
        "backspace" => "BSpace",
        "insert" => "IC",
        "delete" => "DC",
        "home" => "Home",
        "end" => "End",
        "pageup" => "PPage",
        "pagedown" => "NPage",
        "left" => "Left",
        "right" => "Right",
        "up" => "Up",
        "down" => "Down",
        f => return f.to_uppercase(), // f1 -> F1
    }
    .to_string()
}

fn quote(key: &str) -> String {
    let escaped = key
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('$', "\\$");
    format!("\"{escaped}\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_names() {
        let k = |s| key_name(&Chord::parse(s).unwrap(), Layout::Us).unwrap();
        assert_eq!(k("alt+h"), "M-h");
        assert_eq!(k("ctrl+pagedown"), "C-NPage");
        assert_eq!(k("ctrl+alt+left"), "C-M-Left");
        assert!(key_name(&Chord::parse("super+h").unwrap(), Layout::Us).is_err());
    }

    #[test]
    fn tmux_hides_the_same_chord_from_fish() {
        let out = crate::compile::compile(
            &crate::config::Config::parse(
                "[[bind]]\nkeys = \"alt+h\"\naction = \"pane.focus_left\"\n\
                 [[bind]]\nkeys = \"alt+h\"\naction = \"word.left\"\nonly = [\"fish\"]",
            )
            .unwrap(),
        );
        assert!(
            out.warnings
                .iter()
                .any(|w| w.contains("fish") && w.contains("tmux")),
            "{:?}",
            out.warnings
        );
    }
}
