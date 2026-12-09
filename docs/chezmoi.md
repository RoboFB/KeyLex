# Using Keylex with chezmoi

The simplest split: **chezmoi syncs your `keylex.toml`; Keylex writes
the generated files** on each machine. The generated files stay out of
your dotfiles repo, and every machine generates the right variant (VS Code
writes `meta` on Linux and `win` on Windows, Hyprland only on Linux, and
so on).

## Setup

1. Keep the config in your chezmoi source dir, and let chezmoi link it
   into place, so edits (by hand or with `keylex web`) land in the repo
   right away, with no `chezmoi re-add`:

   ```bash
   cd "$(chezmoi source-path)"
   mv ~/.config/keylex/keylex.toml keylex.toml     # or: keylex init -c keylex.toml
   echo keylex.toml >> .chezmoiignore              # not deployed as ~/keylex.toml
   mkdir -p private_dot_config/keylex
   echo '{{ .chezmoi.sourceDir }}/keylex.toml' > private_dot_config/keylex/symlink_keylex.toml.tmpl
   chezmoi apply
   ```

   On Linux (GNOME, Hyprland), paths in `run` may start with `~`, so the
   same file works for every user name. On Windows the config path is `%APPDATA%\keylex\keylex.toml`;
   give it its own symlink entry there.

2. Optionally make chezmoi rerun Keylex whenever the config changes. Create
   `run_onchange_after_keylex-apply.sh.tmpl` in your chezmoi source dir:

   ```bash
   #!/bin/sh
   # keylex.toml hash: {{ include "keylex.toml" | sha256sum }}
   command -v keylex >/dev/null && keylex apply
   ```

   chezmoi runs `run_onchange_` scripts again whenever their rendered
   content changes, and the hash comment changes with the config. The
   `command -v` check keeps `chezmoi apply` working on machines without
   Keylex.

3. Make sure chezmoi doesn't manage the generated files themselves
   (`keybindings.json`, `hypr/keylex.lua`, `fish/conf.d/keylex.fish`).
   If it already does, `chezmoi forget` them, or the two tools will keep
   overwriting each other.

## Alternative: commit the generated files

If you'd rather see generated files in diffs, build into your source dir
and let chezmoi deploy them like any other file:

```bash
keylex build -o ~/.local/share/chezmoi/keylex-out --os linux
```

Then map the output files to their targets in chezmoi. This means one
build per OS and more files to maintain, so start with the first setup.

## Backups

`keylex apply` keeps any file it didn't write as `<file>.keylex-backup`
before replacing it, once. To go back, delete the generated file and
rename the backup.
