# Verification log: Productive hotkeys across OS and apps


Independent fact-check run on 8 December 2026. **78 claims were checked** against primary sources: official docs and help pages, project source files and shipped configs fetched from GitHub, paper PDFs, and Crossref/ACM/dblp metadata for DOIs. Of these, 52 were confirmed as written, 18 were corrected, and 8 were marked unverified. Two claims that the report itself had marked "unverified" were confirmed and their marks removed.

**Confirmed as written (selection):**
- HCI numbers:
  - ExposeHK: 94%/99% hotkey use; audio 50%/64%; tooltips 35%; 2.74 vs 4.16 s; 2.53 vs 5.9 s; 2.4% vs 5.9% errors; 30 apps; 93.4% Cmd; 47.6%/15.4%.
  - Skillometers: 3.3/5.2/7.7 s; 50% vs 28%; 80% vs 42%.
  - Grossman CHI '07: 28.9%; 7 of 14 participants never used a hotkey; 72.8%; 66.6%; 5.19/2.31 s; delay rated 2.2 of 7.
  - Other papers: Tak et al. 2013; Cockburn et al. 2014 (DOI 10.1145/2659796 resolves to "Supporting Novice to Expert Transitions in User Interfaces", ACM CSUR 47(2)); Scarr et al. CHI '11 (doi:10.1145/1978942.1979348); Murphy-Hill/Parnin/Black ICSE 2009 (74.8% and 61.5%); Grudin CACM 1989; Raissi et al. CHI 2020 (doi:10.1145/3313831.3376538); ISIR survey with 853 respondents (doi:10.1145/3765712.3765714, IHM '25).
