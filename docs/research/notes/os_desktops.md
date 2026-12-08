# System-wide keyboard shortcuts: Windows 11, macOS, GNOME, KDE Plasma 6 (as of Dec 2026)

Versions covered and how they were verified:
- Windows 11: Microsoft support page "Keyboard shortcuts in Windows" (stored copy retrieved 2026-12-07). The page does not name a build (24H2/25H2).
- macOS: Apple "Mac keyboard shortcuts" page (102650, dated 14 Sep 2026). It references macOS Tahoe 26 and "macOS 27 Golden Gate". The window-tiling guide's version picker offers macOS 27 Golden Gate, Tahoe 26 and Sequoia 15. The name "macOS 27 Golden Gate" comes only from the fetched Apple pages; I could not check it anywhere else.
- GNOME: help.gnome.org "stable" shortcut page (names no version), plus the current gsettings schemas from GNOME git mirrors (gsettings-desktop-schemas master, mutter main, gnome-shell main, gnome-settings-daemon main), fetched 2026-12-08. These are development-branch defaults (GNOME 49/50 era). Released versions may differ slightly.
- KDE Plasma 6: docs.kde.org stable_kf6 (names no version) plus KWin, Spectacle, plasma-workspace, plasma-desktop and kscreenlocker source on the GitHub mirrors (master, fetched 2026-12-08). Master corresponds roughly to Plasma 6.6/6.7.

## What are the official default shortcuts for each action on each OS?

### Takeaway
All four have default chords for window switching, lock, screenshots, snapping/tiling, workspaces and moving windows between monitors. They differ in a few key places:
- Clipboard history exists by default only on Windows (Win+V) and KDE (Meta+V). On GNOME, Super+V opens the notification list.
- Emoji pickers: Win+. on Windows, Meta+. on KDE, Ctrl+Cmd+Space on macOS. GNOME has no system-wide emoji shortcut.
- File manager: Win+E and Meta+E. GNOME and macOS have no default chord for this.

### Cited Findings

#### Windows 11 (source: https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec)
| Action | Chord |
|---|---|
| Switch windows | Alt+Tab |
| Task View | Win+Tab |
| Search / launcher | Win+S or Win+Q (Win alone opens Start) |
| Run dialog | Win+R |
| File Explorer | Win+E |
| Settings | Win+I |
| Quick Link (power user) menu | Win+X |
| Lock | Win+L |
| Security screen | Ctrl+Alt+Del |
| Task Manager | Ctrl+Shift+Esc |
| Clipboard history | Win+V |
| Emoji panel | Win+. or Win+; |
| Screenshot of a region to the clipboard | Win+Shift+S; PrtScn also "captures a screen region to the clipboard" in current builds |
| Full-screen screenshot saved to the Screenshots folder | Win+PrtScn |
| Snap left / right / maximize / minimize | Win+Left / Right / Up / Down |
| Snap to top / bottom half | Win+Alt+Up / Down |
| Snap layouts | Win+Z |
| Move window to left / right monitor | Win+Shift+Left / Right |
| Show / hide desktop | Win+D |
| Minimize all | Win+M |
| Minimize or restore all except the active window | Win+Home |
| New virtual desktop | Win+Ctrl+D |
| Switch virtual desktop | Win+Ctrl+Left / Right |
| Close current virtual desktop | Win+Ctrl+F4 |
| Open or switch to pinned taskbar app N | Win+1…0 |
| New instance of pinned app N | Win+Shift+N (N = 1…0) |
| Cycle taskbar apps | Win+T |
| Copilot | Win+C ("Open Microsoft Copilot or Microsoft 365 Copilot"; opens Windows search if Copilot is unavailable) |
| Action center | Win+A |
| Notification center and calendar | Win+N |
| Em dash | Win+Shift+- |

