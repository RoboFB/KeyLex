# Targets

A target is one program or desktop Keylex writes a config file for. Run
`keylex actions` for the live list of which actions each target knows;
this page explains what each target writes, what its `native` strings look
like, and its limits.

## `vscode`: Visual Studio Code

- **Writes:** the user `keybindings.json`:
  `~/.config/Code/User/keybindings.json` on Linux,
  `%APPDATA%\Code\User\keybindings.json` on Windows. VS Code watches the
  file and reloads it immediately.
- **Keys:** character keys are written as scan codes (`ctrl+[KeyW]`),
  which VS Code matches by physical position, so the file behaves the same
  on US and German layouts. Super is written as `meta` on Linux and `win`
  on Windows. `keylex build --os` picks which one.
- **`native`:** any VS Code command id, e.g.
  `native = { vscode = "workbench.action.toggleZenMode" }`. To find an id,
  right-click a command in the Keyboard Shortcuts editor and pick
  "Copy Command ID".
- **Limits:** no `when` clauses yet, so every binding applies everywhere in
  VS Code. Keylex owns the whole file; your previous file is kept as
  `keybindings.json.keylex-backup` the first time.

## `hyprland`: Hyprland (Linux, Wayland)

- **Writes:** `~/.config/hypr/keylex.lua`. Add `require("keylex")` to your
  `hyprland.lua` once.
- **Version:** Hyprland 0.55+ (the Lua config). Hyprland 0.57 removed the
  old `hyprland.conf` format entirely, so Keylex doesn't generate it.
- **Keys:** bound by keycode (`"SUPER + code:43"`), so layout doesn't matter.
  The code is the Linux evdev code plus 8.