- OS chords:
  - Windows (Microsoft page): Win+C, Win+V, Win+./;, Win+Shift+S, PrtScn, Win+Ctrl+arrows, Win+Shift+arrows, Win+N, Win+Shift+N, Win+S/Q, Win+E, Win+D, Win+Tab, Win+L, Win+Up.
  - macOS (Apple pages): Cmd+Tab, Cmd+`, Ctrl+Up, Ctrl+Cmd+Q, Ctrl+Cmd+Space/Fn+E, Fn+H, Fn+Ctrl tiling (also on the Sequoia 15 page).
  - GNOME schemas: Super/Alt+Tab, Super+Above_Tab, Super+PgUp/PgDn, Ctrl+Alt+arrows, Super+Shift+arrows, Super+Up/Left, Super+L, Super+A, Super+V/M notifications, Super+S quick settings, Print, Super+1.
  - KDE source: KWin Meta+W/G, Meta+PgUp, Meta+arrows, Meta+Shift+arrows, Meta+Ctrl+arrows, Meta/Alt+Tab; Klipper Meta+V; Dolphin Meta+E; emojier Meta+.; kscreenlocker Meta+L; KRunner Alt+Space/Alt+F2; Spectacle Print / Meta+Shift+S / Meta+Shift+Print.
- Tiling WM configs, every cell checked against the shipped files: sway config.in, i3 etc/config (Mod1, j/k/l/semicolon), Hyprland example/hyprland.lua (Super+Q/C/M/E/V/R/S, arrows only, `:set_enabled(false)`), niri default-config.kdl, GlazeWM sample-config.yaml, Pop Shell README.
- Browsers (Chrome, Firefox and Edge help pages), the chrome.commands rules, Firefox 147 about:keyboard (experimental), and the Vimium keys.
- Office: Word, Excel, Google Docs, Teams and Slack chords.
- Editors: VS Code (PDF and UI page), JetBrains Windows and macOS keymaps, Helix, LazyVim, Zed keymaps, Marketplace install counts, Stack Overflow 2025 (24.3% and 14%), VS Magazine 2026 (27.2%).
- Terminals and shells: kitty (definition.py), WezTerm, Windows Terminal, Ghostty `performable:`, tmux; readline; fish (`bind -k` removed in 4.1.0; `shift-A` rejected in 4.0.6; `ctrl-x,alt-c` syntax in 4.0.0); kitty protocol support list.
- History: CUA 1987/SAA with Shift+Del, Ctrl+Ins and Shift+Ins (Wikipedia); The Register quotes; MacStories quote.

**Corrections made (old -> new, source):**
1. Hotkey time saving "1–3 s" -> "1.4–4.4 s" (lead paragraph and research section). The cited studies give savings of 1.42, 3.37, 1.9, 4.4 and 2.88 s. Sources: https://core.ac.uk/download/162998396.pdf, https://research.autodesk.com/app/uploads/2023/03/skillometers-reflective-widgets-that.pdf_reco6nF5Pb4FQHd2x.pdf, https://www.dgp.toronto.edu/~ravin/papers/chi2007_learninghotkeys.pdf
2. Grossman pilot "2.31 s without the menu" -> "2.31 s for trials that used the hotkey" (5-person pilot). Source: https://www.dgp.toronto.edu/~ravin/papers/chi2007_learninghotkeys.pdf
3. Delay penalty and blinking: now says the delay was a 2-second pilot-only condition and that participants rated the stronger visual (blinking) feedback negatively. Source: same PDF.
4. Lane et al.: "only about 7% of Word users saved with Ctrl+S" -> Ctrl+S was used "about 7 percent of the time" when saving (toolbar about 50%, menu about 35%), self-reported in a survey. Source: https://lists.gnome.org/archives/desktop-devel-list/2005-October/msg00223.html
5. Murphy-Hill et al.: "Among developers ... once every 2 months, even though it is the most effective discovery channel" -> the diary study was mostly non-developers; "most effective" comes from interview ratings that the diary data did not confirm. Venue "CSCW 2015" -> the journal *Computer Supported Cooperative Work* 24, 2015. Source: https://www.cs.ubc.ca/labs/edapt/papers/hill2015.pdf
6. de Alwis & Murphy: "hotkey-driven navigation ... used by every developer in a 10-person study" -> all observed developers (8 of 10) used the navigation operations; the paper says these "are often bound to hot-keys" but does not say every developer used hotkeys. Source: https://cs.ubc.ca/~murphy/papers/disorientation/disorientation-vlhcc06.pdf
7. ISIR survey: "venue and year unconfirmed" -> Bailly, Avellino, Brulé & Malacria, IHM '25 (2025), doi:10.1145/3765712.3765714. Source: https://api.crossref.org/works/10.1145%2F3765712.3765714
8. Citations completed with authors, venue and DOI for Tak et al. (doi:10.1093/iwc/iwt016), Scarr et al., Cockburn et al., Raissi et al. (CHI 2020) and Grudin (CACM 32(10)). Sources: https://research.tue.nl/nl/publications/satisficing-and-the-use-of-keyboard-shortcuts-being-good-enough-i/, https://api.crossref.org/works/10.1145%2F2659796, https://api.crossref.org/works/10.1145%2F3313831.3376538
9. KDE: "moved desktop switching from Ctrl+F1–F4 to Meta+F1–F4 ... shipped in Plasma 6.6/6.7" -> Meta+F1–F4 is the new default, committed 22 Jan 2026, fixed in 6.7.0 and cherry-picked to 6.6; KWin master still keeps Ctrl+F1–F4 as a second default. Sources: https://bugs.kde.org/show_bug.cgi?id=508187, https://github.com/KDE/kwin/blob/master/src/virtualdesktops.cpp
10. Copilot key: "it can be remapped" -> Microsoft's page says the remap option "will ship later this year", so availability is unverified. Source: https://support.microsoft.com/en-us/accessibility/windows/copilot/understand-updates-to-the-copilot-key-on-windows-devices
11. Hyprland bind example `hl.dsp.exec_cmd("kitty")` -> `hl.dsp.exec_cmd(terminal)`. The `terminal` variable is a loop over installed terminals. Source: https://raw.githubusercontent.com/hyprwm/Hyprland/main/example/hyprland.lua
12. JetBrains "Code action (not captured)" -> Alt+Enter (Show Context Actions). Source: https://www.jetbrains.com/help/idea/reference-keymap-win-default.html
13. Helix "Add next occurrence: s" -> "—". `s` selects all regex matches and is not a direct equivalent. Source: https://docs.helix-editor.com/keymap.html
14. fish undo/redo: added that fish also accepts Ctrl+_ for undo and Ctrl+Shift+Z for redo. fzf shells: added Nushell. Sources: https://raw.githubusercontent.com/fish-shell/fish-shell/master/doc_src/interactive.rst, https://raw.githubusercontent.com/junegunn/fzf/master/README.md
15. Firefox Downloads "(not in summary)" -> Ctrl+J (also Ctrl+Shift+Y). Source: https://support.mozilla.org/en-US/kb/keyboard-shortcuts-perform-firefox-tasks-quickly
16. Quote wording fixes: Firefox now quoted as "Firefox hotkeys work best with English (US) QWERTY keyboards"; Google Docs Alt+/ is "Tool finder (formerly Search the menus)"; Slack quick switcher is Ctrl+K or Ctrl+T in the desktop app; MacStories app list adds Cron; Zed keymap names are "Emacs (Beta)" and "Sublime Text". Sources: the respective inline links.
17. VS Code German-layout passage: "Ctrl+Shift+7 elsewhere" -> "on macOS/Linux" (the wiki's example uses the Swiss German layout). The KeyLex `edit.toggle_comment` note was internally inconsistent: Ctrl+#/Ctrl+Shift+7 is VS Code's character-based default, while a physical `[Slash]` binding lands on the QWERTZ `-` key. Source: https://github.com/microsoft/vscode/wiki/Keybinding-Issues
18. Two claims the report had marked unverified are now confirmed. The macOS Spaces chord Ctrl+Left/Right is on https://support.apple.com/guide/mac-help/mh14112/mac. Word Ctrl+H (Replace dialog) is on https://support.microsoft.com/en-us/office/keyboard-shortcuts-in-word-95ef89dd-7142-4b50-afb2-f762f663ceb2. The Word Ctrl+Shift+V / Ctrl+Alt+V flag was also re-checked against the live page.

**Marked unverified (or caveated) in this pass:**
- Chrome "only extension commands can be rebound": not stated on the chrome.commands page.
- LibreOffice Ctrl+Shift+V = Paste Special: the help page drops the modifier glyph and lists "+Shift+V" for two different actions.
- LibreOffice Ctrl+H.
- macOS text-field Ctrl+A/E/K: the Apple page does not enumerate them, though it does imply Ctrl+Y and that Ctrl+U is unbound.
- HotKeyCoach's pop-up mechanism and its effect on learning: only the abstract was retrieved.
- GNOME emoji: IBus's schema default is Super+. / Super+;, but whether it is active under GNOME Shell is unverified.
- Copilot key remap availability.
- Win+L cannot be hooked by AutoHotkey: this rests only on a community Q&A answer. AutoHotkey's Override page says only that its registry method disables all built-in hotkeys "except Win+L and Win+U".

Items the report already marked unverified and that remain so: Chrome/Edge tab search Ctrl+Shift+A (absent from all three official pages), Mac Cmd+K and Discord Ctrl+K, LazyVim `gc`.

**VS Code scan-code question (does Windows honor `ctrl+[KeyW]` / `ctrl+[Slash]`?):**
- Docs, "Keyboard layout-independent bindings" (https://code.visualstudio.com/docs/configure/keybindings): "Using scan codes, it is possible to define keyboard shortcuts that do not change with the change of the keyboard layout." The page lists the accepted scan codes ([KeyA]-[KeyZ], [Slash], etc.) and gives no platform restriction. Its "Keyboard rules" section says nothing about scan codes. Its "Keyboard layouts" section says keys "are string representations for virtual keys" and, for Linux, recommends restarting after a layout change.
- Wiki, "Keybinding Issues" (https://github.com/microsoft/vscode/wiki/Keybinding-Issues): "On Windows, VS Code dispatches on `e.keyCode`" and "On macOS and Linux, VS Code dispatches on `e.code`". Under "How it works on Windows": "All built-in commands, extensions, and user settings register keybindings in terms of `keyCode`". It also recommends custom scan-code keybindings, e.g. `"key": "ctrl+[Backquote]"`, but only in the Linux troubleshooting section. It does not say whether scan-code bindings work on Windows.
- Source (not docs): `src/vs/workbench/services/keybinding/common/windowsKeyboardMapper.ts`, `_resolveChord`. On Windows a `ScanCodeChord` is converted to a `KeyCodeChord` through the current layout's scan-code-to-virtual-key table (`_scanCodeToKeyCode`, built from native-keymap) and then dispatched by keyCode. So `ctrl+[Slash]` is honoured and fires on the physical Slash key (the `-` key on German QWERTZ), and `ctrl+[KeyW]` on the physical W key. With `"keyboard.dispatch": "keyCode"`, the `FallbackKeyboardMapper` resolves scan codes through the US table (`USLayoutResolvedKeybinding._toKeyCodeChord`), so physical-position semantics are lost on non-US layouts.
- Result: no official documentation statement either way. The source reading indicates that scan-code bindings ARE honoured on Windows by physical position, implemented via translation to virtual keys. This has not been runtime-tested on German Windows, including after a layout switch, so KeyLex should keep a test for it.