#### macOS (sources: https://support.apple.com/en-us/102650 and window tiling https://support.apple.com/guide/mac-help/mchl9674d0b0/mac)
| Action | Chord |
|---|---|
| Next app (most recently used) | Cmd+Tab |
| Switch windows of the current app | Cmd+` |
| Spotlight (launcher / search) | Cmd+Space |
| Spotlight from a Finder window | Option+Cmd+Space |
| Lock screen | Ctrl+Cmd+Q |
| Quit app | Cmd+Q |
| Hide front app | Cmd+H |
| Hide all other apps | Option+Cmd+H |
| Minimize front window | Cmd+M |
| Minimize all windows of the app | Option+Cmd+M |
| Force Quit | Option+Cmd+Esc |
| Screenshot: whole screen / selection | Shift+Cmd+3 / Shift+Cmd+4 |
| Screenshot and screen-recording UI | Shift+Cmd+5 |
| Emoji / Character Viewer | Ctrl+Cmd+Space or Fn+E |
| Mission Control | Ctrl+Up |
| Show desktop | Cmd+Mission Control, Fn+H or Fn+F11 |
| Apps view (macOS Tahoe 26 or later) | Fn+Shift+A |
| Tile: Fill / Center | Fn+Ctrl+F / Fn+Ctrl+C |
| Tile left / right / top / bottom half | Fn+Ctrl+Arrow |
| Return to previous size | Fn+Ctrl+R |
| Tile two windows (Left & Right, Top & Bottom) | Fn+Ctrl+Shift+Arrow |
| "& Quarters" layouts | Fn+Ctrl+Option+Shift+Arrow |

Corner tiles have no default shortcut.

What the Apple page does not cover:
- Clipboard history is not mentioned. The page lists only Cmd+X, Cmd+C and Cmd+V.
- No Spaces shortcut (Ctrl+Left/Right) is listed.

Both are in the Gaps below.

#### GNOME (sources: https://help.gnome.org/users/gnome-help/stable/shell-keyboard-shortcuts.html and the schemas listed below)
Schemas: [wm keybindings schema](https://github.com/GNOME/gsettings-desktop-schemas/blob/master/schemas/org.gnome.desktop.wm.keybindings.gschema.xml.in), [mutter schema](https://github.com/GNOME/mutter/blob/main/data/org.gnome.mutter.gschema.xml.in), [gnome-shell schema](https://github.com/GNOME/gnome-shell/blob/main/data/org.gnome.shell.gschema.xml.in), [gsd media-keys schema](https://github.com/GNOME/gnome-settings-daemon/blob/main/data/org.gnome.settings-daemon.plugins.media-keys.gschema.xml.in)

| Action | Chord |
|---|---|
| Activities overview | Super (overlay-key 'Super') |
| App grid | Super+A |
| Run command | Alt+F2 |
| Switch applications | Super+Tab or Alt+Tab |
| Switch windows of the same app | Super+Above_Tab or Alt+Above_Tab ("key above Tab") |
| Cycle windows directly | Alt+Esc |
| Focus the top bar | Ctrl+Alt+Tab |
| Switch workspace left / right | Super+PgUp / PgDn, or Super+Alt+Left / Right, or Ctrl+Alt+Left / Right |
| First / last workspace | Super+Home / Super+End |
| Move window to workspace left / right | Super+Shift+PgUp / PgDn (also Super+Shift+Alt+Left / Right, Ctrl+Shift+Alt+Left / Right) |
| Move window to monitor | Super+Shift+Left / Right / Up / Down |
| Maximize / unmaximize | Super+Up / Super+Down |
| Minimize | Super+H |
| Close | Alt+F4 |
| Half-screen tiling | Super+Left / Right (mutter toggle-tiled-left / right) |
| Lock | Super+L |
| Power Off dialog | Ctrl+Alt+Delete |
| Notification list | Super+V or Super+M |
| Quick Settings | Super+S |
| Focus active notification | Super+N |
| Launch / switch to dash app N | Super+1…9 |
| New window of dash app N | Super+Ctrl+1…9 |
| Screenshot UI | Print |
| Window screenshot | Alt+Print |
| Full-screen screenshot | Shift+Print |
| Screencast | Ctrl+Shift+Alt+R |
| Switch input source | Super+Space |
| Monitor configuration | Super+P |
| Help | Super+F1 |

Not bound by default:
- File manager: the gsd "home" binding defaults to `['']` (empty).
- show-desktop: `[]`.
- Clipboard history: no default.
- Emoji: no system-wide default.

The help page has not been updated to show every schema default. It omits Super+Left/Right tiling and Super+H, which exist in the schemas.

#### KDE Plasma 6 (KWin, Spectacle, plasma-workspace, plasma-desktop and kscreenlocker source on the GitHub mirrors; docs.kde.org)
Source files:
- [KWin useractions.cpp](https://github.com/KDE/kwin/blob/master/src/useractions.cpp)
- [KWin virtualdesktops.cpp](https://github.com/KDE/kwin/blob/master/src/virtualdesktops.cpp)
- [KWin tabbox.cpp](https://github.com/KDE/kwin/blob/master/src/tabbox/tabbox.cpp)
- [KWin overvieweffect.cpp](https://github.com/KDE/kwin/blob/master/src/plugins/overview/overvieweffect.cpp)
- [Spectacle SpectacleCore.cpp](https://github.com/KDE/spectacle/blob/master/src/SpectacleCore.cpp) and [org.kde.spectacle.desktop.cmake](https://github.com/KDE/spectacle/blob/master/desktop/org.kde.spectacle.desktop.cmake)
- [Klipper klipper.cpp](https://github.com/KDE/plasma-workspace/blob/master/klipper/klipper.cpp)
- [KRunner desktop file](https://github.com/KDE/plasma-workspace/blob/master/krunner/org.kde.krunner.desktop.cmake)
- [Emojier desktop file](https://github.com/KDE/plasma-desktop/blob/master/emojier/app/org.kde.plasma.emojier.desktop)
- [Dolphin desktop file](https://github.com/KDE/dolphin/blob/master/src/org.kde.dolphin.desktop)
- [kscreenlocker kscreensaversettings.cpp](https://github.com/KDE/kscreenlocker/blob/master/settings/kscreensaversettings.cpp)
- [plasma-systemmonitor desktop file](https://github.com/KDE/plasma-systemmonitor/blob/master/org.kde.plasma-systemmonitor.desktop)
- [Konsole desktop file](https://github.com/KDE/konsole/blob/master/desktop/org.kde.konsole.desktop)

| Action | Chord |
|---|---|
| Walk through windows | Alt+Tab and Meta+Tab (both in tabbox.cpp master; reverse with Shift) |
| Overview | Meta+W |
| Grid view | Meta+G |
| KRunner (launcher / search) | Alt+Space, Alt+F2 or the Search key |
| Lock | Meta+L |
| Clipboard history at the mouse position (Klipper) | Meta+V |
| Emoji picker | Meta+. (also Meta+Ctrl+Alt+Shift+Space) |
| File manager (Dolphin) | Meta+E |
| Konsole | Ctrl+Alt+T |
| System Monitor | Meta+Esc |
| Kill window | Meta+Ctrl+Esc |
| Spectacle | Print or Meta+Shift+S |
| Full-screen screenshot | Shift+Print |
| Active-window screenshot | Meta+Print |
| Window-under-cursor screenshot | Meta+Ctrl+Print |
| Region screenshot | Meta+Shift+Print |
| Record screen / window / region | Meta+Alt+R / Meta+Ctrl+R / Meta+Shift+R |
| Quick tile left / right / top / bottom | Meta+Arrow |
| Maximize / minimize | Meta+PgUp / Meta+PgDn |
| Restore | Meta+Backspace |
| Close | Alt+F4 |
| Window operations menu | Alt+F3 |
| Show desktop | Meta+D (docs also list Ctrl+F12 "Peek at Desktop") |
| Move focus to the window in a direction | Meta+Alt+Arrow |
| Switch one desktop left / right / up / down | Meta+Ctrl+Arrow |
| Switch to desktop 1–4 | Meta+F1…F4 or Ctrl+F1…F4 |
| Move window to the adjacent desktop | Meta+Ctrl+Shift+Arrow |
| Move window to next / previous screen | Meta+Shift+Right / Left |
| Activate the window demanding attention | Meta+Ctrl+A |
| Center pointer in the focused window / on the screen | Meta+F5 / Meta+F6 |

The plasma-desktop docs page (https://docs.kde.org/stable_kf6/en/plasma-desktop/plasma-desktop/shortcuts.html) lists:
- Meta+Tab / Meta+Shift+Tab: next / previous Activity
- Alt+D chords for widgets
- Meta+= / Meta+-: zoom

This conflicts with current KWin master, which assigns Meta+Tab to the window switcher. The docs page may be stale, or the binding may differ by release. Unresolved.

### Inferences
- Taken together, Windows and KDE ship the most "Windows-like" chord set: Win/Meta+E, +V, +L, +., +D, +arrows, +Shift+arrows for monitors, plus Alt+Tab. GNOME reuses some of the same letters for different things, which trips up people who switch between systems:
  - Super+V opens notifications (Windows: clipboard).
  - Super+S opens Quick Settings (Windows: search).
  - Super+H minimizes.
- macOS keeps window snapping on Fn(Globe)+Ctrl, separate from app shortcuts on Cmd. Workspace switching (Ctrl+arrows) is also not on Cmd.

### Gaps
- macOS Spaces switching (Ctrl+Left/Right, Ctrl+1…9) and App Exposé (Ctrl+Down) are not on the fetched Apple pages. They are well known, but I did not confirm them in this session.
- macOS clipboard history: not in Apple's shortcut list. I could not confirm whether Tahoe 26 or macOS 27 Spotlight added a clipboard-history shortcut.
- Windows Win+Ctrl+Shift+arrows, Win+Shift+Up (stretch vertically), Win+Ctrl+Enter etc. were not found in the fetched portions of the page.
- KDE: whether tapping Meta alone opens the Application Launcher (Kickoff) by default is not confirmed from source. There is a related bug report: https://bugs.kde.org/show_bug.cgi?id=488824
- KDE Meta+Tab conflict: Activities (docs) vs. window switcher (KWin master). Unresolved.
- The GNOME schemas are from the development branch. Exact release mapping (GNOME 47/48/49) not verified.

## Which ones do power users and productivity guides consistently rank as most valuable?

### Takeaway
I did not do a systematic survey of productivity rankings within my tool budget. Treat any "top" list in the final report as opinion or inference, except where noted below.

### Cited Findings
- Tech outlets cover macOS Sequoia tiling shortcuts as a notable productivity feature. Examples: "Every macOS Sequoia Window Tiling Shortcut" ([SlashGear](https://www.slashgear.com/1673225/macos-sequoia-window-tiling-shortcuts)) and "How to use window tiling with macOS Sequoia" ([Computerworld](https://www.computerworld.com/article/3550352/how-to-use-window-tiling-with-macos-sequoia.html)). Tom's Guide also has "9 MacBook keyboard shortcuts you need to know first" ([Tom's Guide](https://www.tomsguide.com/computing/macos/9-macbook-keyboard-shortcuts-you-need-to-know-first)). These are search-result titles only; I did not read the articles.

### Inferences
These are my inferences, not sourced rankings. The actions that appear on every OS and in every vendor's top-level shortcut list are likely the highest-value set:
- app/window switching
- launcher/search
- screenshot region
- lock
- snap/tile
- workspace switch
- move window to monitor
- clipboard history where available

### Gaps
- No consensus ranking was collected from How-To Geek, The Verge or similar.

## Which defaults changed recently?

### Takeaway
Recent changes I could confirm:
- macOS (Sequoia 15 onward): native tiling on Fn/Globe+Ctrl.
- Windows 11: Win+C now opens Copilot, Win+Z opens snap layouts, PrtScn now opens region capture. The Copilot key can be remapped.
- KDE Plasma 6.6/6.7: virtual-desktop and Present Windows defaults moved from Ctrl to Meta.
- KDE Plasma 6: Overview on Meta+W.
- GNOME: Super+S for Quick Settings and Super+V/M for notifications are current schema defaults.

### Cited Findings
- Windows: Win+C "Open Microsoft Copilot or Microsoft 365 Copilot", falling back to Windows search if Copilot is unavailable. PrtScn now "captures a screen region to the clipboard" (it was previously a full-screen capture; the old behaviour is my inference from memory, not checked against an old page). — [Microsoft](https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec)
- Windows Copilot key: hardware makers began shipping it in 2024. It "sometimes replaces the Right Ctrl key or Context Menu key". It can be remapped to Context menu or Right Ctrl under Settings > Bluetooth & devices > Keyboard. The page frames this as a "future Windows 11 update" and names no build. — [Microsoft](https://support.microsoft.com/en-us/accessibility/windows/copilot/understand-updates-to-the-copilot-key-on-windows-devices). Press coverage: [TechRepublic](https://techrepublic.com/article/news-windows-11-copilot-key-remapping), [Windows Central](https://www.windowscentral.com/software-apps/windows-11/windows-11-is-finally-letting-you-change-what-the-copilot-key-does).
- macOS tiling: Fn-Control shortcuts, with an "& Quarters" layout. The tiling guide's version selector offers Sequoia 15, Tahoe 26 and macOS 27. — [Apple](https://support.apple.com/guide/mac-help/mchl9674d0b0/mac)
- macOS Tahoe 26 added Fn+Shift+A to show Apps. — [Apple](https://support.apple.com/en-us/102650)
- KDE: bug 508187 moved desktop switching from Ctrl+F1–F4 to Meta+F1–F4, and also changed Present Windows shortcuts away from Ctrl+F7/F9/F10. The commit message reads "This is system level behavior and should use Meta by default." It was merged 22 Jan 2026, cherry-picked to Plasma/6.6, and is marked fixed in 6.7.0. Ctrl+F1–F4 remain as secondary bindings in the source. — [KDE Bugzilla](https://bugs.kde.org/show_bug.cgi?id=508187); [virtualdesktops.cpp](https://github.com/KDE/kwin/blob/master/src/virtualdesktops.cpp)
- KDE Overview Meta+W and Grid Meta+G. — [overvieweffect.cpp](https://github.com/KDE/kwin/blob/master/src/plugins/overview/overvieweffect.cpp)

### Inferences
- Because of the KDE Ctrl to Meta move, older guides that cite Ctrl+F1–F4 or Ctrl+F9/F10 for KDE are partly outdated.

### Gaps
- Windows 24H2 vs 25H2: the specific snap-layout changes (e.g. snap suggestions, Win+Z numbering) were not confirmed by build number.
- GNOME 46–49 per-version changelog of default keybindings: not researched. I could only see current schema defaults.
- Plasma 6.0 changes, e.g. the Overview / Meta key behaviour at launch: not confirmed from release notes.

## Which chords are reserved by the OS and cannot be rebound by user tools?

### Takeaway
On Windows:
- Win+L cannot be intercepted by a low-level keyboard hook (and therefore not by AutoHotkey). It can only be disabled via the DisableLockWorkstation policy value.
- Ctrl+Alt+Del is the secure attention sequence. Even AutoHotkey's docs note the system's "aggressive detection" of it.
- Most other Win+ shortcuts (e.g. Win+E, Win+R) are overridable.

macOS and Linux desktops were not confirmed from official sources in this session.

### Cited Findings
- "Some keys combinations cannot be intercepted by a LL Keyboard Hook. But they can be disabled with Registry." Examples:
  - Win+L: DisableLockWorkstation=1 under HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System
  - Win+G / Game Bar: AppCaptureEnabled=0 under HKCU\...\GameDVR

  Source: Microsoft Q&A, a community answer rather than official documentation. — [Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/1286619/blocking-windows-hotkeys-in-an-application)
- AutoHotkey: "Windows' built-in hotkeys such as Win+E (#e) and Win+R (#r) can be individually overridden". Pressing Ctrl+Alt+S may make the system "behave as though you pressed Ctrl+Alt+Del" because of "the system's aggressive detection of this hotkey". — [AutoHotkey v2 docs](https://www.autohotkey.com/docs/v2/Hotkeys.htm)
- On Windows, Ctrl+Alt+Del "Opens the security screen". — [Microsoft](https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec)
- On GNOME, Ctrl+Alt+Delete shows the Power Off dialog (a normal rebindable shell binding). — [GNOME Help](https://help.gnome.org/users/gnome-help/stable/shell-keyboard-shortcuts.html)
- On GNOME/mutter Wayland, Ctrl+Alt+F1…F10 switch VT/session. These are defined in [org.gnome.mutter.wayland schema](https://github.com/GNOME/mutter/blob/main/data/org.gnome.mutter.wayland.gschema.xml.in).
- macOS Cmd+Q is a per-app "Quit the current app" menu command, not an OS-reserved global. — [Apple](https://support.apple.com/en-us/102650)

### Inferences
- On macOS, Cmd+Q is implemented by each app's menu. Apps and tools like Karabiner can remap it, so it is not "reserved" the way Win+L is.
- Ctrl+Cmd+Q (lock) and Option+Cmd+Esc (force quit) are system-level. I did not verify whether they can be overridden.
- On Wayland (GNOME, KDE), third-party tools cannot grab arbitrary global keys at all. They must go through the compositor's own settings or the GlobalShortcuts portal. This is an inference from general knowledge; it was not verified in this session.

### Gaps
- No official Microsoft doc explicitly listing non-interceptable hotkeys was found. The Win+L claim rests on the community Q&A plus the documented policy key.
- No Apple doc on reserved or secure-input shortcuts was found.
- No KDE/GNOME doc on Wayland global-shortcut restrictions was fetched.

## Typical German keyboard (QWERTZ) problems with default shortcuts

### Takeaway
The main QWERTZ problem is shortcuts tied to the "`" (grave) key:
- On macOS, Cmd+` becomes Cmd+< on a German layout, and it sometimes breaks.
- GNOME avoids the problem by binding the physical "Above_Tab" key, which is ^ on QWERTZ.

Shortcuts using ; = / [ ] need Shift or AltGr on QWERTZ. That affects Windows Win+; (the alternative emoji chord) and KDE Meta+= (zoom). The primary emoji chords (Win+. and Meta+.) are fine.

### Cited Findings
- macOS: switching between an app's windows is Cmd+` on US layouts ([Apple](https://support.apple.com/en-us/102650)). On German QWERTZ it is "command + <" (the key right of left Shift) ([Sir Apfelot](https://www.sir-apfelot.de/en/?p=50691)). Comment-section reports from the same page (anecdotal):
  - It stopped working on a new German MacBook. The fix was assigning "Fokus in nächstes Fenster" in System Settings > Keyboard > Keyboard Shortcuts.
  - With a US keyboard and German input, Cmd+Shift+` works.
  - Related Apple Community thread: "Toggling a Window — a change (or bug) in Ventura? (German QWERTZ-Keyboard)" — [Apple Discussions](https://discussions-jp-prz.apple.com/thread/254393692)
  - Microsoft Teams forum thread: "shortcut cmd+` for switching windows does not work in new Teams macOS" — [Microsoft Tech Community](https://techcommunity.microsoft.com/discussions/microsoftteams/shortcut-cmd---for-switching-windows-does-not-work-in-new-teams-macos/3980367/replies/4060817)
- GNOME binds switch-group to `<Super>Above_Tab` / `<Alt>Above_Tab`, a layout-independent "key above Tab". The help page describes it as "key above Tab on US keyboards". — [wm schema](https://github.com/GNOME/gsettings-desktop-schemas/blob/master/schemas/org.gnome.desktop.wm.keybindings.gschema.xml.in); [GNOME Help](https://help.gnome.org/users/gnome-help/stable/shell-keyboard-shortcuts.html)
- KWin has an autotest for layout handling: "KEY_GRAVE is 'ё' in the RU layout and '`' in the US layout". This shows KWin deals with non-US keys explicitly. — [kwin globalshortcuts_test.cpp](https://github.com/KDE/kwin/blob/master/autotests/integration/globalshortcuts_test.cpp)
- Windows emoji panel: Win+. or Win+; ([Microsoft](https://support.microsoft.com/en-us/windows/keyboard-shortcuts-in-windows-dcc61a57-8ff0-cffe-9796-cb9706c75eec)). On QWERTZ, ";" is Shift+, so Win+; effectively becomes Win+Shift+,. Win+. still works as one keypress (my inference from the layout).
- KDE zoom: Meta+= / Meta+- ([docs.kde.org](https://docs.kde.org/stable_kf6/en/plasma-desktop/plasma-desktop/shortcuts.html)). On QWERTZ, "=" is Shift+0. Inference: this becomes awkward or ambiguous.

### Inferences
- These defaults work fine on QWERTZ because they use letters, arrows, Tab, Print, PgUp/PgDn or "." only:
  - Win+Shift+S
  - Meta+Shift+S
  - Super/Meta/Win+arrows
  - Win+V, Meta+V
  - Win+., Meta+.
- Ctrl+Cmd+Space works on QWERTZ.
- AltGr on Windows equals Ctrl+Alt. Some app or global Ctrl+Alt+letter shortcuts can therefore collide with AltGr characters (@ = AltGr+Q, € = AltGr+E, { [ ] } = AltGr+7–0, \ = AltGr+ß). This is general knowledge, not sourced in this session. It is relevant to KDE Konsole's Ctrl+Alt+T and GNOME's Ctrl+Alt+arrows (arrows are safe).

### Gaps
- No official vendor document on QWERTZ-specific shortcut problems was found. The evidence is community or anecdotal.
- The AltGr = Ctrl+Alt collision on Windows was not sourced here.
