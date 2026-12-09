//! Hyprland (0.55+ Lua config): writes `~/.config/hypr/keylex.lua`, loaded
//! from `hyprland.lua` with `require("keylex")`.
//!
//! Keys are bound by keycode (`code:N`, evdev code + 8), so layout doesn't
//! matter. Native commands are Lua dispatcher expressions such as
//! `hl.dsp.window.close()`.

use std::path::PathBuf;

use super::{describe, xdg_config, Scope, Target, MARKER};
use crate::compile::Binding;
use crate::keys::Layout;

pub struct Hyprland;

impl Target for Hyprland {
    fn name(&self) -> &'static str {
        "hyprland"
    }

    fn scope(&self) -> Scope {
        Scope::Global
    }

    fn os(&self) -> Option<&'static str> {
        Some("linux")
    }

    fn actions(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("window.close", "hl.dsp.window.close()"),
            (
                "window.fullscreen",
                r#"hl.dsp.window.fullscreen({ action = "toggle", mode = "fullscreen" })"#,
            ),
            (
                "window.maximize",
                r#"hl.dsp.window.fullscreen({ action = "toggle", mode = "maximized" })"#,
            ),
            (
                "window.float",
                r#"hl.dsp.window.float({ action = "toggle" })"#,
            ),
            ("window.focus_left", r#"hl.dsp.focus({ direction = "l" })"#),
            ("window.focus_right", r#"hl.dsp.focus({ direction = "r" })"#),
            ("window.focus_up", r#"hl.dsp.focus({ direction = "u" })"#),
            ("window.focus_down", r#"hl.dsp.focus({ direction = "d" })"#),
            (
                "window.move_left",
                r#"hl.dsp.window.move({ direction = "l" })"#,
            ),
            (
                "window.move_right",
                r#"hl.dsp.window.move({ direction = "r" })"#,
            ),
            (
                "window.move_up",
                r#"hl.dsp.window.move({ direction = "u" })"#,
            ),
            (
                "window.move_down",
                r#"hl.dsp.window.move({ direction = "d" })"#,
            ),
            ("workspace.next", r#"hl.dsp.focus({ workspace = "e+1" })"#),
            ("workspace.prev", r#"hl.dsp.focus({ workspace = "e-1" })"#),
            ("system.lock", r#"hl.dsp.exec_cmd("loginctl lock-session")"#),
        ]
    }

    fn run_command(&self, program: &str) -> Option<String> {
        Some(format!("hl.dsp.exec_cmd({})", lua_string(program)))
    }

    fn render(&self, binds: &[Binding], _layout: Layout, _os: &str) -> String {
        let mut text = format!(
            "-- {MARKER} from keylex.toml. Edit that file and run `keylex apply`.\n\
             -- Load it from hyprland.lua with: require(\"keylex\")\n"
        );
        for b in binds {
            let m = b.chord.mods;
            let mut keys = String::new();
            for (on, name) in [
                (m.super_, "SUPER"),
                (m.ctrl, "CTRL"),
                (m.alt, "ALT"),
                (m.shift, "SHIFT"),
            ] {
                if on {
                    keys.push_str(name);
                    keys.push_str(" + ");
                }
            }
            keys.push_str(&format!("code:{}", b.chord.key().evdev + 8));
            text.push_str(&format!(
                "hl.bind({}, {}) -- {}\n",
                lua_string(&keys),
                b.command,
                describe(b)
            ));
        }
        text
    }

    fn file_name(&self) -> &'static str {
        "hyprland/keylex.lua"
    }

    fn install_path(&self) -> Option<PathBuf> {
        Some(xdg_config()?.join("hypr").join("keylex.lua"))
    }

    /// Running Hyprland, or a Hyprland config folder to write into.
    fn present(&self) -> bool {
        std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()
            || self
                .install_path()
                .and_then(|p| p.parent().map(|d| d.is_dir()))
                == Some(true)
    }

    fn setup_hint(&self) -> Option<&'static str> {
        Some("add `require(\"keylex\")` to ~/.config/hypr/hyprland.lua once")
    }
}

fn lua_string(s: &str) -> String {
    let escaped = s
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    format!("\"{escaped}\"")
}
