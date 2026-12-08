# Google web apps: keyboard shortcuts and conflicts (as of Dec 2026)

Method: official support.google.com pages fetched via WebFetch (stored copies retrieved between 2026-09-20 and 2026-12-07). Keys given as Windows/ChromeOS | macOS. Anything not on an official page is flagged. "Inference" = my reasoning from general browser/layout knowledge, NOT from a cited source.

## Q1: Core shortcuts per app (exact keys, Win/Linux vs macOS, official URLs)

### Takeaway
Gmail, Calendar, Chat, YouTube, Keep and Drive (search only) use single-letter Gmail-style keys (?, /, j/k, c, e, #, g-sequences). Docs/Sheets/Slides/Drive/Keep/Maps use Ctrl+/ (Cmd+/) for the shortcut list and modifier-heavy combos (Ctrl+Alt / Cmd+Option). Mac mostly swaps Ctrl->Cmd and Alt->Option; Meet and some Docs menu keys use Ctrl+Cmd / Ctrl+Option instead.

### Cited Findings

#### Gmail — https://support.google.com/mail/answer/6594
- Show list: `?` (Shift+/); Ctrl on Windows/Chromebook = Cmd on Mac for modifier shortcuts — [Gmail help](https://support.google.com/mail/answer/6594?hl=en)
- Compose/search: `c` compose, `d` compose in new tab, `/` search mail, `q` search chat contacts, `?` help — [Gmail help](https://support.google.com/mail/answer/6594?hl=en)
- Navigation: `j` older conversation, `k` newer, `o`/Enter open, `u` back to list, `` ` `` / `~` next/previous inbox section — [Gmail help](https://support.google.com/mail/answer/6594?hl=en)
- Go-to sequences: `g` then `i` Inbox, `s` Starred, `b` Snoozed, `t` Sent, `d` Drafts, `a` All mail, `k` Tasks, `l` Label — [Gmail help](https://support.google.com/mail/answer/6594?hl=en)
- Actions: `x` select, `s` star, `e` archive, `m` mute, `!` spam, `#` delete, `r`/`a`/`f` reply/reply all/forward (Shift+ variants open in new window), `z` undo, `+`/`=` important, `-` not important, `b` snooze, Shift+T add to Tasks — [Gmail help](https://support.google.com/mail/answer/6594?hl=en)
- Compose formatting: Ctrl/Cmd+B/I/U, Ctrl/Cmd+K link, Ctrl/Cmd+Enter send, Ctrl/Cmd+Shift+C cc, Ctrl/Cmd+Shift+B bcc, Ctrl/Cmd+\ remove formatting — [Gmail help](https://support.google.com/mail/answer/6594?hl=en)
- (Not verified on page: j/k in conversation = n/p for messages — n/p widely documented elsewhere but not returned in my fetch.)

#### Google Docs — https://support.google.com/docs/answer/179738
- Show shortcuts: Ctrl+/ | Cmd+/ ; Tool finder (formerly "search the menus"): Alt+/ | Option+/ (ChromeOS also Alt+Z) — [Docs help](https://support.google.com/docs/answer/179738)
- Paste without formatting Ctrl+Shift+V | Cmd+Shift+V; Insert/edit link Ctrl+K | Cmd+K; Open link Alt+Enter | Option+Enter — [Docs help](https://support.google.com/docs/answer/179738)
- Find Ctrl+F | Cmd+F; Find and replace Ctrl+H | Cmd+Shift+H; Word count Ctrl+Shift+C | Cmd+Shift+C — [Docs help](https://support.google.com/docs/answer/179738)
- Voice typing (Chrome) Ctrl+Shift+S | Cmd+Shift+S; Explore Ctrl+Alt+Shift+I | Cmd+Option+Shift+I; Insert comment Ctrl+Alt+M | Cmd+Option+M — [Docs help](https://support.google.com/docs/answer/179738)
- Strikethrough Alt+Shift+5 | Cmd+Shift+X; Superscript Ctrl+. | Cmd+.; Subscript Ctrl+, | Cmd+, — [Docs help](https://support.google.com/docs/answer/179738)
- Normal text Ctrl+Alt+0 | Cmd+Option+0; Headings Ctrl+Alt+1..6 | Cmd+Option+1..6; Numbered list Ctrl+Shift+7; Bulleted Ctrl+Shift+8; Checklist Ctrl+Shift+9 (Cmd on Mac) — [Docs help](https://support.google.com/docs/answer/179738)
- Next/previous heading: hold Ctrl+Alt, press N or P, then H (Mac: Ctrl+Cmd); next/prev misspelling Ctrl+' / Ctrl+; (Cmd on Mac) — [Docs help](https://support.google.com/docs/answer/179738)
- Menu access: in Chrome Alt+letter (Alt+F = File); in other browsers on Windows/ChromeOS Alt+Shift+letter; Mac Ctrl+Option+letter — [Docs help](https://support.google.com/docs/answer/179738)

#### Google Sheets — https://support.google.com/docs/answer/181110
- Show list Ctrl+/ | Cmd+/ — [Sheets help](https://support.google.com/docs/answer/181110?hl=en)
- Select column Ctrl+Space (both); select row Shift+Space (both); fill down Ctrl+D | Cmd+D; fill range Ctrl+Enter | Cmd+Enter; edit note Shift+F2; insert date Ctrl+; | Cmd+; ; toggle absolute ref F4 | Fn+F4; paste values only Ctrl+Shift+V | Cmd+Shift+V — [Sheets help](https://support.google.com/docs/answer/181110?hl=en)
- Insert row above Ctrl+Alt+= | Cmd+Option+= (rows selected); hide row Ctrl+Alt+9 | Cmd+Option+9; comment Ctrl+Alt+M | Cmd+Option+M; strikethrough Alt+Shift+5 | Cmd+Shift+X (or Cmd+5 / Ctrl+5); next/prev sheet Alt+Down/Up | Option+Down/Up (MacBook Option+Right/Left) — [Sheets help](https://support.google.com/docs/answer/181110?hl=en)
- More Ctrl+Alt combos (Windows/ChromeOS): Ctrl+Alt+0 hide column, Ctrl+Alt+T convert range to table, Ctrl+Alt+R open filter drop-down, Ctrl+Alt+Shift+H revision history, Ctrl+Alt+. / , go to side panel, Ctrl+Alt+\ table column menu, Ctrl+Alt+Shift+; insert date and time, Ctrl+Alt+Z screen reader support, Ctrl+Alt+H braille — [Combined Workspace shortcuts page, Sheets section](https://support.google.com/meet/answer/9298571)

#### Google Slides
- New slide Ctrl+M; duplicate slide Ctrl+D (Mac Cmd+D); find Ctrl+F; find/replace Ctrl+H; print Ctrl+P; stop presenting Esc; full screen when presenting F11; present on ChromeOS listed as Ctrl+Search+5 — [Combined Workspace shortcuts page](https://support.google.com/meet/answer/9298571)
- UNCONFIRMED (not seen in fetch): Present = Ctrl+F5 (Windows) / Cmd+Enter (Mac); Mac new slide = Cmd+M. Dedicated Slides page (believed to be support.google.com/docs/answer/1696717) not fetched.

#### Google Drive — https://support.google.com/drive/answer/2563044
- Show list Ctrl+/ | Cmd+/; search Drive `/` — [Drive help](https://support.google.com/drive/answer/2563044?hl=en)
- Create (Windows: Alt+C then letter; Mac: Control+C then letter): t Doc, p Slides, s Sheet, d Drawing, f Folder, o Form; upload file u, upload folder i — [Drive help](https://support.google.com/drive/answer/2563044?hl=en)
- Go-to (Alt+G / Option+G then letter): n navigation, f folders panel, i items, c page content, d details, t Google bar, a downloads, u uploads, k last message; Alt+V then l toggle grid/list; Alt+V then d/a/e details/activity/approvals pane — [Drive help](https://support.google.com/drive/answer/2563044?hl=en)
- Item actions: Enter open, Ctrl+Enter open in new tab, F2 rename, Ctrl+Alt+A share, Ctrl+Alt+M move, Ctrl+Alt+S star, Ctrl+Alt+R create shortcut, Delete or # remove, Ctrl+Alt+L copy URLs, Ctrl+Shift+C copy titles, Ctrl+Shift+V paste/move, Ctrl+Alt+P preview (Mac: Cmd+Option+...) — [Drive help](https://support.google.com/drive/answer/2563044?hl=en)
- Menus: Alt+N create menu (Mac Control+N), Alt+A or Shift+F10 more actions, Alt+R sort, Ctrl+Shift+S | Cmd+Shift+S settings — [Drive help](https://support.google.com/drive/answer/2563044?hl=en)
- NOTE: the current official page does NOT list older bare-letter Drive keys (j/k, z, n, s, Shift+T etc.); those are legacy/third-party claims.

#### Google Calendar — https://support.google.com/calendar/answer/37034
- Show list `?` (after enabling shortcuts) — [Calendar help](https://support.google.com/calendar/answer/37034?hl=en)
- Navigation: `j` or `n` next date range (k/p previous: not returned by fetch, flag), `t` today, `r` refresh, `g` go to date, `/` search, `s` Settings, `+` add calendar — [Calendar help](https://support.google.com/calendar/answer/37034?hl=en)
- Views: `1`/`d` day, `2`/`w` week, `3`/`m` month, `4`/`x` custom, `5`/`a` schedule/agenda — [Calendar help](https://support.google.com/calendar/answer/37034?hl=en)
- Events: `c` create, `e` details, Backspace/Delete delete, `z` undo, Esc back to grid, Ctrl+S | Cmd+S save — [Calendar help](https://support.google.com/calendar/answer/37034?hl=en)
- Tasks/Keep side panel: Windows Ctrl+Alt+. / , ; ChromeOS Alt+Shift+. / , ; Mac Cmd+Option+. / , — [Calendar help](https://support.google.com/calendar/answer/37034?hl=en)

#### Google Meet (web)
- Mic Ctrl+D | Cmd+D; camera Ctrl+E | Cmd+E; chat Ctrl+Alt+C | Ctrl+Cmd+C; participants Ctrl+Alt+P | Ctrl+Cmd+P; raise/lower hand Ctrl+Alt+H | Ctrl+Cmd+H; captions `c`; Shift+R changes how reactions are heard; full list Shift+? — [Combined Workspace shortcuts page](https://support.google.com/meet/answer/9298571)
- Same mic/camera/chat/hand/captions keys confirmed for external keyboards on Android — [Workspace user help](https://support.google.com/a/users/answer/9896256?hl=en)
- UNCONFIRMED: Ctrl+/ also opening the Meet list (third-party claims); no key to send a reaction found.

#### Google Keep — https://support.google.com/keep/answer/16914649 (screen-reader page; it references a separate "Keyboard shortcuts for Google Keep" page I did not fetch)
- Show list Ctrl+/ | Cmd+/; `c` new note; `I` (capital per page) new checklist; `j`/`k` next/previous note; Shift+J / Shift+K move note; `/` search; `f` pin; `e` archive; `#` trash; Ctrl+Enter | Cmd+Enter save; Ctrl+Shift+8 | Cmd+Shift+8 toggle checklist; Esc cancel/close — [Keep screen reader help](https://support.google.com/keep/answer/16914649)

#### Google Maps — https://support.google.com/maps/answer/6396990
- Tab to focus map; arrows pan; Shift+arrows pan one square; +/- zoom; number keys open listed place; 9 more places, 8 previous; Ctrl+/ show shortcut list; page zoom Ctrl/Cmd +, -, 0 — [Maps accessibility help](https://support.google.com/maps/answer/6396990). Mac variant of Ctrl+/ not stated.

#### Google Chat — https://support.google.com/chat/answer/7649271
- `?` help; `/` search; `h` then `c` DM list; `h` then `r` Spaces list; `q` or Ctrl+Shift+K | Cmd+Shift+K new chat; Ctrl+O | Cmd+O browse Spaces; Ctrl+I | Cmd+I create Space — [Chat help](https://support.google.com/chat/answer/7649271)
- Messages: Up/Down move; `r` or Ctrl+S | Cmd+S focus reply box; Ctrl+G | Cmd+G space/DM menu; Ctrl+J | Cmd+J last message; `h` then `t` thread panel; Esc back to sidebar; Shift+Esc popup focus; Ctrl+. / Ctrl+, next/prev popup; Ctrl+Alt+. / , | Cmd+Option+. / , side panel focus; reply box `:` emoji, Up edit last message — [Chat help](https://support.google.com/chat/answer/7649271)

#### YouTube — https://support.google.com/youtube/answer/7631406
- `k` play/pause (Space when focused); `m` mute; `j`/`l` -/+10 s; Left/Right -/+5 s; Up/Down volume 5%; Home/End; `,`/`.` frame step (paused); `<`/`>` speed; `0`-`9` seek 0-90%; `f` fullscreen; `c` captions; `i` miniplayer; `/` search; Shift+N next, Shift+P previous (playlists); chapters Ctrl+Right/Left (Win) | Option+Right/Left (Mac) — [YouTube help](https://support.google.com/youtube/answer/7631406)
- List: Shift+? or profile picture > Keyboard shortcuts; in the "new computer experience" you must click the player first — [YouTube help](https://support.google.com/youtube/answer/7631406)
- `t` (theater) NOT on official page.

#### YouTube Music
- No official Google help page found; search results only surfaced third-party extensions (e.g. "YouTube Music Hotkeys") — [Chrome Web Store](https://chromewebstore.google.com/detail/youtube-music-hotkeys/fgjkdpncbpnlhbdbmelbhmapblgaamkl). The YouTube help page does not mention YouTube Music — [YouTube help](https://support.google.com/youtube/answer/7631406)

#### Google Photos
- Third-party only (no official page found): `/` search, `x` select, Esc, Left/Right prev/next, +/- zoom, `o` original, `a` auto-enhance, `e` edit, `r` crop, Shift+R rotate, Shift+D download, Shift+A archive, `#` delete, `i` info, Shift+= favorite; Shift+? shows list — [TutorialTactic (unofficial)](https://tutorialtactic.com/blog/google-photos-shortcuts/). Shortcuts introduced in 2016 web update — [Android Police](https://www.androidpolice.com/2016/04/08/google-photos-web-update-brings-uploading-improvements-and-keyboard-shortcuts/)

#### Google Search (results page)
- Official page documents only Tab to accessibility links / "Skip to main content", Enter to activate, and screen-reader heading navigation; no `/`, j/k or settings — [Search accessibility help](https://support.google.com/websearch/answer/181196?hl=en)

### Inferences
- Two families: "Gmail family" (bare letters, `?` help: Gmail, Calendar, Chat, YouTube, Photos) vs "Editors family" (Ctrl+/ help, Ctrl+Alt combos: Docs, Sheets, Slides, Drive, Keep, Maps).

### Gaps
- Slides dedicated page, Meet's own page, Keep's dedicated page and Photos/YouTube Music official pages were not fetched/found; Slides present key (Ctrl+F5 / Cmd+Enter) unconfirmed.
- Gmail n/p and Calendar k/p not returned by fetch summary.

## Q2: Shared conventions vs differences

### Takeaway
`/` = search is the most universal (Gmail, Calendar, Chat, Drive, Keep, YouTube, Photos-unofficial). Help is split: `?` (Gmail, Calendar, Chat, YouTube Shift+?, Meet Shift+?) vs Ctrl+/ (Docs, Sheets, Drive, Keep, Maps). `c` = create in Gmail, Calendar, Keep; j/k in Gmail, Keep (Calendar uses j/n for next range); `#` = delete in Gmail, Drive, Keep; `e` = archive in Gmail and Keep but "event details" in Calendar.

### Cited Findings
- Gmail `?`; Calendar `?`; Drive and Docs Ctrl+/ | Cmd+/ — [Combined Workspace shortcuts page](https://support.google.com/meet/answer/9298571)
- Keep uses Ctrl+/ for its list despite Gmail-style letters — [Keep help](https://support.google.com/keep/answer/16914649)
- Chat uses `?` and `/`, plus `h`-prefixed sequences (not `g`) — [Chat help](https://support.google.com/chat/answer/7649271)
- Gmail uses `g`+letter go-to; Drive uses Alt+G then letter (Option+G on Mac); Calendar's `g` alone = go to date — [Gmail](https://support.google.com/mail/answer/6594?hl=en), [Drive](https://support.google.com/drive/answer/2563044?hl=en), [Calendar](https://support.google.com/calendar/answer/37034?hl=en)
- Ctrl+Alt+. / , = move focus to side panel in Calendar, Chat and Sheets — [Calendar](https://support.google.com/calendar/answer/37034?hl=en), [Chat](https://support.google.com/chat/answer/7649271), [Combined page](https://support.google.com/meet/answer/9298571)
- Ctrl+Shift+8 = bullet list in Docs and checklist toggle in Keep — [Docs](https://support.google.com/docs/answer/179738), [Keep](https://support.google.com/keep/answer/16914649)
- Ctrl+Alt+M = comment in Docs and Sheets — [Docs](https://support.google.com/docs/answer/179738), [Sheets](https://support.google.com/docs/answer/181110?hl=en)

### Inferences (cross-app collisions)
- `d` in Calendar = day view vs Gmail = compose in new tab; `s` Gmail star vs Calendar settings; `e` archive (Gmail/Keep) vs event details (Calendar); `q` Gmail chat-contact search vs Chat new chat; `m` Gmail mute vs Calendar month view vs YouTube mute; `k` Gmail/Keep newer item vs YouTube play/pause. Muscle-memory hazard when switching tabs.
- Ctrl+D: Meet mic toggle vs Sheets fill down vs Slides duplicate slide.
- Ctrl+Shift+C: Docs word count vs Drive copy titles vs Gmail add cc.

### Gaps
- No official Google doc describing a suite-wide shortcut convention.

## Q3: Collisions with browser shortcuts, non-US layouts

### Takeaway
Google documents only (a) "Some shortcuts might not work for all languages or keyboards", (b) Alt vs Alt+Shift menu access depending on browser, and (c) locale-specific date/time keys in Sheets (Germany, Spain, Italy, Portugal). All concrete browser collisions below are my inferences from standard Chrome/Firefox/macOS bindings, not Google documentation.

### Cited Findings
- "Some shortcuts might not work for all languages or keyboards" — Drive, Docs, Sheets — [Drive](https://support.google.com/drive/answer/2563044?hl=en), [Docs](https://support.google.com/docs/answer/179738), [Sheets](https://support.google.com/docs/answer/181110?hl=en); Gmail: shortcuts "aren't supported for all languages or keyboards" — [Gmail](https://support.google.com/mail/answer/6594?hl=en)
- Menu access keys: Chrome Alt+letter; other browsers (Windows/ChromeOS) Alt+Shift+letter; Mac Ctrl+Option+letter — [Docs](https://support.google.com/docs/answer/179738), [Sheets](https://support.google.com/docs/answer/181110?hl=en)
- Sheets insert time/date/date-time use different keys for Portugal, Italy, Germany, Spain (e.g. Ctrl+Shift+D date, Ctrl+Shift+H, Ctrl+Alt+Shift+N) — [Sheets](https://support.google.com/docs/answer/181110?hl=en)
- Voice typing in Docs is flagged "Chrome browsers" only — [Docs](https://support.google.com/docs/answer/179738)
- YouTube: in new computer experience must click player before shortcuts work — [YouTube](https://support.google.com/youtube/answer/7631406)

### Inferences (not Google-documented; verify)
- Browser overrides: Meet Ctrl+D (browser bookmark) and Ctrl+E (Chrome/Firefox address-bar search); Docs/Sheets Ctrl+H find/replace vs browser History; Docs/Gmail Ctrl+K link vs Firefox/Chrome "focus web search"; Docs Ctrl+Shift+C word count vs Chrome DevTools inspect-element picker; Slides Ctrl+M vs Firefox mute tab; Chat Ctrl+Shift+K vs Firefox Web Console, Ctrl+O open file, Ctrl+J downloads, Ctrl+G find next, Ctrl+S save page, Ctrl+I Firefox page info; Drive Ctrl+P / Ctrl+F reused for print/find. Ctrl+Shift+V in Docs matches the browser's own "paste as plain text", so it's aligned, not conflicting.
- AltGr: on Windows, AltGr is delivered as Ctrl+Alt, so Ctrl+Alt+<key> shortcuts can type characters on German (DE) layout instead: Ctrl+Alt+2/3 (Docs Heading 2/3) = ² ³; Ctrl+Alt+7/8/9/0 = { [ ] } (Docs Heading... none beyond 6, but Sheets Ctrl+Alt+9/0 hide row/column, Docs Ctrl+Alt+0 normal text); Ctrl+Alt+Q = @, Ctrl+Alt+E = €, Ctrl+Alt+M = µ (Docs/Sheets comment); Ctrl+Alt+\ requires AltGr+ß. Sheets Ctrl+Alt+= has no direct key on DE (= is Shift+0). Whether Google apps actually lose these to character input depends on event handling — unconfirmed.
- On DE layout `/` is Shift+7, so Ctrl+/ (Docs/Drive/Keep help) may require Ctrl+Shift+7, which is also Docs "numbered list" — possible collision; unconfirmed. Similarly `?` is Shift+ß, `#` is its own key on DE (easy).
- macOS: Cmd+Option+M (Docs/Sheets comment) = "minimize all windows" system-wide in many apps; Cmd+Option+I neighbors DevTools (Docs Explore adds Shift so avoids it).

### Gaps
- Found no Google page listing specific browser conflicts or AltGr guidance; no Google blog on this.

## Q4: Settings (on by default? toggle? customization?)

### Takeaway
Only Gmail (toggle + custom remapping) and Calendar (toggle) have shortcut settings; Chat has an in-dialog toggle for some keys; Sheets has "Enable compatible spreadsheet shortcuts" (Excel-style). Editors, Drive, Keep, Maps, Meet, YouTube have no documented on/off.

### Cited Findings
- Gmail: Settings > See all settings > "Keyboard shortcuts" section > turn on > Save. Action/navigation shortcuts only work when on. Shift+/ dialog contains Enable/Disable link. Default state not stated on the page — [Gmail](https://support.google.com/mail/answer/6594?hl=en)
- Gmail custom shortcuts: enable under Settings > Advanced ("Custom keyboard shortcuts"), then remap in Settings > Keyboard Shortcuts tab; one key per action — [Gmail](https://support.google.com/mail/answer/6594?hl=en)
- Calendar: Settings > Settings > check "Enable keyboard shortcuts" > Save; default not stated — [Calendar](https://support.google.com/calendar/answer/37034?hl=en)
- Chat: `/`, `h c`, `h r`, `q` require enabling keyboard shortcuts in the `?` dialog — [Chat](https://support.google.com/chat/answer/7649271)
- Sheets: Help > Keyboard shortcuts > at bottom "Enable compatible spreadsheet shortcuts" (shortcuts from other companies' spreadsheet apps) — [Sheets](https://support.google.com/docs/answer/181110?hl=en)
- Drive page mentions no on/off setting — [Drive](https://support.google.com/drive/answer/2563044?hl=en)

### Inferences
- Gmail shortcuts are historically off by default for many accounts (hence the "turn on" instructions); treat as unconfirmed for Dec 2026.

### Gaps
- No official statement of default state for Gmail or Calendar; no info on Docs "compatible shortcuts" (only Sheets documented); YouTube/Meet/Keep have no documented disable option.
