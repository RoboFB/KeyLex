# Roadmap

The order is a suggestion. The rule stays the same throughout: generate
the config file a program already reads; only add a runtime component
(daemon, extension, remapper) where no such file exists.

## Next targets

| Target | How | Notes |
|---|---|---|
| **GNOME** | A shell script or `dconf` keyfile that sets `org.gnome.desktop.wm.keybindings`, `org.gnome.shell.keybindings` and `custom-keybindings` via `gsettings` | GNOME keeps shortcuts in dconf, not a file, so the generated artifact is a script plus a way to undo it. Keys there are keysyms, so layout matters here. |
| **bash / readline** | `~/.inputrc` include (`$include`) with `"\C-w": backward-kill-word` style lines | Same character-based limits as fish. Shares most `word.*` and `line.*` actions. |
| **Terminal emulators** | kitty `keylex.conf` via `include`, WezTerm Lua module, Windows Terminal `settings.json` fragment | Terminals sit between you and the shell. They need `tab.*` and `pane.*` and a check against shell bindings on the same chord. |
| **Google Chrome** | Chrome has no file for built-in shortcuts and lets extensions bind only their own commands (`chrome://extensions/shortcuts`). A small Manifest V3 extension that reads a generated JSON file, like the earlier KeyLex Chrome extension, is the realistic route. | The one planned target that needs an extension. |
| **Neovim** | Generated Lua module with `vim.keymap.set` | Shares `tab.*`, `pane.*`, `edit.*`, `go.*`. |
| **KDE Plasma** | `kglobalshortcutsrc` | |

## Features

- **Better defaults from the research**: [research/shortcuts.md](research/shortcuts.md)
  recommends changes to `examples/keylex.toml` (no Super+Q for close,
  Super+L is lock on Windows/GNOME/KDE, avoid Ctrl+` and Ctrl+Alt chords
  on German layouts) and a reserved-chords table per target.
- **Shortcut overlay**: the strongest result in the HCI literature
  (ExposeHK, 94–99% hotkey use) is showing the bindings while a modifier
  is held. Keylex already knows every resolved binding per app.

- **`when`-style context** for VS Code (e.g. only in the editor, only in
  the terminal panel).
- **Unbinding defaults**: let a binding remove the program's default on
  the same chord (VS Code supports `-command` entries, Hyprland `unbind`).
- **Known reserved chords**: warn when binding a chord the OS or a
  program reserves (Win+L on Windows, GNOME's Super tap).
- **Conflicts with app defaults**: ship a table of each target's default
  bindings, so `check` can warn when a Keylex binding hides a default
  you might still want.
- **More layouts**: add a column to `keys::KEYS` per layout (fr, ch-de,
  uk, ...).
- **Per-machine variation**: `only_os = ["linux"]` or host-based sections,
  so one config covers a desktop and a laptop with different apps.

## Interfaces

1. **CLI** (done): `init`, `check`, `build`, `apply`, `actions`, `keys`.
2. **TUI** (ratatui): browse every binding as a table (chord × target),
   see conflicts highlighted, edit and apply. A cheat-sheet view doubles
   as a "what's on this key?" lookup.
3. **GUI**: a keyboard picture showing what each key does in each app.
   Could be a local web page or an egui app. Decide after the TUI shows
   which views are actually useful.

## Runtime layer (only where files can't do it)

Some things can't be expressed as a per-app config file:
- Remapping keys themselves (CapsLock to Ctrl/Escape, home-row mods).
- One chord doing different things depending on the focused app, in apps
  with no config of their own.

For these, generate configs for an existing cross-platform remapper,
[kanata](https://github.com/jtroo/kanata) (Linux, Windows, macOS), rather
than writing a new key interceptor. The earlier KeyLex prototype took that
road (evdev/uinput and a Windows hook); its research is in
[prior-art.md](prior-art.md) and in git history.

## Games (out of scope for now, kept for later)

Games are a natural fit for the "same keys everywhere" idea: movement,
inventory and chat could share actions across games. They were left out
of the prototype on purpose, and these are the constraints to design
around when they come back:

- **Config files, not runtime.** Most games read keybindings from a file at
  startup:
  - **Minecraft (Java):** `options.txt` in the `.minecraft` folder, lines
    like `key_key.forward:key.keyboard.w`. Key names are layout-dependent
    GLFW names. Rewrite only while the game is closed, or it overwrites the
    file on exit.
  - **Factorio:** `config/config.ini` in the user data folder, a
    `[controls]` section with entries like `move-up=W` (verify the
    exact names against a real install when implementing).
- **Never touch a running game.** Anything that injects input or hooks a
  running game process can trigger anti-cheat systems (EAC, BattlEye,
  Vanguard) and get an account banned. A file generator that only runs
  while the game is closed avoids this entirely; a runtime remapper does
  not.
- **Game files are shared with other settings.** `options.txt` and
  `config.ini` hold graphics and audio settings too, so a game target must
  *edit* only its keybinding lines instead of owning the whole file, unlike
  every current target. This needs a "patch lines in place" install mode,
  with the same backup rule.
- **Possible shared vocabulary:** `move.forward/back/left/right`,
  `move.jump`, `move.sneak`, `inventory.open`, `chat.open`,
  `hotbar.1`-`hotbar.9`, `game.pause`.
