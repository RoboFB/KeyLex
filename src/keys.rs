//! Physical key positions, modifiers and chords.
//!
//! Keys in `keylex.toml` name a *position* on the keyboard, spelled like the
//! character a US layout prints there. `ctrl+z` is the key left of `x`, which
//! is "Z" on a US keyboard and "Y" on a German one. Targets that bind by
//! position (VS Code, Hyprland, AutoHotkey) stay layout-independent; targets
//! that only ever see characters (shells) get the character the configured
//! [`Layout`] prints there.

use std::fmt;

use serde::Deserialize;

/// The character layout used for targets that bind characters, not positions.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    #[default]
    Us,
    De,
}

/// Everything a target needs to know about one physical key.
#[derive(Debug)]
pub struct KeyInfo {
    /// Name used in `keylex.toml` (US spelling of the position).
    pub name: &'static str,
    /// Linux evdev key code (`KEY_*`). Hyprland's `code:` is this plus 8, and
    /// for the main block it equals the PC set-1 scancode AutoHotkey uses.
    pub evdev: u16,
    /// VS Code key name: `[KeyW]` style scan codes for character keys.
    pub vscode: &'static str,
    /// AutoHotkey name for non-character keys; character keys use `SCxxx`.
    pub ahk: Option<&'static str>,
    /// Character this position prints on a US layout, if any.
    pub us: Option<char>,
    /// Character this position prints on a German layout. `None` for dead
    /// keys and positions without a character.
    pub de: Option<char>,
}

impl KeyInfo {
    /// The character this position types on `layout`, if it types one.
    pub fn char_on(&self, layout: Layout) -> Option<char> {
        match layout {
            Layout::Us => self.us,
            Layout::De => self.de,
        }
    }

    /// Whether this is a character key (as opposed to enter, arrows, F-keys).
    pub fn is_char(&self) -> bool {
        self.ahk.is_none()
    }
}

const fn ch(
    name: &'static str,
    evdev: u16,
    vscode: &'static str,
    us: char,
    de: Option<char>,
) -> KeyInfo {
    KeyInfo {
        name,
        evdev,
        vscode,
        ahk: None,
        us: Some(us),
        de,
    }
}

const fn letter(name: &'static str, evdev: u16, vscode: &'static str, c: char) -> KeyInfo {
    ch(name, evdev, vscode, c, Some(c))
}

const fn named(name: &'static str, evdev: u16, vscode: &'static str, ahk: &'static str) -> KeyInfo {
    KeyInfo {
        name,
        evdev,
        vscode,
        ahk: Some(ahk),
        us: None,
        de: None,
    }
}

/// Every key position Keylex knows. Order doesn't matter.
pub static KEYS: &[KeyInfo] = &[
    letter("a", 30, "[KeyA]", 'a'),
    letter("b", 48, "[KeyB]", 'b'),
    letter("c", 46, "[KeyC]", 'c'),
    letter("d", 32, "[KeyD]", 'd'),
    letter("e", 18, "[KeyE]", 'e'),
    letter("f", 33, "[KeyF]", 'f'),
    letter("g", 34, "[KeyG]", 'g'),
    letter("h", 35, "[KeyH]", 'h'),
    letter("i", 23, "[KeyI]", 'i'),
    letter("j", 36, "[KeyJ]", 'j'),
    letter("k", 37, "[KeyK]", 'k'),
    letter("l", 38, "[KeyL]", 'l'),
    letter("m", 50, "[KeyM]", 'm'),
    letter("n", 49, "[KeyN]", 'n'),
    letter("o", 24, "[KeyO]", 'o'),
    letter("p", 25, "[KeyP]", 'p'),
    letter("q", 16, "[KeyQ]", 'q'),
    letter("r", 19, "[KeyR]", 'r'),
    letter("s", 31, "[KeyS]", 's'),
    letter("t", 20, "[KeyT]", 't'),
    letter("u", 22, "[KeyU]", 'u'),
    letter("v", 47, "[KeyV]", 'v'),
    letter("w", 17, "[KeyW]", 'w'),
    letter("x", 45, "[KeyX]", 'x'),
    ch("y", 21, "[KeyY]", 'y', Some('z')),
    ch("z", 44, "[KeyZ]", 'z', Some('y')),
    letter("1", 2, "[Digit1]", '1'),
    letter("2", 3, "[Digit2]", '2'),
    letter("3", 4, "[Digit3]", '3'),
    letter("4", 5, "[Digit4]", '4'),
    letter("5", 6, "[Digit5]", '5'),
    letter("6", 7, "[Digit6]", '6'),
    letter("7", 8, "[Digit7]", '7'),
    letter("8", 9, "[Digit8]", '8'),
    letter("9", 10, "[Digit9]", '9'),
    letter("0", 11, "[Digit0]", '0'),
    ch("minus", 12, "[Minus]", '-', Some('ß')),
    ch("equal", 13, "[Equal]", '=', None),
    ch("bracketleft", 26, "[BracketLeft]", '[', Some('ü')),
    ch("bracketright", 27, "[BracketRight]", ']', Some('+')),
    ch("semicolon", 39, "[Semicolon]", ';', Some('ö')),
    ch("quote", 40, "[Quote]", '\'', Some('ä')),
    ch("backquote", 41, "[Backquote]", '`', None),
    ch("backslash", 43, "[Backslash]", '\\', Some('#')),
    ch("comma", 51, "[Comma]", ',', Some(',')),
    ch("period", 52, "[Period]", '.', Some('.')),
    ch("slash", 53, "[Slash]", '/', Some('-')),
    // The extra key next to left shift on ISO (e.g. German) keyboards.
    KeyInfo {
        name: "iso",
        evdev: 86,
        vscode: "[IntlBackslash]",
        ahk: None,
        us: None,
        de: Some('<'),
    },
    named("escape", 1, "escape", "Escape"),
    named("tab", 15, "tab", "Tab"),
    named("enter", 28, "enter", "Enter"),
    named("space", 57, "space", "Space"),
    named("backspace", 14, "backspace", "Backspace"),
    named("insert", 110, "insert", "Insert"),
    named("delete", 111, "delete", "Delete"),
    named("home", 102, "home", "Home"),
    named("end", 107, "end", "End"),
    named("pageup", 104, "pageup", "PgUp"),
    named("pagedown", 109, "pagedown", "PgDn"),
    named("left", 105, "left", "Left"),
    named("right", 106, "right", "Right"),
    named("up", 103, "up", "Up"),
    named("down", 108, "down", "Down"),
    named("f1", 59, "f1", "F1"),
    named("f2", 60, "f2", "F2"),
    named("f3", 61, "f3", "F3"),
    named("f4", 62, "f4", "F4"),
    named("f5", 63, "f5", "F5"),
    named("f6", 64, "f6", "F6"),
    named("f7", 65, "f7", "F7"),
    named("f8", 66, "f8", "F8"),
    named("f9", 67, "f9", "F9"),
    named("f10", 68, "f10", "F10"),
    named("f11", 87, "f11", "F11"),
    named("f12", 88, "f12", "F12"),
];

