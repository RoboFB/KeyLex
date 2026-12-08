# Keyboard shortcuts of major social, media, messaging and reference websites (Dec 2026)

Verification status, which matters for the report writer: the fetch service could not reach many official help pages during this session. help.x.com, reddithelp, facebook.com/help (robots), faq.whatsapp.com (robots), help.twitch.tv, docs.joinmastodon.org, GitHub (rate limit), and mediawiki.org Manual:Access_keys all failed, and the proxy blocked direct curl. VERIFIED below means the page content was actually fetched in this session. Items marked UNVERIFIED come from the researcher's prior knowledge (cutoff mid-2026). They are listed only in the Gaps sections, with the official URL to check, and must not be presented as confirmed.

## Q1: j/k timeline navigation and single-key conventions (X, Reddit, Mastodon, Bluesky, Facebook)

### Takeaway
No official page for X, Reddit, Mastodon, Facebook or Bluesky could be fetched, so none of their keys are verified in this session. From prior knowledge, X, old Reddit (RES-style built-in), Mastodon and Facebook (newer UI) all use the j/k convention: j = next item, k = previous item, ? = show list. Bluesky had no official documented shortcut set as of the last check. Every result for it was third-party browser extensions.

### Cited Findings
- Bluesky: a search for "Bluesky keyboard shortcuts web app" returned only third-party extensions ("Bluesky Shortcuts" Firefox add-on, "bsky-shortcuts" Chrome extension, "Bluesky Keyboard Shortcuts" add-on). This suggests that official keyboard navigation is missing or not documented — [Firefox add-on](https://addons.mozilla.org/addon/bluesky-shortcuts/); [Chrome Web Store bsky-shortcuts](https://chromewebstore.google.com/detail/bsky-shortcuts/cimigenihbmedhakgecdgbjgmplfjkjj); [Bluesky Keyboard Shortcuts add-on](https://addons.mozilla.org/firefox/addon/bluesky-keyboard-shortcuts)
- X/Twitter: a search for the help.x.com shortcut page returned only third-party write-ups (martech.zone, VentureBeat, pie-menu.com, brit.co). The official page did not load — [pie-menu.com X shortcuts](https://pie-menu.com/shortcuts/x); [VentureBeat](https://venturebeat.com/technology/how-to-use-twitter-with-keyboard-shortcuts)

### Inferences
- The j/k convention, ? for help and g+letter "go to" chords are a de facto standard shared by X, Mastodon, Facebook and Gmail-derived UIs. Bluesky relies on extensions, which means the conventions it gets there come from the community.

### Gaps
UNVERIFIED (prior knowledge, needs checking against the official URLs):
- **X** ([help.x.com/en/using-x/x-keyboard-shortcuts](https://help.x.com/en/using-x/x-keyboard-shortcuts)):
  - Actions: ? show list, j/k next/previous post, Space/Shift+Space page down/up, . load new posts, l like, r reply, t repost, s share, b bookmark, u mute account, x block, Enter open post details, o expand photo, i open messages, / search, Ctrl/Cmd+Enter send post, n new post, m new DM.
  - Navigation chords: g h Home, g e Explore, g n Notifications, g r Mentions, g p Profile, g f Drafts, g t Scheduled, g l Likes, g i Lists, g m Messages, g g Grok, g s Settings, g b Bookmarks, g u go to user.
  - Video: k/Space play/pause, m mute (in media).
  - There is no documented user setting to turn shortcuts off.
- **Reddit (new, sh.reddit.com/www)** ([reddithelp article "What are the keyboard shortcuts?"](https://support.reddithelp.com/hc/en-us/articles/205243365)):
  - Actions: j/k next/previous post, a upvote, z downvote, Enter or o open, x expand, c comment, s save, h hide, Shift+? list, n/p next/previous comment (comment view), l/Shift+l permalink.
  - New Reddit has a "Use keyboard shortcuts" toggle (historically in Settings > Account/Feed). Its current location is unverified.
  - **Old Reddit** has no native shortcuts beyond what Reddit Enhancement Suite (RES, third party, in maintenance mode since 2021-2023) provides (j/k, a/z, Enter, x, ?).
- **Mastodon web** ([docs.joinmastodon.org/client/keyboard or the in-app "Keyboard shortcuts" page at /keyboard-shortcuts](https://docs.joinmastodon.org)):
  - Actions: ? or h help, j/k or Down/Up move in list, r reply, m mention author, p open author profile, f or s favourite, b boost, d bookmark, Enter or o open post, e open media, x show/hide CW text, h toggle media visibility, n compose, Alt+n start brand new post, Alt+x/Shift+x toggle CW.
  - Focus: / or s search, 1-9 focus column (advanced UI), Backspace back, Esc unfocus, Ctrl+Enter or Cmd+Enter publish.
  - Go-to chords: g h home, g n notifications, g l local, g t federated, g d DMs, g s starred/favourites, g f favourites, g p pinned, g u own profile, g b blocked, g m muted, g r follow requests.
  - No toggle to disable is known.
- **Facebook** ([facebook.com/help/156151771119453](https://www.facebook.com/help/156151771119453)): Shift+? opens the list, and keyboard shortcuts can be turned off from that dialog ("Use single-character shortcuts" toggle).
  - Actions: j/k scroll between posts, p new post, l like/unlike, c comment, s share, o open attachment, Enter "see more", / search, q search Messenger contacts, ? help, Shift+Up/Down etc. Also access keys: Alt+number (Chrome) or Alt+Shift+number (Firefox): 0 help, 1 Home, 2 timeline, 3 friends, 4 inbox, 5 notifications, 6 settings, 7 activity log, 8 about, 9 terms, m new message.
  - Whether the access keys still exist in the 2026 UI is unverified.
- **Instagram web, Threads, LinkedIn:** no official shortcut documentation known. LinkedIn has an accessibility help page and some keyboard navigation, but no public single-key list was confirmed. This is unverified.

## Q2: Video players: shared and differing keys (YouTube, Netflix, Twitch, Prime Video, Disney+)

### Takeaway
YouTube has the richest documented set: k/Space, j/l ±10 s, arrows ±5 s, f, m, c, 0-9, , . frame step, < > speed, Shift+N/P, i miniplayer, and Shift+? for the list. Netflix's official set is minimal: Space/Enter, F, Esc, arrows ±10 s, M, S skip intro, and no j/k/l. The shared "lingua franca" is Space, F, M, Esc and arrows. Differences: YouTube's arrows seek 5 s versus Netflix's 10 s, YouTube uses k/j/l, captions are c on YouTube only, and Netflix has S for skip intro.

### Cited Findings
- **YouTube** (official) shows the shortcut list via profile picture > Keyboard shortcuts, or SHIFT+?. On the new UI you click the player first — [YouTube Help 7631406](https://support.google.com/youtube/answer/7631406?hl=en)
  - Playback: Space play/pause (when the seek bar is selected), k play/pause, m mute.
  - Seeking: Left/Right arrow seek ±5 s, j back 10 s, l forward 10 s, Ctrl+Left/Right (Win) or Option+Left/Right (Mac) previous/next chapter, 1-9 jump to 10-90 %, 0 start, Home/End start/end.
  - While paused: . next frame, , previous frame.
  - Other keys: > / < speed up/down, Up/Down volume ±5 %, / search box, f fullscreen (Esc exits), c captions on/off, Shift+N next video, Shift+P previous video (playlists only), i Miniplayer — [YouTube Help](https://support.google.com/youtube/answer/7631406?hl=en)
- **Netflix** (official, for computers): Enter or Space play/pause (Space also in the Windows 10/11 app), F full screen, Esc exit full screen, Left arrow rewind 10 s, Right arrow forward 10 s, Up/Down volume, M mute, S skip intro — [Netflix Help 24855](https://help.netflix.com/en/node/24855)
- **Twitch:** the official help page (help.twitch.tv) failed to load. A search for Twitch player shortcuts returned only third-party cheat sheets (maketecheasier, techlomedia) and extensions such as "Twitch Player Controls" and "BetterTwitchControls", which add shortcuts the native player lacks — [maketecheasier Twitch cheatsheet](https://maketecheasier.com/cheatsheet/twitch-keyboard-shortcuts/); [Twitch Player Controls add-on](https://addons.mozilla.org/firefox/addon/twitch-player-controls/); [BetterTwitchControls](https://chromewebstore.google.com/detail/bettertwitchcontrols/mcpifgdjiogonomoebejpifgmioodfag)

### Inferences
- Extensions exist to add seeking and speed keys to Twitch. That suggests Twitch's native set is limited compared with YouTube's (community signal, not official).
- Common subset to rely on across services: Space (play/pause), F (fullscreen), M (mute), Esc (exit fullscreen), Left/Right (seek; 5 s on YouTube, 10 s on Netflix), Up/Down (volume).

### Gaps
- UNVERIFIED **Twitch** ([help.twitch.tv "Keyboard Shortcuts"](https://help.twitch.tv/s/article/keyboard-shortcuts)):
  - Player: Space or k play/pause, m mute, f fullscreen, Alt+t theatre mode, Alt+x clip, Up/Down volume.
  - Chat: Up arrow recalls the last chat message, Tab completes emote/username, and the chat pause key is configurable (scroll/hover/Alt etc.) in chat settings.
  - VOD only: arrow seek.
- UNVERIFIED **Prime Video** (no official public shortcut page known): Space play/pause, F fullscreen, Esc exit, Left/Right ±10 s, Up/Down volume, M mute (community sources).
- UNVERIFIED **Disney+** (no official shortcut page found; community-reported): Space play/pause, F fullscreen, Left/Right ±10 s, M mute, Up/Down volume.
- No search was done for **SoundCloud**. UNVERIFIED: SoundCloud shows a list with h, and its keys are Space play/pause, Shift+Left/Right previous/next track, Shift+Up/Down volume, m mute, l like, r repost, 0-9 seek, p go to playing track, s search, and keyboard chords g s stream, g l likes, g p profile. In-app the help list is under "Keyboard shortcuts".

## Q3: Messaging apps: quick switcher, channel navigation, mark-read

### Takeaway
Ctrl/Cmd+K quick switcher is a de facto standard across Discord (official, verified) and Slack (official pages exist, not fetched). Discord and ChatGPT both use Ctrl/Cmd+/ for the shortcut list. Spotify reuses Ctrl/Cmd+K, but for search.

### Cited Findings
- **Discord** (official blog), CTRL/CMD = Ctrl on Windows, Cmd on Mac — [Discord blog: keyboard shortcuts and custom keybinds](https://discord.com/blog/how-to-use-keyboard-shortcuts-on-discord-create-custom-keybinds)
  - Shortcut list: CTRL/CMD+/ shows the full in-app list.
  - Navigation: CTRL/CMD+K Quick Switcher. Its prefixes are @ users, # text channels, ! voice channels, * servers.
  - Text chat: CTRL/CMD+E emoji picker, CTRL/CMD+S stickers, CTRL/CMD+G GIFs, CTRL/CMD+Shift+U attach file, Up arrow edits your last message. After Tab plus arrows select a message: E or Up edit, + react, Backspace delete, R reply, P pin, F forward.
  - Voice: CTRL/CMD+Shift+M mute, CTRL/CMD+Shift+D deafen, CTRL/CMD+Return answer call, Esc decline, Ctrl+' call the current DM, CTRL/CMD+Shift+Alt/Opt+V jump back to call, CTRL/CMD+Shift+B Soundboard.
  - Custom keybinds live in User Settings > Keybinds (push-to-talk, toggle mute/deafen, streamer mode, navigate back/forward, etc.).
  - Scope: desktop-app shortcuts can work when Discord isn't focused, but web-app shortcuts work only while the browser is focused.
- Discord also has an official help-center article "Discord Commands, Shortcuts and Navigation Guide" (article 31232432266647). It was not fetched — [Discord Support](https://support.discord.com/hc/de/articles/31232432266647-Discord-Commands-Shortcuts-and-Navigation-Guide)
- **Slack** official pages: "Slack keyboard shortcuts" (article 201374536) and "Navigate Slack with your keyboard" (article 115003340723). Both exist but were not fetched — [Slack keyboard shortcuts](https://slack.com/intl/en-sg/help/articles/201374536-Slack-keyboard-shortcuts); [Navigate Slack with your keyboard](https://slack.com/help/articles/115003340723)
- **Spotify** (official; the page says the shortcuts apply to "the desktop app or the web player" but doesn't separate them): Ctrl/Cmd+K search, Space play/pause, Ctrl/Cmd+, preferences. The list opens via Ctrl/Cmd+/ or Ctrl/Cmd+? (also listed: Shift+\ and Shift+?). There are many Alt+Shift+letter "go to" shortcuts: Alt+Shift+H Home, Alt+Shift+Q Queue, Alt+Shift+S Liked Songs, Alt+Shift+J Now Playing, Alt+Shift+L toggle library sidebar, Alt+Shift+R toggle Now Playing sidebar, Alt+Shift+B like. The page also lists Alt+S (Mac) / Ctrl+S (Win) shuffle and Alt+R (Mac) / Ctrl+R (Win) repeat. The page calls the list non-exhaustive — [Spotify Support: keyboard shortcuts](https://support.spotify.com/us/article/keyboard-shortcuts/)
  - CAUTION: the fetched summary also listed bare arrow keys for previous/next/add-to-library/queue. That conflicts with long-standing Spotify docs (Ctrl+Left/Right previous/next, Ctrl+Up/Down volume on Windows). The arrow rows should be treated as a likely extraction error, so re-check on the page.
- **ChatGPT** (secondary source, Tom's Guide, Oct 2026 copy; no official OpenAI page fetched): Ctrl/Cmd+/ opens the shortcuts menu, Ctrl+Shift+O new chat, Ctrl+Shift+S toggle sidebar, Shift+Esc focus input, and Up arrow in an empty input recalls the previous prompt (Mac variants not given by the article; the Cmd equivalents are presumably Cmd+Shift+O etc.) — [Tom's Guide](https://www.tomsguide.com/ai/these-4-chatgpt-keyboard-shortcuts-will-change-how-you-write)

### Inferences
- Ctrl/Cmd+K (switcher or search) and Ctrl/Cmd+/ (show shortcuts) work as the "chat app" convention (Discord, Slack, ChatGPT, Spotify). This differs from the "feed app" convention of j/k plus ?.
- The Discord web client loses the global (background) keybinds that the desktop app has.

### Gaps
- UNVERIFIED **Slack** (check the two Slack URLs above):
  - Navigation: Ctrl/Cmd+K quick switcher (also Ctrl/Cmd+T), Alt+Up/Down previous/next channel or DM (Option on Mac), Alt+Shift+Up/Down previous/next unread, Ctrl/Cmd+Shift+A all unreads, Ctrl/Cmd+Shift+K DMs, Ctrl/Cmd+Shift+T threads, Ctrl/Cmd+[ / ] history back/forward.
  - Reading and editing: Esc marks the current channel read, Shift+Esc marks all read, Alt+click marks a message unread, Up arrow edits the last message.
  - Ctrl/Cmd+/ shows the list.
- UNVERIFIED **WhatsApp Web** ([faq.whatsapp.com](https://faq.whatsapp.com), blocked by robots; the in-app list is under Menu > Keyboard shortcuts, or Ctrl+Alt+/ on Web):
  - Chats: Ctrl+Alt+N new chat, Ctrl+Alt+Shift+N new group, Ctrl+Alt+Shift+U mark unread, Ctrl+Alt+Shift+M mute, Ctrl+Alt+E archive, Ctrl+Alt+Shift+P pin, Ctrl+Alt+Backspace delete chat.
  - Navigation and search: Ctrl+Alt+/ search, Ctrl+Alt+Shift+F search in chat, Ctrl+Alt+Tab / Ctrl+Alt+Shift+Tab next/previous chat, Ctrl+Alt+P profile, Ctrl+Alt+, settings.
  - On Mac, Ctrl+Alt becomes Cmd+Ctrl (web).
  - The Ctrl+Alt base exists because plain Ctrl combos conflict with browser shortcuts. Ctrl+Alt equals AltGr on German/European layouts, which is a known AltGr collision risk (e.g. Ctrl+Alt+/ vs AltGr characters). Community-reported, not officially documented.
- UNVERIFIED **Telegram Web** (telegram.org has no maintained Web-K/Web-A shortcut page): Ctrl+F or Esc+search, Alt+Up/Down or Ctrl+Tab previous/next chat, Up arrow edit last message, Ctrl+Up/Down reply navigation (Web A), Esc close chat. The Desktop app's list lives in the "Telegram Desktop" GitHub wiki (Ctrl+K, Ctrl+J etc. for formatting).
- UNVERIFIED **Signal Desktop** (support.signal.org "Keyboard shortcuts"; the in-app list opens with Ctrl/Cmd+/): Ctrl/Cmd+N new message, Ctrl/Cmd+F search, Alt+Up/Down or Ctrl+Tab previous/next chat, Alt+Shift+Up/Down previous/next unread, Ctrl/Cmd+Shift+M mark/toggle unread, Ctrl/Cmd+Shift+A archive, Ctrl/Cmd+Shift+P/E/X/U formatting, Esc close.
- UNVERIFIED **Messenger web** (messenger.com): Ctrl/Cmd+Alt+/ search?, Ctrl/Cmd+N new message, Ctrl/Cmd+Shift+[ / ] previous/next conversation (from the Messenger desktop app). Unconfirmed, low confidence.
- UNVERIFIED **Claude.ai**: Ctrl/Cmd+K new chat or search, Ctrl/Cmd+Shift+O new chat, Ctrl/Cmd+/ shortcuts list, Ctrl/Cmd+. or Esc stop generation(?), Shift+Enter newline. Not verified; check support.anthropic.com. Low confidence.
- UNVERIFIED **Google Translate web**: Ctrl+Shift+S swap languages, Ctrl+Shift+K virtual keyboard, Ctrl+Shift+F/E... An official list appears in-product (Ctrl+/). **DeepL web**: Ctrl+Enter or automatic translate, Ctrl+C+C system hotkey belongs to the DeepL desktop app only. Neither was verified.
- UNVERIFIED **Amazon**: no official keyboard shortcut set. Amazon uses standard accessible navigation plus a "Skip to main content" link.

## Q4: Wikipedia/MediaWiki accesskey model

### Takeaway
MediaWiki uses HTML accesskey, so the browser supplies the modifier, not the site. Chrome/Edge (Chromium) on Windows: Alt or Alt+Shift (some keys need one specific variant). Firefox Win/Linux: Alt+Shift. macOS in all browsers: Control+Option. Wikipedia discourages access keys because of screen-reader conflicts, and it offers no native way to remap or disable them (an ATAG customization request is tracked in Bugzilla/Phabricator).

### Cited Findings
- Modifier per browser:
  - Chrome / Opera 15+: Windows and Chrome OS Alt, Alt+Shift, or Alt+Ctrl+Shift. Linux Alt+Shift. macOS Control+Option — [Wikipedia: Keyboard shortcuts](https://en.wikipedia.org/wiki/Wikipedia:Keyboard_shortcuts); [Help:Keyboard shortcuts](https://en.wikipedia.org/wiki/Help:Keyboard_shortcuts)
  - Firefox: Windows/Linux Alt+Shift. macOS Control+Option — same sources.
  - IE/Edge (Windows): Alt, sometimes followed by Enter. Safari: macOS Control+Option, Windows Alt — [Wikipedia: Keyboard shortcuts](https://en.wikipedia.org/wiki/Wikipedia:Keyboard_shortcuts)
  - Opera 12 and older: Shift+Esc, then the key — [Help:Keyboard shortcuts](https://en.wikipedia.org/wiki/Help:Keyboard_shortcuts)
- Key-specific modifier quirk in Chrome: r works with Alt or Alt+Shift, f only with Alt+Shift, and . only with Alt. So the "search" accesskey is Alt+Shift+F in Chrome/Firefox on Windows — [Help:Keyboard shortcuts](https://en.wikipedia.org/wiki/Help:Keyboard_shortcuts)
- Default accesskeys on English Wikipedia (Vector):
  - Site: f search, q special pages, r recent changes, u upload (logged-in), x random article, z Main Page.
  - Personal: . user page, l watchlist, n my talk, y my contributions.
  - Page tools: e edit/view source, v edit with VisualEditor, g Wikidata item, h history, j what links here, k related changes, m move, p printable version, w watch/unwatch, t talk page, * purge (gadget).
  - Talk pages: + new section, c content page.
  - Editing: , focus edit box, b edit summary, i minor edit, p preview, v show changes, s publish, w watch.
  - Admin: d delete, = protect — [Wikipedia: Keyboard shortcuts](https://en.wikipedia.org/wiki/Wikipedia:Keyboard_shortcuts)
- Conflicts and limits:
  - Access keys can collide with screen-reader shortcuts. WCAG 2.0 dropped access keys as a technique, and their use is "discouraged".
  - Some letters are context-dependent (p, v, w).
  - The WikEd gadget blocks access keys in Chrome/Firefox.
  - VisualEditor and the 2017 wikitext editor use a different mechanism (e.g. their own s to publish).
  - There's no built-in way to disable or customize them. Customizable shortcuts (ATAG requirement) are an open request (bugzilla:477) — [Wikipedia: Keyboard shortcuts](https://en.wikipedia.org/wiki/Wikipedia:Keyboard_shortcuts); [Help:Keyboard shortcuts](https://en.wikipedia.org/wiki/Help:Keyboard_shortcuts)

### Inferences
- Alt+Shift+F (search) and Alt+Shift+E (edit) are the portable Windows/Linux recipe for Chrome, Edge and Firefox. Control+Option+F works on Mac.
- On Windows, plain-Alt accesskeys in Chromium can shadow browser menu mnemonics (Alt+F, Alt+E open browser/app menus in some setups). That's why Wikipedia uses keys where Alt+Shift is needed in Chrome. This is an inference from the per-key quirk, not explicitly stated on the page.
- On German keyboards, keys such as . , * + = sit in different places or need Shift. For example, * is Shift++ on DE QWERTZ, which turns Alt+Shift+* into a different chord. Inference only; no source found.

### Gaps
- mediawiki.org "Manual:Access keys" / "Help:Navigation" pages couldn't be fetched (url_not_found). The Edge row was absent from the Help page capture but present (as "IE/Edge: Alt") on the Wikipedia: namespace page.
- MediaWiki also exposes the accesskey in tooltips, e.g. "[alt-shift-f]". The browser-specific label generation (jquery.accessKeyLabel) was not verified in this session.

## Q5: Documented conflicts (typing, screen readers, accesskeys/browser menus, German keyboards)

### Takeaway
The one well-documented conflict class found is accesskeys versus screen readers and browser shortcuts (Wikipedia). Other conflicts are mostly undocumented officially: single-key shortcuts firing in text fields, AltGr = Ctrl+Alt on German layouts colliding with WhatsApp's Ctrl+Alt base, and Spotify's Ctrl+R/Ctrl+S overlapping browser reload/save in the web player.

### Cited Findings
- Wikipedia: accesskeys conflict with screen-reader shortcuts and WCAG 2.0 abandoned them — [Help:Keyboard shortcuts](https://en.wikipedia.org/wiki/Help:Keyboard_shortcuts)
- The YouTube new computer experience requires clicking the video player first for shortcuts to work, a focus-dependent behaviour — [YouTube Help](https://support.google.com/youtube/answer/7631406?hl=en)
- Discord: web-app shortcuts only work when the browser is focused. Desktop-app voice keybinds work globally — [Discord blog](https://discord.com/blog/how-to-use-keyboard-shortcuts-on-discord-create-custom-keybinds)
- Spotify documents Ctrl+S (shuffle) and Ctrl+R (repeat) on Windows. In a browser these collide with Save page / Reload unless the page intercepts them — [Spotify Support](https://support.spotify.com/us/article/keyboard-shortcuts/) (the collision itself is an inference)

### Inferences
- Sites with single-key shortcuts (X, Facebook, Reddit, Mastodon, YouTube, Netflix) suppress them while a text input has focus. Bugs and user complaints occur when focus is lost (e.g. "l" liking a post while typing after a focus change). No official documentation was found in this session.
- Facebook (toggle in the Shift+? dialog) and Reddit (settings toggle) are the main sites believed to offer an off switch. X, Mastodon, YouTube and Netflix offer none. This is UNVERIFIED (see Q1 gaps).
- Screen-reader users: NVDA/JAWS browse mode intercepts single-letter keys (h, k, l, b, e, f, etc.) before the page sees them. Single-key site shortcuts therefore only work in focus/forms mode. This is general accessibility knowledge, not sourced here.

### Gaps
- No official documentation found for X shortcuts firing while typing, German-layout problems on any listed site, or AltGr collisions (WhatsApp, Spotify Alt+Shift chords). These need community sources (Reddit, GitHub issues), which were not retrieved due to tool-call limits.
- Not covered at all: Instagram web, Threads, LinkedIn, Prime Video, Disney+, Amazon, Google Translate, DeepL, Claude.ai official help. Only unverified prior-knowledge entries are given above.