- **`native`:** a Lua dispatcher expression, e.g.
  `native = { hyprland = 'hl.dsp.window.pin({ action = "toggle" })' }`. See
  the [dispatcher list](https://wiki.hypr.land/Configuring/Basics/Dispatchers/).
- **`run`:** becomes `hl.dsp.exec_cmd("...")`.
- **Scope:** desktop-wide. A Hyprland chord can't reach any app.

## `gnome`: GNOME (Linux)

- **Writes:** `~/.config/keylex/gnome.sh`, a script of `gsettings` calls,
  and runs it on `apply` (only when `XDG_CURRENT_DESKTOP` contains GNOME).
  GNOME keeps shortcuts in dconf, not a file; `gsettings` changes them per
  user, so no root is needed.
- **Managed settings:** `window.close/fullscreen/maximize/minimize`,
  `window.move_*` (GNOME's half-screen tiling and maximize/unmaximize),
  `workspace.next/prev` and `system.lock`. Each is a GNOME setting holding
  a *list* of chords: every chord you bind to the action replaces the
  whole list, so to keep a GNOME default (like Alt+F4 or Super+L) you bind
  it explicitly, as the starter config does. Settings you don't bind are
  **left as they are**, including your own changes (e.g. an emptied
  `screensaver` so Super+L can run another locker). The flip side:
  removing a binding from `keylex.toml` leaves its last value in GNOME;
  `gsettings reset <schema> <key>` brings back the default.
- **`run`:** becomes a GNOME custom shortcut under
  `/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/keylex/N/`.
  Each apply replaces only those entries in the `custom-keybindings` list;
  shortcuts you made in GNOME Settings stay. The command runs through
  `sh -c`, so `~/bin/script --flag` works. If one of your own custom
  shortcuts uses the same chord, GNOME fires only one of them: delete the
  old one in Settings after moving it to `keylex.toml`.
- **No `window.focus_*`:** GNOME has no "focus the window to the left".
- **Keys:** GNOME matches characters (keysyms), so character keys go
  through `layout`, like for shells.
- **`native`:** `schema key`, e.g.
  `native = { gnome = "org.gnome.desktop.wm.keybindings toggle-above" }`.
  `native = { gnome = "run <command>" }` is a launcher, like `run`.
- Tested against the real GNOME schemas (`gsettings` with the memory
  backend), not yet in a live session.

## `windows`: Windows 11 (AutoHotkey v2)

- **Writes:** `%APPDATA%\keylex\keylex.ahk`. Needs
  [AutoHotkey v2](https://www.autohotkey.com/). To load it at login, put a
  shortcut to it in the `shell:startup` folder.
- **Keys:** character keys are bound by scancode (`#SC023` = Win + the H
  position), so layout doesn't matter. Every hotkey gets AutoHotkey's `$`
  prefix so a `Send` of the same chord can't trigger itself in a loop.
- **`native`:** an AutoHotkey v2 statement, e.g.
  `native = { windows = 'Send "{Media_Play_Pause}"' }`.
- **`run`:** becomes `Run "..."`.
- **Limits:** Windows has no native "focus the window to the left", so
  `window.focus_*` isn't available. `window.move_*` uses Windows' own
  snapping (Win+arrows). Some chords are reserved by Windows and can't be
  taken over by any program, notably **Win+L** (lock) and Ctrl+Alt+Del.
- **Untested** on a real Windows 11 machine so far.

## `fish`: fish shell

- **Writes:** `~/.config/fish/conf.d/keylex.fish`, which fish loads at
  startup automatically. Open a new shell to pick up changes.
- **Version:** fish 4.0+ key notation (`bind ctrl-w ...`). fish 3.x
  would read it as literal text, so the file checks `$version` and binds
  nothing there (Ubuntu 22.04 ships fish 3.3).
- **Keys:** a terminal only passes characters to the shell, so character
  keys are converted using `layout`: with `layout = "de"`, `ctrl+z` becomes
  `ctrl-y`. Skipped with a warning: `super` chords (terminals don't pass
  them on), `shift`+character (indistinguishable from the plain
  character in most terminals) and keys that type non-ASCII or dead-key
  characters on your layout.
- **`native`:** fish bind functions or commands, e.g.
  `native = { fish = "history-token-search-backward" }`. List functions with
  `bind --function-names`.
- **Note:** your terminal emulator sees keys first. If it uses a chord
  itself (many use ctrl+shift+t for new tabs), fish never gets it.

## `tmux`

- **Writes:** `~/.config/tmux/keylex.conf`. Add
  `source-file -q ~/.config/tmux/keylex.conf` to your `tmux.conf` once
  (`-q`: no error on machines where keylex hasn't run yet).
  When `apply` runs inside tmux, it reloads the file right away.
- **Bindings** go into the root table (`bind-key -n`), so they work
  without the prefix.
- **Actions:** only `tab.next/prev` (tmux windows) and `pane.split`,
  `pane.focus_*`. tmux sees every key before the shell inside it, so
  binding `tab.close` on Ctrl+W there would take Ctrl+W away from fish.
  `keylex check` warns when a tmux chord hides a fish binding.
- **Keys:** same rules as fish: characters through `layout`, no super,
  no shift+character.
- Loaded and listed by a real tmux in testing.

## Shared actions

These ids have the same meaning everywhere they exist. Inventing new ones
is cheap: add the id to every target that can do it (see
[adding-a-target.md](adding-a-target.md)).

| Group | Actions |
|---|---|
| Tabs | `tab.close`, `tab.new`, `tab.next`, `tab.prev`, `tab.reopen` |
| Files, search | `file.save`, `search.files`, `search.commands`, `search.text`, `search.history` |
| Editing | `edit.undo`, `edit.redo`, `edit.copy`, `edit.paste`, `edit.comment` |
| Cursor | `line.start`, `line.end`, `line.clear`, `word.left`, `word.right`, `word.delete_back`, `word.delete_forward`, `suggestion.accept` |
| Navigation | `go.definition`, `go.back`, `go.forward` |
| Panes (inside an app) | `pane.split`, `pane.focus_left/right/up/down`, `terminal.toggle`, `sidebar.toggle` |
| Windows (desktop) | `window.close`, `window.fullscreen`, `window.maximize`, `window.minimize`, `window.float`, `window.focus_left/right/up/down`, `window.move_left/right/up/down` |
| Desktop | `workspace.next`, `workspace.prev`, `system.lock` |

`pane.*` moves between splits inside one app; `window.*` moves between
windows on the desktop. They're separate on purpose, so you can give
them related chords (for example `ctrl+alt+h` and `super+h`) without a
conflict.
