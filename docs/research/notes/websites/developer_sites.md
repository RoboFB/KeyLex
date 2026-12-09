# Keyboard shortcuts on developer-focused websites (as of December 2026)

Scope note: 18 tool calls. Official docs were fetched for GitHub (3 pages), GitLab, Bitbucket Cloud, VS Code for the Web, AWS console search, the Azure portal, Algolia DocSearch, JupyterLab, the Chrome Keyboard Lock article and the 2012 Stack Exchange blog post. Most fetches came from stored copies dated 2026-10-20 to 2026-12-07. stackoverflow.com/help was blocked for the fetcher, and the Bitbucket URL /use-keyboard-shortcuts/ returned an error; the correct URL is /keyboard-shortcuts/. I did not reach docs for Gitea/Forgejo/Codeberg, Hacker News, MDN, docs.rs, Read the Docs, npm, crates.io, Colab, CodePen/Replit or the GCP console. Those are listed under Gaps, and nothing from memory about them is given as fact.

## Per-site shortcut tables, how to show the list, on/off/customization settings

### Takeaway
GitHub and GitLab have the richest and most closely matching shortcut sets: `?` shows the list, `s` or `/` focuses search, `t` opens the file finder, `y` makes a permalink, `.` opens the web IDE, and `g`+letter navigates. Both let you turn the shortcuts off in user settings. Bitbucket Cloud has a small set with its own conventions (numbers for PR tabs). AWS has a single documented key (Alt+S / Option+S). Azure uses held `G`+key chords and documents no Mac variant.

### Cited Findings

