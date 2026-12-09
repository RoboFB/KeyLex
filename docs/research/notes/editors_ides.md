# Productive keyboard shortcuts in code editors and IDEs (VS Code/Cursor, JetBrains, Vim/Neovim/LazyVim, Zed, Helix, Emacs), as of Dec 2026

Notation: "W/L" = Windows/Linux, "mac" = macOS. JetBrains = IntelliJ default keymap (CLion/RustRover use the same platform keymap; their per-IDE pages were not fetched separately, so that is an inference).

## Which actions have near-identical chords across VS Code, JetBrains, Zed, Sublime, and where do they diverge?

### Takeaway
VS Code and JetBrains agree on only a few chords: line comment (Ctrl+/ / Cmd+/), find in files (Ctrl+Shift+F / Cmd+Shift+F) and, loosely, keymap editor or settings conventions. They differ on almost all navigation and refactoring keys: the command palette (Ctrl+Shift+P vs Double Shift / Ctrl+Shift+A), quick open (Ctrl+P vs Ctrl+Shift+N), go to definition (F12 vs Ctrl+B), find references (Shift+F12 vs Alt+F7), rename (F2 vs Shift+F6), format (Shift+Alt+F vs Ctrl+Alt+L), terminal (Ctrl+` vs Alt+F12), and back/forward. Ctrl+D is the clearest clash: in VS Code it means "add next occurrence"; in JetBrains it means "duplicate line". Zed avoids picking a single convention. It ships selectable base keymaps (VS Code, JetBrains, Sublime, Atom, Emacs, TextMate, Cursor), so the user picks which convention to follow.

### Cited Findings

**Verified chord table (official sources):**

| Action | VS Code W/L | VS Code mac | JetBrains W/L | JetBrains mac | Helix (modal) | LazyVim (Neovim, leader=Space) |
|---|---|---|---|---|---|---|
| Command palette / find action | Ctrl+Shift+P or F1 | ⇧⌘P (also F1) | Find Action Ctrl+Shift+A; Search Everywhere = Double Shift | ⌘⇧A; Double ⇧ | Space ? | `<leader>sC` (commands list), `<leader>:` (cmd history) |
| Quick open file | Ctrl+P | ⌘P | Go to File Ctrl+Shift+N; Recent Files Ctrl+E | ⌘⇧O; Recent ⌘E | Space f (workspace root), Space F (cwd) | `<leader><space>` or `<leader>ff` |
| Go to symbol in file / workspace | Ctrl+Shift+O / Ctrl+T | ⇧⌘O / ⌘T | Go to Symbol Ctrl+Alt+Shift+N | ⌘⌥O | Space s / Space S | (not captured) |
| Go to definition | F12 (Peek: Alt+F12) | F12 | Go to Declaration or Usages Ctrl+B | ⌘B | g d | `gd` |
| Find references | Shift+F12 | ⇧F12 | Find Usages Alt+F7 | ⌥F7 | g r | `gr` |
| Rename symbol | F2 | F2 | Shift+F6 | ⇧F6 | Space r | `<leader>cr` |
| Code action / quick fix | Ctrl+. | ⌘. | (not captured) | (not captured) | Space a | `<leader>ca` |
| Multi-cursor: add next occurrence | Ctrl+D | ⌘D | Alt+J | ⌃G | s (select regex matches in selection) | n/a |
| Multi-cursor: cursor above/below | Ctrl+Alt+↑/↓; Alt+Click | ⌥⌘↑/↓ | Clone caret: Double Ctrl + Up/Down; Alt+Shift+Click | Double ⌥ + Up/Down | C (next line) / Alt-C (prev line) | n/a |
| Move line up/down | Alt+↑/↓ | ⌥↑/↓ | Alt+Shift+Up/Down (Move Statement: Ctrl+Shift+Up/Down) | ⌥⇧↑/↓ | (not captured) | `<A-j>` / `<A-k>` |
| Duplicate / copy line | Shift+Alt+↓/↑ (copy line down/up) | ⇧⌥↓/↑ | Ctrl+D | ⌘D | — | — |
| Toggle line comment | Ctrl+/ | ⌘/ | Ctrl+/ | ⌘/ | Ctrl-c (normal), Space c | (LazyVim page lists only `gco`/`gcO` add-comment-below/above; `gc` toggle is a Neovim built-in, not verified here) |
| Toggle terminal | Ctrl+` | ⌃` | Alt+F12 | ⌥F12 | — | `<leader>ft`, `<c-/>` |
| Split editor | Ctrl+\ | ⌘\ | (not on reference card) | — | Ctrl-w v (vertical), Ctrl-w s (horizontal) | `<leader>-` (below), `<leader>\|` (right) |
| Navigate back / forward | Alt+← / Alt+→ | ⌃- / ⌃⇧- | Ctrl+Alt+Left / Right | ⌘[ / ⌘] | Ctrl-o / Ctrl-i (jumplist) | (Vim built-in Ctrl-o/Ctrl-i) |
| Format | Shift+Alt+F | ⇧⌥F | Reformat Code Ctrl+Alt+L | ⌘⌥L | = (format selections) | `<leader>cf` |
| Search across files | Ctrl+Shift+F | ⇧⌘F | Find in Files Ctrl+Shift+F | ⌘⇧F | Space / | `<leader>/` or `<leader>sg` |
| Run / debug | F5 start debugging; F9 toggle breakpoint | F5; F9 | Run context config Shift+F10, Debug Shift+F9 (Run... Alt+Shift+F10, Debug... Alt+Shift+F9) | Run ⌃R, Debug ⌃D (Run... ⌃⌥R, Debug... ⌃⌥D) | — | — |
| Other VS Code | Delete line Ctrl+Shift+K; Toggle sidebar Ctrl+B | | | | | |

Sources:
- VS Code W/L: [VS Code keyboard shortcuts for Windows (PDF)](https://code.visualstudio.com/shortcuts/keyboard-shortcuts-windows.pdf). VS Code mac: [VS Code keyboard shortcuts for macOS (PDF)](https://code.visualstudio.com/shortcuts/keyboard-shortcuts-macos.pdf). The keybindings doc confirms that Ctrl+Shift+P is bound to "Show All Commands", and gives Ctrl+K Ctrl+S / ⌘K ⌘S for the Keyboard Shortcuts editor: [VS Code Keybindings docs](https://code.visualstudio.com/docs/configure/keybindings).
- JetBrains W/L: [IntelliJ IDEA default Windows/Linux keymap reference](https://www.jetbrains.com/help/idea/reference-keymap-win-default.html). JetBrains mac: [IntelliJ IDEA default macOS keymap reference](https://www.jetbrains.com/help/idea/reference-keymap-mac-default.html). Note: "Go to Class" (Ctrl+N) and "Split" were not on the fetched reference pages.
- Helix: [Helix keymap docs](https://docs.helix-editor.com/keymap.html). Space-mode pickers, `g d`/`g r`, `Ctrl-w` window mode, jumplist `Ctrl-o`/`Ctrl-i`, `C`/`Alt-C` for cursors on the next/previous line, and `=` for formatting. Helix's own docs warn that some terminals intercept keys such as `Ctrl-i`.
- LazyVim: [LazyVim keymaps](https://www.lazyvim.org/keymaps). `<leader>` = `<space>`, `<localleader>` = `\`. These bindings are a distribution convention, not a Neovim default.
- Zed: [Zed key bindings docs](https://zed.dev/docs/key-bindings). Base keymaps: "Zed (default), VS Code, Atom, Emacs (Beta), JetBrains, Sublime Text, TextMate, Cursor, and None". Optional `vim_mode` or `helix_mode`, where Helix mode is built on top of Vim mode. Keymap editor `cmd-k cmd-s|ctrl-k ctrl-s`, settings `cmd-,|ctrl-,`. That page does not list Zed's own default chords for the command palette or file finder. It only shows `file_finder::Toggle` bound to `shift shift` as an example of customizing a binding.
- Emacs: `M-x` runs `execute-extended-command`, which is Emacs's equivalent of a command palette. `C-g` cancels. Source: [GNU Emacs manual, M-x](https://www.gnu.org/software/emacs/manual/html_node/emacs/M_002dx.html). The page uses the notation `C-` and `M-` (shown as "meta shift x" for M-S-x).

**Convergence and divergence:**
- **Same chord:** comment (Ctrl+/ / ⌘/) and find in files (Ctrl+Shift+F / ⌘⇧F) are identical in VS Code and JetBrains. Sources: the VS Code and JetBrains reference pages above.
- **Different chord:** command palette (Ctrl+Shift+P vs Double Shift / Ctrl+Shift+A), file open (Ctrl+P vs Ctrl+Shift+N; on mac ⌘P vs ⌘⇧O), definition (F12 vs Ctrl+B), references (Shift+F12 vs Alt+F7), rename (F2 vs Shift+F6), format (Shift+Alt+F vs Ctrl+Alt+L), terminal (Ctrl+` vs Alt+F12), back/forward (Alt+←/→ vs Ctrl+Alt+←/→; on mac ⌃-/⌃⇧- vs ⌘[/⌘]), move line (Alt+↑/↓ vs Alt+Shift+↑/↓). Sources: the same pages.
- **Same chord, different action:** Ctrl+D / ⌘D adds the next occurrence in VS Code but duplicates the line in JetBrains. Sources: [VS Code PDF](https://code.visualstudio.com/shortcuts/keyboard-shortcuts-windows.pdf), [JetBrains keymap](https://www.jetbrains.com/help/idea/reference-keymap-win-default.html).
- **Modal editors:** Helix and LazyVim share `gd`/`gr` for definition and references and put their pickers under Space. Helix uses Space f for files and Space / for search. LazyVim uses `<leader><space>` or `<leader>ff` for files and `<leader>/` for search. Sources: [Helix](https://docs.helix-editor.com/keymap.html), [LazyVim](https://www.lazyvim.org/keymaps).

### Inferences
- Cursor is a VS Code fork and, by default, presumably keeps the VS Code chords listed above. Zed's base-keymap list includes a separate "Cursor" preset. I did not fetch a Cursor official keybinding page to check this.
- The "Space as leader, then a mnemonic letter" convention (f = find/files, s = search, c = code) is shared by LazyVim and Helix. That makes it a de-facto modal standard, but it comes from the community and distributions, not from Vim or Neovim defaults.
- The chords that agree across tools (comment, find in files, F5 debug) depend on punctuation or function keys. Most of the divergence is in navigation and refactoring.

### Gaps
- Sublime Text default chords were not fetched from an official source. Its Ctrl+Shift+P palette and Ctrl+P "Goto Anything" are widely known but unverified here.
- Zed's own default chords for the command palette, file finder, go to definition and similar actions were not verified. The docs page did not list them; they are in Zed's default-keymap JSON, which I did not fetch.
- No official Cursor keybinding reference was fetched.
- VS Code "Run without debugging" (commonly Ctrl+F5) was not on the fetched PDFs.
- Emacs basic chords such as C-x C-f (find-file), C-x C-s (save) and C-s (isearch) were not verified on the fetched manual page.
- I did not confirm that CLion and RustRover keymaps are identical to IntelliJ's.

## What German-keyboard (QWERTZ) problems are documented, and how do the tools handle layouts?

### Takeaway
VS Code documents this most fully. On Windows it dispatches on virtual keyCode. On macOS and Linux it dispatches on `e.code` (scan code), using a heuristic layout map. As a result, "Toggle Line Comment" shows up as Ctrl+# on a German layout on Windows and as Ctrl+Shift+7 elsewhere, instead of Ctrl+/. Bindings on Ctrl+Alt+key can swallow AltGr characters such as `[` (AltGr+8). The fix for custom layouts is `"keyboard.dispatch": "keyCode"`. Zed says its non-QWERTY support is "still a work in progress" and offers `use_key_equivalents`.

### Cited Findings
- "On Windows, VS Code dispatches on `e.keyCode`." "On macOS and Linux, VS Code dispatches on `e.code`." On Linux, VS Code uses scan codes to handle layouts. Source: [VS Code wiki: Keybinding Issues](https://github.com/microsoft/vscode/wiki/Keybinding-Issues).
- Toggle Line Comment is bound to `Ctrl+0xBF` (a Windows virtual key). It is shown as `Ctrl+/` on US and `Ctrl+#` on German. The wiki also says "the Comment Line action is bound to `Ctrl+Shift+7` on the German keyboard layout". On German QWERTZ, `/` is Shift+7. Source: [VS Code wiki](https://github.com/microsoft/vscode/wiki/Keybinding-Issues).
- On macOS and Linux, the key-to-character mapping is a heuristic from the `native-keymap` module, with a fallback to `e.keyCode`. Source: [VS Code wiki](https://github.com/microsoft/vscode/wiki/Keybinding-Issues).
- AltGr: typing `[` with AltGr+8 on German fails when a keybinding intercepts Ctrl+Alt+8, because on Windows AltGr is Ctrl+Alt. VS Code's defaults avoid `Ctrl+Alt+[Key]` on Windows, but some extensions don't. The fix is to unbind it in `keybindings.json`. Source: [VS Code wiki](https://github.com/microsoft/vscode/wiki/Keybinding-Issues).
- Fix for custom layouts, Neo, remote desktop and Mac sub-layouts: set `"keyboard.dispatch": "keyCode"` and restart. Other known issues:
  - VS Code on Linux "does not detect switching the keyboard layout"; reloading the window is the workaround.
  - `setxkbmap` customizations are ignored.
  - Neo breaks because only printable-character scan codes are considered.
  - On a Mac, ISO and ANSI keyboards swap Backquote and IntlBackslash.

  Diagnostics: `Developer: Toggle Keyboard Shortcuts Troubleshooting` and `Developer: Inspect Key Mappings`. Source: [VS Code wiki](https://github.com/microsoft/vscode/wiki/Keybinding-Issues).
- VS Code supports layout-independent bindings via scan codes such as `[KeyA]`–`[KeyZ]` and `[Slash]`. Its docs give an example of a Cmd+\ shortcut that is "shown as Ctrl+Shift+Alt+Cmd+7 when the layout is changed to German". Source: [VS Code Keybindings docs](https://code.visualstudio.com/docs/configure/keybindings).
- Zed: "Zed's support for non-QWERTY keyboards is still a work in progress". For non-QWERTY Latin layouts it suggests setting `use_key_equivalents` to `true`. On macOS it can match against either the ASCII key or the actual layout key. On Linux it falls back to the QWERTY-equivalent key when the typed key isn't ASCII. Source: [Zed key bindings](https://zed.dev/docs/key-bindings).

### Inferences
- On QWERTZ, the terminal toggle Ctrl+` lands on a dead key (`´`/`` ` `` sits next to Backspace on German layouts), and Ctrl+\ (split) requires AltGr+ß. These follow from the German layout itself, but this specific pain point is not documented on the pages fetched. JetBrains' Alt+F12 terminal and function-key-based chords are less affected by layout.
- Helix and Vim bracket motions (`[`, `]`, `{`) need AltGr on QWERTZ. That is a known general pain point, but no source was fetched for it.

### Gaps
- JetBrains documentation on non-US layouts (IntelliJ has a "keyboard layout" or national-layout adaptation option on macOS) was not fetched. No JetBrains-specific QWERTZ source.
- No official source specifically on Ctrl+` on German layouts in VS Code.

## Usage data on which IDE commands developers actually use most

### Takeaway
Hard data is old and mostly about Eclipse. Murphy, Kersten & Findlater (IEEE Software 2006) instrumented 41 developers. The Eclipse Usage Data Collector (EUDC) logged more than 13,000 Java developers between 2008 and 2009. Across these datasets, Rename is by far the most used refactoring: about 75% of refactoring-tool uses in EUDC. I found no citable top-N list of general commands. Newer telemetry data from JetBrains Key Promoter or VS Code is not published.

### Cited Findings
- Murphy-Hill, Parnin & Black ("How We Refactor, and How We Know It", ICSE 2009) used four datasets. "Everyone" is public Eclipse Usage Data Collector data on more than 13,000 Java developers, April 2008 to January 2009. "Users" is 41 volunteer programmers recorded in late 2005 with the Mylyn Monitor. That second dataset was the basis of Murphy et al. 2006, "How are Java software developers using the Eclipse IDE?" (IEEE Software). Rename is the most used refactoring tool in every dataset: about 75% of tool uses in Everyone, about 62% in Users and about 29% in Toolsmiths. Source: [How We Refactor (PDF)](https://people.scs.carleton.ca/~jeanpier/Fall2021/Topic%204-%20About%20Smells%20and%20Refactoring/5-%20HowWeRefactor-icse09.pdf).
- Findlater et al. (UBC, 2007) logged 90 Eclipse users over 8 months. The logs held more than 1.6 million command events, including menu, toolbar and keyboard shortcut invocations. They found about 800 unique commands after 22 users and about 2,000 after 90, with the growth partly due to plugin noise. The paper says the most-frequent distribution "was as expected" but gives no list. Source: [Findlater et al. 2007 (PDF)](https://www.cs.ubc.ca/labs/edapt/papers/findlater2007_2.pdf).
- de Alwis & Murphy (VL/HCC 2006) is a field study of 10 Eclipse developers at IBM Ottawa. Navigation functions such as callers and references are "tied to hot-keys", and "All developers that we observed made use of these program navigation operations". Half of the developers became disoriented during the study. Source: [de Alwis & Murphy 2006 (PDF)](https://cs.ubc.ca/~murphy/papers/disorientation/disorientation-vlhcc06.pdf).

### Inferences
- Rename's dominance (60–75% of refactoring-tool use) suggests rename-symbol is one of the highest-value shortcuts. It is also one where tools disagree (F2 vs Shift+F6).

### Gaps
- I could not retrieve the full text of Murphy, Kersten & Findlater 2006, so its frequently quoted top-command list (Delete, Save, Paste, Copy, etc.) is unverified here. The bohrium copy was a bot-challenge page.
- No published JetBrains Key Promoter X aggregate data was found.
- No VS Code telemetry on command frequency was found.
- Murphy-Hill et al. 2012 "Improving software developers' fluency by recommending development environment commands" (FSE) was not fetched.

## Vim modal model, Vim-emulation prevalence, and data on Vim-keybinding adoption

### Takeaway
Vim and Neovim remain heavily used as standalone editors. In the 2025 Stack Overflow survey, 24.3% of respondents to the IDE question used Vim and 14% used Neovim. The 2026 survey (as reported by Visual Studio Magazine) puts Vim at 27.2%. Vim emulation inside other editors is a mass phenomenon: VSCodeVim alone has about 9.2 million installs. Every major editor checked offers a modal mode: IdeaVim for JetBrains, `vim_mode` and `helix_mode` in Zed, and Helix as a native modal editor.

### Cited Findings
- Stack Overflow Developer Survey 2025, "Dev IDEs" question, all respondents (n=26,143) / professional developers (n=20,954):

  | Editor | All respondents | Professional developers |
  |---|---|---|
  | VS Code | 75.9% | 76.2% |
  | Visual Studio | 29% | 29.7% |
  | Notepad++ | 27.4% | 26.9% |
  | IntelliJ IDEA | 27.1% | 28.4% |
  | Vim | 24.3% | 24% |
  | Cursor | 17.9% | 19.3% |
  | PyCharm | 15% | 14.2% |
  | Android Studio | 15% | 14.8% |
  | Neovim | 14% | 13.6% |
  | Sublime Text | 10.5% | 10.5% |
  | Zed | 7.3% | 7.5% |

  Emacs and Helix appear only as write-ins at 0.1% each. Source: [Stack Overflow Survey 2025, Technology](https://survey.stackoverflow.co/2025/technology/).
- Stack Overflow Developer Survey 2026 (results released Oct 6, 2026; responses June 23 to Aug 5; 30,903 valid responses), as reported by Visual Studio Magazine. Base: 13,193 respondents to the editor question.

  | Editor | Share |
  |---|---|
  | VS Code | 70.9% |
  | Notepad++ | 27.8% |
  | Visual Studio | 27.6% |
  | Vim | 27.2% |
  | IntelliJ IDEA | 24.3% |
  | Cursor | 14.9% |
  | Zed | 11.4% |
  | Rider | 7% |

  The article does not mention Neovim. Source: [Visual Studio Magazine, Oct 2026](https://visualstudiomagazine.com/articles/2026/10/06/stack-overflow-2026-survey-vs-code-leads-visual-studio-takes-third.aspx). Caveat: these are secondary-source numbers; I did not fetch survey.stackoverflow.co/2026 directly.
- The VSCodeVim extension ("Vim emulation for Visual Studio Code") has 9,233,955 installs and a 4/5 rating from 395 reviews. Source: [VS Marketplace: vscodevim.vim](https://marketplace.visualstudio.com/items?itemName=vscodevim.vim).
- IdeaVim is JetBrains' Vim emulation plugin. It brings "modal editing, motions, text objects, and commands" into JetBrains IDEs. The page did not show a download count. Source: [JetBrains Marketplace: IdeaVim](https://plugins.jetbrains.com/plugin/164-ideavim).
- Zed offers `vim_mode` and `helix_mode` ("add modal bindings"). Source: [Zed key bindings](https://zed.dev/docs/key-bindings).
- The leader-key convention in practice: LazyVim sets `<leader>` = Space and `<localleader>` = `\`, and builds mnemonic groups on top (`<leader>c…` code, `<leader>s…` search, `<leader>f…` file/find, `<leader>b…` buffers). Source: [LazyVim keymaps](https://www.lazyvim.org/keymaps).
- Helix's model: commands act on the current selection, and normal-mode motions move or create selections. This is selection-then-action, the reverse of Vim's verb-then-object. Space mode works like a leader menu. Source: [Helix keymap](https://docs.helix-editor.com/keymap.html). The docs imply the selection-first model rather than naming it.

### Inferences
- Vim's appeal comes from home-row navigation (hjkl), composable operator+motion+text-object grammar (for example `ciw`, `dap`) and leader-key mnemonics. Those points are established Vim lore. Beyond the IdeaVim description ("motions, text objects"), they are not sourced from the pages fetched here. The report writer should treat them as background.
- A Vim share of 24–27% in Stack Overflow surveys counts people who *use* Vim at all, often for quick terminal edits. It does not mean they use it as their main editor. Vim-*mode* adoption inside VS Code and JetBrains is a separate number, and no survey provides it.

### Gaps
- No JetBrains Developer Ecosystem survey statistic on Vim-mode or IdeaVim usage was found or fetched.
- No IdeaVim download count was available.
- Browser Vim emulation (Vimium, Tridactyl, etc.) install counts were not fetched.

## Keymap-preset phenomenon (evidence of cross-tool consistency demand)

### Takeaway
Every major editor ships or supports other editors' keymaps:
- VS Code has a "Migrate Keyboard Shortcuts from..." menu and a Keymaps Marketplace category. The IntelliJ keybindings extension has about 2.45M installs, and VSCodeVim about 9.2M.
- Zed ships nine base keymaps, including VS Code, JetBrains, Sublime, Emacs and Cursor.
- JetBrains has IdeaVim.

This is strong evidence that users carry muscle memory between tools.

### Cited Findings
- VS Code points users to the "Migrate Keyboard Shortcuts from..." menu and a "Keymaps category" in the Marketplace. The docs page does not name individual keymaps. Source: [VS Code Keybindings docs](https://code.visualstudio.com/docs/configure/keybindings).
- "IntelliJ IDEA Keybindings" (k--kato.intellij-idea-keybindings): 2,451,517 installs. It describes itself as a "Port of IntelliJ IDEA Keybindings, including for WebStorm, PyCharm, PHP Storm, etc." It includes an importer that converts an IntelliJ keymap XML into `keybindings.json` entries. Refactoring commands and sidebar controls are not supported. Source: [VS Marketplace](https://marketplace.visualstudio.com/items?itemName=k--kato.intellij-idea-keybindings).
- VSCodeVim: 9,233,955 installs. Source: [VS Marketplace](https://marketplace.visualstudio.com/items?itemName=vscodevim.vim).
- Zed base keymaps: Zed (default), VS Code, Atom, Emacs (Beta), JetBrains, Sublime Text, TextMate, Cursor, None. There is also a "toggle base keymap selector" action. Source: [Zed key bindings](https://zed.dev/docs/key-bindings).
- JetBrains publishes separate predefined keymaps for Windows/Linux and macOS, with different chords: for example, Go to File is Ctrl+Shift+N vs ⌘⇧O. Sources: [Windows keymap](https://www.jetbrains.com/help/idea/reference-keymap-win-default.html), [macOS keymap](https://www.jetbrains.com/help/idea/reference-keymap-mac-default.html).

### Inferences
- Because Zed offers the VS Code, JetBrains and Cursor keymaps as presets, the established tools' chords act as the "standard", and newer editors adopt them instead of defining their own.
- For a semantic action layer, these presets show that the *action set* is largely shared across editors and only the *chords* differ.

### Gaps
- Install counts for the VS Code Sublime, Emacs, Eclipse and Atom keymap extensions were not fetched.
- I did not fetch a JetBrains page listing its bundled keymaps (VS Code, Eclipse, Emacs, NetBeans, Visual Studio, etc.) or a VS Code keymap plugin for JetBrains.
