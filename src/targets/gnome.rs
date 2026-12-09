//! GNOME: writes `~/.config/keylex/gnome.sh`, a script of `gsettings` calls,
//! and runs it on `apply`. GNOME keeps shortcuts in dconf, not in a file,
//! and `gsettings` changes them per user, so no root is needed.
//!
//! The script sets every GNOME key Keylex manages and resets the ones the
//! config doesn't bind to GNOME's default, so removing a binding from
//! `keylex.toml` really removes it. Native commands are `schema key` pairs,
//! e.g. `org.gnome.desktop.wm.keybindings toggle-above`.
//!
//! GNOME matches keysyms (characters), not key positions, so character keys
//! are translated with the configured layout, like for shells.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{describe, xdg_config, Scope, Target, MARKER};
use crate::compile::Binding;
use crate::keys::{Chord, Layout};

pub struct Gnome;

impl Target for Gnome {
    fn name(&self) -> &'static str {
        "gnome"
    }

    fn scope(&self) -> Scope {
        Scope::Global
    }

    fn os(&self) -> Option<&'static str> {
        Some("linux")
    }

    fn actions(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("window.close", "org.gnome.desktop.wm.keybindings close"),
            (
                "window.fullscreen",
                "org.gnome.desktop.wm.keybindings toggle-fullscreen",
            ),
            (
                "window.maximize",
                "org.gnome.desktop.wm.keybindings toggle-maximized",
            ),
            (
                "window.minimize",
                "org.gnome.desktop.wm.keybindings minimize",
            ),
            // GNOME doesn't tile in four directions; half-screen tiling and
            // maximize/unmaximize are its "move" (same as Super+arrows).
            (
                "window.move_left",
                "org.gnome.mutter.keybindings toggle-tiled-left",
            ),
            (
                "window.move_right",
                "org.gnome.mutter.keybindings toggle-tiled-right",
            ),
            (
                "window.move_up",
                "org.gnome.desktop.wm.keybindings maximize",
            ),
            (
                "window.move_down",
                "org.gnome.desktop.wm.keybindings unmaximize",
            ),
            (
                "workspace.next",
                "org.gnome.desktop.wm.keybindings switch-to-workspace-right",
            ),
            (
                "workspace.prev",
                "org.gnome.desktop.wm.keybindings switch-to-workspace-left",
            ),
            (
                "system.lock",
                "org.gnome.settings-daemon.plugins.media-keys screensaver",
            ),
        ]
    }

    fn check_chord(&self, chord: &Chord, layout: Layout) -> Result<(), String> {
        accelerator(chord, layout).map(|_| ())
    }

    fn render(&self, binds: &[Binding], layout: Layout, _os: &str) -> String {
        // One gsettings key holds a list of chords, so group by key.
        let mut keys: BTreeMap<&str, Vec<&Binding>> = BTreeMap::new();
        for b in binds {
            keys.entry(b.command.as_str()).or_default().push(b);
        }
        let mut text = format!(
            "#!/bin/sh\n\
             # {MARKER} from keylex.toml. Edit that file and run `keylex apply`.\n\
             # Sets the GNOME shortcuts keylex manages; the others go back to GNOME's defaults.\n"
        );
        for (key, group) in &keys {
            let chords: Vec<String> = group
                .iter()
                .map(|b| {
                    let accel =
                        accelerator(&b.chord, layout).expect("compile rejected unbindable chords");
                    format!("'{accel}'")
                })
                .collect();
            let notes: Vec<String> = group.iter().map(|b| describe(b)).collect();
            text.push_str(&format!(
                "gsettings set {key} \"[{}]\"  # {}\n",
                chords.join(", "),
                notes.join("; ")
            ));
        }
        for (_, key) in self.actions() {
            if !keys.contains_key(key) {
                text.push_str(&format!("gsettings reset {key}\n"));
            }
        }
        text
    }

    fn file_name(&self) -> &'static str {
        "gnome/gnome.sh"
    }

    fn install_path(&self) -> Option<PathBuf> {
        Some(xdg_config()?.join("keylex").join("gnome.sh"))
    }

    fn present(&self) -> bool {
        std::env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.to_uppercase().contains("GNOME"))
    }

    fn activate(&self, path: &Path) -> Option<Command> {
        let mut command = Command::new("sh");
        command.arg(path);
        Some(command)
    }
}

