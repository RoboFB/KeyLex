# Targets

## Verified facts behind the targets (checked Nov 2026)

- Hyprland 0.55 moved to a Lua config; 0.57 (Oct 2026) removed
  `hyprland.conf`. Binds: `hl.bind("SUPER + code:28", hl.dsp.window.close())`,
  `code:` = evdev + 8, files included via `require("name")`.
- fish 4.0 introduced `bind ctrl-w ...` key notation, with `super-` as a modifier.
- VS Code matches `[KeyW]`-style scan codes by physical position.
- AutoHotkey v2: `SCnnn` scancode hotkeys; `$` forces the keyboard hook.
- GNOME shortcut settings are `as` lists (`['<Super>l']`); `gsettings set`
  replaces the whole list, `reset` restores the default (schemas checked
  Dec 2026: wm.keybindings, mutter toggle-tiled-*, media-keys screensaver).
  Custom shortcuts: relocatable `media-keys.custom-keybinding:<path>/`
  (`name`, `command`, `binding`), active only if listed in media-keys
  `custom-keybindings`; gsettings accepts nested paths (`.../keylex/0/`),
  GNOME 42 firing them live is not yet confirmed.
- fish 3.x rejects top-level `return` in a sourced file; wrap in `if`.
