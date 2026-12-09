# Website keyboard shortcuts: usage evidence, design guidance and the history of conventions (as of Dec 2026)

## Q1: Is there quantitative data on how many users use web keyboard shortcuts, and which ones?

### Takeaway
I found no published, measured share of users who use shortcuts in Gmail, GitHub, Linear, Superhuman, Slack, Notion, Figma or Atlassian. What vendors publish is marketing language or design rationale, not telemetry. The academic numbers I found come from desktop-era studies or small lab studies, not from field data on web apps.

### Cited Findings
- Gmail help documents turning shortcuts on under Settings > See all settings > "Keyboard shortcuts on" > Save Changes, and lists `?` "Open keyboard shortcut help", `/` "Search mail", `g` then `i` "Go to Inbox", `j` "Older conversation", `k` "Newer conversation". The current page does not say whether shortcuts are off by default. The fact that you have to turn them on suggests they are off for at least some accounts, but this was not confirmed. — [Google Gmail Help 6594](https://support.google.com/mail/answer/6594?hl=en)
- Superhuman's blog ("How to build a remarkable command palette", Tim Boucher, Oct 12 2021, modified Apr 30 2026) says Cmd+K "brings up Superhuman Command, where you can instantly do any action — and also learn the shortcut for next time". The post gives no adoption or usage numbers. The only figures in it are implementation parameters (a fuzzy-match threshold of 0.0015, 5 visible commands). — [Superhuman blog](https://blog.superhuman.com/how-to-build-a-remarkable-command-palette/)
- Discourse Meta ran a community poll "Do you use keyboard shortcuts?" (started Feb 28 2025). When fetched it showed "0 voters", so it contains no usable data. — [meta.discourse.org](https://meta.discourse.org/t/do-you-use-keyboard-shortcuts/355021)
- Lab data (not field data): Setlur & Watson, "ShoCons: Effective Display of Shortcuts in Icon Toolbars", CHIRA 2019, pp. 229–234, DOI 10.5220/0008494502290234. With 18 participants, the proportion of operations performed by shortcut ("achievement") was 51% overall. The paper cites Lane et al. 2005 and Grossman et al. 2007 only qualitatively: shortcuts have "no visual representation", and users do not move to shortcuts as they gain expertise. — [SciTePress PDF](https://www.scitepress.org/Papers/2019/84945/84945.pdf)
- Foundational desktop study, often cited for low shortcut adoption: Lane, D. M., Napier, H. A., Peres, S. C., & Sándor, A. (2005). "Hidden costs of graphical user interfaces: Failure to make the transition from menus and icon toolbars to keyboard shortcuts." *International Journal of Human-Computer Interaction*, 18(2), 133–144. The abstract and numbers could not be retrieved. — [researchr](https://researchr.org/publication/LaneNPS05)
- Beattie, Yeh, Cockburn & Gutwin, "Comparing Chords, Hotkeys, and Toolbars for Mobile Command Selection", Graphics Interface (GI '26). Its background section says prior desktop studies found hotkeys "substantially faster" than GUI controls (citing Card et al. and Lane et al. 2005). It also says toolbars "provide visual guidance rather than requiring memory retrieval". The paper has no web-app or command-palette usage statistics. — [GI 2026 PDF](https://cs.uwaterloo.ca/~dvogel/gi2026/papers/1026b.pdf)
- Search turned up further academic leads that I did not fetch or verify: Grossman, Dragicevic & Balakrishnan, "Strategies for accelerating on-line learning of hotkeys", CHI 2007 ([PDF](https://www.dgp.toronto.edu/~ravin/papers/chi2007_learninghotkeys.pdf)); Lewis et al. 2020 CHI paper on keymaps/shortcut learning ([PDF](https://gregdeon.github.io/files/lewis-2020-CHI-keymap.pdf)); Hendy et al., "Graphically Enhanced Keyboard Accelerators for GUIs", GI 2010 ([PDF](https://www.cs.ubc.ca/~joanna/papers/GI2010_Hendy.pdf)); "Investigating Performance and Usage of Input Methods for Soft Keyboard Hotkeys" ([arXiv 2005.13950](https://arxiv.org/pdf/2005.13950)); and a University of Michigan EECS593 student project ([PDF](https://melodell.github.io/papers/EECS593_HCI_Fall_2023_Group_19.pdf)). The report writer should treat these as leads, not as verified findings.
- Vendor blog posts on choosing shortcuts (CommandBar/Command AI, "Selecting keyboard shortcuts for your app", Sep 16 2022; Knock, "How to design great keyboard shortcuts"; Linear changelog 2021-03-25 "keyboard shortcuts help") showed up in search. I did not fetch them, and the search snippets showed no usage percentages. — [CommandBar](https://www.commandbar.com/blog/selecting-keyboard-shortcuts-for-your-app), [Knock](https://knock.app/blog/how-to-design-great-keyboard-shortcuts), [Linear changelog](https://linear.app/changelog/2021-03-25-keyboard-shortcuts-help)

### Inferences
- What vendors say about being "keyboard-first" (Superhuman, Linear) is product positioning. I found no telemetry showing what share of their users actually use shortcuts or the palette.
- The evidence base is mostly desktop HCI research. Its consistent finding is that many experienced users keep using menus and toolbars instead of shortcuts. Carrying that over to web apps is reasonable but has not been measured.
- Web apps that make shortcuts opt-in, as Gmail appears to, are probably used with shortcuts by a minority. I found no published figure for this.

### Gaps
- I found no published measured percentages from Google/Gmail, GitHub, Linear, Superhuman, Slack, Notion, Figma or Atlassian, and none for command-palette open rates. If such numbers exist, they are probably in conference talks or podcasts I could not locate.
- I could not confirm Gmail's default on/off state from the current help page, or find the original 2004/2005 Gmail shortcut announcement.
- I did not retrieve the specific numbers from Lane et al. 2005 (abstract not accessible).
- I found no academic study that specifically measures command-palette use in web apps.

## Q2: What do authoritative guidelines recommend?

### Takeaway
The sources agree on these points. Shortcuts add to normal navigation and never replace it. Don't override browser, OS or assistive-technology shortcuts. Reserve shortcuts for frequent actions and keep the set small. Show shortcuts in menus and tooltips and offer a cheat sheet. Expose them to assistive technology with `aria-keyshortcuts`. Single-character shortcuts must be possible to turn off or remap, or be active only on focus (WCAG 2.1.4).

### Cited Findings
**W3C WAI-ARIA Authoring Practices, "Developing a Keyboard Interface" > Keyboard Shortcuts**
- "keyboard shortcuts enhance, not replace, standard keyboard access". "Do not use keyboard shortcuts as a substitute for access via navigation", because navigation makes functions discoverable, documentation alone is not enough, and some devices cannot support shortcuts. — [W3C APG](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/)
- A shortcut can move focus (navigation), activate a command without moving focus, or do both. Too many shortcuts "create cognitive load that make the most useful ones more difficult to remember." — [W3C APG](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/)
- When assigning keys, consider mnemonics (Ctrl+S for Save), localization, and copying familiar desktop and browser conventions. — [W3C APG](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/)
- Combinations to avoid:
  - OS: modifier + Tab/Enter/Space/Escape, Meta + any single key, Alt + function keys, and common functions such as zoom and copy/paste.
  - Assistive technology: Caps Lock, Insert or Scroll Lock + other keys, and on macOS Control+Option + other keys.
  - Browser: address bar, notification bar, refresh, bookmarks/history and find.
  - The APG adds that "it is almost impossible to be certain conflicts do not exist". — [W3C APG](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/)
- Overriding a browser shortcut on purpose is acceptable only if all of these hold: the app function is similar to the browser function, users often need the app function, users rarely need the browser function, and there is another way to reach the browser function. Several APG subsections (including exposing and documenting shortcuts) are still marked "to be written". — [W3C APG](https://www.w3.org/WAI/ARIA/apg/practices/keyboard-interface/)

**WCAG 2.1/2.2 SC 2.1.4 Character Key Shortcuts (Level A)**
- Purpose: "reduce accidental activation of keyboard shortcuts". A shortcut that uses only printable characters must meet at least one of three conditions:
  - Turn off: "A mechanism is available to turn the shortcut off."
  - Remap: it can be remapped to include a non-printable key such as Ctrl or Alt.
  - Active only on focus: it works only while its component has focus. — [W3C Understanding 2.1.4](https://www.w3.org/WAI/WCAG22/Understanding/character-key-shortcuts.html)
- Rationale: speech-input software that is not context-aware turns spoken words into key presses and can trigger single-key shortcuts. Keyboard users with dexterity problems hit single keys by accident. Sufficient technique: G217 (mechanism to remap or turn off). Failure: F99. — [W3C Understanding 2.1.4](https://www.w3.org/WAI/WCAG22/Understanding/character-key-shortcuts.html)
- There is a WCAG 3 draft outcome page, "custom keys documented". It showed up in search and was not fetched. — [W3C WCAG3](https://www.w3.org/WAI/WCAG3/informative/input-operation/keyboard-interface-input/custom-keys-documented/)

**MDN, `aria-keyshortcuts`**
- The attribute exposes implemented shortcuts to assistive technology. It "has no effect on the functionality of the page; the keyboard behavior must be added via JavaScript."
- Don't create shortcuts "already being used by the browser, assistive technology, or operating system, unless they are used for the same thing" (example: Control+P = print). "Avoid single letter keyboard shortcuts and common screen reader keyboard shortcuts."
- Shortcuts should be "visible to sighted users and made available to assistive technology", shown "in menus and tooltips", and gathered in a cheat-sheet dialog for complex apps.
- Syntax: modifiers first (Alt, Control, Shift, Meta, AltGraph), describe the physical key (e.g. "Shift+2", not "@"), and plan for layouts where punctuation or numbers need modifiers (French keyboards).
- MDN advises against `accesskey` for most general-purpose sites. — [MDN](https://developer.mozilla.org/en-US/docs/Web/Accessibility/ARIA/Reference/Attributes/aria-keyshortcuts)

**Nielsen Norman Group, "UI Accelerators" (Rachel Krause & Aurora Harley, Oct 18 2024)**
- Accelerators are "additional, alternate ways to accomplish a task" that "others can ignore completely". They should be "readily available, yet easy to ignore".
- Discoverability: reveal them gradually, show contextual hints after a user does an action the slow way, and keep the cheat sheet in Help as a last resort.
- Show shortcuts inline, right-aligned in menus. Tooltips help too, but "hover actions won't work for users who do not use a mouse".
- Don't override copy, paste, select all or print. Focus on frequently repeated actions, give feedback, and offer undo. Keep shortcuts consistent across web, mobile and desktop. — [NN/g](https://www.nngroup.com/articles/ui-accelerators/)

**Apple HIG, Keyboards (native platform guidance; useful for web apps whose users are on Mac)**
- "Respect standard keyboard shortcuts". "Don't repurpose standard keyboard shortcuts for custom actions" unless the standard action makes no sense in the app (example: Cmd+I repurposed for Get Info in an app without text editing). — [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/keyboards)
- "Define custom keyboard shortcuts for only the most frequently used app-specific commands". Too many "can make your app seem difficult to learn." — [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/keyboards)
- Modifiers: prefer Command as the primary modifier, use Shift as a secondary one, use Option sparingly, and avoid Control (the system uses it). Avoid extra modifiers with non-alphabetic characters because of international layouts (on French keyboards Option-5 produces "{"). List modifiers in the order Control, Option, Shift, Command. Don't add a modifier to an existing shortcut for an unrelated command (Shift-Cmd-Z must stay undo-related). The page last changed June 9 2025. — [Apple HIG](https://developer.apple.com/design/human-interface-guidelines/keyboards)

**UK government design guidance**
- Home Office Design System, "Character key shortcuts": "Single character key shortcuts can lead to errors" from mis-keys or speech-to-text. "It is far better to have character key shortcuts that combine two or more key presses". Remap existing single-key shortcuts, or disable them "if they do not bring value". — [Home Office design manual](https://design.homeoffice.gov.uk/accessibility/interactivity/keyboard/character-key-shortcuts)
- Related UK public-sector pages showed up in search but were not fetched: DfE accessibility "operable" guidance ([education.gov.uk](https://design.education.gov.uk/accessibility/understanding-wcag/operable)) and the NZ government "custom keyboard interaction" guidance ([govtnz](https://govtnz.github.io/web-a11y-guidance/ka/accessible-ux-best-practices/keyboard-a11y/keyboard-operability/custom-keyboard-interaction.html)). The history of the old UK government access-key standard is covered in [hobo-web](https://hobo-web.co.uk/uk-gov-access-keys) (not fetched).

### Inferences
- The guidelines disagree on one point. The accessibility sources (WCAG 2.1.4, MDN, Home Office) discourage single-letter shortcuts or require them to be switchable. The de facto power-user conventions (`j`/`k`, `?`, `/`, `g i`) are all single printable characters. Gmail's approach meets WCAG 2.1.4 through the "turn off" option: there is an on/off setting, and since 2017 custom remapping as well.
- Cmd/Ctrl+K for palettes conflicts with browser shortcuts: in Chrome and Firefox Ctrl+K focuses the search/address bar. The APG's "intentional conflict" test is the framework that applies here. (The Ctrl+K browser binding is my own knowledge and was not verified in a source this session.)

### Gaps
- I did not retrieve guidance pages from GOV.UK Design System (design-system.service.gov.uk) or USWDS on keyboard shortcuts. Neither appears to have a dedicated shortcuts pattern; only the Home Office and DfE manuals came up.
- I did not retrieve Material Design 3 or Microsoft Fluent 2 keyboard-shortcut guidance. Search returned only the legacy Win32 UX guide ([learn.microsoft.com inter-keyboard](https://learn.microsoft.com/en-ie/Windows/Win32/uxguide/inter-keyboard)), which was not fetched.
- I found no NN/g article specifically on command palettes. Only the general "UI Accelerators" article was confirmed.

## Q3: Academic work on shortcut discoverability (command palettes, hint overlays, keyboard vs pointing)

### Takeaway
There is solid desktop research on getting people to adopt hotkeys: visual hints, showing shortcuts on icons, and costs or nudges for using menus. I found no peer-reviewed study of command palettes in web apps or of `?`-style help overlays.

### Cited Findings
- ShoCons (Setlur & Watson, CHIRA 2019, DOI 10.5220/0008494502290234) embeds shortcut labels into toolbar icons. In a study with 18 participants, 51% of operations were done by shortcut. — [SciTePress](https://www.scitepress.org/Papers/2019/84945/84945.pdf)
- Beattie et al., GI 2026: in mobile command selection, hotkeys and chords depend on memory retrieval while toolbars give visual guidance. A three-layer toolbar was slowest because of navigation cost. The paper cites hotkey-promotion work (IconHK, ExposeHK). — [GI 2026 PDF](https://cs.uwaterloo.ca/~dvogel/gi2026/papers/1026b.pdf)
- Leads that were not verified: Grossman et al. CHI 2007 on hotkey learning strategies ([PDF](https://www.dgp.toronto.edu/~ravin/papers/chi2007_learninghotkeys.pdf)); Hendy et al. GI 2010 on graphically enhanced accelerators ([PDF](https://www.cs.ubc.ca/~joanna/papers/GI2010_Hendy.pdf)); Lewis et al. CHI 2020 on keymaps ([PDF](https://gregdeon.github.io/files/lewis-2020-CHI-keymap.pdf)).

### Inferences
- The academic consensus I saw (that shortcuts are faster but have to be recalled from memory, so adoption needs visual cues) supports the NN/g and MDN advice to show shortcuts in menus, tooltips and palettes. This is also why Superhuman shows the shortcut inside the palette.

### Gaps
- I found no peer-reviewed web-specific study of command-palette adoption, `?` overlay effectiveness, or Fitts'-law comparisons of keyboard and mouse in web interfaces.

## Q4: History and origin of the j/k, ?, /, g-prefix and Cmd+K conventions

### Takeaway
`j`/`k`, `/` and `?` come from vi (Bill Joy, 1976, ADM-3A terminal) and reached the web through Gmail and then Google Reader, Twitter and Tumblr. In Gmail, `?` became the shortcut-help key. Compose/reply/forward letters (c/r/f) trace back to command-line mail clients. The command palette is credited to Sublime Text. Cmd+K as a palette key was popularised by Slack and Superhuman, but I could not find a primary source for who did it first.

### Cited Findings
- Bill Joy wrote vi in 1976 on an ADM-3A terminal whose h/j/k/l keys carried arrow markings. Gmail's j/k are "either conscious nods to vi" or "unconscious ports". In vi, `/` searches and `?` searches backward. In Gmail, `/` focuses search and `?` opens the cheat sheet. Gmail also uses `g i` (inbox) and `g d` (drafts) go-to sequences. Compose/reply/forward trace to the 1979 MH system (`comp`, `repl`, `forw`), with Elm using r/f and Pine (1992) using `c` for compose. Gmail introduced custom (remappable) shortcuts as a Labs feature around 2017, and Mutt (1995) was an early remappable client. — [Buttondown blog, Ryan Farley, "Gmail's shortcuts come from a 1976 keyboard layout", Jun 26 2025](https://buttondown.com/blog/gmail-shortcuts-history)
- Digital Inspiration (Amit Agarwal, Feb 1 2012): j/k came from vi via Unix-rooted developers to Gmail, Google Reader, Twitter and Tumblr. — [labnol.org](https://labnol.org/internet/j-k-keyboard-shortcuts/20779)
- Official Gmail Blog tip "Read your mail without touching..." (Oct 2008) showed up as a primary Google source on Gmail shortcuts. It was not fetched. — [gmail.googleblog.com 2008/10](https://gmail.googleblog.com/2008/10/tip-read-your-mail-without-touching.html)
- Command palette history (Capiche/Matthew Guay, undated): it credits Sublime Text with introducing the command palette, described as "a single shortcut to invoke the palette, a fuzzy matcher to find commands". Precursors listed: 2004 Google desktop search, and in 2007 Excel Formula AutoComplete, Visual Studio file search and OS X Leopard Help Menu search. It does not mention Spotlight, Alfred, Slack or Superhuman. — [Capiche](https://capiche.com/e/consumer-dev-tools-command-palette)
- The Superhuman blog names Sublime Text, Alfred, Figma, VS Code, Slack, Linear and Vimcal as examples of palettes and binds Cmd+K both to open and to close the palette. — [Superhuman blog](https://blog.superhuman.com/how-to-build-a-remarkable-command-palette/)
- Possibly useful sources that were not fetched: "Why do Sublime Text and VS Code use Ctrl-Shift-P instead of Ctrl-K" ([digitalseams](https://digitalseams.com/blog/why-do-sublime-text-and-vs-code-use-ctrl-shift-p-for-the-command-bar)), Command AI "Command palette past, present and future" ([command.ai](https://command.ai/blog/command-palette-past-present-and-future)), Maggie Appleton "Command bar" ([maggieappleton.com](https://maggieappleton.com/command-bar)), Lea Verou "On web apps and their keyboard shortcuts" (2011) ([lea.verou.me](https://lea.verou.me/2011/12/on-web-apps-and-their-keyboard-shortcuts/)), Scott Hanselman "The web is the new terminal" ([hanselman.com](https://www.hanselman.com/blog/the-web-is-the-new-terminal-are-you-using-the-webs-keyboard-shortcuts-and-hotkeys)).

### Inferences
- The `?` = help convention looks like a Gmail reinterpretation of vi's `?` (backward search), not a direct vi carry-over. The g-prefix "go to" pattern is documented in Gmail and later copied (GitHub, Linear). I did not confirm these later adopters in this session.

### Gaps
- I did not retrieve the original Gmail (2004/2005) or Google Reader (2006/2007) announcements that introduced shortcuts, or a dated primary source for who introduced the `g` prefix.
- I did not find a primary source establishing when Slack (Cmd+K quick switcher) or Superhuman first used Cmd+K, or which came first. Spotlight's (2005) and Alfred's influence on the Cmd+K palette is asserted in commentary but was not verified here.
