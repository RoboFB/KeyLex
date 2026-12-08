# Browser and office/productivity keyboard shortcuts (as of Dec 2026)

Notation: Win/Linux chord first, macOS second. "Cmd" = Command key, "Opt" = Option. Sources fetched 2026-12-07/08 (some served as stored copies from Nov/Dec 2026).

## Which shortcuts are shared by Chrome, Firefox and Edge, and which differ?

### Takeaway
The core tab/navigation set is the same in all three browsers: Ctrl+T, Ctrl+W, Ctrl+Shift+T, Ctrl+Tab, Ctrl+1..8 and Ctrl+9, Ctrl+L or Alt+D, Ctrl+F, Ctrl+D, Ctrl+Shift+O, Ctrl+Shift+B, Ctrl+0/+/-, Alt+Left/Right, F5 or Ctrl+R. They differ mainly on the private window (Firefox uses Ctrl+Shift+P, Chrome and Edge use Ctrl+Shift+N), history (Firefox opens a sidebar), devtools, downloads and some extras.

### Cited Findings
Comparison table (Win/Linux | macOS):

| Action | Chrome | Firefox | Edge (Windows) |
|---|---|---|---|
| New tab | Ctrl+T / Cmd+T | Ctrl+T / Cmd+T | Ctrl+T |
| Close tab | Ctrl+W or Ctrl+F4 / Cmd+W | Ctrl+W (not pinned tabs) / Cmd+W | Ctrl+W or Ctrl+F4 |
| Reopen closed tab | Ctrl+Shift+T / Cmd+Shift+T | Ctrl+Shift+T / Cmd+Shift+T | Ctrl+Shift+T |
| Next tab | Ctrl+Tab or Ctrl+PgDn / Cmd+Opt+Right | Ctrl+PgDn or Ctrl+Tab* / Cmd+Opt+Right or Down | Ctrl+Tab or Ctrl+PgDn |
| Previous tab | Ctrl+Shift+Tab or Ctrl+PgUp / Cmd+Opt+Left | Ctrl+PgUp or Ctrl+Shift+Tab / Cmd+Opt+Left or Up | Ctrl+Shift+Tab or Ctrl+PgUp |
| Tab 1-8 | Ctrl+1..8 / Cmd+1..8 | Ctrl+1..8 (Linux also Alt+1..8) / Cmd+1..8 | Ctrl+1..8 |
| Last tab | Ctrl+9 / Cmd+9 | Ctrl+9 / Cmd+9 | Ctrl+9 |
| Private window | Ctrl+Shift+N / Cmd+Shift+N (Incognito) | **Ctrl+Shift+P / Cmd+Shift+P** | Ctrl+Shift+N (InPrivate) |
| Focus address bar | Ctrl+L, Alt+D, F6 / Cmd+L | Ctrl+L, Alt+D, F6 / Cmd+L, F6 | Ctrl+L, Alt+D, F4 (Ctrl+K / Ctrl+E start a search query there) |
| Find in page | Ctrl+F or F3 / Cmd+F | Ctrl+F / Cmd+F | Ctrl+F or F3; next/prev match Ctrl+G / Ctrl+Shift+G |
| History | Ctrl+H (page) / **Cmd+Y** | Ctrl+H (sidebar), Ctrl+Shift+H (Library) / Cmd+Shift+H | Ctrl+H |
| Back / Forward | Alt+Left/Right / Cmd+[ ] or Cmd+Left/Right | Alt+Left/Right or Ctrl+[ ] / Cmd+[ ] or Cmd+Left/Right | Alt+Left/Right |
| Zoom in/out/reset | Ctrl + / - / 0 (Cmd on Mac) | Ctrl + / - / 0 (Cmd on Mac) | Ctrl + / - / 0 |
| DevTools | Ctrl+Shift+J or F12 / Cmd+Opt+I (the Chrome help page lists Ctrl+Shift+J; Ctrl+Shift+I is the common devtools toggle, not on that page) | F12 or Ctrl+Shift+I / Cmd+Opt+I; Console Ctrl+Shift+K; Inspector Ctrl+Shift+C | Ctrl+Shift+I or F12 |
| Bookmark page | Ctrl+D / Cmd+D | Ctrl+D / Cmd+D | Ctrl+D (all tabs: Ctrl+Shift+D) |
| Bookmarks manager | Ctrl+Shift+O / Cmd+Opt+B | Ctrl+Shift+O (Library) / Cmd+Shift+O; sidebar Ctrl+B / Cmd+B | Ctrl+Shift+O (Favorites) |
| Bookmarks bar | Ctrl+Shift+B / Cmd+Shift+B | (not in fetched summary) | Ctrl+Shift+B |
| Downloads | Ctrl+J / Cmd+Shift+J | (not in fetched summary) | Ctrl+J |
| Reload / hard reload | F5 or Ctrl+R; Shift+F5 or Ctrl+Shift+R / Cmd+Shift+R | F5 or Ctrl+R; Ctrl+F5 or Ctrl+Shift+R / Cmd+R, Cmd+Shift+R | (not in fetched summary) |
| Clear browsing data | Ctrl+Shift+Del / Cmd+Shift+Del | n/a | n/a |
| Reader view | n/a | Ctrl+Alt+R or F9 / Cmd+Opt+R | Immersive Reader F9 |
| Full screen | F11 / Fn+F | n/a | n/a |