/// Other spellings accepted for a key name.
const KEY_ALIASES: &[(&str, &str)] = &[
    ("esc", "escape"),
    ("return", "enter"),
    ("del", "delete"),
    ("ins", "insert"),
    ("pgup", "pageup"),
    ("pgdn", "pagedown"),
    ("-", "minus"),
    ("=", "equal"),
    ("[", "bracketleft"),
    ("]", "bracketright"),
    (";", "semicolon"),
    ("'", "quote"),
    ("`", "backquote"),
    ("\\", "backslash"),
    (",", "comma"),
    (".", "period"),
    ("/", "slash"),
];

/// Modifier set of a chord.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Mods {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// The Windows/Super/Meta key.
    pub super_: bool,
}

/// One key plus its modifiers, e.g. `ctrl+shift+t`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Chord {
    pub mods: Mods,
    /// Index into [`KEYS`].
    key: usize,
}

impl Chord {
    pub fn key(&self) -> &'static KeyInfo {
        &KEYS[self.key]
    }

    /// Parses `"ctrl+alt+t"`. Case and spaces around `+` don't matter.
    pub fn parse(text: &str) -> Result<Chord, String> {
        let mut mods = Mods::default();
        let mut key = None;
        for raw in text.split('+') {
            let part = raw.trim().to_lowercase();
            let flag = match part.as_str() {
                "ctrl" | "control" => &mut mods.ctrl,
                "alt" => &mut mods.alt,
                "shift" => &mut mods.shift,
                "super" | "win" | "meta" | "cmd" => &mut mods.super_,
                "" => return Err(format!("`{text}`: empty key between `+`")),
                _ => {
                    if key.is_some() {
                        return Err(format!("`{text}`: more than one non-modifier key"));
                    }
                    key = Some(
                        find_key(&part).ok_or_else(|| format!("`{text}`: unknown key `{part}`"))?,
                    );
                    continue;
                }
            };
            if *flag {
                return Err(format!("`{text}`: modifier `{part}` listed twice"));
            }
            *flag = true;
        }
        let key = key.ok_or_else(|| format!("`{text}`: no key, only modifiers"))?;
        Ok(Chord { mods, key })
    }
}

fn find_key(name: &str) -> Option<usize> {
    let name = KEY_ALIASES
        .iter()
        .find(|(alias, _)| *alias == name)
        .map_or(name, |(_, real)| real);
    KEYS.iter().position(|k| k.name == name)
}

impl fmt::Display for Chord {
    /// Canonical spelling: modifiers in a fixed order, then the key.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let m = self.mods;
        for (on, name) in [
            (m.super_, "super"),
            (m.ctrl, "ctrl"),
            (m.alt, "alt"),
            (m.shift, "shift"),
        ] {
            if on {
                write!(f, "{name}+")?;
            }
        }
        f.write_str(self.key().name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_normalizes() {
        let chord = Chord::parse("Win + Shift+ESC").unwrap();
        assert_eq!(chord.to_string(), "super+shift+escape");
    }

    #[test]
    fn rejects_bad_chords() {
        assert!(Chord::parse("ctrl+").is_err());
        assert!(Chord::parse("ctrl+shift").is_err());
        assert!(Chord::parse("a+b").is_err());
        assert!(Chord::parse("ctrl+ctrl+a").is_err());
        assert!(Chord::parse("ctrl+nope").is_err());
    }

    #[test]
    fn german_layout_swaps_y_and_z() {
        let z = Chord::parse("ctrl+z").unwrap();
        assert_eq!(z.key().char_on(Layout::Us), Some('z'));
        assert_eq!(z.key().char_on(Layout::De), Some('y'));
    }

    #[test]
    fn key_names_are_unique() {
        for (i, a) in KEYS.iter().enumerate() {
            assert!(
                KEYS[i + 1..]
                    .iter()
                    .all(|b| b.name != a.name && b.evdev != a.evdev),
                "{}",
                a.name
            );
        }
    }
}
