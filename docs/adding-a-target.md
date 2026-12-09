# Adding a target

A target is one file in [src/targets/](../src/targets/) plus one line in
`targets::all()`. Nothing else in the crate knows about specific targets:
the compiler, conflict checker and CLI work through the `Target` trait.

## Steps

1. Create `src/targets/<name>.rs` with a unit struct implementing `Target`:
   - `name()`: the id users write in `only` and `native`.
   - `scope()`: `Global` if the bindings fire desktop-wide (they grab the
     key before any app sees it), `App` if only inside that program.
   - `os()`: `Some("linux")`/`Some("windows")` if it only exists there.
   - `actions()`: the table `shared action id -> native command`. Reuse
     existing ids from [targets.md](targets.md#shared-actions) wherever
     the meaning matches. That's what makes the same chord do the same
     thing across apps.
   - `run_command()`: only if the target can launch programs.
   - `check_chord()`: return `Err(reason)` for chords the target can't
     deliver. They're skipped with a warning instead of written out.
   - `render()`: the complete file. Start the first line with a comment
     containing `targets::MARKER`, which `apply` uses to tell its own
     files apart from the user's (and back the user's up).
   - `file_name()`, `install_path()`, and optionally `setup_hint()`.
2. Add `mod <name>;` and the struct to `all()` in `src/targets/mod.rs`.
3. Add tests: at least one rendering test, plus `check_chord` cases.
4. Document it in [targets.md](targets.md) and remove it from the
   roadmap.

## Picking the key representation

Bind by **physical position** whenever the target supports it (scan
codes, keycodes), because that's what makes one config work on US and
German keyboards. Everything you need is in `keys::KeyInfo`: the evdev
code, VS Code's scan code name, AutoHotkey's name. Add a field there if
your target needs another naming scheme.

Only fall back to characters (`KeyInfo::char_on(layout)`) when the target
genuinely only sees characters, as shells behind a terminal do.

## Prefer files over runtime

A target should write a config file the program already reads. A daemon
or extension is a last resort, for programs without a usable config
format (see [roadmap.md](roadmap.md) for which ones). It can still be a
target: it renders the file the daemon or extension reads.
