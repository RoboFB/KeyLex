//! VS Code: writes the user `keybindings.json`.
//!
//! Character keys are written as scan codes (`ctrl+[KeyW]`), which VS Code
//! matches by position, so the same file works on US and German layouts.

use std::path::PathBuf;

use super::{appdata, describe, xdg_config, Scope, Target, MARKER};
use crate::compile::Binding;
use crate::keys::Layout;

pub struct VsCode;

impl Target for VsCode {
    fn name(&self) -> &'static str {
        "vscode"
    }

    fn scope(&self) -> Scope {
        Scope::App
    }

    fn os(&self) -> Option<&'static str> {
        None
    }

    fn actions(&self) -> &'static [(&'static str, &'static str)] {
        &[
            ("tab.close", "workbench.action.closeActiveEditor"),
            ("tab.new", "workbench.action.files.newUntitledFile"),
            ("tab.next", "workbench.action.nextEditor"),
            ("tab.prev", "workbench.action.previousEditor"),
            ("tab.reopen", "workbench.action.reopenClosedEditor"),
            ("file.save", "workbench.action.files.save"),
            ("search.files", "workbench.action.quickOpen"),
            ("search.commands", "workbench.action.showCommands"),
            ("search.text", "workbench.action.findInFiles"),
            ("go.definition", "editor.action.revealDefinition"),
            ("go.back", "workbench.action.navigateBack"),
            ("go.forward", "workbench.action.navigateForward"),
            ("edit.undo", "undo"),
            ("edit.redo", "redo"),
            ("edit.copy", "editor.action.clipboardCopyAction"),
            ("edit.paste", "editor.action.clipboardPasteAction"),
            ("edit.comment", "editor.action.commentLine"),
            ("line.start", "cursorHome"),
            ("line.end", "cursorEnd"),
            ("word.left", "cursorWordLeft"),
            ("word.right", "cursorWordRight"),
            ("word.delete_back", "deleteWordLeft"),
            ("word.delete_forward", "deleteWordRight"),
            ("pane.split", "workbench.action.splitEditorRight"),
            ("pane.focus_left", "workbench.action.focusLeftGroup"),
            ("pane.focus_right", "workbench.action.focusRightGroup"),
            ("pane.focus_up", "workbench.action.focusAboveGroup"),
            ("pane.focus_down", "workbench.action.focusBelowGroup"),
            (
                "terminal.toggle",
                "workbench.action.terminal.toggleTerminal",
            ),
            ("sidebar.toggle", "workbench.action.toggleSidebarVisibility"),
        ]
    }

    fn render(&self, binds: &[Binding], _layout: Layout, os: &str) -> String {
        let super_name = if os == "windows" { "win" } else { "meta" };
        let mut text =
            format!("// {MARKER} from keylex.toml. Edit that file and run `keylex apply`.\n[\n");
        for (i, b) in binds.iter().enumerate() {
            let m = b.chord.mods;
            let mut key = String::new();
            for (on, name) in [
                (m.ctrl, "ctrl"),
                (m.alt, "alt"),
                (m.shift, "shift"),
                (m.super_, super_name),
            ] {
                if on {
                    key.push_str(name);
                    key.push('+');
                }
            }
            key.push_str(b.chord.key().vscode);
            let comma = if i + 1 < binds.len() { "," } else { "" };
            text.push_str(&format!(
                "  {{ \"key\": {}, \"command\": {} }}{comma} // {}\n",
                json(&key),
                json(&b.command),
                describe(b)
            ));
        }
        text.push_str("]\n");
        text
    }

    fn file_name(&self) -> &'static str {
        "vscode/keybindings.json"
    }

    fn install_path(&self) -> Option<PathBuf> {
        let base = if cfg!(windows) {
            appdata()?
        } else {
            xdg_config()?
        };
        Some(base.join("Code").join("User").join("keybindings.json"))
    }
}

fn json(s: &str) -> String {
    serde_json::to_string(s).expect("serializing a str to JSON cannot fail")
}
