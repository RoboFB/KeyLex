# Keybinding conventions: tiling WMs, terminal emulators, shells (as of Dec 2026)

Research note: Sources were fetched Nov–Dec 2026. Several were cached copies (WebFetch "retrieved_at" dates are Sep–Dec 2026). Each chord below comes from the cited official file or doc unless it is marked as a community convention or inference.

## Q1: De-facto tiling WM conventions, and which WM ships which defaults

### Takeaway
The i3 lineage (i3, sway, GlazeWM) shares one default set: Mod+Enter for a terminal, Mod+Shift+Q to close, Mod+D for the launcher, Mod+direction to focus, Mod+Shift+direction to move, Mod+1..0 for workspaces, and Mod+Shift+number to move a window there. Hyprland's example config and niri differ: Hyprland uses SUPER+Q for the terminal and SUPER+C to close, with arrow keys only; niri uses Mod+T for the terminal, Mod+Q to close and Mod+Ctrl+direction to move. So "Mod+Q" means "open terminal" in Hyprland but "close window" in niri and Pop Shell. The one convention every tool here shares is Mod+number for workspaces.

### Cited Findings

**Hyprland (Lua config: `example/hyprland.lua` in the main branch)**
- `mainMod = "SUPER"`. Binds are Lua calls of the form `hl.bind(chord, dispatcher, options)`, e.g. `hl.bind(mainMod .. " + Q", hl.dsp.exec_cmd("kitty"))`. Dispatchers live under `hl.dsp.*`, such as `hl.dsp.focus({direction="left"})` and `hl.dsp.window.close()`. Option flags include `{mouse=true}` and `{locked=true, repeating=true}`. `hl.bind` returns a handle, so a bind can be switched off with `:set_enabled(false)` — [hyprland.lua](https://raw.githubusercontent.com/hyprwm/Hyprland/main/example/hyprland.lua)
- Defaults: SUPER+Q opens the terminal (kitty). SUPER+C closes the window. SUPER+M exits (via hyprshutdown if it is installed). SUPER+E opens the file manager (dolphin). SUPER+V toggles floating. SUPER+R opens the launcher (hyprlauncher). SUPER+P pseudo-tiles. SUPER+J toggles the split (dwindle) — [hyprland.lua](https://raw.githubusercontent.com/hyprwm/Hyprland/main/example/hyprland.lua)
- Focus uses SUPER+Left/Right/Up/Down only; the example has no hjkl focus binds. SUPER+1..9,0 switches to workspaces 1–10 and SUPER+SHIFT+1..0 moves the window there. SUPER+S toggles the special workspace "magic" (a scratchpad) and SUPER+SHIFT+S moves a window into it. SUPER+scroll goes to the next/previous workspace. SUPER+left-drag moves a window and SUPER+right-drag resizes it. The XF86 media and brightness keys are bound as locked and repeating — [hyprland.lua](https://raw.githubusercontent.com/hyprwm/Hyprland/main/example/hyprland.lua)
- I did not confirm the exact release that introduced the Lua config (0.55 or another). The finding rests only on the presence of `example/hyprland.lua` in main.

**i3 (`etc/config`, the default shipped config)**
- `$mod = Mod1` (Alt) in the shipped `etc/config`. $mod+Return runs i3-sensible-terminal. $mod+Shift+q kills the window. $mod+d runs dmenu_run — [i3 etc/config](https://raw.githubusercontent.com/i3/i3/next/etc/config)
- Focus uses **j/k/l/semicolon** (left/down/up/right), shifted one key right of vim's hjkl, plus the arrow keys. $mod+Shift with the same keys moves the window. $mod+h splits horizontally and $mod+v splits vertically. $mod+f is fullscreen. $mod+s/w/e set stacking/tabbed/toggle split. $mod+Shift+space toggles floating and $mod+space switches focus between tiling and floating. $mod+a focuses the parent. $mod+1..0 switch workspaces and $mod+Shift+1..0 move a window. $mod+Shift+minus sends a window to the scratchpad and $mod+minus shows it. $mod+Shift+c reloads, $mod+Shift+r restarts and $mod+Shift+e exits after an i3-nagbar prompt. $mod+r enters resize mode — [i3 etc/config](https://raw.githubusercontent.com/i3/i3/next/etc/config)
- Inference (not verified here): on first start, i3-config-wizard lets the user pick Win (Mod4) or Alt. Many users pick Mod4.

**sway (`config.in`)**
- `$mod = Mod4` (the logo key). `$left/$down/$up/$right = h/j/k/l` (real vim keys, unlike i3). $mod+Return runs foot. $mod+d runs wmenu-run. $mod+Shift+q kills the window. $mod+Shift+c reloads. $mod+Shift+e exits after a confirmation — [sway config.in](https://raw.githubusercontent.com/swaywm/sway/master/config.in)
- $mod+hjkl or the arrows focus, and $mod+Shift+hjkl or the arrows move. $mod+1..0 switch workspaces and $mod+Shift+N moves a window. $mod+b is splith and $mod+v is splitv. $mod+s/w/e set stacking/tabbed/toggle split. $mod+f is fullscreen. $mod+Shift+space toggles floating and $mod+space toggles focus mode. $mod+a focuses the parent. $mod+Shift+minus and $mod+minus handle the scratchpad. $mod+r enters resize mode — [sway config.in](https://raw.githubusercontent.com/swaywm/sway/master/config.in)

**niri (`resources/default-config.kdl`, scrollable tiling)**
- Mod is Super on a TTY and Alt when niri runs nested. Mod+T opens the terminal (alacritty). Mod+D opens the launcher (fuzzel). Super+Alt+L locks (swaylock). Mod+Q or Alt+F4 closes the window — [niri default-config.kdl](https://raw.githubusercontent.com/YaLTeR/niri/main/resources/default-config.kdl)
- Mod+arrows or Mod+H/J/K/L focus. **Mod+Ctrl**+Left/Right or H/L moves a column (not Mod+Shift). Mod+1..9 switch workspaces and Mod+Ctrl+1..9 move a column. Tapping Mod alone opens the overview. Mod+Shift+F is fullscreen. Mod+F maximizes the column and Mod+M maximizes the window to the edges. Mod+R and Mod+Shift+R cycle preset column widths. Mod+V toggles floating. Print takes a screenshot. Mod+Shift+E quits after a confirmation, and so does Ctrl+Alt+Delete. Mod+Shift+/ shows the hotkey overlay — [niri default-config.kdl](https://raw.githubusercontent.com/YaLTeR/niri/main/resources/default-config.kdl)

**GlazeWM (Windows; `resources/assets/sample-config.yaml`, which is the config it generates)**
- Modifier: **Alt**. alt+h/j/k/l or the arrows focus. alt+shift+h/j/k/l or the arrows move. alt+shift+q closes. alt+enter launches the terminal (cmd). alt+1..9 switch workspaces and alt+shift+1..9 move a window there and follow it. alt+f is fullscreen. alt+t tiles and alt+shift+space floats. alt+space cycles focus. alt+m minimizes. alt+r enters resize mode, and alt+u/p/o/i resize ±2%. alt+v sets the tiling direction. alt+s/a go to the next/previous workspace and alt+d to the most recent one. alt+shift+a/f/d/s move a workspace to the monitor on that side. alt+shift+r reloads, alt+shift+e exits and alt+shift+p pauses — [GlazeWM sample-config.yaml](https://raw.githubusercontent.com/glzr-io/glazewm/main/resources/assets/sample-config.yaml)
- Inference: GlazeWM copies the i3 layout almost one-for-one with Alt as the modifier, because Windows reserves most Win+key combinations.

**Pop Shell (GNOME tiling extension)**
- Super+arrows or Super+h/j/k/l move focus. Super+Return enters window-management mode: a direction moves the window, Shift+direction resizes, Ctrl+direction swaps, and Return applies or Esc cancels. Super+G toggles floating and tiling. Super+O toggles the orientation — [pop-os/shell README](https://raw.githubusercontent.com/pop-os/shell/master_noble/README.md)
- It overrides GNOME defaults: Super+Q closes, Super+M maximizes, Super+, minimizes, Super+Esc locks, Super+F opens Files, Super+E opens Email, Super+B opens the browser and Super+T opens the terminal — [pop-os/shell README](https://raw.githubusercontent.com/pop-os/shell/master_noble/README.md)

### Summary table (verified defaults)
| Action | i3 (etc/config) | sway | Hyprland example | niri | GlazeWM | Pop Shell |
|---|---|---|---|---|---|---|
| Mod | Alt (Mod1) | Super | Super | Super | Alt | Super |
| Terminal | Mod+Enter | Mod+Enter | Super+Q | Mod+T | Alt+Enter | Super+T |
| Close | Mod+Shift+Q | Mod+Shift+Q | Super+C | Mod+Q | Alt+Shift+Q | Super+Q |
| Launcher | Mod+D | Mod+D | Super+R | Mod+D | — | (not listed) |
| Focus | Mod+jkl; / arrows | Mod+hjkl / arrows | Super+arrows | Mod+hjkl / arrows | Alt+hjkl / arrows | Super+hjkl / arrows |
| Move | Mod+Shift+dir | Mod+Shift+dir | (not in example) | Mod+Ctrl+dir | Alt+Shift+dir | Super+Enter mode |
| Workspace N | Mod+N | Mod+N | Super+N | Mod+N | Alt+N | — |
| Move to WS | Mod+Shift+N | Mod+Shift+N | Super+Shift+N | Mod+Ctrl+N | Alt+Shift+N | — |
| Fullscreen | Mod+F | Mod+F | — | Mod+Shift+F | Alt+F | — |
| Float toggle | Mod+Shift+Space | Mod+Shift+Space | Super+V | Mod+V | Alt+Shift+Space | Super+G |
| Exit | Mod+Shift+E | Mod+Shift+E | Super+M | Mod+Shift+E | Alt+Shift+E | — |

### Inferences
- The "community standard" chord set in the objective (Mod+hjkl, Mod+Shift+dir, Mod+N, Mod+Enter, Mod+Shift+Q, Mod+D) matches sway's defaults exactly. sway is effectively the reference, and i3 matches it except for its jkl; focus keys.
- Hyprland's example config uses its own layout (Q=terminal, C=close, M=exit). This plausibly explains why many Hyprland dotfiles remap to the i3-style set. That last point is a community observation and is not sourced.
- For a cross-platform tool such as Keylex, "close window" is the most inconsistent action: Mod+Shift+Q, Super+C, Mod+Q and Alt+F4 all appear. Mod+N for workspaces is the most consistent.

### Gaps
- komorebi's default whkdrc could not be fetched (GitHub raw returned an error). Its chords are unverified.
- I found no defaults for KDE tiling scripts (Krohnkite/Polonium), PaperWM, Forge or Tiling Shell.
- Hyprland 0.55 release notes were not fetched, and neither was its wiki page on Lua config. The Lua-era claim rests on the example file only.

## Q2: Readline/emacs editing keys, and their consistency across bash, zsh, fish and macOS

### Takeaway
The core set works in GNU readline (bash) and fish's defaults: Ctrl+A/E (line start/end), Ctrl+K/U (kill to end/start), Ctrl+W (kill the previous word or path component), Ctrl+Y (yank), Alt+B/F (word back/forward) and Ctrl+R (history search). macOS Cocoa text fields support Ctrl+A/E/K/Y/F/B/N/P/D/H/T, but not Ctrl+U/W or Alt+B/F by default. Fish differs in small ways: Ctrl+W deletes a path component, Ctrl+Z is undo, and Ctrl+R opens a pager. fzf's Ctrl+R replaces history search in all major shells.

### Cited Findings

**GNU readline (bash, emacs mode, the default)**
- C-a/C-e go to the line start/end. M-f/M-b move forward/back a word, where a word is letters and digits. C-k kills to the end of the line. C-u kills back to the start. C-w (unix-word-rubout) kills the previous word **using whitespace as the boundary**, while M-DEL (backward-kill-word) uses the M-b word boundaries. M-d kills the next word. C-y yanks and M-y rotates the kill ring. C-r and C-s search history backward and forward. C-_ or C-x C-u undoes. C-l clears the screen. C-t transposes characters. M-. or M-_ inserts the previous command's last argument (yank-last-arg). `set editing-mode vi` in inputrc switches to vi mode — [GNU Readline user manual](https://tiswww.cwru.edu/php/chet/readline/rluserman.html)
- C-x C-e (edit-and-execute-command) is not on that page; it is a bash-specific binding. I did not verify it here.

**fish (current docs, `interactive.rst`)**
- ctrl-a/home go to the line start. ctrl-e/end go to the line end, and accept the autosuggestion if the cursor is already at the end. right or ctrl-f accept the suggestion and alt-right accepts one word. alt-b/alt-f move by word. alt-left/alt-right move by word, or walk directory history on an empty line — [fish interactive docs](https://raw.githubusercontent.com/fish-shell/fish-shell/master/doc_src/interactive.rst)
- ctrl-u kills to the line start. **ctrl-w deletes the previous path component.** ctrl-k kills to the line end. alt-backspace deletes a word backward. **ctrl-z is undo** and alt-/ is redo. ctrl-y yanks and alt-y rotates. ctrl-x copies the buffer to the system clipboard and ctrl-v pastes. ctrl-r opens history in the pager. up/down search history by prefix and alt-up/down search by the token under the cursor. alt-enter inserts a newline. alt-h or F1 opens the man page. alt-l lists the directory. alt-p appends `&| less`. alt-s prepends sudo. alt-w describes the command. alt-e or alt-v opens $EDITOR. alt-o opens the file at the cursor in a pager. ctrl-space inserts a space without expanding an abbreviation — [fish interactive docs](https://raw.githubusercontent.com/fish-shell/fish-shell/master/doc_src/interactive.rst)
- **fish 4 key notation:** `bind ctrl-x,alt-c` binds a two-key sequence and `bind up` binds the arrow key. Old `\e`/`\cX` strings are still read in the old syntax for compatibility. The terminfo `bind -k` form was deprecated in 4.0 and removed in 4.1.0. Since 4.0.6, `bind shift-A` is rejected in favour of `shift-a` or `A`. In 4.0, ctrl-c calls `clear-commandline` and ctrl-r searches with glob syntax. In 4.1.0, ctrl-z restores the cursor position after a command, and on non-macOS systems alt-left/right move by whole arguments. In 4.3.0, ctrl-w also deletes escaped spaces and OS-specific bindings follow the terminal's host OS. In 4.4.0, vi mode supports counts. In 4.5.0, ctrl-l no longer cancels history search. In 4.9.0, shift-space can be bound separately from space — [fish release notes](https://fishshell.com/docs/current/relnotes.html)

**fzf shell integration**
- CTRL-T pastes the selected files or directories. CTRL-R pastes a command from history: Tab multi-selects, CTRL-R again toggles relevance and chronological order, ALT-R toggles raw mode (context lines), and CTRL-/ or ALT-/ toggles line wrap. ALT-C changes into the selected directory. These work in bash, zsh, fish and Nushell. Enable with `eval "$(fzf --bash)"`, `source <(fzf --zsh)` or `fzf --fish | source`. Customize with FZF_CTRL_T_COMMAND/OPTS, FZF_CTRL_R_OPTS and FZF_ALT_C_COMMAND/OPTS; setting a *_COMMAND to an empty string disables that binding. Fuzzy completion is triggered by `**<TAB>` (fish uses Shift-Tab) — [fzf README](https://raw.githubusercontent.com/junegunn/fzf/master/README.md)

**macOS Cocoa text system**
- Apple says StandardKeyBinding.dict includes "a large number of Emacs-compatible control key bindings". Users can add more in `~/Library/KeyBindings/DefaultKeyBinding.dict`, for example `"~f" = "moveWordForward:"`. Ctrl-Y is yank. The kill ring holds one entry by default (NSTextKillRingSize). Ctrl-U is not bound by default — [Apple Text System Defaults and Key Bindings](https://developer.apple.com/library/mac/documentation/cocoa/conceptual/eventoverview/TextDefaultsBindings/TextDefaultsBindings.html)
- These work in OS X text fields: ⌃A/⌃E (line start/end), ⌃B/⌃F/⌃P/⌃N (move), ⌃H/⌃D (delete back/forward), ⌃K (kill), ⌃Y (yank), ⌃T (transpose), ⌃O (open line), ⌃V (page down), ⌃L (recenter), and ⌃⌥B/⌃⌥F (word movement). There is no default equivalent for M-d, M-DEL (use ⌥⌫ instead), C-r or C-s — [jblevins.org, Emacs keys in OS X text fields](https://jblevins.org/log/kbd) (community source, older)

### Consistency table
| Key | bash/readline | fish | macOS text fields |
|---|---|---|---|
| Ctrl+A / Ctrl+E | line start / end | same (Ctrl+E also accepts the suggestion) | same |
| Ctrl+K | kill to end | same | same |
| Ctrl+U | kill to start | same | not bound |
| Ctrl+W | kill word (whitespace boundary) | kill path component | not a standard binding |
| Ctrl+Y | yank | yank | yank (1-entry kill ring) |
| Alt+B / Alt+F | word back/fwd | same | not default (Ctrl+Alt+B/F instead, or DefaultKeyBinding.dict) |
| Ctrl+R | incremental search | pager search (glob) | none |
| Undo | Ctrl+_ / Ctrl+X Ctrl+U | Ctrl+Z (redo Alt+/) | Cmd+Z |
| Last arg | Alt+. | (not verified) | — |

### Inferences
- The best cross-environment subset is Ctrl+A, E, K and Y. Ctrl+U, Ctrl+W and Alt+B/F work in shells but not, by default, in macOS GUI fields.
- zsh ZLE's emacs keymap is modelled on readline, so the same core keys are likely to work. I did not verify this against the zsh manual (see Gaps).

### Gaps
- I did not fetch the zsh ZLE manual. Its emacs-keymap defaults (bindkey -e; and whether zsh's ^W uses WORDCHARS) are unverified.
- I did not verify fish's alt-. or bash's C-x C-e in this session.

## Q3: Conflicts between terminal and shell shortcuts, how terminals resolve them, and the kitty keyboard protocol

### Takeaway
Linux terminals put their own actions on Ctrl+Shift+letter (kitty, WezTerm, Windows Terminal), which leaves plain Ctrl+letter for the shell: Ctrl+C sends SIGINT and Ctrl+W kills a word. On macOS, terminals use Cmd instead. Windows Terminal goes further: Ctrl+C copies when text is selected and otherwise passes through to the shell. The kitty keyboard protocol (CSI u with progressive enhancement) fixes legacy ambiguities such as Ctrl+I vs Tab and lone Esc, and adds Super/Hyper/Meta and key-release events. kitty, Alacritty, foot, Ghostty, iTerm2, Microsoft Terminal, Rio, Warp, WezTerm and xterm.js support it; among shells, fish and nushell do.

### Cited Findings

**kitty** (`kitty_mod = ctrl+shift`)
- Copy and paste: kitty_mod+c/v (macOS cmd+c/v). New tab: kitty_mod+t. Close tab: kitty_mod+q (macOS cmd+w). Next/previous tab: kitty_mod+right/left or ctrl+tab/ctrl+shift+tab. New window (split): kitty_mod+enter. Close window: kitty_mod+w. Next/previous window: kitty_mod+] / [. Next layout: kitty_mod+l. Scroll: kitty_mod+up/down or k/j, page_up/page_down and home/end. Show scrollback in a pager: kitty_mod+h. Show last command output: kitty_mod+g. Search scrollback: kitty_mod+/ (macOS cmd+f). Font size: kitty_mod+equal/minus/backspace (macOS cmd+plus/minus/0). URL hints: kitty_mod+e. Unicode input: kitty_mod+u. Edit config: kitty_mod+f2. Reload config: kitty_mod+f5. Command palette: kitty_mod+f3 — [kitty options/definition.py](https://raw.githubusercontent.com/kovidgoyal/kitty/master/kitty/options/definition.py)

**WezTerm**
- Copy and paste: SUPER+c/v or CTRL+SHIFT+c/v. New tab: SUPER+t or CTRL+SHIFT+t. Close tab: SUPER+w or CTRL+SHIFT+w. Tab N: SUPER+1..9 or CTRL+SHIFT+1..9. Next/previous tab: CTRL+Tab, CTRL+SHIFT+Tab or CTRL+PageUp/PageDown. Font size: SUPER or CTRL with =, - and 0. Search: CTRL+SHIFT+F. Copy mode: CTRL+SHIFT+X. Quick select: CTRL+SHIFT+Space. Split: CTRL+SHIFT+ALT+" (vertical) or % (horizontal), tmux-like. Pane focus: CTRL+SHIFT+arrows. Pane resize: CTRL+SHIFT+ALT+arrows. Zoom: CTRL+SHIFT+Z. Command palette: CTRL+SHIFT+P. Char select: CTRL+SHIFT+U. Reload: CTRL+SHIFT+R. Scrollback: SHIFT+PageUp/PageDown. `wezterm show-keys --lua` prints all of them — [WezTerm default keys](https://wezterm.org/config/default-keys.html)

**Windows Terminal**
- Copy: ctrl+c, ctrl+shift+c, ctrl+insert or enter. "if no selection exists, the chord goes to the terminal". Paste: ctrl+v, ctrl+shift+v or shift+insert. New tab: ctrl+shift+t. Close pane: ctrl+shift+w. Next/previous tab: ctrl+tab / ctrl+shift+tab. Switch to tab N: ctrl+alt+1..8. Duplicate pane: alt+shift+d (auto), alt+shift+- (down) or alt+shift+plus (right). Focus: alt+arrows. Resize: alt+shift+arrows. Font size: ctrl+plus/minus/0. Find: ctrl+shift+f. Scroll: ctrl+shift+up/down, pgup/pgdn and home/end. Settings: ctrl+, — [Microsoft Learn, Windows Terminal actions](https://learn.microsoft.com/en-us/windows/terminal/customize-settings/actions)

**Ghostty**
- The keybind docs list action names (copy_to_clipboard, new_split:right|down, goto_split, toggle_split_zoom, start_search, toggle_command_palette, toggle_quick_terminal and others) but not the default chords. `ghostty +list-keybinds --default` prints them. The `performable:` prefix makes a binding consume the key only if the action can run, so `performable:ctrl+c=copy_to_clipboard` passes Ctrl+C through to the shell when nothing is selected. `global:` bindings are macOS-only — [Ghostty keybind docs](https://ghostty.org/docs/config/keybind); [action reference](https://ghostty.org/docs/config/keybind/reference)

**kitty keyboard protocol**
- Legacy problems it fixes: Ctrl+I equals Tab, Ctrl+M equals Enter, and Ctrl+R equals Ctrl+Shift+R. Esc is ambiguous, so programs use timing hacks. Only Ctrl and Alt are usable as modifiers. There are no release or repeat events. The protocol adds Super, Hyper, Meta, CapsLock and NumLock. Programs opt in with progressive enhancement flags (`CSI = flags ; mode u`): 1 disambiguate, 2 event types, 4 alternate keys, 8 all keys as escape codes, 16 associated text. Flags use a push/pop stack — [kitty keyboard-protocol.rst](https://raw.githubusercontent.com/kovidgoyal/kitty/master/docs/keyboard-protocol.rst)
- Terminals that support it: kitty, Alacritty, foot, Ghostty, iTerm2, Microsoft Terminal, Rio, Warp, WezTerm and xterm.js (plus AbsoluteTelnet and the TuiOS multiplexer). Shells: nushell and fish. Editors: Vim, Neovim, Helix, Kakoune, and Emacs via the kkp package. Libraries: crossterm, notcurses, Textual, Bubble Tea, tcell, vaxis — [kitty keyboard-protocol.rst](https://raw.githubusercontent.com/kovidgoyal/kitty/master/docs/keyboard-protocol.rst)
- fish 4.0 requests both XTerm modifyOtherKeys and kitty progressive enhancements. Turn this off with the `keyboard-protocols` feature flag — [fish release notes](https://fishshell.com/docs/current/relnotes.html)

**tmux defaults** (prefix C-b)
- c new window. % split left/right. " split top/bottom. n/p next/previous window. 0–9 select window. d detach. x kill pane. & kill window. z zoom pane. Arrow keys select a pane. [ enters copy mode and ] pastes. , renames. w opens the tree chooser. s chooses a session. ? lists keys. : opens the prompt. o goes to the next pane and ; to the last pane. Space cycles layouts. C-arrows resize by 1 cell and M-arrows by 5 cells. C-b C-b sends the prefix through — [tmux(1)](https://man7.org/linux/man-pages/man1/tmux.1.html)
- Common community remaps (not sourced in this session): a C-a or C-Space prefix, `|` and `-` for splits, hjkl pane navigation, and `set -g mode-keys vi`.

### Inferences
- Pattern: on Linux and Windows, terminal UI actions sit on Ctrl+Shift+letter, which is exactly the combination legacy terminal encoding cannot send to the program. The terminal can claim it without stealing a shell key. Under the kitty protocol, programs could receive Ctrl+Shift+letter, so a terminal binding on that chord shadows a key apps could otherwise use.
- Windows Terminal's dual-purpose Ctrl+C and Ctrl+V, and Ghostty's `performable:`, are the two documented ways to give GUI-style copy/paste without breaking SIGINT.

### Gaps
- I did not fetch default bindings for Alacritty, GNOME Terminal/Ptyxis or Konsole. Ghostty's actual default chords are also unverified, because the docs only point to `+list-keybinds`.
- I did not confirm whether bash/readline or zsh support the kitty protocol. They are not on kitty's list, which names only fish and nushell among shells.
- The tmux `extended-keys` option and the rule that picks the default `mode-keys` from VISUAL/EDITOR were truncated in the fetched man page.

## Q4: Vim mode in shells, and its tradeoffs

### Takeaway
Every major shell has a first-class vi mode. Users switch with `set editing-mode vi` (readline/bash) or `fish_vi_key_bindings`. Emacs mode is the default everywhere. fish documents a hybrid that keeps the emacs keys in vi insert mode, and vi mode keeps improving (counts in 4.4.0). I found no reliable data on how common vi mode is.

### Cited Findings
- Readline: `set editing-mode vi` in inputrc. The variable accepts `emacs` or `vi` — [GNU Readline manual](https://tiswww.cwru.edu/php/chet/readline/rluserman.html)
- fish: `fish_vi_key_bindings` enables vi mode and `fish_default_key_bindings` reverts. It starts in insert mode and Escape enters command mode. For the hybrid: `fish_default_key_bindings -M insert` followed by `fish_vi_key_bindings --no-erase insert`. Escape and Alt are indistinguishable unless `fish_escape_delay_ms` is raised — [fish interactive docs](https://raw.githubusercontent.com/fish-shell/fish-shell/master/doc_src/interactive.rst)
- fish 4.1.0 added ctrl-a and ctrl-x in vi mode, and 4.4.0 added counts for movement and deletion — [fish release notes](https://fishshell.com/docs/current/relnotes.html)
- The kitty protocol removes the Esc-timing ambiguity, which is the main technical cost of vi mode in legacy terminals — [kitty keyboard-protocol.rst](https://raw.githubusercontent.com/kovidgoyal/kitty/master/docs/keyboard-protocol.rst)

### Inferences
- Tradeoffs: vi mode gives modal editing, but it adds an Esc delay in legacy terminals, which the kitty protocol fixes. It also loses the emacs keys that transfer to macOS fields and readline apps (Ctrl+A/E/K), which is why the fish hybrid exists. Emacs mode stays the portable default.

### Gaps
- I found no survey data on how many people use vi mode in shells.
- I did not fetch the zsh vi-mode details (bindkey -v, KEYTIMEOUT).
