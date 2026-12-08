# Gap-fill: keyboard shortcuts on work, productivity and developer websites (as of Dec 2026)

Evidence levels: **official** (vendor docs or changelog fetched), **archived official** (none succeeded this pass; web.archive.org was unreachable from this environment), **source code** (read directly from the project's repository on 2026-12-08), **secondary** (third-party site, flagged). Several official pages (linear.app/docs, Microsoft Support tabbed pages, Canva help, meta.stackexchange, confluence.atlassian.com, docs.gitea.com, codeberg.org) could not be fetched or rendered without their tabs or tables. Those gaps are listed explicitly below.

## Which shortcuts does each site have, how is the list shown, is it on by default, and can it be turned off or customized?

### Takeaway
Source code gives the firmest results: rustdoc/docs.rs (`S` or `/` for search, `?` for help, a setting to disable shortcuts) and current Gitea main (`?` help modal, `S`/`T` focus keys, `g`-sequences, with no off switch in the templates). Official docs confirm Jira Cloud (`?` dialog plus an on/off toggle), Airtable (`Ctrl/Cmd+/` list), monday.com (`Shift+?` cheat sheet), CodePen (preset keymaps only), Replit (rebindable in settings) and MDN (`/` focuses search, 2021 source). Linear's full single-key list is backed only by a secondary source. No official way to disable Linear shortcuts was found. Hacker News shows no shortcut feature in its FAQ. A 2022 Zoom staff reply says the web client has no hotkeys.

### Cited Findings

**Linear**
- Official: `Cmd+K` (Mac) / `Ctrl+K` (Windows) opens the command menu; `/` searches issues/projects/documents; `G` then `I` opens Inbox; `G` then `M` opens My Issues; `?` shows the full list of shortcuts — [Linear enablement guide "Navigating Linear"](https://linear.app/enablement/guide/navigating-linear)
- Official: "You can press `?` to bring up the help window"; alternatively Help & Feedback at the bottom of the sidebar → Keyboard shortcuts; the help screen is searchable — [Linear changelog 2021-03-25](https://linear.app/changelog/2021-03-25-keyboard-shortcuts-help)
- Secondary (flag): full single-key list. `C` new issue, `V` new issue fullscreen, `E` edit, `R` rename, `D` duplicate, `S` status, `P` priority, `A` assign, `I` assign to me, `L` labels, `M` add to cycle, `F` filter, `X` select, `J`/`K` move, `Space` peek, `Shift+1..4` set priority, `Shift+0` no priority. `M`-pairs: `MB` blocked, `MX` blocking, `MR` related, `MM` merge. `O`-pairs: `OI`, `OP`, `OC`, `OF`, `OU`, `OT`, `OM`. G-sequences: `GI` Inbox, `GM` My Issues, `GE` All issues, `GD` Board, `GP` Projects, `GT` Teams, `GR` Roadmap, `GC` Cycles, `GV` Active cycle, `GB` Backlog, `GX` Archived, `GS` Settings. `Ctrl/Cmd+Shift+1–9` jumps to team 1–9 — [fastshortcuts.com (page states "June 2026")](https://fastshortcuts.com/shortcuts/linear/)
- Disabling single-key shortcuts: none of the official pages fetched mention it — [Linear enablement guide](https://linear.app/enablement/guide/navigating-linear), [changelog 2021-03-25](https://linear.app/changelog/2021-03-25-keyboard-shortcuts-help)

**Jira (Cloud)**
- Official (Cloud docs): press `?` (Shift+/) from any page for the shortcuts dialog. To disable: Help → Keyboard shortcuts → switch off "Keyboard shortcuts are enabled". Modifier keys differ by browser/OS (Chrome on Windows/Linux uses Alt+Shift; Safari on Windows uses Ctrl; Firefox lets you customize modifier-key shortcuts). The page as fetched did not list G-sequences or `/` — [Atlassian Support: Use keyboard shortcuts (Jira Cloud)](https://support.atlassian.com/jira-software-cloud/docs/use-keyboard-shortcuts/)
- Official but old (Atlassian blog, 2014-10-02): `G` then `D` dashboard, `G` then `A` boards, `G` then `I` issue search, `G` then `G` administrative search, `C` create, `A` assign, `M` comment, `E` edit, `S` share, `.` transition, `J`/`K` previous/next, `1`/`2`/`3` backlog/active sprint/reports, `Z` presentation mode, `T` toggle detail view. `/` was not mentioned — [Atlassian blog](https://www.atlassian.com/blog/jira/4-ways-get-jira-keyboard-shortcuts)

**Gitea (source code, main branch commit 2e315998, 2026-12-08)**
- The global handler opens a "Keyboard Shortcuts" modal when `?` is pressed without modifiers. The modal is built from every element carrying `data-shortcut-keys`. Shortcuts are skipped in inputs, textareas, selects and contenteditable elements, and while a modal or dropdown is open. Multi-key sequences must be typed within 1000 ms — [web_src/js/modules/shortcut.ts](https://github.com/go-gitea/gitea/blob/main/web_src/js/modules/shortcut.ts)
- Keys defined in templates: `S` focuses repo search (repo/home_sidebar_top.tmpl). `T` is go to file (`<kbd>T</kbd>` in view_content.tmpl). Sequences: `g c` code, `g i` issues, `g p` pull requests, `g a` actions, `g b` projects, `g r` releases, `g w` wiki, `g n` notifications. `r` is quote-reply in the issue context menu — [templates/repo/header.tmpl](https://github.com/go-gitea/gitea/blob/main/templates/repo/header.tmpl), [templates/base/head_navbar_icons.tmpl](https://github.com/go-gitea/gitea/blob/main/templates/base/head_navbar_icons.tmpl)
- No template mentions a user setting to disable shortcuts (grep for "disable…shortcut" across templates found nothing). Shortcuts cannot be customized beyond editing templates — [go-gitea/gitea templates](https://github.com/go-gitea/gitea/tree/main/templates)
- Conflicts handling: key matching uses `e.key` uppercased, with modifiers in the order Alt/Control/Meta/Shift. Composition events (`isComposing`, e.g. IME) reset the sequence. Because `e.key` is the produced character, layouts that need AltGr or Shift to type `?` still work, as long as the resulting `?` arrives without Ctrl/Alt/Meta — [shortcut.ts](https://github.com/go-gitea/gitea/blob/main/web_src/js/modules/shortcut.ts)

**docs.rs / rustdoc (source code, rust-lang/rust master, 2026-12-08)**
- `handleShortcut` returns early if Ctrl, Alt or Meta is held ("Don't interfere with browser shortcuts") or if the setting `disable-shortcuts` is true. Keys: `s`/`S`/`/` focus search; `+`/`=` expand all; `-` collapse all; `_` collapse all including impl blocks; `?` show help; `Escape`. Listeners are attached to both keypress and keydown — [src/librustdoc/html/static/js/main.js](https://github.com/rust-lang/rust/blob/master/src/librustdoc/html/static/js/main.js)
- The help dialog lists: `?` help, `S` / `/` focus search, ↑/↓ move in results, ←/→ switch result tab, Enter go to result, `+`/`=` expand, `-` collapse, `_` collapse incl. impl blocks — [main.js buildHelpMenu](https://github.com/rust-lang/rust/blob/master/src/librustdoc/html/static/js/main.js)
- The settings menu has "Disable keyboard shortcuts" (`disable-shortcuts`, default false), so shortcuts are on by default and can be turned off — [src/librustdoc/html/static/js/settings.js](https://github.com/rust-lang/rust/blob/master/src/librustdoc/html/static/js/settings.js)

**MDN**
- Official (Mozilla Hacks, Aug 2021): "Pressing `/` at any point, acts the same as if you had used your mouse cursor to put focus into the `<input>` field". A reply in the comments says `?` works too — [hacks.mozilla.org: How MDN's autocomplete search works](https://hacks.mozilla.org/2021/08/mdns-autocomplete-search/)

**Hacker News**
- Official FAQ describes only mouse actions (clicking timestamps, flag, vouch, hide) and mentions no keyboard shortcuts — [HN FAQ](https://news.ycombinator.com/newsfaq.html)

**Stack Overflow / Stack Exchange**
- Official (2012 blog): shortcuts came from a "Stack Exchange Official Keyboard Shortcuts" browser user script maintained by Stack Exchange; "pressing ? should get you started" — [Stack Overflow blog, 2012-02-08](https://stackoverflow.blog/2012/02/08/stack-exchange-keyboard-shortcuts/)
- Source code of that user script: `G` sequences (`G,H` home, `G,Q` questions, `G,T` tags, `G,U` users, `G,B` badges, `G,N` unanswered, `G,A` ask, `G,I` inbox, `G,P` profile, `G,M` main/meta, etc.), `?` help, `J`/`K` move selection, `V,U`/`V,D` vote, `E` edit, `F` flag, `R` comment — [rchern/StackExchangeScripts SEKeyboardShortcuts.user.js](https://www.github.com/rchern/StackExchangeScripts/blob/master/SEKeyboardShortcuts.user.js)
- Third-party add-ons exist to disable Stack Exchange shortcuts ("No Stack Exchange Shortcuts" for Firefox; "No Stack Exchange Editor Keyboard Shortcuts" for Chrome). This suggests site-native shortcuts, at least in the editor, that users cannot turn off — [Firefox add-on](https://addons.mozilla.org/en-US/firefox/addon/no-stack-exchange-shortcuts), [Chrome extension](https://chrome.google.com/webstore/detail/no-stack-exchange-editor/nhdklhaffdlobbdgheaehofbnfebeddm?hl=en-US) (secondary)

**Airtable**
- Official: "Access the complete list of Airtable shortcuts from a base using Cmd / on a Mac or Ctrl / on a Windows-based computer." `Cmd/Ctrl+K` opens the quick base switcher. `Ctrl/Cmd+F` "does not open your browser's find-in-page by default" and may be reserved for the field when the cursor is in a text input. No disable/customize option and no non-US keyboard note were found — [Airtable keyboard shortcuts](https://support.airtable.com/docs/en/airtable-keyboard-shortcuts)

**monday.com**
- Official: open the shortcut menu via profile picture → "Shortcuts" or by pressing `Shift + ?`. Shortcuts include `Cmd/Ctrl+B` quick search, `Cmd/Ctrl+.` open/close navigation, `Cmd/Ctrl+F` search board, `Cmd/Ctrl+Shift+G` new group, `Cmd/Ctrl+Shift+C` new column, `Cmd/Ctrl+Shift+L` activity log, `Cmd/Ctrl+Shift+E` export to Excel, `Ctrl+G` collapse/expand all groups, `Space` open column view, `Cmd/Ctrl+Enter` select item. The article says nothing about turning shortcuts off — [monday.com Shortcuts](https://support.monday.com/hc/en-us/articles/115005339905-monday-com-Shortcuts)
- Community threads titled "Turn off keyboard shortcuts cheat sheet" and "Disable shortcut cheat sheet" exist (contents not fetched; secondary) — [community.monday.com 96930](https://community.monday.com/t/turn-off-keyboard-shortcuts-cheat-sheet/96930), [97693](https://community.monday.com/t/disable-shortcut-cheat-sheet/97693)

**Canva**
- Official help page exists with sections "Basic keyboard shortcuts", "Element shortcuts", "Text shortcuts", "Video shortcuts", "Zoom keyboard shortcuts", "Page view keyboard shortcuts", "Comment shortcuts", "Desktop app shortcuts". The shortcut tables did not render in the fetch, so no key values were verified — [Canva help: keyboard shortcuts](https://www.canva.com/help/keyboard-shortcuts/)

**Zoom web client**
- Official staff reply (Community Champion/Employee CarlaA, 2022-08-17): "At the moment, hotkeys are not available in the web client". Hotkeys exist in the desktop client (5.2.0+) and the iPad app — [Zoom Community: Hotkeys support for the WEB client?](https://community.zoom.com/meetings-2/hotkeys-support-for-the-web-client-24238)
- A 2022 user thread complains that the PWA lost keyboard shortcuts — [Zoom Community: Zoom PWA keyboard shortcuts](https://community.zoom.com/meetings-2/zoom-pwa-keyboard-shortcuts-27092)
- UW's guide (modified 2026-06-26) covers the desktop app only; its shortcuts "only work when Zoom is the active application" (secondary) — [UW Accessible Technology](https://www.washington.edu/accesstech/meetings/zoom/shortcuts/)

**Google Colab**
- Secondary: "Just add `Ctrl + M` before whatever keyboard shortcut you were using in Jupyter". "See all keyboard shortcuts" = `Ctrl + M + H` (post dated 2020-06-26) — [amitness.com Colab tips](https://amitness.com/posts/google-colab-tips)
- Secondary: command palette `Ctrl+Shift+P` (`Cmd+Shift+P` on Mac). Shortcuts can be viewed and customized via Tools → Keyboard shortcuts. Command mode via `Ctrl+M` or `Esc` — [dataprogpy "Going deeper" (Colab)](https://dataprogpy.github.io/getting-started/colab/going-deeper)

**Replit**
- Official: the Keyboard shortcuts tab in settings lists commands. To rebind, click a command and, when "Recording..." appears, press the new combination. The File Editor, Console and Shell capture Tab; press Esc then Tab to move focus out — [Replit docs: keyboard shortcuts](https://docs.replit.com/references/editor/keyboard-shortcuts.md)

**CodePen**
- Official: the full list is in the editor's "⌘ Keys" (Mac) / "Shortcuts" (PC) menu at the bottom left. Keybinding presets (Sublime, Vim) live under Editor Settings → Keybindings. "We don't currently offer any way to customize specific key bindings". The OS "generally 'win[s]'"; Cmd+Q cannot be overridden; Cmd+S is overridden to save the Pen; CodePen deliberately does not override Cmd+Number. With Sublime bindings, Shift+Tab becomes "indent less" — [CodePen docs: Key bindings](https://blog.codepen.io/documentation/key-bindings/)

**OneDrive / SharePoint web**
- Official (partial): the OneDrive for work or school shortcuts page says to press `?` to show keyboard shortcuts. It also says the shortcuts assume a US keyboard layout and keys on other layouts may not match. The Web tab content did not render, so web-specific keys were not verified — [Microsoft Support: Keyboard shortcuts for OneDrive for work or school](https://support.microsoft.com/en-US/accessibility/onedrive/keyboard-shortcuts-for-onedrive-for-work-or-school)

**PowerPoint for the web**
- The official page exists, but only the Windows tab rendered. Nothing web-specific was verified — [Microsoft Support: Use keyboard shortcuts to create PowerPoint presentations](https://support.microsoft.com/en-us/office/use-keyboard-shortcuts-to-create-powerpoint-presentations-ebb3d20e-dcd4-444f-a38e-bb5c5ed180f4)

### Inferences
- The common convention across Linear, Jira, Gitea, rustdoc, monday.com, GitHub-style sites and the Stack Exchange script is: `?` (Shift+/) for help, `/` or `S` to focus search, and two-key `g x` navigation. On layouts where `?` or `/` needs Shift or AltGr (German QWERTZ: `?` = Shift+ß, `/` = Shift+7), sites that match on `event.key` (Gitea, rustdoc) still work. Sites that match on physical key codes might not. That last point is inferred, not documented by any of these vendors.
- rustdoc's explicit bail-out on Ctrl/Alt/Meta means AltGr-generated characters may be ignored on Windows, where AltGr is reported as Ctrl+Alt. Inferred from the code; no bug report verified.
- Off switches confirmed: rustdoc/docs.rs (setting) and Jira Cloud (toggle). Customization confirmed: Replit (per command), Colab (secondary), CodePen (preset only). None found: Linear, Gitea, Airtable, monday.com.

### Gaps
- Linear: the official docs page (linear.app/docs/keyboard-shortcuts) could not be fetched, and Wayback was unreachable. Single-key list is secondary-only. Whether single-key shortcuts can be disabled is unverified.
- PowerPoint for the web and OneDrive/SharePoint web: Microsoft's tabbed pages render only the Windows tab via fetch, so web-specific keys, Access keys and the "override browser shortcuts" behavior are unverified. The SharePoint-specific page was not found.
- Canva: the shortcut tables did not render. Single-letter element keys (T/R/C/L/S) and the shortcut-list hotkey are unverified.
- Zoom web client: the only evidence is a 2022 staff statement. No 2026 confirmation.
- Stack Exchange: whether native shortcuts exist today as a user preference (e.g. "Enable keyboard shortcuts" in Preferences) could not be verified. meta.stackexchange is blocked for fetching.
- Hacker News: there is no official statement that shortcuts are absent; the FAQ is simply silent on them.
- MDN: the `/` shortcut source is from 2021. MDN's current frontend source was not checked.
- Colab: no official Google page found; evidence is secondary only.
- Jira: the current Cloud page as fetched did not list G-sequences or `/`. G-sequences are backed only by a 2014 Atlassian blog.
- Forgejo/Codeberg: codeberg.org was unreachable (proxy 403), so Forgejo's shortcut code was not checked. The Gitea findings come from Gitea main as of Dec 2026 and may not be in a released version or in Forgejo.
- No vendor in scope documents non-US keyboard conflicts, except Microsoft's general "assumes US layout" note for OneDrive and Jira's browser-modifier note.
