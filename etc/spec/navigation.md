# Navigation

Reference app v0.1.17 (7d83e0cad9), specified 2026-12-20. Screenshots: ~/tmp/mikage-parity/spec/navigation/

Placeholders: "<app>" is the product name shown in the UI, "<cli>" its CLI name. "mod" is Cmd on macOS and Ctrl elsewhere. Shortcuts are written as the app displays them on macOS (⇧ Shift, ⌥ Option, ⌘ Cmd). Paths are relative to the reference repository.

## Window chrome and layout

- **Three-column layout** [core] — A left sidebar (thread inbox), the main thread view, and an optional right panel. The header of the main view shows a breadcrumb "Project / Thread title". Clicking the project part opens a project switcher popover ("Search projects...", project list with a pin button per row, "Add project" at the end). The thread part opens "Thread actions for <title>". Top right has three toggle icons: thread details panel, terminal drawer, right panel. Viewport in testing was 1280x577 and the layout held.
  Driven: yes (02-after-pair.png, 59-breadcrumb-project-menu.png)
  Source: apps/web/src/components/AppSidebarLayout.tsx, apps/web/src/components/chat/ChatHeader.tsx

- **Sidebar header** [core] — Top row: a sidebar toggle icon, then the brand "<app>" as a link (accessible name "<app> home") to "/". Second row: "Search" field trigger, a filter icon (project scope menu), and a new-thread icon. On desktop only, back and forward arrow buttons appear with tooltips "Go back (⌘[)" and "Go forward (⌘])". When the connected environment is a staging or dev build, a tinted backdrop and an environment pill appear in the header.
  Driven: yes (02-after-pair.png)
  Source: apps/web/src/components/sidebar/SidebarChrome.tsx, apps/web/src/components/sidebar/SidebarThreadHeader.tsx

- **Sidebar footer** [core] — A row of icon buttons: Settings, Pull requests, Issues, Usage. Each of the last three can be hidden in Settings > General > Sidebar > "Navigation entries" (summary "N of 3 on", button "Show all navigation entries"). Settings shows a warning dot when an MCP server failed. On the right the footer shows, when relevant: an undo button for the last sidebar triage action, an update pill, and a yellow warning triangle for host pressure (hover text "<machine> is overloaded"). On utility pages (pull requests, issues, usage) the footer becomes a "Back" button.
  Driven: yes (17-snoozed-undo-toast.png, 43-settled-with-undo.png)
  Source: apps/web/src/components/sidebar/SidebarChrome.tsx, apps/web/src/components/settings/SidebarNavigationSettings.tsx

- **Collapse and resize the sidebar** [core] — mod+b toggles the sidebar (command sidebar.toggle, label "Sidebar: Toggle"). Collapsed, the main view takes the full width and the header keeps a sidebar toggle at the far left. The sidebar edge can be dragged to resize; dragging it past a minimum hides it. The state persists per device.
  Driven: yes (52-sidebar-collapsed.png)
  Source: packages/shared/src/keybindings.ts, apps/web/src/components/ui/sidebar.tsx, docs/user/thread-sidebar.md

- **Window title** [common] — Desktop: "Project / Thread". Web: "Project / Thread - <app> (Beta)". A thread with no project uses "No project". With Settings "Screen reader window title" on, the title leads with status: "Status: Thread - Project" (status strings come from the thread status pill, for example "Working", "Pending Approval"). Before the app loads, the document title is the bare app name.
  Driven: no (title bar not visible in the headless browser; read from code)
  Source: apps/web/src/branding.logic.ts, apps/web/src/appInit.tsx, apps/web/src/components/Sidebar.logic.ts

- **Desktop application menu** [common] — Electron menu. App menu: "About <app>", "Check for Updates...", "Settings..." (mod+,), Services, "Hide <app>", "Hide Others", Show All, "Quit <app>". File: "Settings...", "Close Window" (mod+w; it closes developer tools instead when they are focused). Edit: Undo, Redo, Cut, Copy, Paste, "Paste as Text" (mod+shift+v), Delete, Select All, Speech (Start/Stop Speaking). View: Reload (mod+r), Force Reload (shift+mod+r), Toggle Developer Tools (alt+cmd+i on macOS, ctrl+shift+i elsewhere), "Use Custom Frontend…", Actual Size (mod+0), Zoom In (mod+=, mod+plus, mod+shift+=), Zoom Out (mod+-), numpad variants, Toggle Full Screen. Window: Minimize, Zoom, "Bring All to Front". Help: "Check for Updates...".
  Driven: no (desktop only; tested in a browser)
  Source: apps/desktop/src/window/DesktopApplicationMenu.ts

- **Quit confirmation** [niche] — Desktop setting quitConfirmationMode: "direct", "hold" (default) or "double-click". Hold: keep Cmd+Q held 1.2 s. Double-click: press Cmd+Q twice within 500 ms. An overlay explains what to do.
  Driven: no (desktop only)
  Source: packages/contracts/src/settings.ts, docs/user/keybindings.md

