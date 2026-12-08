# Keyboard shortcuts of Microsoft web apps and popular work/productivity SaaS web apps (as of Dec 2026)

Method note: All facts below come from official help pages, fetched 2026-12-06 to 2026-12-08. Several fetches returned cached ("stored copy") versions of the page, so a few details may lag behind the live page. Apps not verified in this pass (no official page fetched): Monday.com, Canva, Airtable, Zoom web, OneDrive/SharePoint web, PowerPoint for the web. These are listed under Gaps. Key notation: "+" means press together; "then" or "," means press in sequence.

## Q1: Core shortcuts per app (shortcut help, search/command palette, navigation, create, go-to), with how to open the list, default on/off, and whether they can be disabled or customized

### Takeaway
Nearly every app opens its shortcut list with `?` (Shift+/) or Ctrl/Cmd+/. Microsoft is the main exception: Teams uses Ctrl+. and the Office web apps put the list in a Help menu dialog. ClickUp is the only verified app with shortcuts **off by default**. Jira, Trello and Miro (single-key shortcuts only) document a user toggle to turn them off. Confluence's toggle covers only the "General" category. Slack and Figma say shortcuts cannot be customized.

### Cited Findings

**Outlook on the web / Outlook.com / new Outlook**
- The official "Keyboard shortcuts for Outlook" page's tables are for **new Outlook for Windows** (which shares its codebase with Outlook on the web). Press `?` to open the keyboard shortcuts list; in People, Shift+? shows People shortcuts — [Microsoft Support](https://support.microsoft.com/en-us/office/keyboard-shortcuts-for-outlook-3cdeb221-7ae5-4c1d-8c1d-9e63216c1efd)
- Keys (default "Outlook" set, new Outlook): New message Ctrl+N; Send Ctrl+Enter; Reply Ctrl+R; Reply all Ctrl+Shift+R; Forward Ctrl+F; Delete = Delete (Shift+Delete permanently deletes); Go to Mail Ctrl+1, Calendar Ctrl+2, Copilot Ctrl+3, People Ctrl+4; Mark read Ctrl+Q; Mark unread Ctrl+U; Flag Insert; Undo Ctrl+Z; Next message Ctrl+> — [Microsoft Support](https://support.microsoft.com/en-us/office/keyboard-shortcuts-for-outlook-3cdeb221-7ae5-4c1d-8c1d-9e63216c1efd)
- The page warns that shortcuts may differ between new and classic Outlook, and that non-US keyboard layouts may not match — [Microsoft Support](https://support.microsoft.com/en-us/office/keyboard-shortcuts-for-outlook-3cdeb221-7ae5-4c1d-8c1d-9e63216c1efd)
- **Shortcut sets:** In Outlook on the web / Outlook.com (modern view), go to Settings (gear) > View all Outlook settings > General > Accessibility. There you can choose a keyboard shortcut set: Outlook (the default), Outlook.com, Gmail, or Yahoo! Mail. You can also turn shortcuts off entirely, then click Save — [How-To Geek (secondary source)](https://www.howtogeek.com/412677/how-to-change-your-outlook.com-shortcuts-to-match-gmail-or-yahoo/). The Microsoft page fetched did not describe this setting, so the path is confirmed only by a secondary source.
- Search, Archive and Select all keys for mail were not listed on the fetched Microsoft page — [Microsoft Support](https://support.microsoft.com/en-us/office/keyboard-shortcuts-for-outlook-3cdeb221-7ae5-4c1d-8c1d-9e63216c1efd)

**Word for the web**
- Editing view: Ctrl+F6 or Ctrl+Shift+F6 moves between the ribbon and the document; Ctrl+F3 collapses or expands the ribbon; Ctrl+K inserts a hyperlink. Reading view: Ctrl+F or F3 finds text, Ctrl+P prints, Esc hides the Search pane. Common keys: Ctrl+C/X/V, Ctrl+Z/Y, Ctrl+B/I/U, Ctrl+A, Ctrl+Alt+G (select image) — [Microsoft Support: Keyboard shortcuts in Word for the web](https://support.microsoft.com/office/keyboard-shortcuts-in-word-web-app-2554e572-59c4-4406-bc4d-94a29c9879fb)
- The page has a combined Windows/Mac table, but its Mac column mostly covers Cmd-based cursor movement (for example, Cmd+Left moves the insertion point to the start of the line). It does not give a full list of Cmd equivalents — [Microsoft Support](https://support.microsoft.com/office/keyboard-shortcuts-in-word-web-app-2554e572-59c4-4406-bc4d-94a29c9879fb)

**Excel for the web**
- Help > Keyboard Shortcuts opens a dialog. You can search it, filter by category, and filter to show **overridden** shortcuts. The toggle **"Enable common shortcuts"** (described as overriding browser keyboard shortcuts) turns on Excel desktop shortcuts that would otherwise conflict with the browser — [Microsoft Support: Control keyboard shortcuts in Excel for the web by overriding browser keyboard shortcuts](https://support.microsoft.com/en-us/office/2a7ed40b-46ef-4982-90db-d61e253eb1b6)

**Teams (web vs. desktop)**
- Show shortcuts: Ctrl+. (period) or Alt+/ in both the web and desktop apps — [Microsoft Support: Keyboard shortcuts for Microsoft Teams](https://support.microsoft.com/office/2e8e2a70-e8d8-4a19-949b-4c36dd5292d2)
- Desktop vs. **web** differences: Search Ctrl+E vs **Ctrl+Alt+E**; New chat Ctrl+N vs **Left Alt+N**; App bar items Ctrl+1..9 vs **Ctrl+Shift+1..9**; Settings Ctrl+, vs **Ctrl+Shift+,**; Toggle video Ctrl+Shift+O vs **"No shortcut"** on web. Same in both: Go to Ctrl+G, Mute Ctrl+Shift+M — [Microsoft Support](https://support.microsoft.com/office/2e8e2a70-e8d8-4a19-949b-4c36dd5292d2)
- The page has no Mac table; the only Mac key it shows is Shift+Command+T (pin window, web). It notes "Some shortcuts (for example, Ctrl+C and Ctrl+V) are reserved by Windows." — [Microsoft Support](https://support.microsoft.com/office/2e8e2a70-e8d8-4a19-949b-4c36dd5292d2)

**Jira Cloud**
- Open the list with `?` (Shift+/) on any page, or via Help > Keyboard shortcuts. The dialog has sections Global, Navigating work items, Work item actions, and App-specific, and it shows the commands for your OS and browser — [Atlassian: Overview of Jira Cloud keyboard shortcuts](https://support.atlassian.com/jira-service-management-cloud/docs/overview-of-jira-cloud-keyboard-shortcuts/)
- Work item keys: O open, A assign, I assign to me, M comment, J/K down/up, N/P next/previous column — [Atlassian](https://support.atlassian.com/jira-service-management-cloud/docs/overview-of-jira-cloud-keyboard-shortcuts/)
- **Disable:** Help > Keyboard shortcuts, then the toggle "Keyboard shortcuts are enabled" — [Atlassian](https://support.atlassian.com/jira-service-management-cloud/docs/overview-of-jira-cloud-keyboard-shortcuts/)
- Admins cannot disable individual keys; there is an open feature request for this — [JRACLOUD-43719](https://jira.atlassian.com/browse/JRACLOUD-43719)

**Confluence Cloud**
- Open the list with Shift+? when viewing a page or live doc, and with Ctrl+/ (Win) or Cmd+/ (Mac) while editing — [Atlassian: Keyboard shortcuts and autocomplete](https://support.atlassian.com/confluence-cloud/docs/keyboard-shortcuts-markdown-and-autocomplete)
- Edit: E. Search: Alt+Shift+Z (Win) / Ctrl+Opt+Z (Mac). Create page: Win+Alt+C (Win) / Ctrl+Opt+C (Mac). Open recent: Ctrl+Alt+G / Cmd+Opt+G. Home: Ctrl+Alt+H / Cmd+Opt+H. Publish: Ctrl/Cmd+Enter. Comment: Ctrl+Alt+C / Cmd+Opt+C. Link: Ctrl/Cmd+K. Heading 1: Ctrl+Alt+1 / Cmd+Opt+1. Bullet list: Ctrl/Cmd+Shift+8. Typing `/` in the editor opens Quick insert — [Atlassian](https://support.atlassian.com/confluence-cloud/docs/keyboard-shortcuts-markdown-and-autocomplete)
- **Disable:** In the shortcuts dialog's General tab, you can turn off only the General category — [Atlassian](https://support.atlassian.com/confluence-cloud/docs/keyboard-shortcuts-markdown-and-autocomplete). Bug tickets report that the disable option did not work: [CONFCLOUD-75684](https://jira.atlassian.com/browse/CONFCLOUD-75684), [CONFCLOUD-65898](https://jira.atlassian.com/browse/CONFCLOUD-65898). Their current status was not checked.

**Trello**
- Shift+? opens the list. Keys: b (board search), f (filter), x (clear filters), t (edit title), j/k (select card), n (new card below hovered card), c (archive hovered card), r (repeat last action), z (undo), Shift+z (redo), Shift+scroll (scroll horizontally) — [Atlassian: Keyboard shortcuts in Trello](https://support.atlassian.com/trello/docs/keyboard-shortcuts-in-trello/)
- **Disable:** Account > Settings > Accessibility > "Disable keyboard shortcuts" — [Atlassian](https://support.atlassian.com/trello/docs/keyboard-shortcuts-in-trello/). See also the community announcement that this option shipped — [Atlassian Community](https://community.atlassian.com/forums/Trello-articles/Option-to-disable-keyboard-shortcuts-is-now-available-on-Trello/ba-p/3094599). The announcement date was not checked.

**Linear**
- Cmd+K (Mac) / Ctrl+K (Win) opens the command menu; `/` searches; G then I opens Inbox; G then M opens My Issues; `?` shows the full shortcut list. Cmd/Ctrl+click opens a link in a new tab — [Linear: Navigating Linear](https://linear.app/enablement/guide/navigating-linear)

**Asana**
- Show all shortcuts: Cmd+/ / Ctrl+/. Search: Tab+/. Quick add: Tab+Q. Complete task: Cmd/Ctrl+Enter. Assign to me: Tab+M. Assign: Tab+A. Due date: Tab+D. Comment: Tab+C. Collaborators: Tab+F. Tag: Tab+T. Subtask: Tab+S. Add to project: Tab+P. My tasks: Tab+Z. Inbox: Tab+I. Home: Tab+H. Focus mode: Tab+X. Move task: Cmd/Ctrl+Up/Down — [Asana Help: Keyboard shortcuts](https://help.asana.com/s/article/keyboard-shortcuts)
- No disable or customize option is documented — [Asana Help](https://help.asana.com/s/article/keyboard-shortcuts)

**Todoist (web)**
- Quick Add: Q. Quick Find: Cmd/Ctrl+K. Search: `/` or F. Shortcut list: `?`. Sidebar: M. Go to: G then I (Inbox), G then T (Today), G then U (Upcoming), H or G then H (Home). Move focus: J/K. Complete task: E. Set date: T. Priority: 1–4. Label: L. Move to: V. Save edits: Cmd/Ctrl+Enter. Back/forward on web: Cmd+[ / Cmd+] (Mac), Alt+Left/Right (Win) — [Todoist Help: Use keyboard shortcuts](https://todoist.com/help/articles/use-keyboard-shortcuts-in-todoist-Wyovn2)
- No web toggle to disable or remap shortcuts is documented. Only the desktop app's global shortcuts are customizable (Settings > Desktop) — [Todoist Help](https://todoist.com/help/articles/use-keyboard-shortcuts-in-todoist-Wyovn2)

**ClickUp**
- Shortcuts are **off by default**. Turn them on via Avatar > Settings > Preferences > Keyboard Shortcuts > Save changes. View the list via Avatar > Keyboard shortcuts. Available on all plans and roles — [ClickUp Help](https://help.clickup.com/hc/en-us/articles/6309030550167)
- Keys: Command Center Cmd/Ctrl+K; Brain Cmd/Ctrl+O; create task T; reminder R; Notepad N or P; sidebar Cmd/Ctrl+\; Home/Inbox/Dashboards H/I/D; assign to me M; status/assignee/date/priority Shift+S/A/D/P; views L/B/C/X. Desktop app only: Cmd/Ctrl+E (global new task) and Cmd/Ctrl+J (Command Center), both changeable — [ClickUp Help](https://help.clickup.com/hc/en-us/articles/6309030550167)
- Remapping in the web app is not supported; there are open requests for it — [ClickUp feedback](https://feedback.clickup.com/feature-requests/p/option-to-disable-and-remap-hotkeys)

**Notion**
- Search or jump to a recent page: Cmd/Ctrl+P or Cmd/Ctrl+K. New page: Cmd/Ctrl+N. Back/forward: Cmd/Ctrl+[ / ]. Dark mode: Cmd/Ctrl+Shift+L. Comment: Cmd/Ctrl+Shift+M. Copy page URL: Cmd/Ctrl+L. Move block: Cmd/Ctrl+Shift+arrows. Block edit/turn-into menu: Cmd/Ctrl+/. `/` opens the block menu. Block types: Cmd+Option+0–9 (Mac) / Ctrl+Shift+0–9 (Win). Markdown autoformat (`#`, `- `, `[] `, `> `). Some shortcuts are listed under "Desktop keyboard shortcuts" (tabs, windows) — [Notion Help: Keyboard shortcuts](https://www.notion.com/help/keyboard-shortcuts)
- No customization is documented — [Notion Help](https://www.notion.com/help/keyboard-shortcuts)

**Figma (browser)**
- Shortcuts panel: Ctrl+Shift+? (Win) / Control+Shift+? (Mac), or Help and resources > Keyboard shortcuts. The panel has a **Layout** tab for keyboard layout preferences. Keyboard controls "are enabled by default for all users and cannot be disabled." Focus toolbar: F6 (Mac) / Ctrl+F6 (Win). Zoom: Cmd/Ctrl + +/-. Keyboard box selection: Option+Space / Ctrl+Space — [Figma Help](https://help.figma.com/hc/en-us/articles/360040328653)
- Custom remapping is not supported; there is a long-running community request for it — [Figma forum](https://forum.figma.com/t/customizable-shortcuts/252/79)

**Miro**
- Tools: V select, H hand, T text, N sticky, S shapes (R rectangle, O oval), L line, D card, P pen, E eraser, C comment, F frame, M minimap, G grid. Command palette: Ctrl/Cmd+K. Search: Ctrl/Cmd+F. Duplicate: Ctrl/Cmd+D. Group: Ctrl/Cmd+G. Lock: Ctrl/Cmd+Shift+L. Zoom to fit: Alt/Option+1. Shortcut list: **F1** or the ? icon in Canvas controls — [Miro Help: Shortcuts and Hotkeys](https://help.miro.com/hc/articles/360017731033)
- "Single key shortcuts can be disabled" (for assistive technologies). The steps are in [Keyboard navigation while working on boards](https://help.miro.com/hc/articles/11997028019858-Keyboard-navigation-while-working-on-boards). Number keys 1–9 switch toolbar tools and cannot be remapped — [Miro Help](https://help.miro.com/hc/articles/360017731033)

**Slack (web)**
- Shortcut list: Cmd/Ctrl+/ (some copies of the page show it differently). Search: Cmd/Ctrl+G. Search the current conversation: Cmd/Ctrl+F. New message: Cmd/Ctrl+N. Previous/next unread: Option/Alt+Shift+Up/Down. Mark read: Esc (current conversation), Shift+Esc (all). Preferences: Cmd/Ctrl+, — [Slack Help: Slack keyboard shortcuts](https://slack.com/help/articles/201374536)
- Shortcuts marked ** work only in the desktop app. These include the **Quick switcher (Ctrl+K / Ctrl+T)**, Threads (Cmd/Ctrl+Shift+T), Cmd/Ctrl+J, Browse channels and Upload. The page says custom shortcuts aren't possible — [Slack Help](https://slack.com/help/articles/201374536)

### Inferences
- `?` is the de facto "show shortcuts" key for single-key-heavy apps (Jira, Confluence view mode, Trello, Linear, Todoist, Outlook). Modifier-centric apps use Ctrl/Cmd+/ (Asana, Slack, Confluence edit mode) or app-specific keys (Teams Ctrl+.; Figma Ctrl+Shift+?; Miro F1).
- Teams web moves nearly every Ctrl+key that a browser owns (Ctrl+N, Ctrl+E, Ctrl+1..9, Ctrl+,) to an alternate combination. This is the clearest documented case of a web app working around browser conflicts.

### Gaps
- Monday.com, Canva, Airtable, Zoom web, OneDrive/SharePoint web, PowerPoint web: no official pages fetched in this pass (unverified).
- Linear's full list (C create, A assign, S status, P priority, L labels) and any setting to turn single-key shortcuts off: not on the fetched guide.
- Jira G-then-sequences (G D dashboard, etc.), C create and `/` search: not in the part of the page returned.
- Outlook on the web: Microsoft's own confirmation of the shortcut-set setting, plus keys for mail search and Archive, was not obtained.

## Q2: Single-key vs modifier-only shortcuts, and toggles to disable single-key shortcuts (WCAG 2.1.4)

### Takeaway
Single-key apps: Jira, Confluence (view mode), Trello, Linear, Todoist, ClickUp, Miro, and Outlook web with the Gmail/Yahoo sets. Asana mostly uses Tab+letter combinations instead of bare letters. Office web, Teams, Slack and Notion are modifier-based. Documented user toggles: Jira, Trello, Miro (single-key only), ClickUp (opt-in), Outlook web (turn off), and Confluence (General category only). No toggle was found for Linear, Todoist or Asana.

### Cited Findings
- Jira: single keys (O, A, I, M, J/K, N/P), with a "Keyboard shortcuts are enabled" toggle — [Atlassian](https://support.atlassian.com/jira-service-management-cloud/docs/overview-of-jira-cloud-keyboard-shortcuts/)
- Trello: single keys, with an Accessibility setting "Disable keyboard shortcuts" — [Atlassian](https://support.atlassian.com/trello/docs/keyboard-shortcuts-in-trello/)
- Miro: single-key tool shortcuts, with "Single key shortcuts can be disabled" for assistive technology — [Miro Help](https://help.miro.com/hc/articles/360017731033)
- ClickUp: single keys (T, R, M, H, I, D), off by default, enabled in Preferences — [ClickUp Help](https://help.clickup.com/hc/en-us/articles/6309030550167)
- Todoist: single keys (Q, E, T, L, V, M, 1–4), no toggle documented — [Todoist Help](https://todoist.com/help/articles/use-keyboard-shortcuts-in-todoist-Wyovn2)
- Asana: two-key "Tab+letter" sequences (Tab+Q, Tab+A ...), no toggle documented — [Asana Help](https://help.asana.com/s/article/keyboard-shortcuts)
- Linear: single keys and sequences (`/`, G then I, `?`) — [Linear](https://linear.app/enablement/guide/navigating-linear)
- Outlook web: the shortcut-set selector includes an option to turn shortcuts off — [How-To Geek (secondary)](https://www.howtogeek.com/412677/how-to-change-your-outlook.com-shortcuts-to-match-gmail-or-yahoo/). An institutional IT warning about the single key J marking mail as junk: [Cornell IT](https://it.cornell.edu/news/outlook-web-shortcut-keys-dont-accidentally-dial-j-junk) (not fetched; title only).
- Figma: keyboard controls "cannot be disabled" — [Figma Help](https://help.figma.com/hc/en-us/articles/360040328653)

### Inferences
- Asana's Tab+letter design avoids bare single-character shortcuts, which arguably sidesteps WCAG 2.1.4 without a toggle. None of these vendors explicitly cite WCAG 2.1.4 on the fetched pages; Miro comes closest by referencing assistive technology.

### Gaps
- Whether Linear offers a single-key off switch: unconfirmed. No WCAG 2.1.4 statements were found on vendor pages.

## Q3: Microsoft Office for the web: browser-taken shortcuts and the browser-shortcut override setting

### Takeaway
Excel for the web documents a Help > Keyboard Shortcuts dialog with an "Enable common shortcuts" toggle that overrides browser shortcuts, plus a filter for overridden ones. The Word web page lists Ctrl+F6 for ribbon/document focus and notes browser side effects in a column. Teams web remaps browser-owned keys. The specific Ctrl+N/T/W lists were not found on the fetched pages.

### Cited Findings
- Excel for the web: Help > Keyboard Shortcuts > "Enable common shortcuts" turns on desktop shortcuts that otherwise conflict with the browser. The dialog can filter to "overridden" shortcuts — [Microsoft Support](https://support.microsoft.com/en-us/office/2a7ed40b-46ef-4982-90db-d61e253eb1b6)
- Word for the web: Ctrl+F6 / Ctrl+Shift+F6 move between the ribbon and the document. The table notes browser side effects, e.g. a Mac shortcut that "in Firefox on Mac ... clears the browser cache," and lists OS/browser keys such as Ctrl+Tab (switch tabs) and Alt+Left (navigate back) — [Microsoft Support](https://support.microsoft.com/office/keyboard-shortcuts-in-word-web-app-2554e572-59c4-4406-bc4d-94a29c9879fb)
- Figma (same pattern): focus toolbar is F6 on Mac but Ctrl+F6 on Windows — [Figma Help](https://help.figma.com/hc/en-us/articles/360040328653)
- Teams web vs desktop: Ctrl+E becomes Ctrl+Alt+E, Ctrl+N becomes Alt+N, Ctrl+1..9 becomes Ctrl+Shift+1..9, Ctrl+, becomes Ctrl+Shift+, — [Microsoft Support](https://support.microsoft.com/office/2e8e2a70-e8d8-4a19-949b-4c36dd5292d2)

### Inferences
- Microsoft's pattern is to add Shift/Alt to keys the browser reserves (Teams), or to offer an opt-in override (Excel). Ctrl+N, Ctrl+T and Ctrl+W cannot be captured by pages in Chromium browsers (a browser behavior, not sourced here). That is the likely reason they are absent or remapped.

### Gaps
- No fetched Microsoft page explicitly lists Ctrl+N/Ctrl+T/Ctrl+W as browser-reserved, or explains F6 vs Ctrl+F6 per browser. The page for Excel for the web shortcuts and the Office web access-key pages (Alt+Win, Alt+Q "Search/Tell me") were not fetched, so those keys are unconfirmed.
- Whether PowerPoint and Word for the web have the same override toggle as Excel: unverified.

## Q4: Command palette convergence (Ctrl/Cmd+K, Ctrl/Cmd+/, Ctrl/Cmd+Shift+P)

### Takeaway
Ctrl/Cmd+K is the dominant "search / command palette" key: Linear, Notion (alongside Ctrl/Cmd+P), Todoist (Quick Find), ClickUp (Command Center), Miro (command palette) and Slack (Quick switcher, desktop app only). Ctrl/Cmd+/ is mostly "show shortcuts" (Asana, Slack, Confluence edit mode). Notion uses it for the block menu. No app verified here uses Ctrl/Cmd+Shift+P.

### Cited Findings
- Linear: Cmd/Ctrl+K opens the command menu — [Linear](https://linear.app/enablement/guide/navigating-linear)
- Notion: Cmd/Ctrl+P or Cmd/Ctrl+K searches or jumps to a recent page; Cmd/Ctrl+/ opens block edit — [Notion Help](https://www.notion.com/help/keyboard-shortcuts)
- Todoist: Cmd/Ctrl+K opens Quick Find — [Todoist Help](https://todoist.com/help/articles/use-keyboard-shortcuts-in-todoist-Wyovn2)
- ClickUp: Cmd/Ctrl+K opens Command Center — [ClickUp Help](https://help.clickup.com/hc/en-us/articles/6309030550167)
- Miro: Ctrl/Cmd+K opens the command palette — [Miro Help](https://help.miro.com/hc/articles/360017731033)
- Slack: Ctrl+K/Ctrl+T opens the quick switcher (desktop only per the page); Cmd/Ctrl+/ shows shortcuts — [Slack Help](https://slack.com/help/articles/201374536)
- Asana: Cmd/Ctrl+/ shows all shortcuts — [Asana Help](https://help.asana.com/s/article/keyboard-shortcuts)
- Confluence: Ctrl/Cmd+K inserts a link (editor) — [Atlassian](https://support.atlassian.com/confluence-cloud/docs/keyboard-shortcuts-markdown-and-autocomplete)
- Word for the web: Ctrl+K inserts a hyperlink — [Microsoft Support](https://support.microsoft.com/office/keyboard-shortcuts-in-word-web-app-2554e572-59c4-4406-bc4d-94a29c9879fb)
- Teams: Ctrl+G is "Go to"; no Ctrl+/ command entry on the fetched page — [Microsoft Support](https://support.microsoft.com/office/2e8e2a70-e8d8-4a19-949b-4c36dd5292d2)

### Inferences
- Ctrl/Cmd+K is overloaded: it is a palette in SaaS apps but "insert link" in editors (Word web, Confluence, Notion with text selected). A cross-app layer should treat it as context-dependent.
- Ctrl+K is also the browser's search-bar shortcut in Chrome and Firefox on Windows/Linux. That is browser behavior, not sourced here; apps capture it when the page has focus.

### Gaps
- Figma Quick actions key (believed to be Cmd/Ctrl+K or Cmd/Ctrl+/) was not on the fetched page, so it is unconfirmed. Jira's and Monday's palette keys are also unconfirmed.

## Q5: Documented conflicts and non-US keyboard layout notes

### Takeaway
Figma has a dedicated Layout tab for keyboard layout. Todoist officially supports QWERTY and QWERTZ (German) and warns about `[`/`]`. Notion says its instructions assume English/QWERTY, with other layouts "on the roadmap". Asana warns that non-English input may break shortcuts. Microsoft (Outlook) warns that non-US layouts may not match. Jira's modifier-based shortcuts vary by browser and OS.

### Cited Findings
- Figma: the shortcuts panel has a **Layout** tab for "keyboard layout preferences" (a separate article covers the details; not fetched) — [Figma Help](https://help.figma.com/hc/en-us/articles/360040328653). Community reports describe mismatches, e.g. Shift+A (auto layout) mapped to the physical QWERTY position — [Figma forum](https://forum.figma.com/report-a-problem-6/auto-layout-shortcut-shift-a-mapped-to-physical-key-position-on-qwerty-inconsistent-with-other-shortcuts-54569)
- Todoist: supported on QWERTY and QWERTZ; other layouts may break some shortcuts; the indent keys Ctrl+] / Ctrl+[ need dedicated bracket keys that many non-English layouts lack — [Todoist Help](https://todoist.com/help/articles/use-keyboard-shortcuts-in-todoist-Wyovn2)
- Notion: instructions assume English/QWERTY, with other layouts on the roadmap. Windows may already bind Ctrl+Shift+(number) to another function (a conflict with block-type shortcuts) — [Notion Help](https://www.notion.com/help/keyboard-shortcuts)
- Asana: "some shortcuts may not work with a non-English keyboard input" — [Asana Help](https://help.asana.com/s/article/keyboard-shortcuts)
- Outlook: non-US keyboard layouts may not match the documented shortcuts — [Microsoft Support](https://support.microsoft.com/en-us/office/keyboard-shortcuts-for-outlook-3cdeb221-7ae5-4c1d-8c1d-9e63216c1efd)
- Jira's modifier for access-key-style shortcuts depends on browser and OS. Chrome: Alt+Shift (Win/Linux), Ctrl+Alt/Option (macOS). Firefox: Alt+Shift (Win/Linux), Ctrl (macOS). Safari: Ctrl (Win), Ctrl+Alt/Option (macOS). For shortcuts that lead to a link, you must press Enter — [Atlassian](https://support.atlassian.com/jira-service-management-cloud/docs/overview-of-jira-cloud-keyboard-shortcuts/)
- Confluence: shortcuts shown depend on your OS; Mac text formatting uses Opt instead of Cmd — [Atlassian](https://support.atlassian.com/confluence-cloud/docs/keyboard-shortcuts-markdown-and-autocomplete)
- Slack: several shortcuts (Quick switcher, Threads, Cmd/Ctrl+J) work only in the desktop app, which implies the browser takes them — [Slack Help](https://slack.com/help/articles/201374536)
- Miro: a community idea asks to support Chrome's shortcuts on boards, which suggests Miro intercepts some browser keys — [Miro Community](https://community.miro.com/ideas/support-chrome-s-shortcuts-on-miro-boards-1147) (title only, not fetched)
- ClickUp: there are feature requests about alternative keyboard layouts and a Cmd+J conflict — [ClickUp feedback](https://feedback.clickup.com/feature-requests/p/keyboard-shortcuts-with-alternative-keyboard-layout) (title only)

### Inferences
- On German QWERTZ, `?` is Shift+ß and `/` is Shift+7, so "press ?" and "Ctrl+/" shortcuts behave differently per app, depending on whether the app matches by character (event.key) or by physical key (event.code). This is general knowledge, not from vendor docs. Todoist explicitly supports QWERTZ, and Notion does not yet support non-QWERTY layouts.
- Miro's layout handling was not documented on the fetched page.

### Gaps
- The contents of Figma's separate keyboard-layout article (supported layouts, behavior) were not fetched. Miro and Notion German-layout specifics beyond the statements above are unconfirmed. Monday, Canva, Airtable and Zoom web layout notes were not researched.
