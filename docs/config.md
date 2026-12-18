# Config reference

Keylex reads one main TOML file, plus the files it includes:

- Linux: `$XDG_CONFIG_HOME/keylex/keylex.toml` (usually `~/.config/keylex/keylex.toml`)
- Windows: `%APPDATA%\keylex\keylex.toml`
- Anywhere else: `keylex -c path/to/keylex.toml ...`

`keylex init` writes a commented starter config:
[examples/keylex.toml](../examples/keylex.toml), which includes
[desktop.toml](../examples/desktop.toml) and [apps.toml](../examples/apps.toml).
Unknown fields are
errors, so a typo like `actoin` is reported instead of silently ignored.

## Top level

| Field | Default | Meaning |
|---|---|---|
| `layout` | `"us"` | `"us"` or `"de"`. Only used by targets that see characters instead of key positions (shells). |
| `include` | `[]` | Files whose `[[bind]]`s are added, e.g. `["desktop.toml", "apps.toml"]`. See below. |
| `[[bind]]` | none | One entry per shortcut, see below. |

## Includes

```toml
# keylex.toml
layout = "us"
include = ["desktop.toml", "apps.toml", "work/vscode.toml"]
```

- Paths are relative to the file that includes them; only `.toml` files.
- An included file holds `[[bind]]`s and more `include`s, nothing else
  (`layout` belongs in the main file).
- All files are checked together, so a chord taken in `desktop.toml` and
  again in `apps.toml` is still reported. Messages name the file:
  `apps.toml bind #3 (...)`.
- A file included twice, or a loop, is an error.

Use it to split by group (desktop vs apps, one file per program) and to
pick per machine: each machine's `keylex.toml` includes the files it
needs. `keylex web` edits every file of the config; including a file
that doesn't exist yet and saving creates it.

## `[[bind]]`

| Field | Required | Meaning |
|---|---|---|
| `keys` | yes | The chord, e.g. `"ctrl+shift+t"`. |
| `action` | one of these three | A shared action id such as `tab.close`. Every target that knows it gets a binding. |
| `run` | | A program to launch, e.g. `"kitty"`. Desktop targets only (GNOME, Hyprland, Windows). |
| `native` | | A table of target-specific commands, e.g. `{ vscode = "workbench.action.zenMode" }`. |
| `only` | no | A list of targets this binding is limited to, e.g. `["vscode", "fish"]`. |

`action` and `run` can't both be set. `native` works on its own (a
binding for one app's own command) or next to `action`/`run`, where it
replaces the translation for the targets it names:

```toml
# Everywhere tab.close is known, except VS Code closes the whole group.
[[bind]]
keys = "ctrl+w"
action = "tab.close"
native = { vscode = "workbench.action.closeEditorsInGroup" }
```

What a `native` string contains depends on the target. See
[targets.md](targets.md): a VS Code command id, a Hyprland Lua dispatcher
expression, an AutoHotkey v2 statement, or a fish bind function.

## Keys

```
keys = "ctrl+alt+t"
```

- Modifiers: `ctrl`, `alt`, `shift`, `super` (also accepted: `win`, `meta`,
  `cmd`). Order and case don't matter.
- Exactly one non-modifier key. Run `keylex keys` for the full list:
  `a`–`z`, `0`–`9`, `f1`–`f12`, `enter`, `escape`, `tab`, `space`,
  `backspace`, `delete`, `insert`, `home`, `end`, `pageup`, `pagedown`,
  arrows, and punctuation positions (`minus`, `equal`, `bracketleft`,
  `bracketright`, `semicolon`, `quote`, `backquote`, `backslash`, `comma`,
  `period`, `slash`, and `iso` for the extra key next to left shift on
  German keyboards). Most punctuation can also be written as the
  character itself, e.g. `ctrl+/`.

A key name is a **position**, spelled as a US keyboard labels it. On a
German keyboard, `z` is the key labeled Y, `semicolon` is Ö and `slash`
is the `-` key.

## Checks

`keylex check` (and `build`/`apply`, which refuse to write while there
are errors) reports:

**Errors**
- An included file that's missing, not `.toml`, included twice, or that
  sets anything besides `include` and `[[bind]]`.
- A chord that doesn't parse, or an unknown key name.
- An unknown action id. Close misspellings get a "did you mean ..." hint.
- An unknown target name in `only` or `native`.
- The same chord bound twice for the same target.

**Warnings**
- A desktop-wide binding (GNOME, Hyprland, Windows) on the same chord as an app
  binding on the same OS. The desktop grabs the key first, so the app
  binding can never fire.
- A binding a target can't deliver, e.g. `super+...` in a terminal shell,
  or a key that types a non-ASCII character (like `ö` with `layout = "de"`)
  in fish. It's left out for that target only.
- A binding listed for a target by `only` that the target has no
  translation for.

Binding the same chord in different apps (`ctrl+w` closing a tab in VS
Code and deleting a word in fish) is fine and reported as nothing.