- **History navigation** [common] — mod+[ and mod+] go back and forward in app history (when "!terminalFocus"). Desktop shows arrow buttons in the sidebar header.
  Driven: no (desktop buttons absent in the browser; the shortcut is the same router history as the browser's)
  Source: packages/shared/src/keybindings.ts, apps/web/src/components/sidebar/SidebarChrome.tsx

- **Focus cycling between areas** [niche] — F6 and Shift+F6 (also mod+F6, mod+shift+F6) move focus between workspace areas: sidebar, thread, composer, right panel, terminal. Palette commands "Focus Next Workspace Area" and "Focus Previous Workspace Area". Closing the command palette returns focus to where it was.
  Driven: no (read from code and docs)
  Source: packages/shared/src/keybindings.ts, docs/user/keyboard-focus.md

- **Pop-out thread windows** [niche] — Behind the setting threadPopoutWindowsEnabled (default false). Thread menu "Pop out into window" opens a thread in its own desktop window; in that window the item becomes "Return to main window". Command thread.popout has no default key.
  Driven: no (desktop only, off by default)
  Source: packages/contracts/src/settings.ts, apps/web/src/components/threadActionMenu.logic.ts

## Thread list (sidebar inbox)

- **Inbox sections** [core] — The list is partitioned, in priority order, into Snoozed, Settled, Pinned, Working, then Active. Pinned threads sit at the top under a "Pinned" boundary (shown while dragging). Active threads follow with no header. "Working", "Snoozed" and "Settled" are collapsible shelf headers with a muted count on the right and a chevron ("Snoozed 1", "Settled 0"). An empty section header still shows with count 0 when relevant.
  Driven: yes (11-sidebar-working-section.png, 18-snoozed-shelf-expanded.png, 42-pinned-section.png, 45-settled-shelf.png)
  Source: packages/client-runtime/src/state/threadList.ts, apps/web/src/components/sidebar/SidebarListMarkers.tsx, apps/web/src/components/Sidebar.tsx

- **Working shelf** [common] — Setting sidebarWorkingShelfEnabled, default on. Threads that are running or monitoring fold into a collapsed "Working N" shelf at the bottom of the active list. When a thread needs the user (approval, input, failure, completion), it leaves the shelf and returns to the top of the inbox. Thread groups never move into Working. Settings copy: "Fold working and monitoring threads into a Working section. They return to the top of the inbox when they need you. The boring sidebar in Labs has no Working section."
  Driven: yes (11-sidebar-working-section.png)
  Source: packages/client-runtime/src/state/threadList.ts, apps/web/src/components/settings/SettingsPanels.tsx

- **Sort order** [core] — Active threads sort by their order key (manual drag order with newest activity first); with the Working shelf on, threads that come back from Working go to the top in return order. Working sorts by last send time. Snoozed sorts by wake time, soonest first. Settled sorts newest settled first. Thread sort setting: "updated_at" (default) or "created_at".
  Driven: partly (observed order in 02-after-pair.png and 42-pinned-section.png; the rules are from code)
  Source: packages/client-runtime/src/state/threadList.ts, packages/contracts/src/settings.ts

- **Settled paging** [common] — The Settled shelf shows the first 10 threads, then loads 25 more per page from the server as you scroll. A load failure shows "Could not load older threads. Retry".
  Driven: no (not enough settled threads on the test server)
  Source: apps/web/src/components/Sidebar.tsx, packages/client-runtime/src/state/threadList.ts

- **Thread row layout** [core] — Default row has three lines. Top: project icon (two-letter monogram in a tinted square, or a favicon), project name, flexible space, relative time ("now", "1m", "2h") or a status label. Middle: title, truncated with an ellipsis. Bottom: environment (laptop icon and machine name), then space, terminal count, subagents, pull request badge, issue badge, and the agent (provider) icon. Branch is hidden by default. Hovering a row replaces the time with a clock button (accessible name "Snooze thread") and "✓ Settle" (accessible name "Settle thread"). The selected row is highlighted.
  Driven: yes (02-after-pair.png, 41-woke-thread.png)
  Source: apps/web/src/components/sidebar/SidebarThreadRow.tsx, packages/shared/src/sidebarRowLayout.ts

- **Row hover card** [common] — Hovering a row for a moment shows a card to the right: full title, then rows for project, machine, branch, and model (with provider icon).
  Driven: yes (18-snoozed-shelf-expanded.png, 41-woke-thread.png)
  Source: apps/web/src/components/sidebar/SidebarThreadRow.tsx

- **Customizable row layout** [niche] — Settings "Sidebar thread rows" > "Customize" opens an editor with four lines: Top, Middle, Bottom, Hidden. Items: title, projectIcon, projectName, environment, branch, terminals, pullRequest, issues, agents, subagents, time, spacer. Environment and branch have "wide" or "compact" forms; title has "truncate" or "wrap". Up to 6 spacers. "Row height": "Same height" (keeps Middle and Bottom lines even when empty) or "Fit each thread".
  Driven: no (read from code)
  Source: packages/shared/src/sidebarRowLayout.ts, apps/web/src/components/settings/SidebarRowLayoutRow.tsx

- **Row status labels** [core] — The time slot shows a status when one applies: "Setting up", "Goal", "Working" (with elapsed time, e.g. "Working 0s"), "Waiting", "Approval", "Input", "Needs you", "Request", "Limited", "Failed", "Woke", "Done". Working shows a spinner. A thread with an unsent composer draft shows "Unsent draft". A thread created offline shows "Waiting to sync with its environment". A handed-off thread shows "Handed off from <machine>". A woken thread has a "Dismiss Woke notification" button.
  Driven: yes ("Working" in 11-sidebar-working-section.png, "Approval" in 35-sidebar-status-approval.png)
  Source: apps/web/src/components/sidebar/SidebarThreadRow.tsx, apps/web/src/components/Sidebar.logic.ts

- **Status pill (header and title)** [common] — Same states rendered as a pill with a color: "Pending Approval", "Needs you" / "Awaiting Input", "Guest Request", "Connecting" / "Reconnecting" / "Offline", "Working", "Waiting", "Failed", "Plan Ready", "Completed".
  Driven: no (read from code)
  Source: apps/web/src/components/Sidebar.logic.ts

- **Unread state** [common] — A thread whose last run completed while the user was elsewhere is unread (bold title). Menu item "Mark unread" appears only for a completed, not running thread. Command thread.toggleRead ("Thread: Toggle Read/Unread") has no default key.
  Driven: no (no unread thread was produced during testing)
  Source: apps/web/src/components/threadActionMenu.logic.ts, apps/web/src/components/settings/KeybindingsSettings.logic.ts

- **Row keyboard and mouse** [core] — Click or Enter/Space opens the thread. Double-click (no modifiers) or F2 starts inline rename; an empty title is rejected with "Thread title cannot be empty". Right-click, Shift+F10 or the ContextMenu key opens the row menu. Up/Down move between rows, Right/Left expand and collapse shelves and groups, Tab leaves the list.
  Driven: partly (right-click and click driven: 13-thread-row-context-menu.png; keys from docs)
  Source: apps/web/src/components/sidebar/SidebarThreadRow.tsx, docs/user/keyboard-focus.md

- **Multi-select and bulk actions** [common] — Shift-click selects a range, mod-click toggles a row. Right-click on a selection opens a bulk menu: "Snooze (N)", "Settle (N)", "Mark unread (N)", "Delete (N)".
  Driven: no (avoided changing other agents' threads)
  Source: apps/web/src/components/Sidebar.tsx

- **Jump to thread by number** [core] — mod+1 through mod+9 open the Nth visible thread (thread.jump.N, desktop only, not while the model picker is open). Holding mod for 200 ms shows number hints on the first nine rows. On desktop, Ctrl+Tab and Ctrl+Shift+Tab cycle threads in the same order; mod+shift+] and mod+shift+[ do it everywhere.
  Driven: no (mod+N is desktop-only; browsers claim Ctrl+Tab)
  Source: packages/shared/src/keybindings.ts, apps/web/src/components/Sidebar.logic.ts, docs/user/keybindings.md

- **Recent thread switcher** [niche] — Commands thread.recent.next and thread.recent.previous ("Recent Threads: Next/Previous"), unbound by default. Pressing the bound key while holding Ctrl opens a list "Recent threads" ordered by last visit; further presses move the highlight ("N of M"); releasing Ctrl opens the highlighted thread ("Release to open"); Escape cancels. A single tap jumps to the previous thread without showing the list.
  Driven: no (unbound by default)
  Source: apps/web/src/components/recentThreads/RecentThreadSwitcher.tsx, apps/web/src/components/recentThreads/recentThreadSwitcher.logic.ts

- **Drag and drop in the list** [common] — Drag rows to reorder Active, to move between Pinned and Active (a "Pinned" boundary label appears), and onto the Settled shelf to settle (dashed placeholder box). Dragging across several rows settles the range; Escape cancels. Dropping files onto a thread row attaches them to that thread's composer ("Drop files on a thread to attach them.").
  Driven: no (drag gestures were not exercised)
  Source: apps/web/src/components/sidebar/SidebarListMarkers.tsx, apps/web/src/components/sidebar/SidebarFolderDrop.tsx, docs/user/thread-sidebar.md

- **Subagent threads** [niche] — Subagent threads are hidden from the top level and shown under their parent; the row's bottom line shows a subagent count. Palette "Show subagents" lists them.
  Driven: no (no subagents on the server)
  Source: packages/client-runtime/src/state/threadList.ts

## Triage: pin, settle, snooze, archive, delete

- **Pin** [core] — Row menu "Pin"/"Unpin", header menu "Pin thread"/"Unpin thread", shortcut mod+shift+p (thread.pin, menu shows ⇧⌘P). Pinned threads move to the top; the row's top line shows a pin glyph before the project name. Unpinning asks for a second click if confirmThreadUnpin is on (default off).
  Driven: yes (42-pinned-section.png)
  Source: apps/web/src/components/threadActionMenu.logic.ts, packages/shared/src/keybindings.ts

- **Settle** [core] — "Settle" in the row menu, the hover "✓ Settle" button, or mod+shift+s (thread.settle). The thread moves into the Settled shelf and the app navigates to the next thread. "Un-settle" moves it back. Any new activity un-settles a thread automatically.
  Driven: yes (43-settled-with-undo.png, 45-settled-shelf.png, 46-settled-row-menu.png)
  Source: apps/web/src/components/threadActionMenu.logic.ts, packages/client-runtime/src/state/threadSettled.ts

- **Auto-settle** [common] — Settings > Threads > Auto-settle. "Auto-settle merged threads" (default on): "Settle a thread when its pull request merges. Closed pull requests still settle automatically." "Auto-settle inactive threads": "Sidebar threads with no activity for this long settle automatically." "Days of inactivity before auto-settle", 1 to 90, default 7, with "Any new activity un-settles a thread automatically." "Keep threads with a PR": "Inactivity does not settle threads with a pull request. Merge and close still do." Per thread, header menu "Auto-settle behavior" > "Follow settings" / "Never".
  Driven: yes (settings page, 51-settings-threads.png); the timer itself not driven
  Source: packages/contracts/src/settings.ts, apps/web/src/components/settings/SettingsPanels.tsx

- **Snooze menu** [core] — Row menu "Snooze" submenu, the hover clock button, or the header menu "Snooze thread". Default choices, each with its wake time on the right: "In 1 hour", "In 3 hours", "This evening" (6:00 PM), "Tomorrow" (9:00 AM), "Monday" (9:00 AM, labelled "Next week" when Monday is next), then "Indefinitely" and "Custom…". Choices that have already passed today are left out, and choices that land on the same minute are merged. Labels: "In N minutes/hours", "This morning/afternoon/evening" by hour (before 12, before 17, later), "Tomorrow", weekday name or "Next <Weekday>".
  Driven: yes (14-snooze-submenu.png)
  Source: packages/client-runtime/src/state/threadSettled.ts, apps/web/src/components/threadActionMenu.logic.ts

- **Custom snooze** [common] — Dialog "Custom snooze", subtitle "Choose when snoozed threads return to your inbox." Tabs "Date and time" (fields Date, Time) and "Duration" ("Snooze for" number plus Unit: Minutes, Hours, Days). Link "Edit snooze options". Buttons Cancel, Snooze. Errors: "Choose a valid date and time in the future.", "Enter a positive duration.". If the time passes before submit: "That snooze time has passed. Choose another time."
  Driven: yes (15-custom-snooze-dialog.png, 16-custom-snooze-duration.png)
  Source: apps/web/src/components/CustomSnoozeDialog.tsx, apps/web/src/components/Sidebar.tsx

- **Snoozed state and wake** [core] — Snoozed threads sit in the Snoozed shelf with an alarm glyph and the remaining time ("2h"). Indefinite snooze is stored as 9999-12-31T23:59:59Z. A thread wakes when its time comes or when it needs the user (approval, input), returning to the top of the inbox with the "Woke" label. Manual wake: row menu "Wake", hover "Wake thread now", header "Wake thread".
  Driven: yes (19-settled-shelf-empty.png shows "2h", 40-snoozed-row-context-menu.png shows "Wake", 41-woke-thread.png after waking)
  Source: packages/client-runtime/src/state/threadSettled.ts, apps/web/src/components/sidebar/SidebarThreadRow.tsx

- **Snooze options setting** [common] — Settings > Threads > Snooze > "Snooze options": "Choices in every snooze menu, listed soonest first. Weekdays mean the next one after today." Each option is "In N hour(s)", or "Today/Tomorrow/<Weekday> at HH:MM". "Add option", up to 8 ("Up to 8 options"), up to 30 days out. Row hints "Passed for today", "Duplicate of an option above", "Same time as an option above". Live preview: "Menu now: In 1 hour · In 3 hours · This evening · Tomorrow · Indefinitely". With none: "Menus offer only Custom…".
  Driven: yes (51-settings-threads.png)
  Source: apps/web/src/components/settings/SnoozePresetsSettings.tsx, packages/contracts/src/settings.ts

- **Undo for triage** [core] — After settle, snooze, unpin, archive or draft discard, the footer shows an undo button ("⌘Z to undo") for 5 seconds, with a notice "Settled," / "Snoozed," / "Unpinned," / "Archived," / "Discarded," plus a count for bulk actions. mod+z (thread.undo, when not in a terminal or text field) undoes.
  Driven: yes (17-snoozed-undo-toast.png, 43-settled-with-undo.png; the button expired before it could be clicked)
  Source: apps/web/src/components/sidebar/SidebarThreadUndoNotice.tsx, packages/shared/src/keybindings.ts

- **Archive** [core] — Row menu "Archive", header menu "Archive thread". Disabled while a run is active. Archived threads leave the sidebar. With confirmThreadArchive on (default off; setting copy "Require a second click on the inline archive action") a dialog asks 'Archive thread "<title>"?'.
  Driven: yes (47-archived-undo.png)
  Source: apps/web/src/components/threadActionMenu.logic.ts, apps/web/src/components/Sidebar.tsx

- **Archive page** [common] — Settings > Archive. Search "Search archived threads". Threads grouped under project headings, each card shows title and "Archived just now · Created 4m ago" with icon buttons Unarchive and Delete. Empty: "No archived threads" / "Threads you archive stay here and can be restored at any time." with two cards "Archive a thread — From its menu in the sidebar." and "Settled threads — Cleared from Settled."
  Driven: yes (32-settings-archive.png, 48-settings-archive-list.png, 50-archive-after-delete.png)
  Source: apps/web/src/components/settings/ArchivedThreadsPanel.tsx

- **Delete** [core] — Row menu "Delete…" (red). Confirmation (confirmThreadDelete default on): 'Delete thread "<title>"?' / "This permanently clears conversation history for this thread." / Cancel, Confirm. After deleting the open thread the app opens the newest unsettled thread in the same project.
  Driven: yes (49-delete-confirm.png)
  Source: apps/web/src/components/Sidebar.tsx, apps/web/src/components/Sidebar.logic.ts

- **Row context menu** [core] — Groups separated by lines. 1: Pin/Unpin, Snooze ▸ (or Wake), Settle/Un-settle, Mark unread. 2: "Rename…", "Regenerate title" ("Regenerating…" while busy), group items ("Add to group…", "Move to group…", "Remove from group" when groups are on), "Move to project…" (disabled while running), "Turn into project". 3: "Pop out into window"/"Return to main window" (if enabled), hand-off ("Continue on another machine…", "Share with guest…" when enabled), "Copy link", "Copy other ▸" (Thread ID, Branch, Path). 4: "Archive", "Delete…". Read-only connections disable items that change the thread except triage.
  Driven: yes (13-thread-row-context-menu.png, 40-snoozed-row-context-menu.png, 46-settled-row-menu.png)
  Source: apps/web/src/components/threadActionMenu.logic.ts

- **Thread header menu** [common] — "Thread actions for <title>": "Find in thread", "Pop out", "New thread on <branch>", Pin/Unpin thread, Settle/Un-settle thread, Snooze/Wake thread, group items, "Rename thread", "Regenerate title", "Mark unread", "Share with guest", "Move to project…", "Continue on another machine…", "Turn into project", "Auto-settle behavior ▸", "Copy link", "Copy other ▸", "Project settings", "Archive thread", "Delete". Draft threads get a short menu: "Copy ▸ Path/Branch", "Project settings", "Discard draft".
  Driven: no (read from code; the row menu was driven instead)
  Source: apps/web/src/components/threadActionMenu.logic.ts

- **Copy thread reference** [common] — mod+shift+c (thread.copyReference, "Copy Link: Right Panel or Thread") copies a link to the thread, or to the open right-panel item. Palette: "Copy thread <title>".
  Driven: no (clipboard not checked)
  Source: packages/shared/src/keybindings.ts, apps/web/src/components/CommandPalette.tsx

## Search and filters

- **Sidebar thread search** [core] — Click "Search" to turn the row into a field "Search threads" with a clear button ("Clear thread search"). Typing filters the list into compact one-line rows ("Thread search results"). Matches on title, branch, project, environment and PR number rank first; then message-content matches from the server ("Searching thread messages…"). Errors: "Couldn't search thread messages", "Thread search is unavailable on this server.". No result: "No threads found". Escape clears and closes.
  Driven: yes (20-sidebar-search-open.png, 21-sidebar-search-results.png, 22-sidebar-search-empty.png)
  Source: apps/web/src/components/sidebar/SidebarThreadHeader.tsx, packages/client-runtime/src/state/threadList.ts

- **Recent searches** [common] — Focusing an empty search field lists "Recent searches" (max 10, trimmed, deduplicated, newest first) and "Clear search history". Stored per browser in localStorage.
  Driven: yes (23-sidebar-search-recent.png)
  Source: packages/client-runtime/src/searchQueryHistory.ts, apps/web/src/components/Sidebar.tsx

- **Project scope filter** [core] — The filter icon opens a menu with "Search projects...", "Add project", "All projects", then each project (monogram + name). Click picks one project; Shift+click or Shift+Enter adds to a multi-select; Ctrl+click, ContextMenu or Shift+F10 opens that project's settings. Hovering a project row shows a gear ("Project settings for <name>") and a pin button. "No matching projects." when the search misses. When scoped, the filter icon becomes the project's monogram and the label reads "Projects: a, b". Empty scoped list: "No threads in <project> yet" (or "No active threads in <project>"; plural variants "...in these projects") with a "Show all projects" button.
  Driven: yes (24-project-scope-menu.png, 25-project-scoped-empty.png, 26-project-scope-menu-selected.png)
  Source: apps/web/src/components/sidebar/SidebarProjectScopeMenu.tsx, apps/web/src/components/Sidebar.tsx

- **Environment filter** [niche] — With more than one connected machine, a filter "Filter environments": "All environments", "This machine", then each environment. Shows "No environments" when none.
  Driven: no (one machine connected)
  Source: apps/web/src/components/sidebar/SidebarEnvironmentFilter.tsx

- **"Show more" for long lists** [niche] — Project-grouped lists show a limited number of threads with "Show all" / "Show less" toggles.
  Driven: no
  Source: apps/web/src/components/Sidebar.tsx

## Projects

- **Project identity in the list** [core] — Every thread shows its project's monogram (first two letters, tinted per project) or a chosen icon/favicon. Threads with no project use a dashed square and "No project". Projects with matching repositories on several machines are combined into one project group by default.
  Driven: yes (02-after-pair.png)
  Source: apps/web/src/components/sidebar/SidebarThreadRow.tsx, packages/contracts/src/settings.ts

- **Project grouping and order settings** [common] — Settings > General > Sidebar: "Project grouping" ("Combine matching repositories across environments."; modes repository (default), repository_path, separate) and "Project order": "Last user message" (default), "Created at", "Manual".
  Driven: yes (27-settings-general.png)
  Source: packages/contracts/src/settings.ts, apps/web/src/components/settings/SettingsPanels.tsx

- **Add project: sources** [core] — From the palette "Add project", the scope menu "Add project", the empty sidebar, or the onboarding hero. If several environments are connected, an "Environments" step comes first ("Connect an environment"; "No connected environment can add a project"). Then "Sources": "New project — Start a new Git repository from a name", "Local folder — Browse a folder on disk", "Git URL — Clone from a remote URL", "GitHub repository — Clone GitHub owner/repo". Footer: "↑↓ Navigate", "Enter Select", "Backspace Back", "Esc Back".
  Driven: yes (55-palette-add-project-sources.png)
  Source: apps/web/src/components/CommandPalette.tsx, apps/web/src/components/CommandPalette.logic.ts

- **Add project: browse local folder** [core] — The palette input turns into a path field starting at "~/" (configurable in Settings > Threads "Add project starts in"; empty means "~/"). Placeholder "Enter path (e.g. ~/projects/my-app)". The list shows "Directories" of the typed path with ".." to go up; typing filters. An "Add Enter" button at the right adds the typed folder. Enter on a typed path adds it and opens a new draft thread in it ("What should we build in <project>?"). Errors: "Failed to add project", "Relative paths require an active project.", "Windows-style paths are only supported on Windows.".
  Driven: yes (56-palette-browse-folder.png, 57-palette-browse-typed-path.png, 58-project-added.png)
  Source: apps/web/src/components/CommandPalette.tsx, apps/web/src/components/settings/settingsSearch.ts

- **Add project: clone and create** [common] — Git URL: "Enter a Git clone URL and press Enter to continue.", then "Choose a destination path and press Enter to clone."; failures "Clone failed", "Repository lookup failed". New project: name field "Project name", "Press Enter to create this folder and add it as a project.", optional "Create private repository on <host>", buttons "Create & Clone" / "Create & Add". Setting "Clone into host folders": "Clones go to github.com/owner/repo under the folder above, like ghq."
  Driven: no (no network clone attempted)
  Source: apps/web/src/components/CommandPalette.tsx, apps/web/src/components/settings/settingsSearch.ts

- **Drop folders to add projects** [common] — Dragging folders over the sidebar shows "Drop folders to add projects". In a browser: "Dropping folders needs the desktop app". Files rather than folders: "Only folders can be added as projects".
  Driven: no (drag from the OS not possible headlessly)
  Source: apps/web/src/components/sidebar/SidebarFolderDrop.tsx

- **Project context menu** [common] — In the boring sidebar (project folders), right-click a project header: "New thread", "Copy path", "Pin project", "Project settings". Each header also has a "+" button ("New thread in <project>") and a collapse chevron.
  Driven: yes (39-project-folder-context-menu.png)
  Source: apps/web/src/components/Sidebar.tsx

- **Project settings page** [core] — Settings > Projects with the scope "Applying settings for <project> across All environments" and the hint "Can't find a setting? Keep this project picked above and hop to any other settings page." Rows: Name ("The shared name for this project group in the sidebar and thread lists."), "Project icon" (Automatic; "Choose icon", "Choose file"), "Pin" ("Pinned projects come first in project pickers."), "Archive" ("Hides the project from project pickers. Threads and files are kept."; button Archive/Unarchive). Then New threads (Model, Workspace), Actions ("No actions configured.", "Add action"), Repositories ("Add folder"), Checkouts (grouping rule per checkout, "Default (Group by repository)"), and Danger.
  Driven: yes (60-project-settings-page.png)
  Source: apps/web/src/components/settings/ProjectSettingsPanel.tsx

- **Remove project** [core] — Danger section "Remove project": "Deletes the project entry and its threads. Files on disk are not touched." (multi-machine variants "Remove checkout", "Remove this project everywhere", button "Remove all entries"). Confirmation 'Remove project "<name>"?' listing Path and Environment, "Any archived threads are deleted from <app>. Provider sessions are kept.", "This removes only the project entries, not the files on disk.", "This action cannot be undone.", Cancel/Confirm. With threads: 'Remove project "<name>" and delete its N threads?'.
  Driven: yes (61-remove-project-confirm.png)
  Source: apps/web/src/components/settings/ProjectSettingsPanel.tsx

- **Projects settings list** [common] — Settings > Projects with "All projects" picked: "Choose a project", "Import projects and their threads" (Open), "Your projects" list with paths, a "No project" scratch entry, and default actions.
  Driven: yes (31-settings-projects.png)
  Source: apps/web/src/components/settings/ProjectsSettings.tsx

- **Pin project** [niche] — Pin from the scope menu, the breadcrumb switcher, the folder menu, the palette ("Pin project"/"Unpin project") or project settings. Pinned projects come first in project pickers.
  Driven: no (not toggled; buttons visible in 26 and 59)
  Source: apps/web/src/components/settings/ProjectSettingsPanel.tsx, apps/web/src/components/CommandPalette.tsx

- **New thread** [core] — The sidebar new-thread icon has tooltip "New thread (⇧⌘O)" and "New thread in current project: Shift+click (⇧⌘N)". mod+n (outside a terminal) and mod+shift+o start a new thread (chat.new); mod+shift+n starts one in the current project (chat.newLocal); mod+alt+n starts one without a project (chat.newWithoutProject). A new draft shows the hero "What should we build in <project>?" with "or start without a project", or "What should we work on?" / "No project".
  Driven: yes (09-palette-new-thread-in.png, 53-new-thread-project-picker.png)
  Source: apps/web/src/components/sidebar/SidebarThreadHeader.tsx, apps/web/src/components/chat/DraftHeroProjectHeading.tsx

## Boring sidebar and thread groups

- **Boring sidebar (Labs)** [niche] — Settings > Labs (first visit shows "Labs features are not stable" with "Go back" / "I understand"). "Boring sidebar (group by project)" replaces the inbox with collapsible project folders (header with monogram, name, "+" new thread, chevron), threads inside sorted by latest user message, no Working shelf. Option "Two-line folder rows". Palette gains "Turn on/off boring sidebar" after the Labs warning is accepted.
  Driven: yes (33-settings-labs.png, 37-labs-boring-on.png, 38-boring-sidebar-folders.png; turned back off afterwards)
  Source: apps/web/src/components/settings/LabsSettingsPanel.tsx, apps/web/src/components/Sidebar.tsx

- **Thread groups (Labs)** [niche] — "Thread groups" switch. Row menu "Add to group…" opens "Add to group" ("Group name", "Create group"; "Threads stay in their current lists."). Group header menu: "New thread in group", Pin/Unpin group, Reopen/Settle group, Wake/Snooze group, "Custom…", "Edit group" ("Change the group's name, icon, and color."), "Ungroup threads". Option "Group color background" tints rows.
  Driven: no (Labs switch left off)
  Source: apps/web/src/components/sidebar/SidebarThreadGroup.tsx, apps/web/src/components/ThreadGroupDialog.tsx

## Command palette

- **Open and close** [core] — mod+k (commandPalette.toggle). A centered dialog with a search field "Search commands, projects, and threads...", grouped results, and a footer "↑↓ Navigate · Enter Select · Esc Close". Submenu pages show a back arrow and "Backspace Back · Esc Back"; Backspace on an empty field goes back. Closing returns focus.
  Driven: yes (03-command-palette-root.png, 54-palette-reopen.png)
  Source: apps/web/src/components/CommandPalette.tsx, apps/web/src/components/CommandPalette.logic.ts

- **Root list** [core] — Two groups. "Actions", in order: "New thread in **<current project>**" (⇧⌘N), "New thread in..." ▸ (Projects page, "No project" with ⌥⌘N), "New thread without a project" (⌥⌘N), "Triage an issue" ("An agent investigates a <app> problem and helps file an issue"), thread actions when a thread is open (Find in current thread ⌘F, "Find on page in browser", "Copy prompt link", "Copy prompt link with repo and model", "Copy thread <title>" ⇧⌘C, "Link pull request to thread", "Show linked items", "Show subagents", "Share with guest", "Restart agent session", Pin thread, Settle thread, Snooze, Regenerate title, "Move to project…", "Continue on another machine…", "Auto-settle behavior", "Copy other", "Archive thread", "Delete"), "Go to file" (⌘P), "Search project contents" (⇧⌘F), "New project", "Add project", "Open WSL folder" (Windows), "Change theme" ▸ (⌥⌘A), "Change appearance" ▸ (⌥⇧⌘A: System, Light, Dark), "Toggle theme editor" (⌥⇧⌘T), "Open pull requests", "Open issues", "Use <app> in another app" (MCP), "Open workflows", "Open usage" (⌘U), "Focus Next/Previous Workspace Area", "Open settings", "Pin/Unpin project", "Project settings". Then "Recent Threads": up to 12, each "project · #branch" plus relative time; the open one says "Current thread".
  Driven: yes (03-command-palette-root.png, 04-command-palette-scrolled.png)
  Source: apps/web/src/components/CommandPalette.tsx, apps/web/src/components/CommandPalette.logic.ts

- **Unified search** [core] — Typing searches across groups: "Actions", "Suggestions" (options inside submenus, e.g. "Change theme: <name>"), "Threads", "Projects", "Settings" (each settings row, with its page name as a tag, e.g. "Boring sidebar (group by project) Labs"), and "In messages" (thread content). Empty: "No matching commands, projects, or threads.".
  Driven: yes (05-palette-search.png, 08-palette-theme-search.png, 36-palette-boring-toggle.png, 07-palette-no-results.png)
  Source: apps/web/src/components/CommandPalette.logic.ts

- **Actions-only filter** [common] — A leading ">" limits results to actions. Empty: "No matching actions.".
  Driven: yes (06-palette-actions-filter.png)
  Source: apps/web/src/components/CommandPalette.logic.ts

- **Restart agent session** [niche] — Palette action with confirmation "Agent session will restart" / "Your next message restarts the agent. This conversation is kept."
  Driven: no
  Source: apps/web/src/components/CommandPalette.tsx

- **Port forwarding pages** [niche] — "Forward a port" and "Forwarded ports" pages, with "Type a port number to forward it".
  Driven: no (remote environments only)
  Source: apps/web/src/components/CommandPalette.tsx

- **Custom frontend** [niche] — Desktop: "Custom frontend ▸ Configure…" and "Restore bundled frontend".
  Driven: no (desktop only)
  Source: apps/web/src/components/CommandPalette.tsx

## Keyboard shortcuts and keybinding config

- **Default shortcut table** [core] — Navigation: mod+b sidebar, mod+[ / mod+] back/forward, f6 / shift+f6 focus areas, mod+k palette, mod+p go to file, mod+shift+f project search, mod+u usage, mod+shift+t reopen closed tab. Threads: mod+n and mod+shift+o new thread, mod+shift+n new in project, mod+alt+n new without project, mod+shift+[ / ] previous/next thread, ctrl+tab / ctrl+shift+tab (desktop), mod+1..9 jump (desktop), mod+shift+c copy link, mod+shift+s settle, mod+shift+p pin, mod+z undo triage, mod+f find in thread, escape stop the run (when "!terminalFocus && !previewFocus && (!editableFocus || (composerFocus && composerEmpty))"). Composer: mod+s stash, mod+enter send alternate / background / send and next thread, mod+alt+enter send in background / send and new thread, mod+shift+enter or ctrl+enter steer a queued message, alt+arrowup edit queued message, mod+shift+d dictation, mod+shift+m model picker, mod+shift+h host, mod+shift+e effort, ctrl+shift+, and ctrl+shift+. effort down/up, mod+shift+a mode, mod+shift+x workspace, mod+shift+g branch, mod+shift+l previous worktree, mod+shift+k copy PR number, mod+o open in favourite editor. Panels: mod+j terminal, mod+alt+b right panel, mod+alt+e maximize, mod+shift+b thread panel, mod+t new right-panel tab, mod+d diff (terminal split inside a terminal), mod+w close tab, mod+shift+j preview. Appearance: mod+alt+a theme, mod+alt+shift+a cycle appearance, mod+alt+shift+t theme editor.
  Driven: partly (mod+k, mod+b, mod+shift+s, Escape driven; the table is from code)
  Source: packages/shared/src/keybindings.ts, packages/contracts/src/keybindings.ts

- **keybindings.json** [core] — A JSON array of rules {key, command, when?} at ~/.<cli>/userdata/keybindings.json on the environment's machine. The last matching rule wins. "Unassign" in Settings removes a binding. Key syntax: modifiers cmd/meta, ctrl/control, alt/option, shift, mod joined with "+", plus a key (named keys like space, esc, arrowup, f6). when grammar: variables, !, &&, ||, parentheses, depth at most 64. Limits: 256 rules, key at most 64 chars, when at most 256 chars. Project scripts get commands script.<id>.run (id ^[a-z0-9][a-z0-9-]*$, at most 24 chars). A bad file shows a toast "Invalid keybindings configuration" and the error "Unable to parse keybindings config at <path>: <detail>"; the settings page shows a warning icon with "Open keybindings.json".
  Driven: partly (file button and warning icon in 29-settings-keybindings.png; file not edited)
  Source: packages/contracts/src/keybindings.ts, packages/shared/src/keybindings.ts, docs/user/keybindings.md

- **When-clause variables** [common] — terminalFocus, terminalOpen, previewFocus, previewOpen, composerFocus, composerEmpty, editableFocus, rightPanelOpen, modelPickerOpen, isMac, isWeb, isDesktop, true, false. The settings editor names unknown ones: "<app> does not recognize this condition yet".
  Driven: no (read from code)
  Source: apps/web/src/components/settings/KeybindingsSettings.logic.ts, packages/shared/src/keybindings.ts

- **Keybindings settings page** [core] — Settings > Keybindings. "Search keybindings" (matches command labels and key symbols such as ⌘, ⌥), "Add keybinding", "Open keybindings.json". Rows grouped Navigation, Threads, Composer, Terminal, "Preview & diff", Appearance, "Project scripts", Other, with labels like "Sidebar: Toggle", "Thread: Jump: 3", "Run Script: <name>". Source badges "Custom" and "Project". Click a key cell to record ("Press shortcut"); unbound shows "Unassigned" ("No keyboard shortcut assigned. Click Unassigned to set one."). Row actions "Unassign", "Reset to default", "Remove". The "When" editor builds conditions with "Always", "Not", "and", "or", "Group", "Negate group", "Clear all conditions", "Remove condition", "Remove group and its conditions"; invalid text shows "Use variables with !, &&, ||, and parentheses.". Conflicts: "Conflicts with <command>." / "...and more." and "The most recent matching binding wins when both conditions can apply." Footnote: "The browser may claim some shortcuts first. The desktop app receives them all." Read-only: "This connection can view keybindings but cannot change them." No environment: "Connect an environment to change keybindings." Save error: "Unable to save keybinding". "No keybindings match your search."
  Driven: yes (29-settings-keybindings.png, 30-keybindings-add.png)
  Source: apps/web/src/components/settings/KeybindingsSettings.tsx, apps/web/src/components/settings/KeybindingsSettings.logic.ts

- **Shortcut hints in UI** [common] — Menus, tooltips and palette rows show the bound shortcut as key caps (⇧ ⌘ N), always reflecting the user's current bindings. Menu items show e.g. ⇧⌘P next to Pin and ⇧⌘S next to Settle.
  Driven: yes (03-command-palette-root.png, 53-new-thread-project-picker.png)
  Source: apps/web/src/components/CommandPalette.tsx, apps/web/src/components/threadActionMenu.logic.ts

## Notifications and badges

- **Thread notification mode** [core] — Settings > General > Notifications > "Thread notifications": "Off" (default), "Notifications only", "Sound only", "Notifications with sound". Errors when the browser cannot notify: "Notifications need a supported browser over HTTPS, or the desktop app. Sound only is still available."
  Driven: yes (settings visible in 27-settings-general.png; not changed)
  Source: apps/web/src/components/settings/NotificationSettings.tsx, packages/contracts/src/settings.ts

- **OS notifications** [core] — Sent only when the window is hidden or unfocused and permission is granted. Titles: "Thread completed", "Approval needed", "Input needed", "Thread failed", "Usage limit reached", "Guest request". Body: the thread title. Action "Open thread"; clicking focuses the window and opens the thread. Snoozed, archived and quiet (background) runs do not notify; completions of background-woken runs have a 5 s grace period. Two sounds: one for completion, one for needing input.
  Driven: no (needs OS permission and a backgrounded window)
  Source: apps/web/src/components/ThreadNotificationCoordinator.tsx, apps/web/src/components/ThreadNotificationCoordinator.logic.ts, apps/web/src/threadNotifications.ts

- **In-app notifications** [common] — Switch "In-app notifications" (default off). When the window is focused and the event is for a thread other than the open one, a toast with the same title and an "Open thread" action appears.
  Driven: no (setting left off)
  Source: apps/web/src/components/ThreadNotificationCoordinator.tsx, packages/contracts/src/settings.ts

- **Dock badge and favicon badge** [common] — The badge counts pending OS notifications. Desktop: app.setBadgeCount on macOS and Linux, an overlay icon on Windows ("N threads with new notifications"). Web: the favicon gets a red (#e5484d) circle with the count, "9+" above 9. Cleared on window focus.
  Driven: no (no notifications pending)
  Source: apps/desktop/src/ipc/methods/notificationBadge.ts, apps/web/src/components/ThreadNotificationCoordinator.tsx

- **Toasts region** [common] — A "Notifications" live region at the bottom right hosts toasts (errors, undo, clone progress with "Remove project" when a clone fails).
  Driven: yes (region present in snapshots; 17-snoozed-undo-toast.png)
  Source: apps/web/src/components/ui/toast.tsx, apps/web/src/components/ProjectCloneToastCoordinator.tsx

## Empty states and onboarding

- **First-run gate** [core] — On a fresh workspace (at most one project and thread, onboardingCompletedAt unset, not hosted) the app shows the welcome wizard. While settings load: "Still connecting" with "Retry"; on failure "Could not read settings" with "Reload".
  Driven: no (workspace already had projects)
  Source: apps/web/src/onboarding/firstRun.logic.ts, apps/web/src/components/onboarding/FirstRunGate.tsx

- **Welcome page** [core] — Step "Set up your agents." ("Install, sign in, paste a code."), agent list with per-agent setup and "Add more agents", "Set up all"; when done "You're set. N agents ready." Step "Bring in your projects" with "Find my projects" and opt-in "Also show my usage stats...". Phone step "Use <app> on your phone", "Add to PATH" for the CLI, a telemetry note. Buttons "Start" or "Start without an agent".
  Driven: yes (28-welcome-page.png)
  Source: apps/web/src/components/onboarding/WelcomePage.tsx, docs/user/welcome-page.md

- **No projects hero** [core] — Home with no projects: "What should we work on?" with "Add a project to start your first thread." (or "Add a project, or start without one."), buttons "Add project" and "Start without a project". Sidebar: "No projects yet" with an "Add project" button; "No threads yet" when there are projects but no threads.
  Driven: partly (34-home-route.png shows the hero with projects present; the no-projects copy is from code)
  Source: apps/web/src/components/NoProjectsHero.tsx, apps/web/src/components/Sidebar.tsx

- **No active thread** [common] — "No active thread" / "Pick a thread to continue" / "Select an existing thread or create a new one to get started." Failure to start a draft: "Couldn’t start a new thread" with "Try again".
  Driven: no
  Source: apps/web/src/components/NoActiveThreadState.tsx, apps/web/src/routes/_chat.index.tsx

- **Hosted empty states** [niche] — Hosted (cloud relay) builds: "No computer connected", "This computer is off".
  Driven: no (local build)
  Source: apps/web/src/components/HostedEmptyState.tsx

- **Pairing page** [common] — A browser that is not paired sees a pairing screen with a "Pairing token" field and "Continue". Tokens come from "<cli> auth pairing create".
  Driven: yes (01-initial.png)
  Source: apps/web/src/routes/pair.tsx

## Not covered

- Drag and drop (reorder, drag to settle, range settle, folder and file drop) was read from code, not driven.
- Desktop-only chrome: application menu, quit confirmation, back/forward buttons, dock badge, pop-out windows, mod+1..9, Ctrl+Tab cycling.
- OS notifications, sounds and the favicon badge, because they need permission and a background window.
- Thread groups and multi-select bulk actions, to avoid changing other agents' threads.
- Multi-environment features: environment filter, cross-machine grouping, hand-off ("Continue on another machine…"), guest sharing, port forwarding.
- Hosted (cloud relay) mode, mobile layouts and the phone setup flow.
- The first-run wizard end to end on a fresh workspace.
- Settings pages outside navigation (appearance, providers, chat, diffs) and the full theme editor.

## Completeness check

Items that the [completeness check](README.md#completeness) found in the source and the sections above leave out.

- **/projects/:projectKey redirect** [niche] — Deep link that redirects to `/settings/projects?project=<key>` (or to `/pair` when not signed in). Belongs in navigation (routes). — apps/web/src/routes/projects.$projectKey.tsx
- **/settings/beta legacy route** [niche] — Old Labs URL kept so links redirect to `/settings/labs`. Navigation/settings routes. — apps/web/src/routes/_chat.settings.beta.tsx
- **Trackpad swipe back/forward** [common] — A horizontal two-finger swipe over the main content navigates app history. An arrow indicator tracks progress (120 px to trigger, axis lock after 8 px, horizontal must dominate 2:1, momentum sampled; ignored over horizontal scrollers). Navigation (history). — apps/web/src/components/HistorySwipeNavigation.tsx

## From the earlier maps

Facts from the feature maps written between 2026-12-17 and 2026-12-19 that the sections above do not repeat. They describe earlier builds; where they disagree with the sections above, the sections above are newer.

- **Sidebar width storage and clamp** [common] — The dragged sidebar width persists in localStorage under `chat_thread_sidebar_width`. The width is clamped by the interface font size so the main content keeps at least 40rem. (from the 2026-12-17 map; apps/web/src/components/threadSidebarWidth.ts)
- **Keyboard focus follows moved rows** [common] — Arrow keys move between sidebar rows without opening them, VS Code style. When a focused thread moves to another shelf (pin, settle, snooze), focus follows the row. (from the 2026-12-17 map; apps/web/src/lib/sidebarTree.ts)
- **Unread watermark** [common] — Unread state comes from a server-side lastVisitedAt watermark per thread, with a local fallback while the server value is missing. (from the 2026-12-17 map; apps/web/src/components/Sidebar.logic.ts (resolveThreadLastVisitedAt), apps/web/src/hooks/useThreadVisitedMigration.ts)
- **Pinned order** [common] — Pinned threads can be reordered by drag within the Pinned section. The pinned order is persisted server-side. (from the 2026-12-17 map; packages/shared/src/pinOrderKey.ts, apps/web/src/components/Sidebar.tsx)
- **Older settled loading** [niche] — Older settled threads are paged per environment and merged into the list only while the Settled shelf is expanded. (from the 2026-12-17 map; apps/web/src/state/olderSettledShelf.ts)
- **Message-match snippets in thread search** [common] — Server-side message-content matches show a snippet prefixed "You:" or "Agent:" depending on who wrote the matching message. (from the 2026-12-17 map; apps/web/src/components/ThreadSearchMatch.tsx)
- **Prefetch on hover** [niche] — Hovering (intent) on a sidebar thread prefetches it so it opens fast. (from the 2026-12-17 map; apps/web/src/components/sidebar/useThreadIntentPrefetch.ts)
- **Keybindings reload toast** [niche] — A toast appears when keybindings.json is reloaded after an edit on disk (the invalid-file toast is already in the spec). (from the 2026-12-17 map; apps/web/src/components/KeybindingsUpdateToast.tsx)
- **Project content search options** [common] — The mod+shift+F content search is an overlay mode of the palette with case-sensitive, whole-word and regex toggles. Escape from the files or content mode returns to command mode. (from the 2026-12-17 map; apps/web/src/components/search/ProjectContentSearchDialog.tsx, apps/web/src/commandPaletteStore.ts)
- **Desktop sign-in onboarding step** [common] — First run on desktop offers a cloud account sign-in step with GitHub, Google, email or passkey, which can be skipped. (from the 2026-12-17 map; apps/web/src/components/onboarding/DesktopSignInStep.tsx)
- **Hosted empty state actions** [niche] — The hosted "No computer connected" / "This computer is off" state also offers a pairing link and a desktop app download. (from the 2026-12-17 map; apps/web/src/components/HostedEmptyState.tsx)
- **Translation and locale handling** [niche] — UI strings use per-locale JSON catalogs. The desktop app picks the language from the OS locale list. The formatting locale (dates, numbers) is kept separate from the catalog locale. (from the 2026-12-17 map; apps/web/src/i18n/runtime.ts, apps/web/src/i18n/locales.ts, apps/web/src/timestampFormat.ts)