/// GTK accelerator syntax, e.g. `<Super><Shift>q`.
fn accelerator(chord: &Chord, layout: Layout) -> Result<String, String> {
    let m = chord.mods;
    let key = chord.key();
    let name = if key.is_char() {
        let c = key
            .char_on(layout)
            .ok_or_else(|| format!("`{}` types no character on this layout", key.name))?;
        keysym(c).ok_or_else(|| format!("no GNOME key name known for `{c}`"))?
    } else {
        named_keysym(key.name)
    };
    let mut accel = String::new();
    for (on, tag) in [
        (m.super_, "<Super>"),
        (m.ctrl, "<Control>"),
        (m.alt, "<Alt>"),
        (m.shift, "<Shift>"),
    ] {
        if on {
            accel.push_str(tag);
        }
    }
    accel.push_str(&name);
    Ok(accel)
}

fn keysym(c: char) -> Option<String> {
    if c.is_ascii_alphanumeric() {
        return Some(c.to_string());
    }
    let name = match c {
        '-' => "minus",
        '=' => "equal",
        '[' => "bracketleft",
        ']' => "bracketright",
        ';' => "semicolon",
        '\'' => "apostrophe",
        '`' => "grave",
        '\\' => "backslash",
        ',' => "comma",
        '.' => "period",
        '/' => "slash",
        '<' => "less",
        '+' => "plus",
        '#' => "numbersign",
        'ä' => "adiaeresis",
        'ö' => "odiaeresis",
        'ü' => "udiaeresis",
        'ß' => "ssharp",
        _ => return None,
    };
    Some(name.to_string())
}

fn named_keysym(name: &str) -> String {
    match name {
        "escape" => "Escape",
        "tab" => "Tab",
        "enter" => "Return",
        "space" => "space",
        "backspace" => "BackSpace",
        "insert" => "Insert",
        "delete" => "Delete",
        "home" => "Home",
        "end" => "End",
        "pageup" => "Page_Up",
        "pagedown" => "Page_Down",
        "left" => "Left",
        "right" => "Right",
        "up" => "Up",
        "down" => "Down",
        f => return f.to_uppercase(), // f1 -> F1
    }
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const WM: &str = "org.gnome.desktop.wm.keybindings";
    const MUTTER: &str = "org.gnome.mutter.keybindings";
    const MEDIA: &str = "org.gnome.settings-daemon.plugins.media-keys";

    #[test]
    fn accelerators() {
        let a = |s| accelerator(&Chord::parse(s).unwrap(), Layout::Us).unwrap();
        assert_eq!(a("super+shift+q"), "<Super><Shift>q");
        assert_eq!(a("ctrl+alt+pagedown"), "<Control><Alt>Page_Down");
        assert_eq!(a("super+f11"), "<Super>F11");
        let de = accelerator(&Chord::parse("super+z").unwrap(), Layout::De).unwrap();
        assert_eq!(de, "<Super>y");
    }

    #[test]
    fn groups_chords_and_resets_unbound_keys() {
        let out = crate::compile::compile(
            &crate::config::Config::parse(
                "[[bind]]\nkeys = \"super+shift+q\"\naction = \"window.close\"\n\
                 [[bind]]\nkeys = \"alt+f4\"\naction = \"window.close\"",
            )
            .unwrap(),
        );
        let script = Gnome.render(out.bindings_for("gnome"), Layout::Us, "linux");
        assert!(
            script.contains(&format!(
                "gsettings set {WM} close \"['<Super><Shift>q', '<Alt>F4']\""
            )),
            "{script}"
        );
        assert!(script.contains(&format!("gsettings reset {MEDIA} screensaver")));
        assert!(script.contains(&format!("gsettings reset {MUTTER} toggle-tiled-left")));
    }
}
