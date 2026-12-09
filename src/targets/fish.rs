//! fish shell (4.0+ key notation): writes `conf.d/keylex.fish`.
//! Older fish would read `ctrl-w` as the literal text "ctrl-w", so the file
//! does nothing there.
//!
//! A terminal only passes characters on to the shell, not key positions, so
//! character keys are translated with the configured layout.

use std::path::PathBuf;

use super::{describe, terminal_char, xdg_config, Scope, Target, MARKER};
use crate::compile::Binding;
use crate::keys::{Chord, Layout};

pub struct Fish;

impl Target for Fish {
    fn name(&self) -> &'static str {
        "fish"
    }

    fn scope(&self) -> Scope {
        Scope::App
    }

    fn os(&self) -> Option<&'static str> {
        None
    }

    fn actions(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("edit.undo", "undo"),
            ("edit.redo", "redo"),
            ("edit.copy", "fish_clipboard_copy"),
            ("edit.paste", "fish_clipboard_paste"),
            ("line.start", "beginning-of-line"),
            ("line.end", "end-of-line"),
            ("line.clear", "kill-whole-line"),
            ("word.left", "backward-word"),
            ("word.right", "forward-word"),
            ("word.delete_back", "backward-kill-word"),
            ("word.delete_forward", "kill-word"),
            ("search.history", "history-pager"),
            ("suggestion.accept", "accept-autosuggestion"),
        ]
    }

    fn check_chord(&self, chord: &Chord, layout: Layout) -> Result<(), String> {
        key_name(chord, layout).map(|_| ())
    }

    fn render(&self, binds: &[Binding], layout: Layout, _os: &str) -> String {
        let mut text = format!(
            "# {MARKER} from keylex.toml. Edit that file and run `keylex apply`.\n\
             # Needs fish 4.0+ key names; older fish skips this file.\n\
             if test (string split . -- $version)[1] -ge 4\n"
        );
        for b in binds {
            let key = key_name(&b.chord, layout)
                .expect("compile already rejected chords fish can't bind");
            text.push_str(&format!(
                "    bind {} {} # {}\n",
                fish_quote(&key),
                b.command,
                describe(b)
            ));
        }
        text.push_str("end\n");
        text
    }

    fn file_name(&self) -> &'static str {
        "fish/keylex.fish"
    }

    fn install_path(&self) -> Option<PathBuf> {
        if cfg!(windows) {
            return None;
        }
        Some(
            xdg_config()?
                .join("fish")
                .join("conf.d")
                .join("keylex.fish"),
        )
    }
}

/// fish 4 key notation, e.g. `ctrl-w`, `alt-left`.
fn key_name(chord: &Chord, layout: Layout) -> Result<String, String> {
    let m = chord.mods;
    let base = match terminal_char(chord, layout)? {
        Some(c) => c.to_string(),
        None => chord.key().name.to_string(),
    };
    let mut name = String::new();
    for (on, prefix) in [(m.ctrl, "ctrl-"), (m.alt, "alt-"), (m.shift, "shift-")] {
        if on {
            name.push_str(prefix);
        }
    }
    name.push_str(&base);
    Ok(name)
}

fn fish_quote(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn german_layout_types_the_german_character() {
        let chord = Chord::parse("ctrl+z").unwrap();
        assert_eq!(key_name(&chord, Layout::Us).unwrap(), "ctrl-z");
        assert_eq!(key_name(&chord, Layout::De).unwrap(), "ctrl-y");
    }

    #[test]
    fn refuses_what_terminals_cannot_send() {
        assert!(key_name(&Chord::parse("super+a").unwrap(), Layout::Us).is_err());
        assert!(key_name(&Chord::parse("ctrl+semicolon").unwrap(), Layout::De).is_err());
        assert_eq!(
            key_name(&Chord::parse("shift+left").unwrap(), Layout::Us).unwrap(),
            "shift-left"
        );
    }
}
