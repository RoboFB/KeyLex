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
cargo run -- -c examples/keylex.toml check
cargo run -- -c examples/keylex.toml build -o /tmp/out --os linux
```

Keep `docs/` in sync with behaviour. `docs/research/` holds verified shortcut research (Dec 2026); read its
"Implications for KeyLex" before changing default bindings.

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
- `examples/*.toml` is user-facing (`keylex.toml` includes `desktop.toml`
  and `apps.toml`; `keylex init` writes all three); `tests/example.rs`
  keeps them free of errors and warnings.
- `cfg!(windows)` paths aren't exercised in this Linux dev environment;
  the `x86_64-pc-windows-gnu` std isn't installable offline here.