- Chrome table (all Chrome rows) — [Chrome keyboard shortcuts, Google Help](https://support.google.com/chrome/answer/157179?hl=en)
- Firefox rows. *Ctrl+Tab goes to the most recently used tab only if the "Ctrl+Tab cycles through tabs in recently used order" setting is on; otherwise it goes to the next tab. — [Firefox keyboard shortcuts, Mozilla Support](https://support.mozilla.org/en-US/kb/keyboard-shortcuts-perform-firefox-tasks-quickly)
- Edge rows, plus Edge-only shortcuts: Ctrl+Shift+K duplicates the tab, Ctrl+M mutes the tab, Ctrl+Shift+U starts or stops Read Aloud, Ctrl+Shift+Y opens Collections, Ctrl+Shift+L pastes and searches/goes, Ctrl+Shift+V pastes without formatting, Ctrl+Enter adds www./.com, Ctrl+Shift+M switches profile or opens Guest, Ctrl+Shift+E searches in the sidebar, Alt+Shift+B focuses the favorites bar, and Alt alone focuses "Settings and more". — [Keyboard shortcuts in Microsoft Edge, Microsoft Support](https://support.microsoft.com/en-us/microsoft-edge/keyboard-shortcuts-in-microsoft-edge-50d3edab-30d9-c7e4-21ce-37fe2713cfad)
- Edge focuses the address bar with F4. Chrome and Firefox use F6 for that. — same Edge and Chrome sources

### Inferences
- Firefox's Ctrl+Shift+P for private browsing is the most notable cross-browser difference. Edge follows Chrome (both Chromium).
- The Mac History shortcut differs between browsers: Chrome uses Cmd+Y, Firefox uses Cmd+Shift+H for the sidebar.

### Gaps
- **Tab search:** none of the three official pages I fetched lists a tab search shortcut. Commonly cited chords are Chrome Ctrl+Shift+A / Cmd+Shift+A and Edge Ctrl+Shift+A, but these are **unconfirmed** from an official page in this session. A long-running Mozilla Connect idea thread asks for a "Search tabs" shortcut in Firefox ([Mozilla Connect idea](https://connect.mozilla.org/t5/ideas/keyboard-shortcut-for-quot-search-tabs-quot/idc-p/109521)), which suggests Firefox had no default one; not verified.
- The Edge macOS table was not retrievable (the page has a Mac tab, but its content was not in the fetch).
- No shortcuts confirmed for Edge's newer features (Copilot, split screen, vertical tabs).

## Browser rebinding: extensions, Chrome limits, Firefox about:keyboard; keyboard-driven browsing extensions

### Takeaway
Chrome lets users rebind only **extension** commands (chrome://extensions/shortcuts), not built-in browser shortcuts. Extension shortcuts must use Ctrl or Alt, cannot use Ctrl+Alt, and an extension can suggest at most four. Firefox added a native shortcut editor at **about:keyboard in Firefox 147** (confirmed), still labelled experimental.

### Cited Findings
- Chrome commands API: "Extension command shortcuts must include either Ctrl or Alt". Ctrl+Alt combinations are not permitted (AltGr conflict). Shift is optional. — [chrome.commands, Chrome for Developers](https://developer.chrome.com/docs/extensions/reference/api/commands)
- An extension "may specify at most four suggested keyboard shortcuts". Users can assign more in chrome://extensions/shortcuts. — same
- Certain OS and Chrome shortcuts "always take priority over Extension command shortcuts and cannot be overridden". — same
- Allowed keys: A-Z, 0-9, named keys (Comma, Period, Home, End, PageUp/Down, Space, Insert, Delete), arrow keys and media keys. Media keys cannot take modifiers. Global commands (work while Chrome is unfocused) are limited to suggested Ctrl+Shift+[0-9] and are not supported on ChromeOS. `_execute_action` is reserved for opening the extension's action. — same
- Firefox: "Starting in Firefox 147, you can customize dozens of Firefox keyboard shortcuts on Windows, MacOS, and Linux from the about:keyboard settings page." You can search, change (pen icon), clear and reset each shortcut, or "Reset all shortcuts to defaults". The page is labelled experimental ("may not always work as expected"), works best with English (US) QWERTY, and is not on Android/iOS. — [Customize keyboard shortcuts in Firefox, Mozilla Support](https://support.mozilla.org/en-US/kb/customize-keyboard-shortcuts-firefox)
- Mozilla ran a "Customizable hotkeys is live - please help us scope version 2" discussion on Mozilla Connect. — [Mozilla Connect thread](https://connect.mozilla.org/t5/discussions/customizable-hotkeys-is-live-please-help-us-scope-version-2/m-p/117142) (page not fetchable; title only)
- Vimium core keys: f/F open a link in the current/new tab; j/k scroll; gg/G go to top/bottom; H/L go back/forward; J or gT / K or gt go to the previous/next tab; o/O open a URL, bookmark or history entry in the current/new tab; T searches open tabs; b opens a bookmark; / is find; x/X close/restore a tab; yy copies the URL; ? shows help. Supports Chrome, Edge and Firefox. Works on new tab pages opened with its own `t` command; other new tab pages need the companion "Vimium New Tab Page" extension. — [Vimium README, GitHub](https://github.com/philc/vimium)

### Inferences
- Because Chrome built-ins "cannot be overridden" by extensions, the only way to change Ctrl+T/Ctrl+W behaviour in Chrome is outside the browser (OS-level remapping tools). Firefox 147+ is now the only one of the three with a first-party built-in shortcut editor.
- Vimium-style extensions work only inside web page content. Built-in browser pages and restricted pages (e.g. chrome:// pages, the Web Store) are generally off-limits to content scripts, but this was **not** confirmed from the Vimium README in this session.

### Gaps
- **Tridactyl** (Firefox-only, Vim-like, can replace more of the UI) and **Surfingkeys** (Chrome/Firefox, JS-configurable): not fetched; no cited details.
- No official source confirmed whether Edge has its own built-in shortcut customization page.
- The exact list of actions in Firefox about:keyboard ("dozens") was not found.

## Which office shortcuts do reputable sources rate as the biggest time-savers? Any data?

### Takeaway
Microsoft's own "frequently used" tables give the canonical core sets. In Excel, the high-value set is navigation and selection (Ctrl+Arrow, Ctrl+Shift+Arrow), F2, F4, Alt+=, Ctrl+E, Ctrl+1, Ctrl+T and Ctrl+PgUp/PgDn. The ribbon is fully keyboard-accessible via Alt KeyTips. I found **no hard usage or time-savings data** (no Microsoft telemetry, no Excel training study).

### Cited Findings
**Excel** (Windows) — [Keyboard shortcuts in Excel, Microsoft Support](https://support.microsoft.com/en-us/office/keyboard-shortcuts-in-excel-1798d9d5-842a-42b8-9c99-9b7213f0040f)
- "Frequently used" items include: Ctrl+W, Ctrl+O, Ctrl+S, Ctrl+C/X/V, Ctrl+Z, Ctrl+B; Alt+H (Home tab), Alt+H,H (fill color), Alt+H,A,C (center), Alt+H,B (borders), Alt+H,D,C (delete column); Alt+N/P/A/W/M (Insert/Page Layout/Data/View/Formulas tabs); Shift+F10 (context menu); Ctrl+9/Ctrl+0 (hide rows/columns).
- Ctrl+Arrow moves to the edge of the data region. Ctrl+Shift+Arrow extends the selection to the last nonblank cell. F2 edits the cell. F4 cycles absolute/relative references. Ctrl+; enters today's date. Ctrl+T (or Ctrl+L) creates a table. Alt+= inserts SUM. Ctrl+E runs Flash Fill. Ctrl+1 opens Format Cells. Ctrl+Space / Shift+Space selects the column / row. Ctrl+D fills down. Ctrl+PgUp/PgDn goes to the previous/next sheet. Ctrl+Alt+V opens Paste Special (then V for values).
- KeyTips: press Alt (or F10) to show letter badges on the ribbon. Alt+H opens Home, and pressing the letters drills down.
- Not on that page (in this fetch): Ctrl+Shift+L (filter toggle) and Ctrl+R (fill right). Both are widely cited; treat them as **unconfirmed here**.

**Word** (Windows) — [Keyboard shortcuts in Word, Microsoft Support](https://support.microsoft.com/en-us/office/keyboard-shortcuts-in-word-95ef89dd-7142-4b50-afb2-f762f663ceb2)
- Ctrl+Shift+V pastes text only. Ctrl+Alt+V pastes formatting (per the fetch). Ctrl+Backspace deletes the word to the left. Ctrl+Left/Right moves by word. Shift+F3 cycles case. Ctrl+Space removes manual character formatting. Ctrl+Alt+1/2/3 apply Heading 1-3. Ctrl+K inserts a hyperlink. F4 repeats the last action. Ctrl+Y redoes. Alt or F10 shows KeyTips. Alt+Q jumps to the Tell Me / Search box.
- Note: on Word Ctrl+Shift+V = "paste text only" (plain), which matches the browser/Google Docs convention. (Older Word versions used Ctrl+Shift+V for "paste formatting"; the fetched page attributes paste formatting to Ctrl+Alt+V. **Flag:** verify on the live page, since the summarizer may have mixed up rows.)

**Google Docs** — [Google Docs keyboard shortcuts, Google Help](https://support.google.com/docs/answer/179738?hl=en)
| Action | Win/ChromeOS | macOS |
|---|---|---|
| Search the menus (tool finder) | Alt+/ | Opt+/ |
| Paste without formatting | Ctrl+Shift+V | Cmd+Shift+V |
| Word count | Ctrl+Shift+C | Cmd+Shift+C |
| Heading 1-6 | Ctrl+Alt+1..6 | Cmd+Opt+1..6 |
| Insert/edit link | Ctrl+K | Cmd+K |
| Clear formatting | Ctrl+\ | Cmd+\ |
| Strikethrough | Alt+Shift+5 | Cmd+Shift+X |
| Comment | Ctrl+Alt+M | Cmd+Opt+M |
| Show shortcuts | Ctrl+/ | Cmd+/ |
| Redo | Ctrl+Shift+Z | Cmd+Shift+Z |
| Voice typing (Chrome) | Ctrl+Shift+S | Cmd+Shift+S |
- Per the fetched page, Ctrl+Y / Cmd+Y is listed as "repeat last action", not redo (**flag**: Ctrl+Y also redoes in practice; verify).

**Teams** (desktop | web) — [Keyboard shortcuts for Microsoft Teams, Microsoft Support](https://support.microsoft.com/en-us/office/keyboard-shortcuts-in-microsoft-teams-2e8e2a70-e8d8-4a19-949b-4c36dd5292d2)
- Search: Ctrl+E | Ctrl+Alt+E. Go to a chat/channel: Ctrl+G. Show shortcuts: Ctrl+. or Alt+/. New chat: Ctrl+N | Left Alt+N. Toggle mute: Ctrl+Shift+M. Toggle video: Ctrl+Shift+O (desktop). App bar items: Ctrl+1..9 | Ctrl+Shift+1..9. Accept call: Ctrl+Shift+A (video) / Ctrl+Shift+S (audio). New line: Shift+Enter.

**LibreOffice** — [LibreOffice Help: general shortcut keys](https://help.libreoffice.org/latest/en-US/text/shared/04/01010000.html)
- The page's modifier glyphs did not render in the fetch. It lists "+Shift+V" for Paste Special and also for paste unformatted text, "+Q" for exit, "+F" for the Find toolbar, and "+Shift+F10" to dock/undock windows. The modifier is presumably Ctrl (Cmd on macOS), but this is **unconfirmed**. Commonly cited: Ctrl+Alt+Shift+V paste unformatted, Ctrl+Y redo, Ctrl+H Find & Replace, F11 Styles; all **unverified here**.

### Inferences
- Across Excel/Word/Google Docs the "biggest time-savers" by consensus are structural: word/region jumps with Ctrl+Arrow, extending selection with Shift, F4 repeat (Word) or absolute ref (Excel), Paste Special/plain paste, headings via Ctrl+Alt+1..3, Ctrl+K links, and menu search (Alt+Q in Office, Alt+/ in Google Docs). The menu searchers are a form of command palette.

### Gaps
- **No quantitative data** found on which office shortcuts save the most time (no Microsoft usage data, no Excel training studies). Not searched exhaustively; flag as missing.
- PowerPoint and Outlook pages not fetched (Outlook Ctrl+Shift+V = move to folder, a CUA break, is **unverified**).
- Google Sheets not fetched.
- macOS Office variants not fetched.

## How consistent is CUA across apps/OSes; where does it break? Origin.

### Takeaway
CUA was published by IBM in 1987 as part of Systems Application Architecture (SAA). Its original clipboard keys were Shift+Del / Ctrl+Ins / Shift+Ins, not Ctrl+X/C/V. Windows 3 adopted CUA wholesale. The core Ctrl+C/V/X/Z/A/S/F/P set is now near-universal in GUI apps, but it breaks in terminals and Unix editors, on macOS (Cmd instead of Ctrl), and around redo, plain paste and app-specific overrides.

### Cited Findings
- CUA was first published in 1987 by IBM as part of SAA, with a detailed spec in December 1987. Original keys: Shift+Del cut, Ctrl+Ins copy, Shift+Ins paste, F1 help, F10 menus, F5 refresh, Alt+F4 close, Esc cancel, Enter accept. It "never had significant impact" on Unix character-mode apps. GNOME and KDE "feature extensive CUA compatibility." — [IBM Common User Access, Wikipedia](https://en.wikipedia.org/wiki/IBM_Common_User_Access)
- CUA was "one small part" of SAA and a "walk up and use" design. It standardized menu bars, dialogs, and keystrokes for open/save/print/cut/copy/paste/help, and did not assume a mouse. Windows 3 was "straight by the CUA book" (from OS/2 1.2). CDE uses CUA. GNOME 3 "eliminated most of that". Vi, Emacs, Joe, Pico and Nano don't follow it; CUA "never reached" the shell. macOS is "non-CUA". — [The rise and fall of CUA, The Register (Jan 2024)](https://www.theregister.com/2024/01/24/rise_and_fall_of_cua)
- History of cut/copy/paste origins (Xerox PARC/Apple). — [Hackaday: The origin of cut, copy and paste](https://hackaday.com/2021/01/20/the-origin-of-cut-copy-and-paste/) (not fetched; title only)

Documented inconsistencies:
- **Redo:** Google Docs documents Ctrl+Shift+Z / Cmd+Shift+Z as redo ([Google Docs help](https://support.google.com/docs/answer/179738?hl=en)). Word documents Ctrl+Y as redo and F4 as repeat ([Word help](https://support.microsoft.com/en-us/office/keyboard-shortcuts-in-word-95ef89dd-7142-4b50-afb2-f762f663ceb2)).
- **Ctrl+Shift+V:** means paste plain text in Word, Google Docs and Edge ([Edge help](https://support.microsoft.com/en-us/microsoft-edge/keyboard-shortcuts-in-microsoft-edge-50d3edab-30d9-c7e4-21ce-37fe2713cfad)), but opens the Paste Special dialog in LibreOffice ([LibreOffice help](https://help.libreoffice.org/latest/en-US/text/shared/04/01010000.html), modifier glyph missing).
- **Ctrl+W:** closes a tab in browsers, but closes the workbook in Excel ([Excel help](https://support.microsoft.com/en-us/office/keyboard-shortcuts-in-excel-1798d9d5-842a-42b8-9c99-9b7213f0040f)).
- **Ctrl+K:** inserts a link in Word and Docs, starts a search from the address bar in Edge, and opens the quick switcher in Slack (see next section).
- **Ctrl+H:** opens History in browsers, versus Find & Replace in Word/LibreOffice (Word/LibreOffice binding **unverified** here).
- **Ctrl+D:** bookmarks in browsers, fills down in Excel.
- **Ctrl+E:** Flash Fill in Excel, search in Teams, address bar search in Edge.
- **macOS:** Chrome History is Cmd+Y on Mac versus Ctrl+H on Windows. Tab switching on Mac is Cmd+Opt+Left/Right, not Ctrl+PgUp/PgDn ([Chrome help](https://support.google.com/chrome/answer/157179?hl=en)).

### Inferences
- The core seven (C/V/X/Z/A/S/F) plus Ctrl+Arrow/Ctrl+Backspace/Home/End/Shift-selection are effectively universal in GUI text fields on Windows/Linux. The second-tier letters (D, E, H, K, W, Y, Shift+V) are where meanings diverge between apps.
- In Linux terminals Ctrl+C is SIGINT, so terminal emulators use Ctrl+Shift+C/V for copy/paste. This is common knowledge but **not sourced** in this session.
- F2 = rename (Explorer) vs edit cell (Excel): the Excel half is sourced; the Explorer half is **not sourced** here.

### Gaps
- No primary IBM CUA document fetched. When Ctrl+Z/X/C/V entered CUA/Windows (Windows 3.1 supported both sets) is not confirmed here.
- No source fetched on Ctrl+Backspace failures (e.g. in some terminals or older Windows controls such as Notepad pre-2018 / Run dialog).

## How common is the Ctrl/Cmd+K command palette / quick switcher pattern?

### Takeaway
"Cmd+K bars" are a widely recognised modern interface pattern: fuzzy-search pop-ups that combine navigation and command execution. Examples include Slack (Ctrl/Cmd+K quick switcher), Notion, Obsidian, Linear, Superhuman, Arc, Todoist and Craft. VS Code popularised Ctrl+Shift+P (command palette) and Ctrl+P (quick open). Office (Alt+Q), Google Docs (Alt+/) and Teams (Ctrl+E/Ctrl+G) offer similar search-the-commands boxes.

### Cited Findings
- MacStories (approx. Nov 2022): "Command bars are command-line bars that pop up in the middle of the screen when you hit a certain keyboard shortcut", traditionally Cmd+K (Cmd+E and Cmd+/ also used). It names Obsidian, Craft, Todoist, Arc, Cron and Notion; Things had a similar "Type Travel" in 2018. "These bars also do double duty as universal search bars." — [MacStories: Command-K Bars as a Modern Interface Pattern](https://www.macstories.net/linked/command-k-bars-as-a-modern-interface-pattern/)
- VS Code: "⇧⌘P (Windows, Linux Ctrl+Shift+P), which brings up the Command Palette". Quick Open is ⌘P / Ctrl+P. — [VS Code User Interface docs](https://code.visualstudio.com/docs/getstarted/userinterface)
- Slack (Win/Linux): Quick switcher Ctrl+K or Ctrl+T (desktop app). Search Ctrl+G (Mac Cmd+G). Search current conversation Ctrl/Cmd+F. Jump to the most recent unread Ctrl/Cmd+J. Previous/next channel Alt/Opt+Up/Down; previous/next unread add Shift. All Unreads Ctrl/Cmd+Shift+A. Mark read Esc; mark all read Shift+Esc. New message Ctrl/Cmd+N or Ctrl/Cmd+Shift+K. Threads Ctrl/Cmd+Shift+T. Up arrow edits your last message. — [Slack keyboard shortcuts, Slack Help](https://slack.com/help/articles/201374536-Slack-keyboard-shortcuts). (The Mac quick switcher chord Cmd+K was not shown in the fetch; it is widely known but **unconfirmed here**. The page's "show shortcuts list" chord is ambiguous: the intro says Ctrl/Cmd+, but the table maps that to Preferences, so likely a page error. Commonly cited: Ctrl/Cmd+/, **unverified**.)
- Teams: Ctrl+G "go to" a chat/channel, Ctrl+E search. — [Teams shortcuts, Microsoft Support](https://support.microsoft.com/en-us/office/keyboard-shortcuts-in-microsoft-teams-2e8e2a70-e8d8-4a19-949b-4c36dd5292d2)
- Superhuman blog: "How to build a remarkable command palette". — [Superhuman blog](https://blog.superhuman.com/how-to-build-a-remarkable-command-palette/) (not fetched; title only)
- Curated lists of command palette implementations exist: [awesome-command-palette (stefanjudis)](https://www.github.com/stefanjudis/awesome-command-palette)

### Inferences
- Ctrl/Cmd+K has become the de-facto "jump anywhere" key in chat and SaaS apps (Slack, Discord, Notion, Linear). Ctrl/Cmd+Shift+P is the developer-tool convention (VS Code and derivatives). This collides with CUA-era meanings of Ctrl+K (insert link in Word/Docs).

### Gaps
- **Discord:** the official support article (support.discord.com, article 31232432266647 "Discord Commands, Shortcuts and Navigation Guide") failed to load. Ctrl+K / Cmd+K quick switcher and Ctrl+/ shortcut list are widely reported but **unconfirmed from the official page** in this session.
- No quantitative adoption data (e.g. share of top SaaS apps with Cmd+K) found.
