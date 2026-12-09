# CLAUDE.md

Guidance for working on this repository.

## What Keylex is

A **config compiler for keybindings**. One `keylex.toml` maps chords to
shared actions (`tab.close`, `window.focus_left`); Keylex translates them
into each program's own config file (VS Code, Hyprland, GNOME via a
`gsettings` script, AutoHotkey for Windows 11, fish, tmux), checks for
conflicts and installs the files. No daemon,
no key interception. See [README.md](README.md).

This repo was rewritten from scratch in November 2026. The earlier
interceptor/router prototype (evdev/uinput capture, native IPC adapters,
spotlight) lives in git history before the rewrite commit.

## Commands

```bash
cargo build
cargo test                      # unit tests + tests/example.rs
cargo clippy --all-targets
cargo fmt
cargo run -- -c examples/keylex.toml check
cargo run -- -c examples/keylex.toml build -o /tmp/out --os linux
```

## Layout

```
src/main.rs         CLI (clap): init, check, build, apply, actions, keys
src/config.rs       keylex.toml -> Config (serde, deny_unknown_fields)
src/keys.rs         physical key table (KEYS), Chord parsing, Layout
src/compile.rs      Config -> per-target Bindings + errors/warnings
src/install.rs      diff + write with backup of foreign files
src/targets/mod.rs  Target trait, all(), MARKER
src/targets/*.rs    one file per target
examples/keylex.toml  starter config (`keylex init`), must stay warning-free
docs/               user docs; keep them in sync with behaviour
docs/research/      verified shortcut research (Dec 2026); read its
                    "Implications for KeyLex" before changing default bindings
```

## Rules

- **KISS first.** Solve the problem in front of you; a change that
  deletes code is usually right. No new abstraction unless it removes more
  than it adds.
- **Generate files programs already read.** Runtime components (daemons,
  extensions, remappers) only where no config file exists; see
  docs/roadmap.md.
- **Bind by physical position** wherever the target supports it, so one
  config works on US and German layouts. Characters only for targets that
  only see characters (shells).
- **Never destroy user files.** Every generated file's first line contains
  `targets::MARKER`; `install::write` backs up anything without it, once.
- **New target** = one file + one line in `targets::all()`. See
  docs/adding-a-target.md. Update docs/targets.md and the roadmap.
- **Errors vs warnings:** errors stop `build`/`apply` (the config is
  wrong); warnings are for bindings skipped or shadowed (the config is
  valid, but something won't fire).
- **New default bindings follow docs/keybinding-grammar.md** (Super =
  desktop, Ctrl = program, Alt = inside a program, Shift = more of the
  same, no Ctrl+Alt).
- `examples/keylex.toml` is user-facing; `tests/example.rs` keeps it free
  of errors and warnings.
- `cfg!(windows)` paths aren't exercised in this Linux dev environment;
  the `x86_64-pc-windows-gnu` std isn't installable offline here.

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
