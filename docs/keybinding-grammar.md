# Keybinding grammar

The rules KeyLex's default bindings follow, so that a new program or a
new action has an obvious place before you ever look it up. Every chord
answers two questions: **where does it act** (the modifier) and **what
does it do** (the key). Shift changes *how much*.

The research behind it is in [research/shortcuts.md](research/shortcuts.md).
The starter config ([examples/keylex.toml](../examples/keylex.toml) and the
files it includes) follows
these rules; new defaults should too.

## 1. The modifier says where

| Modifier | Layer | Examples |
|---|---|---|
| **Super** | Desktop and window manager: windows, workspaces, launchers | Super+H focus window left, Super+Enter terminal |
| **Super+Alt** | Session and system: rare, must not be hit by accident | Super+Alt+L lock |
| **Ctrl** | The current program and its documents: tabs, files, search, editing | Ctrl+T new tab, Ctrl+S save, Ctrl+P find file |
| **Alt** | Moving *inside* a program: panes, splits, history | Alt+H pane left, Alt+Left back |
| *(none)* | Function keys that programs already agree on | F12 go to definition, F2 rename |

**Ctrl+Alt is not used.** On Windows, AltGr is Ctrl+Alt, so such chords
swallow characters like `@ [ ] { }` on German and other layouts.

## 2. Shift means more of the same

Shift turns an action into its stronger, wider or reverse form. It never
does something unrelated.

| Plain | With Shift | Kind |
|---|---|---|
| Ctrl+T new tab | Ctrl+Shift+T reopen closed tab | stronger |
| Ctrl+F find in file | Ctrl+Shift+F find in project | wider |
| Ctrl+P find file | Ctrl+Shift+P find command | wider |
| Ctrl+Tab next tab | Ctrl+Shift+Tab previous tab | reverse |
| Super+H focus window left | Super+Shift+H *move* the window left | carry it along |
| Super+F maximize | Super+Shift+F fullscreen | stronger |

**Destructive desktop actions need Shift:** closing a window is
Super+Shift+Q, never a single modifier and a letter. A slip of the finger
should never close something.

## 3. The key says what

- **H J K L = left, down, up, right**, on every layer, with the arrow keys
  as an equal alternative. (Super+L is the one exception; see below.)
- **Letters are mnemonic where possible:** T tab, W close tab, S save,
  F find, P palette/files, Q quit/close, Enter open/launch.
- **PageUp/PageDown = previous/next** of a list: Ctrl for tabs, Super for
  workspaces.
- Only **layout-safe keys**: letters, digits, arrows, Enter, Space, Escape,
  F-keys, PageUp/PageDown. `/ \` ; = [ ]` sit elsewhere (or behind Shift,
  AltGr or a dead key) on German keyboards.

## 4. Never move what everyone already agrees on

The shared basics stay where every program has them: Ctrl+C/X/V/Z/A/S/F,
the browser tab keys (Ctrl+T/W/Tab/1-9), Alt+F4, Alt+Tab, Win+L. Unifying
means filling the gaps around them, not relearning them.

## 5. Known exceptions

| Exception | Why |
|---|---|
| Super+L stays **lock** (Windows, GNOME, KDE), so "focus right" uses Super+Right | Windows doesn't let any program take Win+L |
| Redo is **Ctrl+Y**, not Ctrl+Shift+Z | Terminals can't tell Ctrl+Shift+Z from Ctrl+Z, and Ctrl+Y is redo in Word and VS Code on Windows |
| **Shells and tmux** only use Ctrl and Alt | Terminals don't pass Super on, and can't tell Shift+letter from the plain letter |
| Inside tmux, the **Alt** layer belongs to tmux panes | tmux sees keys before the shell, so fish never gets Alt+H/J/K/L there |
| Alt+F4 also closes windows | Every desktop already knows it (rule 4) |

## 6. Checking a new binding

Before adding a chord, ask:

1. Which layer does it act on? That decides the modifier.
2. Is there a plain version it extends? Then it's that chord plus Shift.
3. Does it point somewhere? Then H/J/K/L and the arrows.
4. Is it destructive? Then it needs Shift.
5. Do I use it daily? If not, leave it to the command palette (Ctrl+Shift+P)
   instead of a hotkey.
6. Does `keylex check` stay quiet?

A future `keylex check` could flag bindings that break rules 1–3; the
rules are written so a program can test them.
