//! Windows 11: writes an AutoHotkey v2 script with global hotkeys.
//!
//! Character keys are bound by scancode (`SC011`), so the script works on
//! US and German layouts alike. Native commands are AutoHotkey v2
//! statements such as `WinClose "A"`.

use std::path::PathBuf;

use super::{appdata, describe, Scope, Target, MARKER};
use crate::compile::Binding;
use crate::keys::Layout;

pub struct Windows;

impl Target for Windows {
    fn name(&self) -> &'static str {
        "windows"
    }

    fn scope(&self) -> Scope {
        Scope::Global
    }

    fn os(&self) -> Option<&'static str> {
        Some("windows")
    }

    fn actions(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("window.close", r#"WinClose "A""#),
            (
                "window.maximize",
                r#"(WinGetMinMax("A") = 1) ? WinRestore("A") : WinMaximize("A")"#,
            ),
            ("window.minimize", r#"WinMinimize "A""#),
            // Windows has no "focus the window to the left"; snapping is the closest.
            ("window.move_left", r##"Send "#{Left}""##),
            ("window.move_right", r##"Send "#{Right}""##),
            ("window.move_up", r##"Send "#{Up}""##),
            ("window.move_down", r##"Send "#{Down}""##),
            ("workspace.next", r##"Send "^#{Right}""##),
            ("workspace.prev", r##"Send "^#{Left}""##),
            ("system.lock", r#"DllCall("LockWorkStation")"#),
        ]
    }

    fn run_command(&self, program: &str) -> Option<String> {
        Some(format!("Run {}", ahk_string(program)))
    }

    fn render(&self, binds: &[Binding], _layout: Layout, _os: &str) -> String {
        let mut text = format!(
            "; {MARKER} from keylex.toml. Edit that file and run `keylex apply`.\n\
             #Requires AutoHotkey v2.0\n\
             #SingleInstance Force\n\n"
        );
        for b in binds {
            let m = b.chord.mods;
            // `$` makes AutoHotkey use its keyboard hook, so a `Send` of the
            // same chord can't re-trigger the hotkey and loop.
            let mut hotkey = String::from("$");
            for (on, sym) in [(m.ctrl, '^'), (m.alt, '!'), (m.shift, '+'), (m.super_, '#')] {
                if on {
                    hotkey.push(sym);
                }
            }
            let key = b.chord.key();
            match key.ahk {
                Some(name) => hotkey.push_str(name),
                None => hotkey.push_str(&format!("SC{:03X}", key.evdev)),
            }
            text.push_str(&format!("{hotkey}::{} ; {}\n", b.command, describe(b)));
        }
        text
    }

    fn file_name(&self) -> &'static str {
        "windows/keylex.ahk"
    }

    fn install_path(&self) -> Option<PathBuf> {
        Some(appdata()?.join("keylex").join("keylex.ahk"))
    }

    fn setup_hint(&self) -> Option<&'static str> {
        Some("install AutoHotkey v2, run keylex.ahk once, and put a shortcut to it in `shell:startup` to load it at login")
    }
}

/// AutoHotkey v2 string literal: backtick is the escape character.
fn ahk_string(s: &str) -> String {
    format!("\"{}\"", s.replace('`', "``").replace('"', "`\""))
}