**GitHub (github.com)** — [About keyboard shortcuts](https://docs.github.com/en/get-started/accessibility/keyboard-shortcuts). Mac swaps Ctrl to Cmd and Alt to Option unless stated otherwise.

| Area | Key (Win/Linux) | Key (macOS) | Action |
|---|---|---|---|
| Site-wide | `?` | `?` | Show the shortcuts dialog for the current page |
| Site-wide | `S` or `/` | same | Focus search |
| Site-wide | `G` `N` | same | Go to notifications |
| Site-wide | `Alt`+`↑` | `Option`+`↑` | Focus hovercard; `Esc` closes it |
| Repository | `G` then `C`/`I`/`P`/`A`/`W`/`G`/`S` | same | Code / Issues / Pull requests / Actions / Wiki / Discussions / Security and quality |
| Source browsing | `t` | same | File finder |
| Source browsing | `y` | same | Expand URL to permalink |
| Source browsing | `b` | same | Blame view |
| Source browsing | `l` / `w` | same | Jump to line / switch branch or tag |
| Source browsing | `i` / `a` | same | Show or hide diff comments / annotations |
| Code view (line selected) | `Shift`+`J` | same | Highlight selected line |
| Code view | `Alt`+`Shift`+`C` | `Option`+`Shift`+`C` | Line menu |
| Code view | `Ctrl`+`Enter` | `Cmd`+`Enter` | Highlight symbol and its occurrences |
| Source editing | `.` | same | Open in github.dev in the same tab (sign-in required) |
| Source editing | `>` | same | Open in github.dev in a new tab |
| Source editing | `E` | same | Open file in the Edit tab |
| Editor | `Ctrl`+`Shift`+`F` | `Cmd`+`Option`+`F` | Replace (example of a difference beyond the modifier swap; the editor is CodeMirror-based) |
| Issues list | `C` | same | Create issue |
| Issues list | `Ctrl`+`/` | `Cmd`+`/` | Focus issues search |
| Issues list | `U` / `L` / `M` / `A` / `O` or `Enter` | same | Filter author / labels / milestones / assignee; open issue |
| Issues & PRs | `Q` / `M` / `L` / `A` / `X` | same | Request reviewer / milestone / label / assignee / link issue or PR |
| Issues & PRs | `Ctrl`+`Shift`+`P` | `Cmd`+`Shift`+`P` | Toggle Write/Preview |
| Issues | `Alt`+`Shift`+`C` / `A` / `P` | `Option`+`Shift`+... | Create sub-issue / add existing sub-issue / edit parent |
| PR Files changed | `C` / `T` | same | Commits dropdown / filter changed files |
| PR Files changed | `Ctrl`+`Shift`+`Enter` | `Cmd`+`Shift`+`Enter` | Submit review comment |
| Notifications | `E`, `Shift`+`U`, `Shift`+`I`, `Shift`+`M` | same | Done, unread, read, unsubscribe |
| Projects | `Ctrl`+`F`; `Ctrl`+`Shift`+`\` | Cmd variants | Focus filter; row actions |
| Command palette (search) | `Ctrl`+`K` or `Ctrl`+`Alt`+`K` | `Cmd`+`K` or `Cmd`+`Option`+`K` | Open palette; use the Alt/Option variant while editing Markdown |
| Command palette (command) | `Ctrl`+`Shift`+`K` | `Cmd`+`Shift`+`K` | Open in command mode; `>` inside the palette also switches |

- Show the list: press `?` on any page; the dialog lists that page's shortcuts. — [GitHub docs](https://docs.github.com/en/get-started/accessibility/keyboard-shortcuts)
- All shortcuts are on by default. Under Settings > Accessibility > General, clearing **Character keys** turns off shortcuts that have no modifier key. Modifier shortcuts keep working, and the docs warn that you "may still be able to trigger shortcuts for your web browser." — [Managing accessibility settings](https://docs.github.com/en/account-and-profile/how-tos/account-settings/managing-accessibility-settings)
- Command palette customization: dropdowns under github.com/settings/accessibility set separate keys for search mode and command mode. A custom key both opens and closes the palette. GitHub says the defaults "may conflict with default OS and browser shortcuts" and offers customization as the fix, but names no specific conflict. The palette is described as public preview, off by default, and enabled through feature preview. — [GitHub Command Palette](https://docs.github.com/en/get-started/accessibility/github-command-palette)
- GitHub documents no way to remap individual character shortcuts. — [GitHub docs](https://docs.github.com/en/get-started/accessibility/keyboard-shortcuts)
- github.dev: `.` opens the current repo or PR in the same tab and `>` in a new tab. You can also change the URL from github.com to github.dev. The page says nothing about keyboard layouts. — [github.dev docs](https://docs.github.com/en/codespaces/the-githubdev-web-based-editor)

**GitLab (gitlab.com and self-managed)** — [Keyboard shortcuts](https://docs.gitlab.com/user/shortcuts/). Global keys are the same on every OS. Text-editing keys use Ctrl on Windows/Linux and Cmd on macOS.

| Area | Key | Action |
|---|---|---|
| Global | `?` | Show or hide the shortcut sheet |
| Global | `Shift`+`h`/`p`/`g`/`a`/`l`/`s`/`i`/`m`/`r`/`t` | Home, Projects, Groups, Activity, Milestones, Snippets, Issues, MRs, Review requests, To-Do List |
| Global | `s` or `/` | Search bar |
| Global | `f` | Focus filter bar |
| Global | `p` `b` | Performance bar |
| Global | `g` `x` | Toggle GitLab / GitLab Next (GitLab.com only) |
| Global | `.` | Open Web IDE |
| Global | `d` | Open GitLab Duo Chat |
| Project | `g` + `o`/`v`/`r`/`f`/`c`/`n`/`d`/`i`/`b`/`m`/`p`/`j`/`e`/`k`/`s`/`w` | Overview, activity, releases, files, commits, graph, analytics, work items, boards, MRs, pipelines, jobs, environments, Kubernetes, snippets, wiki |
| Project | `t` / `i` | File search / new issue |
| Repo files | `y` | File permalink |
| Repo files | `Shift`+`f` | File tree browser |
| Issues | `e` / `a` / `m` / `l` / `c` `r` / `r` | Edit description / assignee / milestone / label / copy reference / reply with quote |
| MRs | `]` or `j`, `[` or `k` | Next / previous file |
| MRs | `Ctrl`+`p` (Cmd+p on Mac) | Jump to file |
| MRs | `n` / `p`, `c` / `x`, `b`, `v`, `;` / `Shift`+`;`, `Shift`+`d` | Threads, commits, copy branch name, mark viewed, expand/collapse all, inline vs side-by-side |
| MRs | `Ctrl`+`Enter` / `Shift`+`Ctrl`+`Enter` (Cmd on Mac) | Pending review comment / publish immediately |
| Text editing | `Ctrl/Cmd`+`Shift`+`p`, `+b`, `+i`, `+k`, `+[`/`]`, `+Enter`; `↑` | Preview, bold, italic, link, outdent/indent, submit; `↑` edits your last comment |
| Repo graph | `h`/`j`/`k`/`l` or arrows | Scroll |

- Turn on/off: Avatar > Preferences > Behavior > **Enable keyboard shortcuts**. Text-editing shortcuts stay on when this is off. — [GitLab docs](https://docs.gitlab.com/user/shortcuts/)
- Duo Chat IDE keys (Alt/Option + d/n/r/t) are customized in each IDE's keymap settings. — [GitLab docs](https://docs.gitlab.com/user/shortcuts/)
- Doc problem: the rich text editor table appears to give `Ctrl/Cmd+Shift+V` for both "paste without formatting" and "redo". Verify before quoting. — [GitLab docs](https://docs.gitlab.com/user/shortcuts/)

**Bitbucket Cloud** — [Keyboard shortcuts](https://support.atlassian.com/bitbucket-cloud/docs/keyboard-shortcuts/)

| Area | Key | Action |
|---|---|---|
| All pages | `?` (Shift+?) | Show shortcuts |
| All pages | `[` | Expand or collapse the left nav |
| All pages | `/` | Focus site search |
| Repository | `]` / `c` / `f` | Right sidebar / search code / filter files |
| Pull request | `a` / `r` / `s` / `w` | Approve / request changes / finish review / watch |
| Pull request | `1` / `2` / `3` | Overview / Files changed / Commits tab |
| Pull request | `f` | Expand or collapse the file tree |

- Turn on/off: Settings cog > Personal Bitbucket settings > **Enable keyboard shortcuts**. — [Atlassian](https://support.atlassian.com/bitbucket-cloud/docs/keyboard-shortcuts/)
- Doc problem: the table also lists `?` as "Search Bitbucket Cloud", which looks like an error. Community threads report that PR `j`/`k` does not work, and the doc does not list it. — [Atlassian](https://support.atlassian.com/bitbucket-cloud/docs/keyboard-shortcuts/); [Community thread](https://community.atlassian.com/t5/Bitbucket-questions/pull-request-keyboard-shortcuts-J-K-A/qaq-p/2699201) (thread not fetched)
- A JIRA ticket titled "Use Shift instead of Caps Lock in shortcuts" exists (BCLOUD-22885). Its content was not fetched. — [JIRA](https://jira.atlassian.com/browse/BCLOUD-22885)

**AWS Management Console** — [Unified Search](https://docs.aws.amazon.com/awsconsolehelpdocs/latest/gsg/unified-search-regular.html)
- `Alt`+`S` on Windows, `Option`+`S` on macOS, focuses the search bar. Type a query such as "ec2" and press `Enter` to go to the top result. The page does not mention Linux and documents no settings, other shortcuts or conflicts. — [AWS docs](https://docs.aws.amazon.com/awsconsolehelpdocs/latest/gsg/unified-search-regular.html)
- The URL `.../gsg/keyboard-shortcuts.html` returned only front matter, with no shortcut list. — [AWS](https://docs.aws.amazon.com/awsconsolehelpdocs/latest/gsg/keyboard-shortcuts.html)

**Azure portal** — [Keyboard shortcuts in the Azure portal](https://learn.microsoft.com/en-us/azure/azure-portal/azure-portal-keyboard-shortcuts). Hold the first key, then press the second.

| Key | Action |
|---|---|
| `G`+`N` | Create a resource |
| `G`+`/` | Search resources, services and docs |
| `Ctrl`+`/` | Search resource menu items |
| `G`+`,` | Focus the command bar |
| `G`+`.` | Toggle focus between the header and left sidebar |
| `G`+`D` / `G`+`A` / `G`+`B` / `G`+`R` | Dashboard / All resources / All services / Resource groups |
| `G`+number | Open the Favorites item in that position |

- There are no Mac variants, no on/off setting and no conflicts section. Some services, such as Resource Graph Explorer and Kusto, have their own shortcut pages. — [Microsoft Learn](https://learn.microsoft.com/en-us/azure/azure-portal/azure-portal-keyboard-shortcuts)

**Algolia DocSearch** (used on many docs sites) — [@docsearch/core API](https://docsearch.algolia.com/docs/packages/core/api)
- `DEFAULT_KEYBOARD_SHORTCUTS` sets `'Ctrl/Cmd+K'`, `'/'` and `'Ctrl/Cmd+I'` to `true`. "All shortcuts are enabled by default." `Ctrl/Cmd+K` toggles the modal. `/` opens it when the user is not editing content. `Escape` first leaves Ask AI, then closes the modal. The `keyboardShortcuts` option "Overrides individual shortcut defaults" with boolean fields; setting a field to false to disable it is implied, not stated. The page does not say what Ctrl/Cmd+I does, presumably Ask AI. — [DocSearch API](https://docsearch.algolia.com/docs/packages/core/api)

**JupyterLab (browser)** — [Commands](https://jupyterlab.readthedocs.io/en/latest/user/commands.html)
- Command palette: `Ctrl`+`Shift`+`C` (`Cmd`+`Shift`+`C` on Mac). "Show Keyboard Shortcuts…" (`apputils:display-shortcuts`) is bound to `Ctrl Shift H`. Commands exist to add, edit, delete and reset keybindings (`shortcuts:*`). This part of the page mentions no browser conflicts; only the first 100k of 136k characters were read. — [JupyterLab docs](https://jupyterlab.readthedocs.io/en/latest/user/commands.html)

**Stack Overflow / Stack Exchange**
- The 2012 official announcement says the shortcuts came as an "official" userscript that has to be installed, and that `?` gets you started. The blog post does not list the keys. — [Stack Overflow Blog 2012](https://stackoverflow.blog/2012/02/08/stack-exchange-keyboard-shortcuts/)
- stackoverflow.com/help/keyboard-shortcuts could not be fetched (site blocked for the fetcher), so the current state is unverified. — n/a

### Inferences
- GitHub's and GitLab's character-key sets are close enough that muscle memory mostly carries over. Bitbucket and Azure use different patterns.
- AWS Alt+S on Windows/Linux is a single-modifier Alt chord. With a German layout that should not hit AltGr, since AltGr is right Alt, but AWS does not document this.

### Gaps
- Bitbucket Data Center/Server shortcuts were not researched. The Cloud doc does not mention conflicts.
- AWS Linux behavior and any AWS setting to turn off or remap the search shortcut were not found.
- Azure Mac behavior is undocumented.

## Which sites share conventions (/, s, ?, t, g+letter, j/k, Ctrl+K) and where they diverge

### Takeaway
`?` for help and `/` for search are close to universal among the documented sites: GitHub, GitLab, Bitbucket and DocSearch. `s` as a second search key, `t` for the file finder, `y` for permalink, `.` for the web IDE and `g`+letter navigation are shared by GitHub and GitLab. Ctrl/Cmd+K means "command palette/search" on GitHub and DocSearch but "insert link" in GitLab's editor. Azure and AWS follow their own patterns.

### Cited Findings
- `?` shows the shortcuts on GitHub, GitLab and Bitbucket. — [GitHub](https://docs.github.com/en/get-started/accessibility/keyboard-shortcuts); [GitLab](https://docs.gitlab.com/user/shortcuts/); [Bitbucket](https://support.atlassian.com/bitbucket-cloud/docs/keyboard-shortcuts/)
- `/` focuses or opens search on GitHub (also `S`), GitLab (also `s`), Bitbucket and DocSearch. — same sources plus [DocSearch](https://docsearch.algolia.com/docs/packages/core/api)
- `t` opens the file finder and `y` makes a permalink on both GitHub and GitLab. `.` opens github.dev on GitHub and the Web IDE on GitLab. — [GitHub](https://docs.github.com/en/get-started/accessibility/keyboard-shortcuts); [GitLab](https://docs.gitlab.com/user/shortcuts/)
- `g`+letter: GitHub uses `g c/i/p/a/w/g/s` within a repo and `g n` for notifications. GitLab uses `g o/f/c/i/m/p/w...` within a project, and Shift+letter (not g+letter) for global destinations. Azure uses held `G`+key: `G+/`, `G+N`, `G+D`. — sources above; [Azure](https://learn.microsoft.com/en-us/azure/azure-portal/azure-portal-keyboard-shortcuts)
- `j`/`k`: GitLab uses them for next/previous file in MRs and for scrolling the repo graph. GitHub's keyboard shortcut page lists no j/k in this fetch. — [GitLab](https://docs.gitlab.com/user/shortcuts/)
- Ctrl/Cmd+K: GitHub command palette; DocSearch modal toggle; GitLab "add link" in text editing. — [GitHub palette](https://docs.github.com/en/get-started/accessibility/github-command-palette); [DocSearch](https://docsearch.algolia.com/docs/packages/core/api); [GitLab](https://docs.gitlab.com/user/shortcuts/)
- Where the same letter means different things: `b` is blame on GitHub but "copy source branch" in GitLab MRs. `c` is "create issue" on GitHub issue lists, "next commit" in GitLab MRs and "search code" in Bitbucket repos. `f` is "focus filter" globally in GitLab and file filter or tree in Bitbucket. `a` is assignee on GitHub/GitLab but Approve on Bitbucket PRs. — sources above
- Markdown preview toggle is `Ctrl/Cmd+Shift+P` on both GitHub and GitLab. In VS Code that same chord opens the Command Palette, and Firefox reserves it. — [GitHub](https://docs.github.com/en/get-started/accessibility/keyboard-shortcuts); [GitLab](https://docs.gitlab.com/user/shortcuts/); [VS Code Web](https://code.visualstudio.com/docs/setup/vscode-web)

### Inferences
- `a` (assign vs approve) and `c` are the riskiest letters across forges for users who switch between them.

### Gaps
- Hacker News (believed to have no native shortcuts), docs.rs (`S` focuses search per the task brief), MDN, Read the Docs, npm, crates.io, Gitea/Forgejo/Codeberg, Colab, CodePen, Replit and GCP: no official docs were fetched, so their conventions are unverified. Google Colab's documented "Ctrl+M"-prefixed command chords and Gitea/Forgejo's limited shortcut set (if any) need confirmation.

## What VS Code for the Web docs say about browser-reserved keys; Keyboard Lock and PWA

### Takeaway
VS Code for the Web documents a short list of browser-stolen keys with alternative chords: New File uses Ctrl+Alt+N instead of Ctrl+N, Close Editor uses Ctrl+Shift+Alt+N instead of Ctrl+W, and Firefox users open the Command Palette with F1 instead of Ctrl+Shift+P. It does not mention a PWA install or the Keyboard Lock API as a workaround. Keyboard Lock only works in JS-initiated fullscreen, which makes it unsuitable for a normal editor tab. No researched site was found to document using it.

### Cited Findings
- "⌘N (Windows, Linux Ctrl+N) opens a new window instead." Use Ctrl+Alt+N (Cmd+Alt+N on macOS). — [VS Code for the Web](https://code.visualstudio.com/docs/setup/vscode-web)
- "⌘W (Windows Ctrl+F4, Linux Ctrl+W) closes the current tab in browsers." Use Ctrl+Shift+Alt+N (Cmd+Shift+Alt+N on macOS). — [VS Code for the Web](https://code.visualstudio.com/docs/setup/vscode-web)
- Ctrl+Shift+P "is reserved in Firefox"; use F1. — [VS Code for the Web](https://code.visualstudio.com/docs/setup/vscode-web)
- Ctrl+Shift+B: VS Code for the Web overrides it and redirects to the "Build" menu in the Command Palette. — [VS Code for the Web](https://code.visualstudio.com/docs/setup/vscode-web)
- Alt+Left/Right: "If focus is outside the editor, these shortcuts trigger tab history navigation instead." — [VS Code for the Web](https://code.visualstudio.com/docs/setup/vscode-web)
- General: "Certain keyboard shortcuts may also work differently in the web." "VS Code Desktop lets you use a full set of keyboard shortcuts not limited by your browser." The page does not mention Ctrl+T, Ctrl+Shift+T, PWA install or Keyboard Lock. — [VS Code for the Web](https://code.visualstudio.com/docs/setup/vscode-web)
- Keyboard Lock API: `navigator.keyboard.lock()` locks all keys, or specific codes such as `"KeyW"`. It is "only available when JavaScript-initiated full screen is active". Holding Esc for 2 seconds exits. Since Chrome 130 it requires a permission. The article names no specific apps (games, remote desktop and streaming are its use cases) and says nothing about installed PWAs. — [Chrome for Developers](https://developer.chrome.com/docs/capabilities/web-apis/keyboard-lock); spec at [WICG](https://wicg.github.io/keyboard-lock/); [MDN](https://developer.mozilla.org/docs/Web/API/Keyboard/lock)
- Firefox has an open bug, 1886771, which shows up for Keyboard Lock searches. It was not fetched, so its exact status is unverified. — [Bugzilla](https://bugzilla.mozilla.org/show_bug.cgi?id=1886771)

### Inferences
- The fullscreen requirement means github.dev and vscode.dev cannot capture Ctrl+W/Ctrl+N in a normal tab through Keyboard Lock, which matches the docs offering alternative chords instead.

### Gaps
- No primary source was found confirming whether installing vscode.dev as a PWA frees Ctrl+W/Ctrl+N/Ctrl+T. This is commonly claimed for Chromium standalone app windows but unverified here.
- No developer site among those researched documents use of the Keyboard Lock API.

## Documented conflicts with OS, browser and German/AltGr layouts

### Takeaway
Official docs here only mention conflicts in general terms. GitHub says palette keys may clash with OS/browser shortcuts and that browser shortcuts still fire with character keys disabled. GitLab says the OS or browser may override shortcuts on Linux. VS Code Web lists specific browser-reserved chords. None of the fetched official pages mentions German layout or AltGr, including GitHub's `.` key, AWS Alt+S, or Azure G+/ where `/` is Shift+7 on German keyboards.

### Cited Findings
- GitHub command palette defaults "may conflict with default OS and browser shortcuts"; the fix is customization in Accessibility settings. — [GitHub](https://docs.github.com/en/get-started/accessibility/github-command-palette)
- With character keys disabled on GitHub, browser shortcuts can still fire and modifier shortcuts still work. — [GitHub accessibility settings](https://docs.github.com/en/account-and-profile/how-tos/account-settings/managing-accessibility-settings)
- GitLab: on Linux the OS or browser may override GitLab shortcuts. There is a troubleshooting section but no specific fixes. — [GitLab](https://docs.gitlab.com/user/shortcuts/)
- VS Code Web: Ctrl+N, Ctrl+W, Firefox Ctrl+Shift+P and Alt+Left/Right are browser-reserved, as quoted above. — [VS Code for the Web](https://code.visualstudio.com/docs/setup/vscode-web)
- The github.dev page has no keyboard-layout notes. — [github.dev docs](https://docs.github.com/en/codespaces/the-githubdev-web-based-editor)

### Inferences
- On German QWERTZ, `/` is Shift+7, `?` is Shift+ß, `>` is Shift+<, `[`/`]` are AltGr+8/9 and `;` is Shift+comma. Single-character shortcuts that check `event.key` should still work. Chords like Azure `G+/`, GitLab `Cmd/Ctrl+[`/`]` and Bitbucket `[`/`]` need AltGr or Shift, which may break chord detection depending on implementation. This is layout knowledge, not documented by these vendors.
- The `.` key on German layout is unshifted, so GitHub `.` should work. The `>` (new tab) key needs Shift+< on the ISO key.

### Gaps
- No official documentation was found on AltGr/German-layout conflicts for any of these sites. No source was found for an "Alt+S conflict" in the AWS console, for example with browser menu access keys.
- Stack Overflow/Stack Exchange's current shortcut state is unverified because the help page was blocked.
