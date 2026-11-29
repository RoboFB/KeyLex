# Using Keylex with chezmoi

The simplest split: **chezmoi syncs your `keylex.toml`; Keylex writes
the generated files** on each machine. The generated files stay out of
your dotfiles repo, and every machine generates the right variant (VS Code
writes `meta` on Linux and `win` on Windows, Hyprland only on Linux, and
so on).

## Setup

1. Add the config to chezmoi:

   ```bash
   chezmoi add ~/.config/keylex/keylex.toml
   ```

   On Windows the path is `%APPDATA%\keylex\keylex.toml`. Use a chezmoi
   template or `.chezmoiignore` if you keep one shared file for both.

2. Make chezmoi rerun Keylex whenever the config changes. Create
   `run_onchange_after_keylex-apply.sh.tmpl` in your chezmoi source dir:

   ```bash
   #!/bin/sh
   # keylex.toml hash: {{ include "dot_config/keylex/keylex.toml" | sha256sum }}
   keylex apply
   ```

   chezmoi runs `run_onchange_` scripts again whenever their rendered
   content changes, and the hash comment changes with the config. `after_`
   makes it run once the config file is already in place.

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
