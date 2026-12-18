# Keylex

**One keybinding config for your whole computer.**

Every program has its own shortcut format, its own defaults and its own
place to keep them. Keeping "close tab", "undo" or "focus the window to the
left" on the same keys across your editor, browser, shell and desktop means
editing five files in five syntaxes, and doing it again on every machine.

Keylex is a **config compiler**. You write one `keylex.toml` that says *what*
each shortcut does, using shared action names like `tab.close` or
`window.focus_left`. Keylex translates it into each program's own config
file, checks it for conflicts, and installs it. It doesn't intercept
keystrokes or run in the background; the programs do what they always do.

```toml
layout = "de"            # your keyboard, for shells (see below)

[[bind]]
keys = "ctrl+w"
action = "tab.close"     # VS Code gets it now; more apps later

[[bind]]
keys = "ctrl+z"
action = "edit.undo"     # VS Code *and* fish, same key, same behaviour

[[bind]]
keys = "super+h"
action = "window.focus_left"   # Hyprland

[[bind]]
keys = "super+enter"
run = "kitty"
only = ["hyprland"]
```

## Supported today

| Target | OS | Writes | Binds by |
|---|---|---|---|
| `vscode` | Linux, Windows | `Code/User/keybindings.json` | key position |
| `hyprland` | Linux | `~/.config/hypr/keylex.lua` (Hyprland 0.55+ Lua config) | key position |
| `windows` | Windows 11 | `%APPDATA%\keylex\keylex.ahk` (AutoHotkey v2) | key position |
| `gnome` | Linux (GNOME) | `~/.config/keylex/gnome.sh`, run by `apply` (`gsettings`, no root) | character, via `layout` |
| `fish` | Linux | `~/.config/fish/conf.d/keylex.fish` (fish 4.0+) | character, via `layout` |
| `tmux` | Linux | `~/.config/tmux/keylex.conf` | character, via `layout` |

Chrome, bash, terminal emulators and more are planned; see
[docs/roadmap.md](docs/roadmap.md).

## Quick start

```bash
cargo install --path .          # or: cargo build --release
keylex init                     # writes a commented starter config (3 files)
$EDITOR ~/.config/keylex/*.toml
keylex check                    # errors, conflicts, skipped bindings
keylex apply --dry-run          # show the diff
keylex apply                    # write the files
keylex web                      # or all of the above in a local web page
```

`keylex web` opens a page in your browser, like fish's `fish_config`: edit
the config with live checking, see every binding as a table, grouped by
what it acts on (window, tab, pane…) and on a keyboard picture, preview each generated file and its diff, add a binding
by pressing the chord, save and apply. It only listens on 127.0.0.1 and
behind a random token; stop it with Ctrl+C.

The starter config is `keylex.toml` plus two files it includes:
`desktop.toml` (Super: windows, workspaces, launchers) and `apps.toml`
(Ctrl and Alt: tabs, search, editing, panes). Split or add files as you
like; see [docs/config.md](docs/config.md#includes).

On Windows the config lives at `%APPDATA%\keylex\keylex.toml`.

`keylex apply` backs up any file it didn't write itself to
`<file>.keylex-backup` before replacing it, and never overwrites that
backup. Two targets need a one-time manual step, which `apply` prints:

- **Hyprland:** add `require("keylex")` to `~/.config/hypr/hyprland.lua`.
- **tmux:** add `source-file -q ~/.config/tmux/keylex.conf` to your `tmux.conf`.
- **Windows:** install AutoHotkey v2, run `keylex.ahk`, and put a shortcut
  to it in `shell:startup`.

`apply` only touches targets that are in use on the machine: GNOME when
you run a GNOME session, Hyprland when it runs or `~/.config/hypr` exists.
Nothing needs root, so it also works on a school or work PC.

## German and English keyboards

Key names in `keys = "..."` mean a **position** on the keyboard, spelled
the way a US keyboard labels it. `ctrl+z` is always the key left of X,
which is Z on a US keyboard and Y on a German one. VS Code, Hyprland and
AutoHotkey all support binding by position, so your shortcuts stay where
your fingers expect them, whichever layout is active.

Shells are the exception: a terminal only passes characters on, so for
`fish` Keylex converts positions with `layout`. Bindings a terminal
can't deliver (super, non-ASCII characters like `ö`) are skipped with a
warning instead of producing a binding that never fires.

## Commands

| Command | What it does |
|---|---|
| `keylex init` | Write the starter config (never overwrites) |
| `keylex check` | Report errors and warnings; exits non-zero on errors |
| `keylex build -o DIR [--os linux\|windows]` | Write every target's file into `DIR` |
| `keylex apply [--dry-run] [--only TARGET]` | Install this machine's files |
| `keylex actions` | List shared actions and which targets understand them |
| `keylex keys` | List key names |
| `keylex web [--no-open]` | Edit, check and apply the config in a local web page |

`-c FILE` picks a different config for any command.

## Using it with chezmoi (or any dotfiles repo)

Keep the config folder in your dotfiles and let Keylex own the generated
files. Two setups work:

- **Simple:** have chezmoi link `~/.config/keylex` to your dotfiles, and
  run `keylex apply` from a chezmoi `run_onchange_` script so it reruns
  whenever the config changes. See [docs/chezmoi.md](docs/chezmoi.md).
- **Everything in git:** run `keylex build -o <dir>` and commit the output,
  so you can review generated files in diffs.

## Documentation

- [docs/research/shortcuts.md](docs/research/shortcuts.md): verified research on the most used and most productive shortcuts across OSes and apps, plus HCI studies on shortcut adoption (raw notes in `docs/research/notes/`)
- [docs/research/website-shortcuts.md](docs/research/website-shortcuts.md): verified research on shortcuts web apps define (Google, Microsoft 365, GitHub/GitLab, SaaS tools, social sites) and their conflicts with browsers, extensions, screen readers and German layouts (raw notes in `docs/research/notes/websites/`)
- [docs/keybinding-grammar.md](docs/keybinding-grammar.md): the rules the defaults follow (which modifier means what, Shift = more of the same)
- [docs/config.md](docs/config.md): full config reference
- [docs/targets.md](docs/targets.md): every target's actions, quirks and limits
- [docs/adding-a-target.md](docs/adding-a-target.md): write a new generator
- [docs/roadmap.md](docs/roadmap.md): what's next, including games
- [docs/chezmoi.md](docs/chezmoi.md): dotfiles integration
- [docs/prior-art.md](docs/prior-art.md): research notes on other remapping tools
- [docs/hotkeys-reference.csv](docs/hotkeys-reference.csv): default shortcuts of VS Code, Chrome, GNOME, Neovim and Fusion 360, for designing new actions

## Status

Early prototype. The compiler, conflict checker and all four targets
work and are tested, and the generated files are checked with VS Code's
JSONC parser, a Lua interpreter and fish's syntax checker. None of it has
been tried against a live Hyprland session or AutoHotkey on Windows 11 yet.
