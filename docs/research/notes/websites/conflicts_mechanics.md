# Website keyboard shortcuts: conflict mechanics across browser, extension, assistive-tech and input layers (as of Dec 2026)

## Browser layer: which shortcuts pages cannot intercept; Keyboard Lock; fullscreen/PWA

### Takeaway
A small set of tab/window-management chords (Ctrl/Cmd+T, W, N and their Shift variants, plus Ctrl+Tab-type switching, F11/Esc) are reserved by browsers and never reach page JS outside of special fullscreen/Keyboard-Lock situations. Most other Ctrl chords (Ctrl+S/P/F/K/D/B, Ctrl+/) can be preventDefault-ed by pages, and Firefox additionally lets the user forbid that per site. Keyboard Lock exists only in Chromium browsers and only works during JS-initiated fullscreen.

### Cited Findings
- Chromium intent (Jan 2017, "Browser Shortcuts in Fullscreen"): names Ctrl/Cmd+(T|W|N) and Ctrl/Cmd+Shift+(T|W|N) as browser keys Chrome does not send to the web app; proposal was that in fullscreen "all keys normally reserved by the browser (except Escape and/or F11, as appropriate)" go to the app — [blink-dev Intent to Implement and Ship](https://groups.google.com/a/chromium.org/g/blink-dev/c/wlRDnLbyVlk)
- That intent distinguishes itself from System Keyboard Lock, which "focuses on keys (and shortcuts) that the browser does not normally handle (like Alt-Tab)" — [blink-dev](https://groups.google.com/a/chromium.org/g/blink-dev/c/wlRDnLbyVlk)
- Older Chromium design doc (2012): "most problematic cases are ctrl-n, ctrl-w and ctrl-t, which are accelerators in Chromium"; OS accelerators like Alt-Tab never reach the page — [Chromium design doc: browser keys](https://www.chromium.org/developers/design-documents/extensions/proposed-changes/apis-under-development/browser-keys/) (historical; not current behavior spec)
- Firefox: Ctrl+N / Ctrl+T open new window/tab even when the page calls preventDefault; Alt+letter menu accesskeys reported not reaching page JS; a commenter states F11 "is explicitly not default-preventable on Chrome even on fullscreen". The bug to pass Accel+N/T/Tab to content in JS fullscreen is still UNCONFIRMED/P3 with an unlanded WIP patch — [Bugzilla 1593883](https://bugzilla.mozilla.org/show_bug.cgi?id=1593883)
- Firefox 58 (Bug 380637, FIXED) added a preference to stop pages overriding keyboard shortcuts and a per-site permission ("Override keyboard shortcuts") to block overrides; the pref is `permissions.default.shortcuts` (a related bug reports it breaking Backspace/Del) — [Bugzilla 380637](https://bugzilla.mozilla.org/show_bug.cgi?id=380637); [Bugzilla 1445942](https://bugzilla.mozilla.org/show_bug.cgi?id=1445942). Bug 380637 originated from a web app unable to reliably bind Ctrl+S (2007).
- I could not retrieve an authoritative complete reserved-key list for Firefox; thread suggestions (Ctrl+Tab, Ctrl+±, Ctrl+R, Ctrl+S, Ctrl+W) are proposals only — [Bugzilla 380637](https://bugzilla.mozilla.org/show_bug.cgi?id=380637)
- Keyboard Lock spec: API is "only valid when the a JavaScript-initiated fullscreen is active"; `navigator.keyboard` is `[SecureContext]`; long (>2 s) Esc press must exit lock; UA "MUST provide a way for the user to exit"; best-effort — no override of secure attention sequences like Ctrl+Alt+Del — [WICG Keyboard Lock](https://wicg.github.io/keyboard-lock/)
- MDN: lock() captures listed physical codes "regardless of which modifiers are used", e.g. locking `KeyW` delivers Ctrl+W, Ctrl+Shift+W etc. to the app; marked Experimental; intended for fullscreen games / remote-desktop apps — [MDN Keyboard API](https://developer.mozilla.org/en-US/docs/Web/API/Keyboard_API)
- Browser support: Chrome (68+), Edge (79+), Opera (55+); not Firefox, not Safari — [caniuse](https://caniuse.com/mdn-api_keyboard_lock) (caniuse lists implausibly high "through" version numbers; treat only the yes/no as reliable)

### Inferences
- For a translation extension: never map a unified chord to an output that is Ctrl/Cmd+T/W/N(+Shift) or Ctrl+Tab expecting the page to receive it — the browser will act on it instead. Conversely, KeyLex's own unified chords should avoid these since neither page nor (per Chrome docs) extension can claim them.
- Commonly overridden chords (Ctrl+S, Ctrl+P, Ctrl+F, Ctrl+K, Ctrl+D, Ctrl+B, Ctrl+/) are deliverable to pages but in Firefox may be blocked per-site by the user; an extension synthesizing events must not assume the site's handler wins.
- Keyboard Lock is irrelevant to normal browsing (fullscreen-only, Chromium-only).

### Gaps
- No primary source fetched for Safari's reserved shortcuts or for PWA/installed-app (standalone window) differences in shortcut delivery; not verified whether Chrome PWA windows deliver Ctrl+T/W/N to the app.
- No authoritative current list of Chrome's reserved accelerators (exists in Chromium source, not fetched). Ctrl+L (address bar) reservation status unverified.

## Extension layer: commands API limits; keyboard-browsing extensions vs site shortcuts

### Takeaway
Extension `commands` shortcuts are narrowly constrained (Ctrl or Alt required, no Ctrl+Alt on Chrome, max 4 suggested, browser chords win), so a chord-translation extension will mostly rely on content-script keydown listeners — exactly the mechanism Vimium-style extensions use, and they resolve collisions only through per-site exclusion lists, pass-through keys and insert/ignore modes.

### Cited Findings
- Chrome: shortcuts "must include either Ctrl or Alt"; Shift optional; "Key combinations that involve Ctrl+Alt are not permitted in order to avoid conflicts with the AltGr key"; at most four suggested shortcuts (users add more at chrome://extensions/shortcuts); global commands limited to Ctrl+Shift+[0..9] suggestions and work when Chrome is unfocused; ChromeOS has no global commands; certain OS/Chrome shortcuts "always take priority ... and cannot be overridden"; keys limited to A–Z, 0–9, standard keys, arrows, media keys (no modifiers with media keys) — [Chrome commands API](https://developer.chrome.com/docs/extensions/reference/api/commands)
- Chrome extensions can't programmatically change shortcuts; Firefox can via `commands.update()` and `about:addons` Manage Extension Shortcuts; Safari 26+ lets users change extension shortcuts in settings — [MDN manifest commands](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/manifest.json/commands)
- Firefox: 2–3 key combos; modifier Ctrl/Alt/Command/MacCtrl mandatory except function keys; secondary modifier Shift or (Fx ≥63) another modifier; keys A–Z, 0–9, F1–F12, Comma, Period, Home, End, PageUp/Down, Space, Insert, Delete, arrows; F13–F19 only via commands.update (Fx 135+); "If a key combination is already used by the browser (like Ctrl+P) or by an existing add-on, then you can't override it ... your event handler will not be called" — [MDN manifest commands](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/manifest.json/commands)
- Vimium resolves collisions with exclusion rules (URL regex + excluded keys); empty key list disables Vimium on the site; insert mode (`i`, Esc to exit) disables all bindings. Its wiki's Gmail recommendation passes through `?jkpxercgils#ud/` — i.e. Gmail's own single-key shortcuts collide with ~16 Vimium keys — [Vimium wiki: Disabling Vimium](https://github.com/philc/vimium/wiki/Disabling-Vimium)
- Numerous Vimium issues concern site conflicts (e.g. issues #107, #428, #1560, #2399, #2400) — [Vimium issues](https://www.github.com/philc/vimium/issues) (titles not individually verified)
- Tridactyl: `blacklistadd mail.google.com/mail` auto-enters ignore mode; Shift+Insert toggles ignore mode; `<C-v>` passes a single keystroke to the site; `bindurl` for site-specific binds; `seturl ... superignore true` for full disable; cannot run on about:, data:, view-source:, file: pages or addons.mozilla.org; it overrides Firefox's Ctrl+F and Ctrl+B by default — [Tridactyl README](https://github.com/tridactyl/tridactyl)
- Surfingkeys: `settings.blocklistPattern` regex; Alt-s toggles per site; Alt-i PassThrough mode to "use built-in shortcuts from any site itself"; `p` = 1-second ephemeral pass-through; insert mode auto-enters in editable elements; README acknowledges "limitations from Google Chrome itself" — [Surfingkeys README](https://github.com/brookhong/Surfingkeys)

### Inferences
- Every major keyboard-browsing extension converged on the same three escape hatches: per-site disable list, per-site passed keys, and a temporary pass-through/ignore mode. KeyLex should provide these from day one.
- Content scripts cannot run on browser-internal pages (about:, chrome://, store pages), so a KeyLex extension will have dead zones.

### Gaps
- Did not retrieve specific Vimium issue text for GitHub/YouTube complaints; Vimium C docs not fetched.

## Assistive tech: screen readers, speech input, WCAG 2.1.4, aria-keyshortcuts, accesskey

### Takeaway
Screen readers in browse mode consume single letters for quick navigation (so site single-key shortcuts are unreachable until focus mode/pass-through), and speech input can trigger single-key shortcuts accidentally; WCAG 2.1.4 requires single-character shortcuts to be turn-off-able, remappable to include a modifier, or focus-scoped.

### Cited Findings
- NVDA browse mode single-letter keys: h heading, l list, i list item, t table, k link, f form field, b button, e edit field, p paragraph, 1–9 heading levels (Shift = previous); NVDA+Shift+Space toggles single-letter navigation; NVDA+Space toggles focus/browse mode; NVDA+F2 passes next key through to the app — [NVDA Commands Quick Reference](https://download.nvaccess.org/documentation/keyCommands.html)
- WCAG 2.1.4 Character Key Shortcuts: for shortcuts using only letter/punctuation/number/symbol characters, one of: mechanism to turn off; mechanism to remap to include non-printable keys (Ctrl, Alt); or only active when the component has focus. Rationale includes speech recognition software that emits simulated keypresses; access keys exempt because they use modifiers — [W3C Understanding 2.1.4](https://www.w3.org/WAI/WCAG22/Understanding/character-key-shortcuts.html)
- aria-keyshortcuts only exposes shortcuts to AT, "has no effect on the functionality"; syntax is modifiers + one key, space-separated alternatives; write keys pressed not characters produced ("Shift+2" not "@"); warns overriding screen reader keys "can completely shut down access"; advises avoiding single-letter shortcuts and noting layout differences (e.g. French digits need Shift) — [MDN aria-keyshortcuts](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-keyshortcuts)
- accesskey modifiers differ per browser/OS: Firefox Windows/Linux Alt+Shift+key, Mac Ctrl+Option+key; Edge Windows Alt+key; Safari Mac Ctrl+Option+key; Opera Windows Alt+key. MDN says accesskeys conflict with system/browser/AT shortcuts and "it is generally advised not to use accesskeys" — [MDN accesskey](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/accesskey) (Chrome row was garbled in the fetched table; not cited)
- github/hotkey README warns character-key shortcuts "can be a drawback for certain users" and recommends a way to disable or remap — [github/hotkey](https://github.com/github/hotkey)

### Inferences
- A KeyLex extension that synthesizes single-letter site shortcuts would be swallowed by a screen reader in browse mode unless injected below the AT layer (synthetic DOM events bypass the screen reader, which may actually be beneficial but also surprising). Unified chords should include a modifier to stay WCAG-2.1.4-friendly and avoid speech-input misfires.

### Gaps
- JAWS and VoiceOver quick-nav key sets, and Dragon/Talon/Voice Control specifics, not fetched from primary sources (a Google group thread "Web Application Reserved Keystrokes in JAWS" exists but was not read).

## Input layer: event.key vs event.code, non-US layouts, AltGr, IME

### Takeaway
`event.key` follows the character (layout-dependent; breaks chords like Ctrl+/ on QWERTZ where / is Shift+7), `event.code` follows the physical key (layout-independent but meaningless for symbol shortcuts); on Windows AltGr arrives as Ctrl+Alt, so Ctrl+Alt site shortcuts collide with typing characters on German and other layouts. Big apps (Figma, Discourse) have long-standing reports.

### Cited Findings
- `code` "represents a physical key ... isn't altered by keyboard layout or the state of the modifier keys"; "KeyQ" is Q on QWERTY, ' on Dvorak, A on AZERTY; use `key` to know the character — [MDN KeyboardEvent.code](https://developer.mozilla.org/en-US/docs/Web/API/KeyboardEvent/code)
- `isComposing` is true between compositionstart and compositionend (IME) — [MDN isComposing](https://developer.mozilla.org/en-US/docs/Web/API/KeyboardEvent/isComposing) (MDN page does not itself document the keyCode 229 convention)
- Chrome bans Ctrl+Alt extension shortcuts explicitly "to avoid conflicts with the AltGr key" — [Chrome commands API](https://developer.chrome.com/docs/extensions/reference/api/commands)
- tinykeys matches against both `key` and `code`; notes Windows AltGr on non-US layouts and advises `event.code` (`KeyS`) for letters — [tinykeys README](https://github.com/jamiebuilds/tinykeys)
- github/hotkey matches `event.key`; "this normalization only works on US keyboard layouts" — [github/hotkey](https://github.com/github/hotkey)
- Discourse (Dec 2016): a layout producing a symbol via "AltGr+1 or Ctrl+Alt+1" clashed with the composer's heading shortcut; tracked as pr-welcome; Discourse uses Mousetrap — [Discourse Meta](https://meta.discourse.org/t/editor-keyboard-shortcuts-conflict-with-some-international-keyboard-layouts/53969)
- Figma community reports (undated in fetch, community evidence): Cmd+/ "Hide UI" fails on Swedish layout; Cmd+Opt+P changes font style instead of running plugin on non-US layout; ]-based Bring to Front fails; German Mac users report problems. Staff: no "solution timeline" yet — [Figma forum](https://forum.figma.com/archive-21/broken-shortcuts-for-non-us-keyboard-layouts-2308)
- Similar AltGr/Ctrl+Alt collisions reported outside the web (Blender text editor, MuseScore) — [Blender #71809](https://projects.blender.org/blender/blender/issues/71809); [MuseScore](https://musescore.org/en/node/368152) (community)

### Inferences
- For a translator emitting per-site keys: on QWERTZ, emitting a key event with key="/" requires choosing whether to send code="Slash" (US position) or code="Digit7"+shiftKey — sites checking `key` vs `code` will react differently. Generate synthetic events per-site after testing which property the site reads.
- KeyLex unified chords should avoid Ctrl+Alt+<key> on Windows to not steal AltGr characters ([ ] { } \ @ ~ | on German).

### Gaps
- No primary-source documentation found for GitHub, Google Docs, Slack or Jira German-layout bugs in this session; `KeyboardLayoutMap` (navigator.keyboard.getLayoutMap) behavior not researched in depth.

## Shortcuts firing while typing (inputs / contenteditable) and library behavior

### Takeaway
Major libraries suppress shortcuts in text fields by default, but definitions of "text field" differ (contenteditable not always included), so behavior across sites is inconsistent.

### Cited Findings
- tinykeys ignores events from `[contenteditable]`, input, textarea, select by default; `options.ignore` customizes — [tinykeys](https://github.com/jamiebuilds/tinykeys)
- hotkeys-js: "By default hotkeys are not enabled for INPUT SELECT TEXTAREA elements" (contenteditable only in the custom `hotkeys.filter` example); scopes via setScope, one active scope besides 'all' — [hotkeys-js](https://github.com/jaywcjlove/hotkeys-js)
- github/hotkey: hotkeys from `data-hotkey`; space-separated sequences (`g n`); `Mod` = Meta on macOS, Control elsewhere; form fields get focused, others clicked; `data-hotkey-scope` scopes to a form field — [github/hotkey](https://github.com/github/hotkey)
- tinykeys sequence keys must be within 1000 ms (default timeout) — [tinykeys](https://github.com/jamiebuilds/tinykeys)

### Inferences
- A translation extension must replicate the site's own focus logic (don't synthesize "j" into a contenteditable) and handle multi-key sequences with timing (GitHub "g n", tinykeys 1 s window).

### Gaps
- Mousetrap and react-hotkeys-hook READMEs not fetched (Mousetrap is known to stop in inputs unless class "mousetrap", but not verified here).

## Site vs site conflicts

### Takeaway
Single keys and common chords carry different meanings across sites; only partial primary evidence collected.

### Cited Findings
- Gmail uses many single-letter shortcuts (j, k, ?, p, x, e, r, c, g, i, l, s, #, u, d, /) — evidenced by Vimium's recommended Gmail pass-through list `?jkpxercgils#ud/` — [Vimium wiki](https://github.com/philc/vimium/wiki/Disabling-Vimium)
- GitHub uses `g n`-style sequences via its hotkey library — [github/hotkey](https://github.com/github/hotkey)
- Document editors legitimately override Ctrl+P for app-specific print — [MDN aria-keyshortcuts](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-keyshortcuts)

### Inferences
- Collision classes for KeyLex: (1) single keys j/k/?// used by Gmail/GitHub-style apps vs Vimium-style extensions vs screen-reader quick nav; (2) Ctrl/Cmd+K used as command palette/search vs link insertion in editors vs browser search-bar focus (unverified, from general knowledge).

### Gaps
- Did not collect sourced per-site tables (YouTube, Slack, Notion, Jira, Linear Ctrl+K/Ctrl+/ meanings). Needs a dedicated pass over each site's official shortcut help page.
