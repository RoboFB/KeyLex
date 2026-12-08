# Website shortcuts

Companion to [shortcuts.md](shortcuts.md), which covers the browser's own
keys (tabs, address bar, zoom). This page is about shortcuts that *web
pages* define for themselves: Gmail, GitHub, YouTube, Jira, Notion.
Checked against each site's official help page in December 2026.

## A de-facto convention exists, without a standard

Large web apps converged on the same small vocabulary, mostly borrowed from
Vim and Gmail:

| Key | Meaning | Sites (official docs) |
|---|---|---|
| `?` (Shift+/) | Show the shortcut list for this page | GitHub, Gmail, YouTube, Jira |
| `/` | Focus the search box | GitHub (also `S`), Gmail, YouTube |
| `j` / `k` | Next / previous item in a list | Gmail (conversations), Jira (items) |
| `g` then a letter | "Go to" a section | GitHub (`g c` Code, `g i` Issues, `g p` Pull requests, `g n` Notifications), Gmail (`g i` Inbox) |
| `c` | Create / compose | Gmail (compose), Jira (create item) |
| `Esc` | Close the popup or hovercard | GitHub |
| Ctrl/Cmd+K | Command palette / quick search | GitHub, Notion (also Ctrl/Cmd+P), Slack |

Exceptions show how thin the convention is. On YouTube, `j`/`k`/`l` don't
mean next/previous: `j` seeks back 10 s, `k` plays/pauses and `l` seeks
forward 10 s. Notion uses `/` for its block menu instead of search.

## Per site

| Site | Shortcut list | Highlights | Can you turn them off or change them? |
|---|---|---|---|
| **Gmail** | `?` | `c` compose, `/` search, `j`/`k` older/newer conversation, `e` archive, `r` reply, `x` select, Shift+I mark read, `g i` inbox | **Off by default:** Settings > See all settings > Keyboard shortcuts on. Custom shortcuts can be turned on under Settings > Advanced, then edited; one key per action. |
| **GitHub** | `?` | `s` or `/` search, `g n` notifications, `g c`/`g i`/`g p`/`g a`/`g w` repository tabs, Esc closes hovercards; command palette Ctrl+K or Ctrl+Alt+K (Cmd+K / Cmd+Option+K on Mac), and the Alt variant inside Markdown fields | Character-key shortcuts can be switched off in accessibility settings (modifier shortcuts stay). The command palette keys can be changed in the same settings. |
| **YouTube** | Shift+? | `k` play/pause, `j`/`l` −/+10 s, `0`–`9` jump to 0–90%, `.`/`,` frame step while paused, `>`/`<` speed, `f` fullscreen, `m` mute, `c` captions, `/` search | No setting found on the help page. With the newer layout you have to click the player first. |
| **Jira Cloud** | Shift+/ (`?`) | `c` create, `o` open, `a` assign, `i` assign to me, `m` comment, `j`/`k` down/up, `n`/`p` next/previous column | Off switch in Help > Keyboard shortcuts. |
| **Notion** | not listed | Ctrl/Cmd+P or +K search/jump, Ctrl/Cmd+F find in page, `/` block menu, Ctrl/Cmd+N new page (desktop app), Ctrl/Cmd+[ and ] back/forward | Not documented. |

Not checked yet (good next candidates): X/Twitter, Reddit, Google
Calendar/Drive, Outlook on the web, Linear, Figma, Discord on the web.

## Rules that shape all of this

- **WCAG 2.1.4 Character Key Shortcuts (Level A).** A shortcut made only of
  a letter, number, punctuation or symbol key must be *turn-off-able*,
  *remappable to include a modifier*, or *active only while its component
  has focus*. The reason given: avoid accidental activation, especially
  by speech-input software that types simulated keys. This is why GitHub
  and Jira have off switches. Source:
  [W3C Understanding 2.1.4](https://www.w3.org/WAI/WCAG22/Understanding/character-key-shortcuts.html).
- **`accesskey` is not a usable alternative.** The HTML attribute's
  activation chord differs per browser and OS (Firefox Alt+Shift+key on
  Windows, Ctrl+Option+key on macOS) and can collide with browser and
  assistive-technology shortcuts. MDN advises against using it on most
  sites. Source: [MDN accesskey](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/accesskey).
- **Browser shortcuts win.** Chrome's built-in shortcuts can't be taken
  over by pages or extensions (see shortcuts.md), so sites stay in the
  space the browser leaves: single keys and a few Ctrl+letter chords.

## German keyboard pitfall

Sites listen for the *character* typed (`event.key`), not the key position.
On a German layout `?` is Shift+ß and `/` is Shift+7, so "press `/` to
search" becomes Shift+7. GitHub's `s` for search is the layout-safe
alternative. (Layout fact from the QWERTZ layout itself; how each site
reads keys wasn't checked in their code.)

## What this means for KeyLex

1. **Websites don't fit the config-compiler model.** No site reads its
   shortcuts from a local file. The only per-user settings are inside the
   site's own account settings (Gmail custom shortcuts, GitHub's command
   palette keys), which a compiler can't write.
2. **The realistic route is the planned Chrome extension** (see
   [roadmap.md](../roadmap.md)): a content script that listens on chosen
   sites and translates a KeyLex chord into the site's own key. For
   example, `list.next` on Alt+J becomes the site's `j` on Gmail and
   Jira. Extension shortcuts must include Ctrl or Alt, so the extension's
   own chords are limited; a content script listening to page key events
   isn't. This is a design idea, not tested.
3. **Vocabulary to add** when that happens, because these meanings
   already repeat across sites: `help.shortcuts` (`?`), `search.focus`
   (`/`), `list.next` / `list.prev` (`j`/`k`), `go.section` (`g`+letter),
   `item.new` (`c`), `palette.open` (Ctrl+K). YouTube's `j`/`k` show that
   each site still needs its own translation table, the same as apps.
4. **Respect WCAG 2.1.4.** Anything KeyLex injects into web pages should
   use a modifier by default and be easy to switch off.

## Sources

- GitHub: [Keyboard shortcuts](https://docs.github.com/en/get-started/accessibility/keyboard-shortcuts), [Command palette](https://docs.github.com/en/get-started/accessibility/github-command-palette)
- Gmail: [Keyboard shortcuts for Gmail](https://support.google.com/mail/answer/6594)
- YouTube: [Keyboard shortcuts](https://support.google.com/youtube/answer/7631406)
- Jira Cloud: [Use keyboard shortcuts](https://support.atlassian.com/jira-software-cloud/docs/use-keyboard-shortcuts/)
- Notion: [Keyboard shortcuts](https://www.notion.com/help/keyboard-shortcuts)
- W3C: [Understanding SC 2.1.4 Character Key Shortcuts](https://www.w3.org/WAI/WCAG22/Understanding/character-key-shortcuts.html)
- MDN: [accesskey](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Global_attributes/accesskey)
- Slack's Ctrl+K quick switcher: from [shortcuts.md](shortcuts.md)
