//! GNOME: writes `~/.config/keylex/gnome.sh`, a script of `gsettings` calls,
//! and runs it on `apply`. GNOME keeps shortcuts in dconf, not in a file,
//! and `gsettings` changes them per user, so no root is needed.
//!
//! The script only sets the GNOME keys the config binds; everything else
//! keeps whatever value the user gave it. Native commands are `schema key`
//! pairs, e.g. `org.gnome.desktop.wm.keybindings toggle-above`.
//!
//! `run` bindings become GNOME custom shortcuts under
//! `.../custom-keybindings/keylex/N/`. The script rewrites only those
//! entries in the `custom-keybindings` list and keeps the user's own. The
//! command runs through `sh -c`, so `~` and arguments work.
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

const MEDIA_KEYS: &str = "org.gnome.settings-daemon.plugins.media-keys";
const CUSTOM_DIR: &str = "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings";
/// Prefix of a launcher command, as `run_command` builds it.
const RUN: &str = "run ";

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

    fn run_command(&self, program: &str) -> Option<String> {
        Some(format!("{RUN}{program}"))
    }

    fn check_chord(&self, chord: &Chord, layout: Layout) -> Result<(), String> {
        accelerator(chord, layout).map(|_| ())
    }

    fn render(&self, binds: &[Binding], layout: Layout, _os: &str) -> String {
        let accel = |b: &Binding| {
            accelerator(&b.chord, layout).expect("compile rejected unbindable chords")
        };
        // One gsettings key holds a list of chords, so group by key.
        let mut keys: BTreeMap<&str, Vec<&Binding>> = BTreeMap::new();
        let mut launchers = Vec::new();
        for b in binds {
            match b.command.strip_prefix(RUN) {
                Some(program) => launchers.push((b, program)),
                None => keys.entry(b.command.as_str()).or_default().push(b),
            }
        }
        let mut text = format!(
            "#!/bin/sh\n\
             # {MARKER} from keylex.toml. Edit that file and run `keylex apply`.\n\
             # Sets only the GNOME shortcuts bound in keylex.toml; the rest stay as they are.\n"
        );
        for (key, group) in &keys {
            let chords: Vec<String> = group.iter().map(|b| format!("'{}'", accel(b))).collect();
            let notes: Vec<String> = group.iter().map(|b| describe(b)).collect();
            text.push_str(&format!(
                "gsettings set {key} \"[{}]\"  # {}\n",
                chords.join(", "),
                notes.join("; ")
            ));
        }

        // Launchers: replace keylex's own custom shortcuts, keep the user's.
        text.push_str(&format!(
            "\n# Launchers: GNOME custom shortcuts under {CUSTOM_DIR}/keylex/\n\
             command -v dconf >/dev/null && dconf reset -f {CUSTOM_DIR}/keylex/\n\
             entries=$(gsettings get {MEDIA_KEYS} custom-keybindings | grep -o \"'[^']*'\" | grep -v '/keylex/' | tr '\\n' ,)\n"
        ));
        for (i, (b, program)) in launchers.iter().enumerate() {
            let path = format!("{CUSTOM_DIR}/keylex/{i}/");
            let schema = format!("{MEDIA_KEYS}.custom-keybinding:{path}");
            text.push_str(&format!("# {}\n", describe(b)));
            // GNOME runs the command without a shell; `sh -c` gives it one,
            // so `~`, `$HOME` and arguments work like in Hyprland's exec.
            let command = format!("sh -c {}", sh_quote(program));
            for (field, value) in [
                ("name", *program),
                ("command", &command),
                ("binding", &accel(b)),
            ] {
                text.push_str(&format!(
                    "gsettings set {schema} {field} {}\n",
                    sh_quote(&gvariant_string(value))
                ));
            }
            text.push_str(&format!("entries=\"$entries'{path}',\"\n"));
        }
        text.push_str(&format!(
            "gsettings set {MEDIA_KEYS} custom-keybindings \"[${{entries%,}}]\"\n"
        ));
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

/// A GVariant string literal: `'it\\'s'`.
fn gvariant_string(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
}

/// A POSIX shell single-quoted word.
fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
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
    fn groups_chords_and_leaves_unbound_keys_alone() {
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
        assert!(!script.contains("gsettings reset"), "{script}");
        assert!(!script.contains(MUTTER), "{script}");
    }

    #[test]
    fn launchers_keep_the_users_own_custom_shortcuts() {
        let out = crate::compile::compile(
            &crate::config::Config::parse(
                r#"[[bind]]
keys = "super+g"
run = "/home/me/it's here""#,
            )
            .unwrap(),
        );
        let script = Gnome.render(out.bindings_for("gnome"), Layout::Us, "linux");
        let entry = format!("gsettings set {MEDIA}.custom-keybinding:{CUSTOM_DIR}/keylex/0/");
        assert!(
            script.contains(&format!(r#"{entry} binding ''\''<Super>g'\'''"#)),
            "{script}"
        );
        assert!(script.contains(&format!("{entry} command ")), "{script}");
        assert!(script.contains("grep -v '/keylex/'"), "{script}");
        assert!(
            script.contains(r#"custom-keybindings "[${entries%,}]""#),
            "{script}"
        );
    }

    #[test]
    fn quoting() {
        assert_eq!(gvariant_string(r"a'b\c"), r"'a\'b\\c'");
        assert_eq!(sh_quote("it's"), r"'it'\''s'");
    }
}
