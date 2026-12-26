Parity
======

Where mikage stands against the reference app, feature by feature. Every
feature in the [spec](spec/README.md) has one line here, read against mikage's
code on 2026-12-20 and updated since. The [roadmap](roadmap.md) orders the work.

Each line gives the status, the feature, its centrality in the reference app
(core, common or niche; see [centrality](spec/README.md#centrality)), and the
evidence: what mikage has, with file paths and flow ids from
[flows.md](flows.md), and what is missing. Older measurements in pixels, taken
at a 1280-wide window, sit on the line they belong to.

- `done`: mikage does what the reference does, or the same job its own way.
- `partial`: the core of it exists; the line says what is missing.
- `missing`: nothing yet.
- `different`: a deliberate difference, with the principle behind it.
- `n/a`: does not apply to a local, single-user, native app.

When a feature lands, change its line in the same commit as its flow in
[flows.md](flows.md).

Summary
-------

| Area | done | partial | missing | different | n/a | total |
| --- | --- | --- | --- | --- | --- | --- |
| [Navigation](#navigation) | 20 | 36 | 19 | 1 | 6 | 82 |
| [Composer](#composer) | 21 | 34 | 23 | 1 | 3 | 82 |
| [Transcript](#transcript) | 26 | 34 | 17 | 0 | 5 | 82 |
| [Providers](#providers) | 13 | 52 | 17 | 4 | 1 | 87 |
| [Git](#git) | 20 | 61 | 118 | 1 | 4 | 204 |
| [Panels](#panels) | 36 | 62 | 97 | 1 | 1 | 197 |
| [Settings](#settings) | 9 | 36 | 67 | 7 | 0 | 119 |
| [Platform](#platform) | 10 | 30 | 41 | 10 | 15 | 106 |
| **Total** | 155 | 345 | 399 | 25 | 35 | 959 |

By centrality, across every area:

| Centrality | done | partial | missing | different | n/a | total |
| --- | --- | --- | --- | --- | --- | --- |
| core | 80 | 206 | 92 | 8 | 3 | 389 |
| common | 58 | 128 | 191 | 9 | 10 | 396 |
| niche | 17 | 11 | 116 | 8 | 22 | 174 |

Navigation
----------

The sidebar inbox, triage, search, projects, the command palette, keyboard and notifications. Spec: [spec/navigation.md](spec/navigation.md).

### Window chrome and layout

- `partial` **Three-column layout** (core). Sidebar, main view and right panel (inspector) exist; the breadcrumb is `project / title` and the title is a button labelled `Thread actions for TITLE` that opens the thread menu (component/header.rs); the three top-right toggles are details, terminal and right panel (header.rs, flows `app.details`, `app.inspector`, `app.terminal`). Missing: the project half of the breadcrumb is plain text, not a project switcher popover (search, pin per row, "Add project"). The hero has a project menu (`hero-project`, component/empty_state.rs) but the thread header does not. Measured at 1280 wide: black page, `#040404` sidebar, 1px border at 8% white; header 52 tall with 20 side padding, a 14px project badge, `project / title` at 14/500 and 28px toggles (radius 8). mikage matches.
- `partial` **Sidebar header** (core). Sidebar toggle `hide-sidebar` and the logo with "mikage" (component/sidebar.rs), a `search` magnifier button beside the toggle (opens the palette), then the nav rows `new-thread`, `inbox` and `automations` (flows `app.sidebar`). By design (etc/design/README.md §9.2) the reference app's `Search` row, filter and new-thread icons give way to the magnifier and the `New thread` / `Inbox` / `Automations` rows, and there is no add-project button (⌘O, the palette and the hero's project menu add projects). `project-scope` beside the magnifier scopes the list to a project (flows `app.sidebar.scope`). Missing: the brand is not a link home, and there are no back and forward buttons (⌘[ and ⌘] do it, flow `app.keyboard`). A dev-build environment pill does not apply. Measured: 28px title-bar buttons and 32-tall nav rows (16 icon, 13px).
- `partial` **Sidebar footer** (core). The footer has the `Settings  ⌘,` and `Usage  ⌘U` buttons, a connection indicator (Connected, Connecting…, Offline, Not connected), and, between them, the triage undo notice (`Snoozed,`/`Archived,`/`Unpinned,` then an undo arrow and `Undo`) for 5 seconds, and an `Update` pill left of the indicator when a newer release exists, which opens Settings at About and reads `Downloading 42%`, `Restart to update` or `Restarting…` while a copy that updates itself does (sidebar.rs, component/triage.rs; flows `app.connect`, `app.offline`, `app.sidebar.triage`, `app.settings.about`, `app.update`). Missing: an MCP-failure warning dot on Settings; the pill does not download or install by itself and shows no release notes. Pull requests and Issues have no mikage feature behind them. Host pressure does not apply to a local server. Measured: a 44-tall row (4 top, 8 sides and bottom) of 32px icon buttons, radius 8, 16px `#8b8b8b` icons, 4 apart. mikage matches the settings button and puts a connection dot at the right.
- `done` **Collapse and resize the sidebar** (core). ⌘B, `hide-sidebar` and `show-sidebar` toggle it (view.rs, header.rs). Dragging `sidebar-resize` resizes from 208 to the window less 640, double-click resets, and a drag below 52 hides it (view.rs, state.rs). Visibility and width persist in `settings.json` (flows `app.sidebar`, `app.settings`). Measured: 256 wide, dragged from 208 to the window less 640 on a 16-wide rail with a 2px line on hover; double-click resets. mikage matches with a 9-wide handle.
- `partial` **Window title** (common). `Project / Thread` for an open thread, `No project / Thread` outside a project, and the page's name elsewhere (`State::title`; flows `app.title`). Missing: the screen-reader status prefix and its setting.
- `partial` **Desktop application menu** (common). The menus are generated from the action table (`Action::menu`, crates/mikage-ui/src/menu_bar.rs; flow `app.menu`): `Check for updates` and `Settings…` (⌘,) in the app menu beside Rune's About, Services, Hide, Hide Others, Show All and Quit; File; Rune's Edit and Window (Minimize ⌘M, Zoom, Close ⌘W, Bring All to Front); View, with `Actual size` (⌘0), `Zoom in` (⌘=) and `Zoom out` (⌘-) (flow `app.zoom`), where AppKit adds its own Enter Full Screen; Thread; Help. Missing: Paste as Text, Delete and Speech. Reload, Developer Tools and Custom Frontend are Electron-only.
- `missing` **Quit confirmation** (niche). Cmd+Q quits at once through the default menu.
- `partial` **History navigation** (common). `Go back` (⌘[) and `Go forward` (⌘]) move through the threads and pages that were open (`History`, crates/mikage-ui/src/history.rs: the last 50, with a cursor, forgetting deleted threads and removed projects; flow `app.keyboard`), from the keyboard, the palette and the View menu, and both can be rebound. Missing: the back and forward buttons in the sidebar header.
- `missing` **Focus cycling between areas** (niche). No F6 handling in keys.rs.
- `missing` **Pop-out thread windows** (niche). The app has one window.

### Thread list (sidebar inbox)

- `partial` **Inbox sections** (core). Open root threads list pinned first, then grouped by project (or one flat list with grouping off), with child threads indented under their parent, and `Snoozed N` (soonest to wake first) and `Settled N` shelf headers at the foot of the list that open in place into dimmed one-line rows; archived threads are left out (state.rs, sidebar.rs, shelf.rs; flows `app.sidebar`, `app.sidebar.triage`). Missing: a Working shelf, a `Pinned` boundary while dragging, and empty headers with count 0.
- `different` **Working shelf** (common). mikage has no Working shelf. Its `Inbox` row and view (⌘I) list everything waiting, working or recently finished across projects, by design (etc/design/README.md §1 "an **Inbox** view that lists everything working or waiting", §9.19; flows `app.inbox`).
- `partial` **Sort order** (core). Open roots sort pinned first, then by latest activity (newest run or creation id) (state.rs, `active_at` state.rs). Missing: manual drag order; a thread that starts needing you does not rise to the top, although design §2 principle 4 says "Every list (sidebar, …) sorts and weighs by that order" (the palette and `State::threads` do rank by status, state.rs and 1673-1682); settled threads sort by activity rather than settle time; no `updated_at`/`created_at` setting.
- `n/a` **Settled paging** (common). The app holds the whole projected `State` (AGENTS.md invariant 3; flows `server.subscribe` replays the log), so there is nothing to page from the server. A long shelf would use `Sidebar::virtual_rows` (design §9.2).
- `done` **Thread row layout** (core). Three lines in the flat list (sidebar.rs): project badge, pin, project name and the relative time or live clock; the title with an ellipsis; then the status glyph, word and harness mark. Grouped lists use one-line rows (see **Boring sidebar**). Hovering swaps the time for the snooze clock (`snooze-ID`, or `wake-ID` on a snoozed row) and `Settle` (`settle-ID`, sidebar.rs), and the selected row is filled; a snoozed row, one line on its shelf, shows a clock and the time left. Not present: terminal count, PR and issue badges, subagent count. Environment does not apply. Measured: 239×78 cards, radius 6, selected fill 11% white; project chip and time at 12px gray, title at 14/500. mikage matches.
- `done` **Row hover card** (common). Resting the pointer on a row for 600 ms shows a card to its right with the whole title, the project, the branch, the harness's mark and model, and the status (`thread-card`, sidebar.rs; flows `app.sidebar`). The reference's machine line does not apply.
- `missing` **Customizable row layout** (niche). The row layout is fixed.
- `partial` **Row status labels** (core). The third line shows `Waiting for you`, `Working` (with a live clock in the time slot), `Failed`, `Limited`, `New answer`, `Stopped`, `Offline`, or `New` before the first session (component/status.rs, sidebar.rs; flows `app.sidebar`). Missing: `Setting up` (the worktree state exists, `WorktreeSetup`), a separate `Input` for questions versus approvals, `Unsent draft` (drafts exist, flows `app.composer.draft`, but the row does not show them), `Woke` and `Done`. Hand-off labels do not apply yet.
- `missing` **Status pill (header and title)** (common). The thread header shows no status (component/header.rs). Design §9.3 specifies a session chip that is not built.
- `partial` **Unread state** (common). Unread is tracked: `view-thread` is sent on select (flows `thread.view`, `app.unread`), and the row shows `New answer` with a dot. `Mark unread` in the row and header menus, the palette and the menu bar sends `mark-unread`, which forgets what was viewed (`ThreadUnread`; flows `thread.view`, `app.unread`). Missing: the title is not bold when unread (sidebar.rs always uses weight 500, although design §9.2 says `ui-strong` when unread).
- `partial` **Row keyboard and mouse** (core). Click selects, double-click renames inline with the empty-title error (flows `app.sidebar.rename`), and secondary click opens the row menu (sidebar.rs). The list is one Tab stop: Up and Down move a focus ring between rows and headers, Enter or Space opens the row, F2 (`Rename thread`, rebindable) renames it and gives the ring back, and ⇧F10 or the ContextMenu key opens its menu (flow `app.keyboard`, test `view/tests.rs::keyboard_navigation`). Missing: Left/Right to collapse and expand shelves and groups (Enter or Space on a header folds it). Measured: the rename field has radius 4, 4 padding and a 1px ring, with the text selected; an empty title warns `Thread title cannot be empty`. mikage matches.
- `partial` **Multi-select and bulk actions** (common). ⌘-click toggles a row and ⇧-click selects a range, as do ⇧Up and ⇧Down from the focus ring; Escape clears. With two or more selected, a bar above the sidebar footer and the menu on a selected row offer `Pin (N)`, `Snooze (N)`, `Settle (N)`, `Archive (N)` and `Delete (N)…`, each for the threads it applies to; Delete confirms once with the count, refusals are reported together, and the undo notice counts (batch.rs, bulk.rs, component/selected.rs; flow `app.sidebar.select`). A second ⇧-click replaces the first range instead of adding to it. Missing: `Mark unread (N)`, regenerate titles, and groups.
- `partial` **Jump to thread by number** (core). ⌘1–⌘9 select the first nine rows of the sidebar's flat list, pinned first and then by recent activity (`State::numbered` over `State::recent`, fixed in f225673), and the palette shows the ⌘N keycap on thread rows (component/palette.rs). Holding ⌘ alone for 200 ms shows a `⌘N` keycap in place of the time on the first nine rows (`Hold`, sidebar.rs), and `Previous thread` (⇧⌘[) and `Next thread` (⇧⌘]) step through the same order, wrapping (flow `app.keyboard`). Missing: Ctrl+Tab and Ctrl+Shift+Tab cycling.
- `missing` **Recent thread switcher** (niche). The visit history exists (see **History navigation**), but nothing lists it.
- `missing` **Drag and drop in the list** (common). Rows have no drag handlers. Pinned order is not draggable. Files dropped on a row are not attached.
- `partial` **Subagent threads** (niche). Delegated child threads (`task.delegate`) follow their parent in the sidebar, with the same one-line row in project groups and indented in the flat list (sidebar.rs, `lineage` in state.rs) and open from `task-ID` rows. Missing: collapsing them under the parent, a subagent count on the parent row, and a palette "Show subagents".

### Triage: pin, settle, snooze, archive, delete

- `done` **Pin** (core). ⇧⌘P, `Pin thread`/`Unpin thread` in the palette, `Pin`/`Unpin` in the row menu and `Pin thread` in the header menu. Pinned rows sort first with a pin glyph after the project chip, and hovering shows pin-off so a click unpins (flows `thread.pin`, `app.sidebar.pin`; sidebar.rs, thread_menu.rs). Not present: the confirm-unpin setting (default off in the reference). Measured: a 12px pin at 65% gray after the project chip.
- `done` **Settle** (core). Hover `Settle`, ⇧⌘S, the row and header menus, and the palette `Settle thread` send `close-thread`, without a confirmation as in the reference; the server stops a running run (and force-ends it after 10 s) and kills its harness before the worktree goes; the thread moves to the Settled shelf (flows `app.sidebar.settle`, `thread.close`; state.rs). Un-settle is the hover undo button on settled rows, `Un-settle` in the row and header menus, ⇧⌘S and the palette's `Un-settle thread`; it sends `reopen-thread`, which restores the worktree from the thread's kept branch (flows `thread.reopen`). Sending to a settled thread, or an agent's message to it, un-settles it too. Settling, archiving or deleting the open thread opens the next thread in the sidebar's order (flows `app.sidebar.settle`).
- `partial` **Auto-settle** (common). Open threads settle after 7 days without activity (`thread.settle-inactive`); a reopened, unarchived or woken one waits for its next run. Missing: settling when the pull request merges or closes, keeping threads with a pull request, and `Never` for one thread (pinning does that).
- `done` **Snooze menu** (core). The hover clock (`snooze-ID`), the row menu's `Snooze ▸`, the header's `Snooze thread ▸` and the palette's `Snooze thread` page offer the reference's presets: In 1 hour, In 3 hours, This evening (dropped once 6 PM has passed), Tomorrow, Next week (Monday 9 AM), each with its time, sorted and deduplicated, then Indefinitely (snooze_choice.rs, component/triage.rs; flows `app.sidebar.triage`, `thread.snooze`). The CLI (`t snooze`) and the `triage_thread` tool snooze too.
- `partial` **Custom snooze** (common). `Custom…`, last in every snooze menu and on the palette's snooze page, opens `Custom snooze` with a date and a time, filled in with an hour from now, a line that reads the time back, and the reference's error for a time that is not in the future (snooze_form.rs; flows `app.sidebar.triage`). Missing: the `Duration` tab, the `Edit snooze options` link, and pickers for the date and the time: both are typed. The CLI's `--until` and the tool's `until` take any time.
- `done` **Snoozed state and wake** (core). `ThreadSnoozed`/`ThreadWoke` events; snoozed threads leave the list for the `Snoozed N` shelf and wake back at their time from the server's schedule timer, on `Wake thread now`/`Wake`, or when a permission request arrives; settling clears the snooze (orchestrator.rs `tick`, state.rs; flows `thread.snooze`).
- `missing` **Snooze options setting** (common). No settings for it; the presets are fixed (snooze_choice.rs).
- `done` **Undo for triage** (core). Snoozing, archiving and unpinning show `Snoozed,`/`Archived,`/`Unpinned,` with an undo arrow and `Undo` in the sidebar footer row for 5 seconds, with a count after a bulk action (`Archived 3,`); undo restores the previous snooze time or wakes, unarchives, or pins again, for all of them (undo.rs, state.rs; flows `app.sidebar.triage`, `app.sidebar.select`). Settle has no undo toast; Un-settle reverses it.
- `done` **Archive** (core). `Archive`/`Unarchive` in the row and header menus and the palette, `t archive`/`t unarchive` and the `triage_thread` tool; archived threads leave the sidebar, board and palette thread list, keeping their worktree; archiving a thread with an active run is refused, and the menu item is disabled (flows `thread.archive`, `app.sidebar.triage`).
- `partial` **Archive page** (common). Settings › Archive lists archived threads grouped by project with `Created AGO`, Unarchive and Delete buttons, and the empty state `No archived threads` (component/triage.rs; flows `app.settings.archive`). Missing: search.
- `done` **Delete** (core). `Delete…` in the row menu, `Delete` in the header menu, the palette, the Archive page, `t delete` and the `triage_thread` tool. The app confirms first (`Delete thread "TITLE"?`, `This permanently clears conversation history for this thread.`) and opens the newest active thread in the project afterwards. `ThreadDeleted` drops the thread and its runs, sessions, approvals and tasks from `State` (the log keeps the events) and queues removing its worktree (flows `thread.delete`, `app.sidebar.triage`).
- `partial` **Row context menu** (core). Secondary click opens Pin/Unpin (⇧⌘P), Snooze ▸ or Wake, Settle or Un-settle (⇧⌘S); `Rename…`; `Copy link` (flow `app.links`) and `Copy other ▸` Thread ID, Branch, Path; Archive or Unarchive, and `Delete…` in red (component/thread_menu.rs; flows `app.thread-menu`, `app.sidebar.triage`). `Mark unread` follows Settle on a thread whose answer has been read. Missing: Regenerate title, Move to project…. Groups, pop-out, hand-off and guest sharing do not apply yet.
- `partial` **Thread header menu** (common). The breadcrumb title opens `Find in thread`, `New thread on BRANCH`, `Pin thread` ⇧⌘P, `Snooze thread ▸` or `Wake thread`, `Settle thread` or `Un-settle thread` ⇧⌘S, then `Rename thread` and `Mark unread`, then `Copy link` and `Copy other ▸` Thread ID, Branch, Path, then `Archive thread` and `Delete`, in the reference's order (thread_menu.rs; flows `app.thread-menu`, `app.links`). Missing: Regenerate title, Move to project…, Auto-settle behavior, Project settings (no project settings page), and the short draft menu. Measured: the breadcrumb title is a button with a 14px chevron that fades in on hover. mikage matches the button and chevron.
- `partial` **Copy thread reference** (common). ⇧⌘C is bound to `Copy thread`, which copies the whole thread as Markdown (flows `app.copy`; action.rs). `Copy link`, in the thread menus, the palette and the menu bar, copies `mikage://threads/ID` (flow `app.links`) and has no key; `Copy other ▸ Thread ID` copies the id. Missing: a link to the open right-panel item.

### Search and filters

- `partial` **Sidebar thread search** (core). The `Search` row opens the command palette instead of filtering in place, by design (etc/design/README.md §9.2 "It is a trigger for the command palette (9.20), not a live filter"). The palette matches thread titles and project names, with threads that need you first, and from 3 characters the prompts and answers of every thread that is not archived (state.rs, passages.rs; flows `app.palette`). Missing: matching branch, and a "No threads found" style empty state for threads.
- `missing` **Recent searches** (common). The palette query is cleared on open (state.rs) and nothing is remembered.
- `partial` **Project scope filter** (core). `project-scope` in the title bar opens `All projects` and each project; picking one lists only its threads, the button shows its badge and the help reads `Projects: NAME`; an empty scope shows `No active threads in NAME` or `No threads in NAME yet` with `Show all projects`; the palette has a `Scope sidebar to a project` page. The choice is a device preference (flows `app.sidebar.scope`). Missing: shift-click to pick several projects (native popup menus carry no modifiers) and searching the project list.
- `n/a` **Environment filter** (niche). One server per app with no multiple machines (flows `app.connect`), so there are no environments to filter.
- `missing` **"Show more" for long lists** (niche). Project groups list every thread; there is no preview limit with "Show all" / "Show less".

### Projects

- `partial` **Project identity in the list** (core). Each row and the breadcrumb show a 14 pt badge with the project's first letter and the project name (sidebar.rs, header.rs). Missing: two-letter monograms, a per-project tint, a chosen icon or favicon, and a dashed folder for no project (§18) (scratch threads show an "N" badge and "No project", flows `project.scratch`). Combining projects across machines does not apply.
- `partial` **Project grouping and order settings** (common). Settings → General → Sidebar → `Group threads` picks By project or None (app-side `settings.json`; flows `app.settings`). Groups order by their most recent thread (`State::rows`). Missing: the "Project order" choice (Created at, Manual) and project drag reordering. Grouping across environments does not apply.
- `partial` **Add project: sources** (core). ⌘O, the palette `Add project` and `Add project…` in the hero's and the sidebar's project menus open the palette's `Sources` page, and the welcome page lists the same sources (`app.welcome`): `New project` (Start a new Git repository from a name), `Open folder…` (Browse a folder on disk) and `Clone from URL` (page.rs, project_source.rs; flows `app.project.open`, `app.palette`). Missing: the GitHub repository source and the host picker; mikage has no host integration.
- `partial` **Add project: browse local folder** (core). The native dialog does the same job: choosing a folder opens the project and selects its hero `What should we build in NAME?` (flows `app.project.open`, `app.hero`). Missing: a typed path field with directory completion in the palette (keyboard-only flow), and the "Add project starts in" setting. Errors go to the banner.
- `partial` **Add project: clone and create** (common). `New project` asks for a name and a location and makes the folder, the repository and its first commit; `Clone from URL` asks for a URL and a destination that follows the URL, and clones in the background behind a row under the header with the stage, the percentage and `Cancel`, or the failure and `Dismiss` (add_project.rs, component/project_form.rs, component/clones.rs; flows `project.create`, `project.clone`, `app.project.open`). Only https, ssh and git URLs are cloned, and never over a folder that is not empty. Both are dialogs, not steps inside the palette. A finished clone is selected on a new thread page and otherwise leaves a `Cloned NAME` row with `Open project`. Missing: `Retry` on a failed clone, the credential prompt (git cannot ask), and path completion in the destination.
- `partial` **Drop folders to add projects** (common). Folders dropped on the window, outside the composer, open as projects; files answer `Only folders can be added as projects.` in the banner (`State::drop_folders`, view.rs; flows `app.project.open`). Missing: the `Drop folders to add projects` overlay while dragging.
- `partial` **Project context menu** (common). Secondary click on a `project-ID` header opens `New thread`, `Copy path` and `Remove project…` (sidebar.rs, `view/tests.rs::nav`, flows `app.project.remove`). Pin project and Project settings are left out: mikage has neither project pinning nor project settings.
- `missing` **Project settings page** (core). Settings has no page for a project: its panes are General, Appearance, Keybindings, Providers, Tools, Threads, Worktrees, Archive and About (pane.rs). Settings → Threads can save its defaults for one project (`threads-scope`, flow `app.settings`), and per-project setup is `mikage.toml` in the repository (flows `worktree.setup`).
- `partial` **Remove project** (core). `Remove project…` in the project menu and the palette open a confirm naming the thread count; confirming deletes the project's threads, their worktrees (those with uncommitted changes are kept) and its automations, drops its settings overrides and leaves the folder on disk (flows `project.remove`, `app.project.remove`, `cli.project`, `mcp.remove_project`). Departure: like `thread.delete`, removal is refused while one of its threads is running instead of cancelling the run. Missing: a stale-list guard (the expected thread ids).
- `missing` **Projects settings list** (common). No project list in settings.
- `missing` **Pin project** (niche). No project pin.
- `done` **New thread** (core). ⌘N, ⇧⌘N, the sidebar's `new-thread` row and the palette `New thread in PROJECT` open the current project's hero `What should we build in NAME?` with `or start without a project`; ⌥⌘N, `start-scratch` and `New thread without a project` open the scratch hero `What should we work on?` over a `No project` chip (flows `app.hero`, `app.project.open`, `project.scratch`; view.rs; empty_state.rs). The palette's `New thread in...` page lists the current project, `No project` (⌥⌘N) and the other projects (`app.palette`). Not present: the ⇧⌘O alias.

### Boring sidebar and thread groups

- `done` **Boring sidebar (Labs)** (niche). mikage makes it the default rather than a Labs option: open threads group under a 32-tall `project-ID` header (chip, name, `new-thread-ID` plus and a chevron on hover) that collapses on click, showing the hidden count and a dot when a hidden thread waits; collapsed projects persist and the selected thread stays listed; pinned threads stay on top and Settled stays below (`State::rows`, sidebar.rs; flows `app.sidebar`; `--scene sidebar`). Settings → General → Sidebar → `Group threads` and the palette action `Ungroup sidebar threads` turn it off (`app.settings`). Rows are one line, 36 tall and inset to the project name, measured against the reference app's folder rows; its status label in the time slot (`Working`, `Done`) becomes mikage's status glyph beside the time, with the word as the tooltip, and pinned threads keep that row with their project chip in front. Differences: threads sort by most recent activity rather than the latest user message, there is still no Working shelf to drop, and "Two-line folder rows" does not apply.
- `missing` **Thread groups (Labs)** (niche). No thread groups.

### Command palette

- `done` **Open and close** (core). ⌘K or `search` opens `palette` with `Search commands, projects, and threads...`, grouped results and the footer `↑↓ Navigate · Enter Select · Esc Close`. Pages show `palette-back`, `Backspace Back · Esc Back`, and Backspace on an empty query goes back (flows `app.palette`; component/palette.rs, keys.rs). Measured: 576 wide, top at 25% of the window (225 at 900 tall, the reference's `min(25vh, 90vh − 420)`, at least 10%), at most 420 tall, radius 16. mikage matches.
- `partial` **Root list** (core). Actions, shown only when available: New thread in PROJECT, New thread without a project, Go to what needs you, Retry failed run, Find in thread, Go to file ▸ (⌘P, flow `app.file`), Copy thread, Copy link, Pin/Unpin thread, Settle/Un-settle thread, Copy other ▸, Open in EDITOR, Add project, Open inbox, Open settings, Change appearance ▸, Toggle thread details, diff panel, terminal, sidebar (action.rs). Then Projects and Threads (every thread, including settled ones, needs-you first) (state.rs). `New thread in...` ▸ opens a Projects page: the current project with `Current · ROOT`, `No project` with ⌥⌘N, then the rest with their roots (state.rs `entries`, palette.rs). `Copy other` ▸ offers Thread ID, Branch and Path. Snooze thread ▸, Wake thread, Archive/Unarchive thread and Delete thread are listed too. Missing: Recent Threads capped at 12 with branch and "Current thread" first (current is marked but not ordered by visit), Search project contents, New project, Project settings, Pin project, Restart agent session, focus area actions. Measured: 32-tall rows, radius 8, 16 icons, keycaps; footer `↑ ↓ Navigate · Enter Select · Esc Close`. mikage matches.
- `partial` **Unified search** (core). Typing searches Actions, Settings rows (`Editor` in General, `Color scheme` in Appearance, found by name, pane or "Settings"), Projects and Threads by title or project (state.rs), then "In messages" by what was said (see **Sidebar thread search**). Missing: "Suggestions" (page options inline, such as `Change appearance: Dark`). The empty copy is `Nothing called "QUERY".` with `New thread "QUERY"`, worded per design §9.20.
- `missing` **Actions-only filter** (common). A leading ">" is matched literally.
- `missing` **Restart agent session** (niche). No action restarts a session on demand; `Force stop` ends the session of a run that ignores a stop (`app.stop`).
- `n/a` **Port forwarding pages** (niche). Remote environments only. mikage runs worktrees on the server's machine.
- `n/a` **Custom frontend** (niche). Electron-only (loading another web bundle). mikage is a native Rune app.

### Keyboard shortcuts and keybinding config

- `partial` **Default shortcut table** (core). Bound in the action table (action.rs): ⌘K, ⌘B, ⌘N/⇧⌘N (new thread in project), ⌥⌘N, ⇧⌘S, ⇧⌘P, ⌘[ and ⌘] back and forward, ⇧⌘[ and ⇧⌘] previous and next thread (flow `app.keyboard`), ⌘F find in thread, ⌘P go to file (flow `app.file`), ⌘U usage, ⌘J terminal, ⌘D diff, ⌘, settings, ⌥⇧⌘A appearance, ⌥⌘A theme, ⌘=, ⌘- and ⌘0 for the text size (flow `app.zoom`), plus mikage's own ⌘I Inbox, ⌘O add project, ⌘R retry, F2 rename and ⇧⌘A go to what needs you. ⌘1–9, ⌘Z undo triage and Escape stop (flows `app.stop`) are bound in keys.rs. Terminal ⌘D/⇧⌘D/⌘W/⌘N apply while focused (flows `app.terminal`); elsewhere ⌘W closes the window through Rune's Window menu (flows `app.menu`). Conflicts with the reference: ⇧⌘C copies markdown rather than a link; ⇧⌘A is "needs you" rather than the mode picker; ⌘R retries rather than reloads. Missing: F6, ⇧⌘F, ⇧⌘T, Ctrl+Tab, the composer keys (⌘S stash, ⇧⌘M model picker, ⇧⌘E effort, ⇧⌘G branch, ⌘O favourite editor), ⌥⌘B, ⌥⌘E maximize, ⌘T.
- `partial` **keybindings.json** (core). `keybindings.json` beside `settings.json` holds the overrides of one `Keymap` (keymap.rs; flow `app.keybindings`): an object from command id to a shortcut or `null`, per device, read at launch and written on every change; what it cannot use falls back to the default with a notice in Settings → Keybindings (tests `keymap.rs::load`, `keymap.rs::ids`, `state/tests.rs::persist_keymap`). Missing: `when` conditions, more than one shortcut for a command, shortcuts without ⌘, project script commands, and picking up edits to the file while the app runs.
- `missing` **When-clause variables** (common). No contexts. Ad-hoc checks in keys.rs (`tx.focus_within("terminal-drawer")`, `typing`, `s.picker`) stand in for them.
- `partial` **Keybindings settings page** (core). Settings → Keybindings lists every palette action, grouped under Navigation, Threads and General, with its shortcut from the keymap, and each can be changed (settings.rs, `--scene keybindings`, flow `app.keybindings`). No search and no When column; ⌘1–9, ⌘G, ⌘Z and Escape are bound in keys.rs outside `Action` and are not listed.
- `done` **Shortcut hints in UI** (common). Keycaps on palette rows (palette.rs, `Keymap::keys`), `key_equivalent` in menus (thread_menu.rs), keys in tooltips (`Settings  ⌘,`, `Hide sidebar  ⌘B`, `New thread  ⌘N`) and on buttons (`Open folder…  ⌘O`), per design §2 principle 8. Those of actions come from the keymap (`Keymap::keys`, `Keymap::help`, `Keymap::item`), so they follow a rebinding (flow `app.keybindings`).

### Notifications and badges

- `done` **Thread notification mode** (core). `Thread notifications` in Settings picks Off (the default), Notifications only, Sound only or Notifications with sound, per device (`crates/mikage-ui/src/notification_mode.rs`, state.rs; flows `app.notify`). Sounds are the system's (`crates/mikage-ui/src/sound.rs`), one for a finished run and one for the rest, rather than the reference's own two.
- `done` **OS notifications** (core). While the window is blurred, approvals, completed root runs (not cancelled) and failed root runs post a notification titled with the thread (`Needs approval: TITLE`, the first line of the answer, `Failed: MESSAGE`); clicking one selects the thread (alert.rs, lib.rs; flows `app.notify`), and a question posts `Input needed: TITLE`. Differences: the thread is the title and the kind leads the body, no "Open thread" action button, and no 5 s grace period.
- `missing` **In-app notifications** (common). No toasts exist (see **Toasts region**). Design §9.17 specifies "Needs you elsewhere" and "Failed elsewhere" toasts, but they are not built.
- `done` **Dock badge and favicon badge** (common). The dock badge shows the number of threads with a pending approval and clears at zero (state.rs; flows `app.notify`). It counts needs-you rather than unseen notifications, per design §2 principle 4 ("dock badge … weighs by that order"). A favicon does not apply to the desktop app.
- `missing` **Toasts region** (common). Errors go to the single banner (flows `app.errors`). Copy confirmations are inline checks. There is no toast stack, although design §9.17 specifies `ToastStack`.

### Empty states and onboarding

- `done` **First-run gate** (core). With no projects the app shows the welcome page (welcome.rs; flow `app.welcome`). It is derived from the projects in `State`, so there is no record of onboarding completion to keep, and it goes once a project exists. Connection states are in the footer and banner (flows `app.connect`).
- `partial` **Welcome page** (core). With no projects: `Point me at a folder.`, then `You're set. N agents ready.` or `Set up your agents. Install one or sign in.`, an `Agents` list and a `Projects` list of New project, Open folder… and Clone from URL with `Start without a project` (welcome.rs; flow `app.welcome`; `--scene welcome`). Missing: `Set up all`, `Find my projects` and the usage-stats opt-in, the phone step, `Add to PATH`, the telemetry note, and the `Start` buttons (adding a project is what leaves the page).
- `done` **No projects hero** (core). The welcome page: `Point me at a folder.` / `mikage runs coding agents in your projects. Each thread gets its own worktree.` with `New project`, `Open folder…`, `Clone from URL` and `Start without a project  ⌥⌘N` (welcome.rs; flows `app.welcome`, `app.project.open`). The copy follows design §9.22. Not present: the sidebar "No projects yet"/"No threads yet" lines (the sidebar list is just empty).
- `done` **No active thread** (common). With nothing selected the main view falls back to the first project's hero (state.rs, flows `app.hero`). Drafts are local, so "Couldn't start a new thread" cannot happen.
- `n/a` **Hosted empty states** (niche). No hosted relay. The app talks to a local `mikage serve` (flows `app.connect`).
- `n/a` **Pairing page** (common). The app reads the bearer token from `MIKAGE_DATA/token` on the same machine (flows `server.auth`, `app.connect`). The browser build is the scripted demo only (AGENTS.md map, `crates/mikage-web`), so there are no remote browser clients to pair.

Composer
--------

The prompt editor, drafts, trigger menus, attachments, pickers, and sending, steering and queueing. Spec: [spec/composer.md](spec/composer.md).

### New-thread hero and project chooser

- `partial` **New thread entry** (core). ⌘N, ⇧⌘N, the sidebar's `New thread` row (`new-thread`) and the palette's "New thread in NAME" select the current project's hero (crates/mikage-ui/src/view.rs, crates/mikage-ui/src/view.rs, crates/mikage-ui/src/action.rs; flow `app.hero`); the hero keeps one draft across projects (crates/mikage-ui/src/state.rs). Missing: the "Projects" palette picker when several projects exist (⌘N always uses the current project, i.e. the shift-click path), and inheriting the current thread's model and options (the hero keeps its own global `config`, crates/mikage-ui/src/state.rs).
- `partial` **Draft hero headline** (core). "What should we build in NAME?" with NAME as `hero-project`, "What should we work on?" for scratch, and "or start without a project" with the ⌥⌘N tip (crates/mikage-ui/src/component/empty_state.rs; flow `app.project.open`). Missing: the collapse-and-slide transition on send (the hero is swapped for the thread at once when `Message::Select` lands, crates/mikage-ui/src/socket.rs); thread-group line (mikage has no groups).
- `partial` **Hero project combobox** (core). `hero-project` opens a native popup of projects (current checked), "No project" and "Add project…" (crates/mikage-ui/src/component/empty_state.rs; test crates/mikage-ui/src/view/tests.rs `hero_project_menu`). Choosing another project keeps the draft, since the hero holds one draft for every project (a36cbdb). Missing: search field, favicons, pin toggles, "No matching projects.".
- `partial` **Add project from the hero** (common). "Add project…" opens the palette's `Sources` page with New project, Open folder… and Clone from URL (empty_state.rs; flow `app.project.open`). Missing: the GitHub repository source and a path input with completion.
- `partial` **Start without a project** (common). `start-scratch`, ⌥⌘N, the palette action and the "No project" row open the single scratch project (crates/mikage-ui/src/state.rs, crates/mikage-ui/src/view.rs; flow `project.scratch`); headline "What should we work on?", chip "No project", branch chip hidden (crates/mikage-ui/src/component/composer.rs). Differences: one scratch repository with a worktree per thread instead of a folder per thread. The draft carries over (a36cbdb). Missing: turning a scratch thread into a project.
- `done` **No-projects hero** (common). `empty`, the welcome page: "Point me at a folder." with "New project", "Open folder…", "Clone from URL" and "Start without a project" (⌥⌘N) (crates/mikage-ui/src/component/welcome.rs; flow `app.welcome`). Copy follows mikage's voice (etc/design/README.md §3); the "No active thread" side-route state has no equivalent because a selection always resolves to a hero, the Inbox or Automations.
- `done` **Index route opens a draft** (common). With nothing selected the app shows the hero of the most recently active project (`State::hero`, crates/mikage-ui/src/state.rs, ordering crates/mikage-ui/src/state.rs).
- `missing` **Triage hero** (niche). No problem-report entry point or "What went wrong?" headline.
- `missing` **Multi-model draft (fan-out)** (common). The picker selects one model (crates/mikage-ui/src/state.rs); `Request::Create` makes one thread (crates/mikage-ui/src/socket.rs).

### Drafts and persistence

- `partial` **Per-thread and per-project drafts** (core). Each thread keeps its own draft, and the hero one draft for every project (a36cbdb): text (with cursor, `TextEdit`) and attachments; an empty draft is dropped (crates/mikage-ui/src/state.rs; test crates/mikage-ui/src/state/tests.rs `drafts`; flow `app.composer.draft`). Missing from the draft: model, options and harness (one global `harness`/`config`, crates/mikage-ui/src/state.rs), base branch (`base` is cleared on every selection change, crates/mikage-ui/src/state.rs), reply target, context chips other than review comments.
- `done` **Draft persistence** (core). Every thread's draft and the hero's, text, attachment paths and review comments, are saved to `drafts.json` in the data directory 300 ms after the last change, on every selection change and on quit, and restored at launch; once the app has caught up with the server, drafts of threads that no longer exist are dropped (crates/mikage-ui/src/drafts.rs, crates/mikage-ui/src/state.rs; test crates/mikage-ui/src/state/tests.rs `persist_drafts`; flow `app.composer.draft`). Attachments are paths, so nothing is too large to keep, and there is one window, so no cross-tab merge. What a draft holds is tracked under Per-thread and per-project drafts.
- `partial` **Unsent draft in sidebar** (core). A thread with an unsent message shows a pencil in its row, and `New thread` reads `Draft` while the hero holds one (crates/mikage-ui/src/component/sidebar.rs, `State::drafted`; flows `app.sidebar`, `--scene drafts`). Missing: the draft card with its project and first line, Discard and its undo.
- `done` **Send keeps draft until accepted** (core). Offline sends keep the draft and show "Not connected to the mikage server." (`request` returns false, crates/mikage-ui/src/state.rs; flow `app.offline`). When the server rejects `create-thread`, `configure` or `send`, the prompt and attachments go back into the thread's composer, or the hero's if no thread was created, unless the user has typed or attached since, with "Message not sent: REASON" (`Message::Unsent`, crates/mikage-ui/src/socket.rs, crates/mikage-ui/src/state.rs; test crates/mikage-ui/src/state/tests.rs `unsent`; flow `app.composer.submit`). A `Create` that fails after the thread exists selects that thread with the prompt in its composer.

### Prompt editor

- `partial` **Editor and placeholder** (core). Auto-growing field, two to nine lines then scrolls (crates/mikage-ui/src/component/composer.rs); placeholders "Ask anything. @ files, / commands" (kept while a run works), "Offline. Your draft is kept.", "Send feedback to decline this request" while an approval waits, and "Choose an option above" / "Type your answer" for questions (crates/mikage-ui/src/component/composer.rs). Missing: "$ skills" in the placeholder (no skills), "Type your own answer, or leave this blank to use the selected option" (no harness sends options and text together), "Enable a provider…" when no harness is ready, composer font settings; the closed-thread placeholder in etc/design/README.md §3 is not implemented either. Measured: a 652-wide card (`#0e0e0e`, radius 16, 1px `#1a1a1a` edge); 14px on 22.75, 16 in from the sides and top, two lines growing to 208 then scrolling. mikage matches the sizes.
- `partial` **Send shortcut** (core). Enter sends, Shift+Enter or Option+Enter insert a newline; with Settings → General → Composer → "Send shortcut" set to ⌘Enter, ⌘Enter sends and Enter inserts a newline, and the footer hints and `send` tooltip name the chosen keys (`send-key` in `settings.json`; crates/mikage-ui/src/send_key.rs, crates/mikage-ui/src/component/composer.rs, crates/mikage-ui/src/keys.rs; test crates/mikage-ui/src/view/tests.rs `send_key`; flows `app.composer.submit`, `app.settings`). Rune's text input keeps Return for an IME composition. Missing: the "⌘Enter for multiline prompts" option.
- `missing` **Live Markdown (rich text composer)** (common). The composer is a plain `text_input` (crates/mikage-ui/src/component/composer.rs).
- `missing` **Code block language picker** (niche). No rich editor, so no code blocks.
- `done` **Message length limit** (core). `Command::Send.text` is a `PromptText` of at most 120,000 characters (crates/mikage-protocol/src/prompt_text.rs), failing with "prompt is N characters; the limit is 120000"; `mikage-client` checks it before sending, and the app refuses to send with "Message not sent: prompt is N characters; the limit is 120000", keeping the draft (crates/mikage-ui/src/state.rs; tests `prompt_text.rs::from_str`, `state/tests.rs::submit`; flows `run.send`, `app.composer.submit`).
- `done` **Type and paste to focus** (common). With no text field focused and nothing open over the page, a printable key or a paste goes into the composer of the thread or hero and focuses it; the Inbox's j, k and o, the surface launcher's T, D and F and a focused terminal keep their input (`view.rs::typed`, `State::compose`; flow `app.composer.type`).
- `done` **Typing guard for approvals** (niche). The approval card sits in the transcript and the composer stays, so typing never reaches it: ↩ approves only when nothing or the card is focused, and ⌘↩ / ⌘⌫ do nothing while a text field is focused (crates/mikage-ui/src/view.rs; `app.approval`).
- `partial` **Reply to a response** (common). `run-ID/reply` "Reply to this response" quotes the answer as a Markdown blockquote above the draft and focuses the composer (crates/mikage-ui/src/component/transcript.rs, crates/mikage-ui/src/state.rs; flow `app.transcript`). Missing: the "Replying to {excerpt}" strip with Cancel reply, and a reply reference carried by the run and linked in the timeline.
- `partial` **Cite assistant text** (common). Selecting text in the transcript shows `cite` (`Cite`), which puts the selection above the draft as a Markdown blockquote and focuses the composer (crates/mikage-ui/src/component/transcript.rs `cite`; flow `app.transcript`). Missing: the citation as a chip that links back to the reply and can carry a comment.
- `partial` **Responsive footer** (common). Footer: attach, spacer, the queue/steer hint while a run works, model trigger (model and effort), the permission chip in a thread, send; on the hero, a row under the card holds the `placement` chip, the branch chip and the permission chip (crates/mikage-ui/src/component/composer.rs; flows `app.composer.permissions`, `app.hero`). Missing: compact layout under 620 px and the "More composer controls" overflow menu; no image-thumbnail cap (no thumbnails).

### Trigger menus: mentions, pull requests, commands, skills

- `partial` **Trigger detection** (core). `/` only when the whole composer starts with it and has no space (crates/mikage-ui/src/state.rs); `@` only as the last token at the end of the text, not under the cursor (crates/mikage-ui/src/state.rs); Up/Down move, Enter/Tab insert, Escape dismisses for the current text (crates/mikage-ui/src/keys.rs; flow `app.composer.slash`). Missing: cursor-based token detection, `#`, `$` (with the currency exclusions), `:`, `@file:12-14` exclusion, full-width boundaries.
- `partial` **@ file and folder search** (core). `@` lists up to 50 fuzzy matches from `git ls-files` in the thread's worktree, cached until the next send, with "Searching workspace files..." and "No matching files." (crates/mikage-ui/src/state.rs, crates/mikage-ui/src/state.rs, crates/mikage-ui/src/component/composer.rs; flows `project.files`, `app.composer.slash`). Missing: folders, the "Files and folders" group label and "No matching files or folders." copy, inline chips with preview (inserted as plain `@path ` text, crates/mikage-ui/src/state.rs).
- `missing` **@ thread mentions** (common). `@` searches files only.
- `missing` **@ project mentions** (common). `@` searches files only.
- `missing` **@ model mentions** (common). `@` searches files only.
- `n/a` **@ machine mentions** (niche). mikage has no linked machines: the app talks to one `mikage serve` (AGENTS.md, first paragraph).
- `missing` **# pull requests** (common). No pull-request listing anywhere (`gh` is used only to create pull requests).
- `partial` **/ command menu** (core). The harness's advertised commands (session commands, else the harness's latest session) fill `slash-menu` with "No matching command." (crates/mikage-ui/src/state.rs, crates/mikage-ui/src/component/composer.rs; flows `harness.commands`, `app.composer.slash`). The built-in `/model`, `/side`, `/btw`, `/fork` and `/clear` come first, in the reference's order and wording, from one table that the menu, the reading of a sent message and the documentation share (crates/mikage-ui/src/builtin.rs); as in the reference the harness's own `/fork` is hidden, its `/clear`, and here its `/side` and `/btw`, while ours is offered, and its `/model` is listed after ours. Missing: `/secret`, skills in the menu, "Commands" group label, ranking by description; `/` only at the start of the message. Measured: a drawer under the card's top edge, at most 288 tall, `No matching command.` mikage matches.
- `missing` **$ skills** (common). No skill discovery or `$` trigger.
- `missing` **: skill expander** (niche). No skills.
- `done` **/model** (common). `/model`, chosen in the menu or sent, opens the model picker instead of sending; beyond the reference, `/model NAME` picks the model that matches, or opens the picker on that search (crates/mikage-ui/src/builtin.rs, crates/mikage-ui/src/state.rs `switch_model`; flows `app.composer.slash`, `app.picker`). Only at the start of the message (Trigger detection).
- `missing` **/usage-limits** (niche). Codex's own `/usage-limits` passes through as a harness command; there is no panel above the composer, though limits are recorded (`run.quota`) and shown on the Usage page.
- `missing` **/goal** (niche). No standing-goal concept; a harness that advertises `/goal` gets it as plain prompt text.
- `done` **/side and /btw** (common). `/side [prompt]` or `/btw [prompt]` in a started thread opens a side chat beside it, forked from its conversation and answering while its run goes on; without a prompt the pane opens focused, and a failure reads `Could not start a side chat: ERROR` in the banner; neither is offered in the pane (crates/mikage-ui/src/component/side_chat.rs; flows `thread.side-chat`, `app.side-chat`, `--scene side-chat`).
- `done` **/fork** (common). `/fork`, chosen in the menu or sent as the whole message, forks from the last response and opens the fork, as `Fork from last response` in the thread menu and palette does (crates/mikage-ui/src/builtin.rs; flows `app.composer.slash`, `app.fork`). Unlike the reference, attachments and review comments in the composer do not stop it; they stay in the source thread's draft.
- `done` **/clear (fresh session)** (common). `/clear`, from the menu or typed, arms the composer: `Your next message starts a fresh session` with `Keep the current session` (crates/mikage-ui/src/component/composer.rs, `app.composer.fresh`). Staged attachments and review comments go with that message. Unlike the reference, it is kept with the draft over a restart, and `mikage thread send --fresh` does the same (`cli.thread-send`).

### Attachments and context

- `partial` **Attach button** (core). Paperclip `attach` "Attach files" opens the native multi-file picker; duplicates skipped; hidden in the web demo (crates/mikage-ui/src/component/composer.rs, crates/mikage-ui/src/state.rs, crates/mikage-ui/src/state.rs; flow `app.composer.attach`). Missing: Files…/Folder… menu (folder as a mention), drop anywhere on the thread (files drop on the composer card only).
- `partial` **Attachment limits** (core). One check, `Attachment::admit`, serves the composer as files are attached and the server at `send`, so the CLI and the agents' tools get it too: 100 files, images 10 MiB each and 80 MiB together, other files 2 GiB (the reference's limit to a local server; attachments are paths, never uploads), no empty files, and no image types that cannot be sent; a refusal names the file and the limit in the reference's words (crates/mikage-protocol/src/attachment.rs, crates/mikage-protocol/src/attachment_refusal.rs, crates/mikage-orchestration/src/orchestrator.rs, crates/mikage-ui/src/state.rs; tests crates/mikage-protocol/src/attachment.rs `admit`, crates/mikage-orchestration/src/orchestrator/tests.rs `attachments`, crates/mikage-ui/src/state/tests.rs `attach`; flows `run.send`, `app.composer.attach`). Missing: HEIC and HEIF conversion to JPEG (they go as files, as before).
- `done` **Image resize and compression** (common). The composer attaches a smaller copy of a large image, kept in `attachments/ID/` in the data directory: a PNG or JPEG over 2000 px on its longest edge is scaled to 2000 px, and an image still over 10 MiB becomes a JPEG at quality 92, 85, 78 and 68, then at 75% and 55% of the size, until it fits; sources over 50 MiB are not scaled (crates/mikage-ui/src/shrunk.rs, crates/mikage-ui/src/state.rs; tests crates/mikage-ui/src/shrunk.rs `new`, crates/mikage-ui/src/state/tests.rs `attach`, `paste`; flow `app.composer.attach`). The fallback is always JPEG, never WebP, and files sent from the CLI are not scaled.
- `partial` **Image shelf** (core). Picked, dropped and pasted images show as 64 px thumbnails above the text, each with a remove button, and so do MOV, MP4 and M4V videos, as their first frame under a play mark with their length; a click opens the viewer (`app.transcript`); a pasted image is written to `attachments/ID/pasted-image.png` in the data directory (crates/mikage-ui/src/component/composer.rs, crates/mikage-ui/src/pasted.rs; flow `app.composer.attach`); images are sent as ACP `image` blocks or Pi `images` when supported, videos as paths. Missing: "Remove {name}" confirmation when referenced; no upload progress (no upload step).
- `partial` **File chips** (common). Non-image files show as rows with a file icon, name and directory, and the sent message shows them as chips (`run-ID/attachments`) (crates/mikage-ui/src/component/composer.rs; flow `app.composer.attach`). Missing: size in the chip and the "File attachment, NAME, SIZE" label.
- `done` **Large paste to file** (common). A paste of 32 KiB or more is written to `attachments/ID/pasted-text.txt` in the data directory and attached, with a notice in the banner; ⌘⇧V pastes inline (crates/mikage-ui/src/pasted_text.rs, crates/mikage-ui/src/state.rs; test crates/mikage-ui/src/state/tests.rs `paste`; flow `app.composer.attach`). A pasted file is held to the attachment limits (`run.send`), which no paste of text reaches.
- `n/a` **Send waits for uploads** (core). mikage has no upload step: attachments are paths on the server's machine, read when the turn starts (flow `app.composer.attach`, `run.send`). Revisit if remote clients ever attach files.
- `partial` **Drop overlay** (common). Files dragged over the composer card ring it in the focus colour, and dropping them attaches them (crates/mikage-ui/src/component/composer.rs; flow `app.composer.attach`); folders dropped elsewhere on the window open as projects (flow `app.project.open`). Missing: the full-panel drop target over the thread, and dragging a sidebar thread in as a mention.
- `missing` **Other context chips** (niche). No terminal-selection or preview-annotation chips; review comments are rows above the text (`app.review-comment`).
- `missing` **Pasted secrets** (niche). No secret detection or storage.

### Model, provider and traits

- `partial` **Model button** (core). `model-picker` shows the harness mark and the short model name with the reasoning level ("Opus 5.5 High"), tooltip "HARNESS · LABEL" (crates/mikage-ui/src/component/picker.rs; scene `picker`). Missing: ⇧⌘M toggle, a disabled state when no picker is possible.
- `partial` **Model picker** (core). Opens above the chip and slides rather than flips; rail of Favorites, ready harnesses, then dimmed unusable ones with a status dot, and "+" (Add provider, opens the Add provider dialog); "Search models...", model rows with a check and a hover star (favourites sort first and are saved in the log, shared by every app; hidden models leave the list), "No favorites yet", "Show more"/"Show less" after four models, reasoning column, other settings; footer with the speed segmented control, "Manage providers…" and the mode chip; a setup panel (status, message, sign in / Re-check / Open Providers settings) for an unusable harness; "No models found", Up/Down/Enter/Escape, locked-rail tip (crates/mikage-ui/src/component/picker.rs, crates/mikage-ui/src/state.rs, crates/mikage-ui/src/keys.rs; flow `app.picker`). Missing: "New" badges, a real current/legacy split (mikage folds after the first four), keyboard rail navigation (Left/Right, ⇧⌘↑/↓, ⌘1–9). Measured: a 552×391 popover with a 44 provider rail, a 316 model list, a 192 reasoning column and a 45 footer. mikage matches the layout.
- `different` **Provider lock and handoff** (common). The lock matches: other rails are disabled with "NAME is unavailable in this thread. Start a new thread to switch harnesses." (crates/mikage-ui/src/component/picker.rs; flow `harness.lock`). Handing a started thread to another harness is excluded by AGENTS.md Invariant 7 ("A thread is locked to one harness").
- `partial` **Effort / reasoning** (core). The "Reasoning" column titled with the model's short name lists the `thought_level` values with a check, or "No effort levels" (crates/mikage-ui/src/component/picker.rs; flow `app.picker`). Missing: ⇧⌘E to open the picker on effort, ⌃⇧, and ⌃⇧. to step, the "ultrathink" lock for Claude Code.
- `partial` **Speed (fast mode)** (common). An ACP `speed` config option is normalized (crates/mikage-provider-acp/src/normalize.rs) and shows as the picker footer's segmented control (`speed-VALUE`, crates/mikage-ui/src/component/picker.rs). Missing: the "Fast mode on" tooltip on the button.
- `done` **Provider sub-options** (niche). Every config option outside model, thought_level and mode shows as a `setting-ID` submenu (crates/mikage-ui/src/component/picker.rs, crates/mikage-ui/src/component/picker.rs; flow `app.picker`).
- `partial` **Remembered defaults** (common). Settings → Threads and the picker's `Set as default` save a default harness and per-harness option defaults in the event log, for all projects or one (`settings.configure`, `app.picker`); hero choices stay for every thread the hero starts while the app runs. Missing: remembering the last choice without an explicit save.
- `missing` **Usage-limit switch** (niche). Limits are recorded (`run.quota`), and a thread can resume at reset (`app.limit`), but nothing switches to a fallback model.

### Permissions, workspace and host

- `partial` **Permissions (runtime mode)** (core). The permission chip (composer footer in a thread, the row under the card on the hero) shows the harness's `mode` option as Supervised, Auto-accept edits, Auto or Full access by rank, and opens a "Permissions" popover with the four icon segments and the chosen mode's description; a segment sets the harness's mode of that rank with `configure`, and one the harness lacks is dimmed (crates/mikage-ui/src/component/permissions.rs, crates/mikage-ui/src/component/permission.rs; flows `app.composer.permissions`, `harness.config`). The picker footer still shows the harness's own mode names (`picker-mode`). Missing: default Full access for new threads, the shortcut (⇧⌘A is already Go to what needs you, crates/mikage-ui/src/view.rs), managed caps.
- `partial` **Workspace mode** (core). The hero's `placement` chip offers "New worktree" (the default) and "Current checkout", the project's own folder (crates/mikage-ui/src/component/placement.rs; flows `app.composer.placement`, `thread.checkout`). Missing: the setting for a default and the ⇧⌘X/⇧⌘L shortcuts.
- `partial` **Branch / base ref** (core). On the hero, `branch` shows the current branch and opens a menu of up to 40 branches; the choice becomes `base` of `create-thread` (crates/mikage-ui/src/component/composer.rs; flows `app.composer.branch`, `project.branches`). Missing: searchable list ("Search refs...", "current" marker), remote refs ("From X (remote)"), ⇧⌘G, and "Preparing worktree" as a send state (the transcript's setup card shows the stages, flow `app.transcript.setup`).
- `n/a` **Host (run on)** (niche). No multi-machine environments; one server per app connection (AGENTS.md, first paragraph).

### Send, stop, steer and queue

- `done` **Stop** (core). Escape (picker closed, composer empty, not in a terminal), `stop` and the stop state of `send` stop the run and pause the runs queued behind it; "Stopping…" for up to 10 s, then "Not responding to stop" with Force stop; the transcript footer reads "Stopped" with Retry (crates/mikage-ui/src/keys.rs, crates/mikage-ui/src/state.rs; flows `app.stop`, `run.cancel`, `run.resume`).
- `done` **Stop** (core). Escape (picker closed, composer empty, not in a terminal), `stop` and the stop state of `send` cancel the run; "Stopping…" for up to 10 s; the transcript footer reads "Stopped" (crates/mikage-ui/src/keys.rs, crates/mikage-ui/src/state.rs; flows `app.stop`, `run.cancel`).
- `done` **Follow-up behavior: steer vs queue** (core). While a run is running, the send key steers (`run.steer`) or queues (`run.queue`) as the setting says, Steer by default; the alternate key does the opposite for one message. Steers go natively on Pi, by interrupt-and-restart on ACP, and run ahead of queued prompts (crates/mikage-ui/src/state.rs, crates/mikage-ui/src/follow_up.rs; flow `app.composer.queue`). The alternate key follows the send shortcut: ⌘Enter, or ⇧⌘Enter when ⌘Enter sends (crates/mikage-ui/src/send_key.rs; test crates/mikage-ui/src/view/tests.rs `send_key`).
- `missing` **Send variants** (common). While a run is running ⌘Enter is the other of steer and queue (flow `app.composer.queue`), and outside a text field it answers an approval with Allow always (crates/mikage-ui/src/keys.rs). Nothing starts a thread in the background, sends and moves to the next thread, or sends and opens a new one.
- `partial` **Queued messages panel** (core). Queued runs already render in the transcript with a "Queued" note (crates/mikage-ui/src/component/transcript.rs) and a queued run can be cancelled over the CLI (flow `run.cancel`). The control above the composer starts with `N queued`, shows the first 3 rows then `Show more`/`Show fewer`, and each row has `Send now`, Move up and Move down on hover, Edit and Remove (`app.composer.queue`). Missing: Ctrl+Enter and ⇧⌘Enter, and the source label on messages queued by automations or agents.
- `done` **Edit a queued message** (common). ⌥↑ in the composer or the pencil on a queued row loads the message into the composer under "Editing in the composer" with Cancel; the send button becomes "Update queued message" and rewrites the run in place (crates/mikage-ui/src/state.rs, crates/mikage-ui/src/component/composer.rs; flows `run.edit`, `app.composer.queue`).
- `done` **Paused queue and resume** (common). A user stop pauses the thread's queue (`queue-paused`); the queued list above the composer starts with "Paused · N queued" and Resume, and sending a prompt also resumes. A paused queue stays paused across a restart (crates/mikage-ui/src/component/composer.rs; flows `run.resume`, `app.composer.queue`, `server.recover`).
- `missing` **Compact before send** (niche). No compaction control (a harness's own `/compact` passes through as text).
- `partial` **Pending approvals and questions in the composer** (core). The composer stays while an approval waits ("Send feedback to decline this request"); sending the text declines every pending approval of the thread and queues it (`app.composer.submit`). Questions dock above it with radio options and ⌥N, and text questions get "Submit" beside the stop button (crates/mikage-ui/src/component/composer.rs, crates/mikage-ui/src/component/approval.rs; flows `app.approval`, `approval.question`). Missing: multi-question navigation (Previous/Next) and question dismiss.

### Recall, suggestions and stash

- `done` **Prompt history recall** (common). In an empty composer Up brings back the last prompt sent in the thread and Up again older ones; Down walks forward and past the newest empties the composer. An edited recall is a draft, and the arrows move the caret again (`State::recall`, crates/mikage-ui/src/view.rs; flow `app.composer.recall`).
- `done` **Suggested next prompt** (common). After a turn the user started ends, the text harness predicts the next message, because ACP carries no prediction. It shows as the empty composer's placeholder; Tab or Right accepts it and Escape dismisses it for that run (`State::suggestion`, crates/mikage-ui/src/component/composer.rs; flows `run.suggestion`, `app.composer.suggestion`).
- `missing` **Prompt stash** (common). No stash.

### Voice input

- `missing` **Dictation button** (common). No microphone or speech input.
- `missing` **Voice setup and model download** (common). No speech engine.
- `missing` **Voice errors** (niche). No voice input.
- `missing` **Voice settings** (niche). No voice input.

### Links, banners and settings

- `partial` **Prompt links** (common). `mikage://new?prompt=TEXT` opens the new-thread page with the prompt in the composer, at most 8,000 characters with the characters that do not show removed, and never sends it; `&project=NAME` names another project. The notice reads `Prompt added from a link. Read it before you send.`, asks before it replaces a draft, and a bad link reads `Could not open the link: REASON` (flow `app.links`). Missing: the `repo`, `provider`, `model` and `pr` parameters, and "Copy prompt link" for the current draft.
- `partial` **System banners above the composer** (common). The strip shows the harness notice (signed out, not installed, needs attention, unavailable, turned off, broken or unsupported version) with Refresh and Open provider setup (crates/mikage-ui/src/component/composer.rs; flow `app.composer.strip`); worktree progress and failure are a card in the transcript (flow `app.transcript.setup`); offline is a top banner plus the offline placeholder and an empty send button (flow `app.offline`). Missing: dismiss, "No models are available"; "Environment disconnected" on the send button.
- `missing` **Read aloud** (niche). No text-to-speech.
- `partial` **Composer keybindings** (core). Bound: ⌘N and ⇧⌘N new thread, ⌥⌘N without a project, Escape stop, ⇧⌘A go to what needs you, ⌘1–9 threads, ⌘K palette (crates/mikage-ui/src/keys.rs; crates/mikage-ui/src/action.rs). Missing: ⌘S stash, ⇧⌘M model, ⇧⌘E effort and ⌃⇧,/., permissions, ⇧⌘X workspace, ⇧⌘G branch, ⇧⌘L, ⇧⌘D dictation, ⌘Enter/⌥⌘Enter variants, Ctrl+Enter and ⇧⌘Enter queue keys, ⌥↑; bindings are not remappable. ⇧⌘A means "go to what needs you" in mikage, not permissions.
- `partial` **Composer settings** (common). Settings → General has a Composer section with "Send shortcut" (crates/mikage-ui/src/component/settings.rs; flow `app.settings`). Missing: a Chat pane, Rich text composer, Resize image attachments, Show skills in slash menu. Follow-up behavior is in General.

Transcript
----------

The timeline, messages and Markdown, work rows, approvals, questions, scrolling and titles. Spec: [spec/transcript.md](spec/transcript.md).

### Layout and timeline structure

- `partial` **Virtualized timeline** (core). One scroll column renders every run of the thread (`crates/mikage-ui/src/component/transcript.rs`, `ScrollSpec::stick_bottom()`); no row windowing, and answers do not use `Markdown::windowed` although design §9.5 calls for it. The column is a fixed 644 (`transcript.rs` `COLUMN`); no "Chat width" or "Word wrap" settings (`app.settings` has neither).
- `missing` **Empty thread** (common). A thread with no runs renders a blank column (`transcript.rs`). Only reachable through `mikage thread new` (`cli.thread-new`), since the app creates a thread together with its first prompt (`socket.rs`).
- `missing` **Paged history** (common). The app replays and holds the whole log (`server.subscribe`), and the transcript draws every run; there is no "Load earlier turns".
- `partial` **Turn fold ("Worked for")** (core). A completed run with work folds under `run-ID/fold` "Worked for {prose}" or "Worked", chevron rotates, opens to one group row per stretch of steps (sentence and time, see Work group with summary) and the text the agent wrote between them, in order; only plans and the last reply stay below the rule (`transcript.rs::flow`; `app.transcript`, `view/tests.rs::fold`). Gaps: edits and failed calls stay visible under the rule (`step.rs`, design §9.6), which the spec does not do. Stopped and failed runs never fold, by design §9.6 ("the last rows stay so you can see where it stopped"), so "You stopped after" has no equivalent; "Continued for" needs steering; folds are not loaded on demand (everything is in memory). Measured: `Worked for 16s >` at 14px gray over a hairline.
- `missing` **Attempt fold (cut off by a steer)** (niche). Steering exists (`run.steer`) and the steered run is marked `steer`, but the transcript draws the run it cut off like any other.
- `done` **Live working indicator** (core). A running run opens with `run-ID/working` "Working for {prose}", ticking each second, over a rule, then a shimmering "Thinking" row until the first output and the live steps; "Stopping…" and "Not responding to stop" with Force stop take its place after a stop (`crates/mikage-ui/src/component/transcript.rs`, `app.transcript`, `app.stop`, design §10.4). The composer keeps its placeholder and only the send button turns into Stop. Worktree setup has its own card at the end of the transcript, headed "Setting up worktree…" (`app.transcript.setup`). A compaction has its own row instead of a "Compacting" variant (see Context compaction row).
- `done` **Thinking row** (core). Live thought shows the blinking eyes and a "Thinking" shimmer with a 3-line tail; finished, it is a "Thought" disclosure that opens to the text on the rail (`crates/mikage-ui/src/component/work.rs`, `--scene thinking`). Consecutive thoughts are not merged into "Thought (×N)".
- `done` **Context compaction row** (common). A compaction is a `compaction` item (`crates/mikage-protocol/src/item.rs`, flow `run.compaction`) shown as a row among the run's steps (`run-ID/compaction-N`, `crates/mikage-ui/src/component/work.rs`, `app.transcript`, `--scene compaction`): "Compacting context…" shimmering, then "Context compacted" with "150K → 32K tokens" after it (nothing without sizes), "Context compaction failed" with the message or "Context compaction stopped", in the reference app's words. As there, a folded run keeps its latest compaction visible and a compaction alone does not fold a run. Claude Code and Pi report the sizes; Codex reports none.
- `partial` **Lifecycle rows** (common). Task rows under the run that delegated (`crates/mikage-ui/src/component/task.rs`) show "TITLE · Working / Waiting for you / Done / Failed / Cancelled" and open the child thread (`task.delegate`); cancelled and queued runs get a "Cancelled"/"Queued" note (`transcript.rs`). Stopped runs show "Run interrupted · Stopped by user" with Retry (`app.retry`). Forks show "Forked from conversation" with "Open source conversation" after the inherited turns, and the source shows "Conversation fork" with "Open fork" after the forked turn (`transcript.rs`, `app.fork`). A "New session" divider stands above a run that started a fresh session (`run.fresh`). Missing: a handoff row although `run.handoff` exists server-side; no "Show N more" for long groups.
- `partial` **Parent thread link** (niche). A child thread's first run reads "From TITLE" above the bubble (`transcript.rs`), but it is plain text, not a link, and has no environment.

### User messages

- `partial` **User message bubble** (core). Right-aligned bubble, max 80% wide, `surface.soft`, radius XL, the prompt rendered as selectable Markdown like an answer, so inline code, links, lists and quotes show formatted (`transcript.rs::bubble`, `--scene reading`). No "Pasted text" attachment. Measured: radius 16, padding 12, fill `#1e1e1e`, 14px on 22.75; hover actions are 24px ghost buttons (radius 8, 12px icons) and copy shows a check for 1 s. mikage matches.
- `done` **Long message fold** (common). A prompt estimated at 16 or more wrapped lines (about 22rem) clips to 176 (11rem) with a fade, and `run-ID/more` toggles "Show full message" / "Show less"; find opens it when a match falls past the fold (`transcript.rs::clip`, `view/tests.rs::find`, `--scene reading`). The height is estimated from the source at 64 characters a line, not measured.
- `done` **User message actions** (core). Hover reveals `run-ID/actions`: day-aware time with the full date on hover, `run-ID/edit` "Edit from here" and `run-ID/copy-prompt` "Copy message", which shows a check and "Copied" for a second (`transcript.rs`, `stamp.rs`; `app.transcript`). Edit while busy shows "Interrupt the current turn before reverting checkpoints." instead of being disabled (`state.rs`). No "Copy prompt link" (see Prompt deep links); actions always sit below the bubble.
- `partial` **Provenance badges on user messages** (common). Runs sent by another thread or task show "From TITLE" (`transcript.rs`; `task.message`). No steer badges (runs carry `steer`, `run.steer`), no automations, guests or moved threads.
- `partial` **User message attachments** (common). Attached images and videos show as thumbnails above the bubble that open the viewer, a video as its first frame under a play mark with its length, other files as 28-tall chips with icon and name, full path in the tooltip (`transcript.rs`; `app.composer.attach`, `app.transcript`). No download, no "Sending…" state, and no drop overlay over the thread (files drop on the composer, see **Drop overlay**).
- `partial` **Reply quote in a user message** (common). "Reply to this response" puts a Markdown blockquote of the reply above the draft (`state.rs`), and the sent bubble renders it as a quote, but it is not clipped to two lines and does not link back to the response.

### Assistant messages and markdown

- `partial` **Assistant message** (core). Full width, no bubble, streamed word by word with `Markdown::streaming` and a word fade (`transcript.rs`, design §9.5). No "(empty response)" placeholder, no screen-reader heading, and no "Response streaming" setting.
- `partial` **Markdown rendering** (core). GFM through rune-kit's `Markdown` with headings, lists, tables, quotes, inline code and task lists (`transcript.rs`). Task checkboxes are read-only (`on_task` unset); no GitHub alert / Insight callouts, no math (rune's `math_renderer` hooks are not installed), no source/rendered toggle or markdown-fence preview. Measured: 14px on 22.75 at 90% of `#f5f5f5`; inline code 11.9px on 10% white, radius 4.
- `partial` **Code blocks** (core). Syntax highlighted with the theme's syntax palette in a recessed card; hovering shows the language and `…/code-N/copy` "Copy code", which shows a check and "Copied" for a second (`transcript.rs::code` through `Markdown::code_frame`, `--scene reading`). "Run in terminal" is under Panels. No wrap toggle.
- `partial` **Tables** (common). Tables render full width with hairline rules and a row hover (`transcript.rs::markdown`, `--scene reading`). No "Copy table" button or menu: rune-kit has no per-table frame hook to attach one to.
- `partial` **File links** (core). Absolute, `file://` and worktree-relative paths (with `:LINE`, `:LINE:COLUMN`, `:LINE-LINE` or `#L12C3`) render teal 500 and open in the chosen editor at that line and column, else Finder (`transcript.rs`, `location.rs`, `state.rs::locate`; `app.transcript`, `app.editor`). Right-click opens the file options: "Open in EDITOR", "View in mikage" (the file viewer, `app.file`), "Reveal in Finder", "Copy relative path" and "Copy full path", plus "Open diff" when one recent turn changed the file (`transcript.rs::options`, `state.rs::relative`, `state.rs::turn_of`). No file-type icon, no error toasts. Measured: teal (`rgb(13,154,180)`) 14/500 links with a language icon; mikage has no icon.
- `partial` **External links** (core). Web links open in the system browser, with a globe before them, or the GitHub mark for github.com; right-click offers "Open link" and "Copy link" (`transcript.rs`, `--scene reading`). No fetched favicon (`Markdown::link_favicon` needs a network loader), no PR linking (mikage has no PR integration).
- `partial` **Images and media in replies** (common). A Markdown image that names a local GIF, JPEG, PNG or WebP file, absolute or relative to the worktree, draws in the message at up to the column's width and opens in the viewer on click; one that names a local MOV, MP4 or M4V video draws its first frame under a play mark and plays in the viewer (crates/mikage-ui/src/thumbnails.rs, crates/mikage-ui/src/poster.rs; flow `app.transcript`, `--scene reply-video`). Missing: images and video from the web, which are never fetched and show their alt text; audio.
- `partial` **Expanded image viewer** (common). Clicking an image or a video in a user message, the composer or a reply opens it with its name, Previous, Next and Close; a video plays at once, muted, with play and pause, the time, a scrubber and a mute button (`viewer.rs`; `app.transcript`, `--scene video-viewer`). No zoom, drawing, "Add to chat", tool screenshots, captions or picture in picture.
- `missing` **Mermaid diagrams** (niche). rune-kit supports diagram renderers, but mikage enables only the `markdown` and `syntax` features (root `Cargo.toml`) and installs none.
- `missing` **HTML renders** (niche). No way for an agent to publish a page; nothing renders HTML.
- `missing` **MCP apps** (niche). `mikage-tools` returns text only; no MCP app UI surface.
- `n/a` **Sent message and Home Screen widget rows** (niche). mikage has no mobile companion or device push; there is nothing to send to.
- `n/a` **Template cards** (niche). A hosted template catalog of the reference app; mikage has no templates.

### Message actions

- `partial` **Assistant meta row** (core). Hover on a finished run's last message reveals `run-ID/meta` with Copy, "Reply to this response", "Fork from this response" and the day-aware finish time (`transcript.rs`). No Read aloud; non-normal endings show in the run footer ("Stopped", "Hit the token limit", `transcript.rs`) rather than as a badge in the row.
- `done` **Copy message** (core). `run-ID/copy-reply` copies the message source and swaps to a check with "Copied" for a second (`transcript.rs`; `state/tests.rs::copied`).
- `partial` **Fork from this response** (core). `run-ID/fork` on a finished reply of the thread's own runs creates "TITLE fork" with the conversation up to that reply and opens it; the fork starts with the inherited turns and a "Forked from conversation" row with "Open source conversation" (`thread.fork`, `app.fork`, `--scene fork`). Offered for every harness, since the fork's first session gets the conversation as a handoff. Missing: the icon's pulse while the fork is made, and the right panel's Lineage section.
- `partial` **Reply to this response** (common). `run-ID/reply` quotes the reply into the composer as a Markdown blockquote and focuses it; only offered on finished runs (`transcript.rs`, `state.rs::quote`). No "Replying to {preview}" banner with an X; the quote is ordinary draft text.
- `done` **Edit from here (rewind)** (core). `run-ID/edit` opens `rewind-dialog` "Edit from here?" with Cancel, "Revert files too" and "Revert and keep changes"; busy threads get "Interrupt the current turn before reverting checkpoints." (`crates/mikage-ui/src/component/rewind.rs`, `state.rs`; `app.rewind`, `thread.rewind`, `tests/ui.rs::rewind`). "Revert files too" is hidden rather than disabled without a checkpoint, and the body copy differs.
- `missing` **Read aloud** (niche). No speech support.
- `partial` **Selection toolbar (cite, side chat)** (common). Once a selection in the transcript is made, `cite` (`Cite`) floats above its first line, or under its last when there is no room, and quotes it into the composer (`transcript.rs` `cite`; flow `app.transcript`; test `view/tests.rs::cite`). Missing: "Ask in side chat" and "Read from here", the too-long notice, and a key that cites without the mouse.

### Work rows (tool calls)

- `done` **Work group with summary** (core). While a run is live, two or more finished non-edit calls fold into one summary row with an icon and a sentence (`crates/mikage-ui/src/component/step.rs`, `activity.rs`), opening to the rows on a rail (`work.rs`); wording follows design §9.6 ("Ran 3 commands · 2 reads, 1 search") and edits and failures stay separate rows. In an open turn fold each stretch of steps between messages is one `run-ID/group-N` row with the reference's sentence ("Changed 1 file, ran 1 command, and performed 1 other action": the two kinds that rank first, edits and reads counted by distinct file, the rest as other actions), the kind's icon or the wrench, and a timestamp on the right, closed by default and opening to the calls one row each (`tally.rs`, `work.rs::group`; `app.transcript`, `--scene worklog`). Gaps: the timestamp is the run's start, since items carry no time of their own, and there is no " · N active agents". Measured: 24-tall 14px rows. mikage matches.
- `partial` **Expanded tool list** (core). A summary opens to one row per call on the rail, and every row with detail (input, text output or locations) expands on click to a recessed `mono` well under it, its open state kept per entry in `State::expanded` (`run-ID/tool-N`; edits keep `run-ID/change-N`); the chevron shows on hover (`work.rs`, `detail.rs`; `app.transcript`, `view/tests.rs::tool_detail`). Rows and disclosures take keyboard focus and open with Enter or Space (`view/tests.rs::tool_detail`). Missing: an open summary has no height cap with fade.
- `partial` **Command rows** (core). Run-kind rows (terminal icon) show the harness's own title, shimmering while in progress (`work.rs`, `work_kind.rs`). Expanded: a `$ command` line in `mono` from the call's input (`command` as a string, or an argv with a `sh -c`/`-lc` wrapper stripped; else the title), then the output (`detail.rs`, `view/tests.rs::tool_detail`). Missing: status verbs ("Running/Ran/Failed X") and shell highlighting; long commands wrap instead of folding with "Show more".
- `done` **Failed command** (core). A failed call gets a red cross and the tooltip "Failed: TITLE", and never folds away (`work.rs`, `step.rs`). Expanded, a red `exit N` sits at the right of the command line when the output names it (`Exit code N`, `Exit code: N`, `exit status N`, `exited with code N`), and the output follows (`detail.rs::new`, `view/tests.rs::tool_detail`, `--scene tools`).
- `partial` **Streaming command output panel** (core). The output well shows the call's `ToolContent::Text` (a Markdown code fence around it is removed) and updates as the harness streams it; it keeps the last 12 lines with `Show all N lines` / `Show less`, scrolls past 280 sticking to the bottom, and says `No output.` once a call that printed nothing has finished (`work.rs::output`, `view/tests.rs::tool_detail`, `--scene tools`). Missing: a resize handle, "Loading output…" and "Output is no longer available."; ANSI colour is not rendered. The ACP client still advertises `terminal: false` (`crates/mikage-provider-acp/src/client.rs`), so output arrives as text, and `ToolContent::Terminal` keeps only an id.
- `partial` **File change rows** (core). Edit rows always stand alone with "+A −D" and open to each file's `+A −D`, `run-ID/change-N/open` "Open diff" and a diff of each changed region (`work.rs`, `change.rs`; `app.transcript` `run-ID/change-N`). Missing: the label is the harness title, not "Edited/Created X" by status.
- `done` **Open diff from a tool call** (core). `run-ID/change-N/open` opens the inspector on that call's edits under the `Tool call` scope, with paths relative to the worktree and every file expanded (`work.rs`, `state.rs::open_diff`, `change.rs::files`; `app.inspector`, `view/tests.rs::open_diff`).
- `partial` **File read rows** (common). Read rows show an eye icon and the harness title, e.g. "Read crates/…/reconnect.rs" (`--scene question`); expanded, the path with its lines (`foo.rs:12-31` from the input's `offset` and `limit`) and the first 12 lines of the contents, with `Show all N lines` (`detail.rs`, `view/tests.rs::tool_detail`). Missing: reads of other threads (`mcp.read_thread`) show as generic tool rows, not "Read thread “title”" links.
- `partial` **File and code search rows** (common). Search-kind rows (magnifier) show the harness title; expanded, `PATTERN in PATH` and the result text (`detail.rs`, `view/tests.rs::tool_detail`). Missing: the match count and match highlights.
- `partial` **Web search rows** (common). Fetch-kind rows get a globe icon and the title (`work_kind.rs`); expanded, the URL or query and the result text (`detail.rs`, `view/tests.rs::tool_detail`). Missing: result links with snippets.
- `partial` **MCP and other tool rows** (common). Other tools get a wrench icon and the title (`work_kind.rs`); expanded, the input as compact JSON (clamped to 8 lines) and the output (`detail.rs`, `view/tests.rs::tool_detail`). Missing: key/value layout with JSON highlighting and output images.
- `missing` **Viewed images strip** (niche). No image content in `ToolContent` (`tool_content.rs`).
- `done` **Created thread and subagent rows** (common). Delegated tasks show as `task-ID` rows under the run that started them, with status glyph and "Working / Waiting for you / Done / Failed / Cancelled", and open the child thread (`crates/mikage-ui/src/component/task.rs`; `task.delegate`, `app.transcript`). Child approvals are answered in the child thread or from the Inbox (`app.inbox`), not inline in the parent; there is no side panel to open them in.
- `n/a` **MCP sign-in card** (niche). ACP and Pi do not surface MCP sign-in requests to the client; mikage's own MCP server authenticates with per-session tokens (`mcp.credentials`).
- `missing` **Tool call visibility setting** (common). No setting; every call is drawn (`work.rs`).

### Plans and to-do lists

- `done` **To-do checklist row** (core). An agent plan is one row, "Tasks {done}/{total} · {current step}" or "Tasks {done}/{total}", that updates in place, since a new plan replaces the old item, and opens (`run-ID/plan-N`) to the steps on a rail with ✓, a ringed dot for the step in progress and a ring for the rest (`crates/mikage-ui/src/component/plan.rs`, `crates/mikage-protocol/src/transcript.rs`; `--scene reading`).
- `missing` **Proposed plan card** (common). No plan-mode output type; ACP has no proposed-plan message, and Claude's plan arrives as an ordinary tool call or message.

### Approvals

- `partial` **Inline approval card** (core). The pending approval is a card at the end of its run in the transcript (design §9.11, `approval.rs`, `transcript.rs`; `--scene approval`): ringed blush dot, a title by kind ("Command approval", "File change approval", "File read approval", else the agent's title), "N of M", the command or paths in a mono well from the tool detail ACP sends with the request (`approval-requested` `detail`, `approval.request`), and "This command requires approval". Missing: the cwd, diffs, the agent's reason, "Scroll to read all of it.", and Pi detail (Pi confirm dialogs carry only text).
- `done` **Approval decisions** (core). "Decline" (the harness's reject-once option, ⌘⌫) and "Approve" (allow once, primary, ↩), with "Cancel" and "Always allow this session" (allow always, ⌘↩) and any other native options in the ⋯ menu (`approval.rs`; `app.approval`, `view/tests.rs::approve`).
- `done` **Decline with feedback** (common). While an approval waits the composer reads "Send feedback to decline this request"; sending declines the thread's approvals and queues the text as the next prompt (`app.composer.submit`). The text goes as a new prompt rather than inside the harness's own decline.
- `n/a` **Full access override explanation** (niche). mikage has no permission modes of its own; the mode is the agent's own option (`harness.config`), so mikage cannot know why a full-access agent still asked.
- `missing` **Push hooks approval** (niche). `worktree.commit` pushes without asking about hooks; no app-originated approvals exist (approvals come only from harnesses, `approval.request`).
- `done` **Stale approval** (niche). Approvals expire when their turn or session ends, and after a restart (`approval.expire`, AGENTS.md invariants 5 and 6), so a card for a dead process never lingers; resolving one with no live request fails with "approval `ID` has no live permission request" (`approval.resolve`).
- `done` **Resolved approval rows** (common). A settled approval is a speech-bubble row among the run's steps, where it was asked: `Allowed once`, `Always allowed`, `Declined`, `Always declined` or `Expired`, then the command or the agent's title; it opens to the whole request (`receipt.rs`, `part.rs`, `work.rs`; `app.approval`, `--scene receipts`). Difference: the row also says how the approval was answered.
- `done` **Approval signals outside the transcript** (common). The sidebar row and the Inbox show the ringed "Waiting for you" status (design §8), ⇧⌘A goes to it (`app.approval`), and background windows notify when Thread notifications is on (`app.notify`). No status window title.

### Questions (user input requests)

- `partial` **Question panel** (core). A question is an approval with `input` (Pi `input`/`editor`) or with only `other` options (Pi `select`) (`approval.question`): a panel docked above the composer with a "Question" header that collapses, the question, and radio rows with ⌥N (`approval.rs`, `composer.rs`; `--scene question`, `--scene question-input`); the transcript shows "Input requested". No markdown body, the question's own header, option descriptions (no harness sends them), multi-select or several questions per request ("i/N"). ACP has no question request, so Claude and Codex questions only arrive as messages.
- `partial` **Question keyboard paths** (core). Options carry ⌥N keycaps for the first nine and ⌥N picks one, from the composer too (`view/tests.rs::pick`); one question per request, so a pick submits at once. Missing: bare digits outside a field and Ctrl+digit.
- `done` **Free-text answers** (common). The composer is the answer box ("Type your answer", "Choose an option above"); Enter or "Submit" beside the stop button sends `answered` text (`composer.rs`; `approval.question`, `state/tests.rs::question`). One question per request, so no Previous/Next; no attachments with answers.
- `partial` **Collapse and dismiss** (common). The header collapses the panel to "Question · {text}" ("Show the question and its options" / "Hide the question and its options"); sending text to an options question declines it, and unanswered questions expire with the turn (`approval.expire`). No dismiss X.
- `done` **Answered question row** (common). `approval-ID/asked` collapses to one row, the question in secondary ink and the answer in primary ink, placed where the run asked, and opens to the question, its options as bullets and a typed answer (`receipt.rs`, `work.rs`; `--scene question-answered`). The position comes from `State`, which records the run and its item count when the question arrives.

### Errors, retries and stopping

- `done` **Error rows** (core). A failed run ends in `run-ID/failed`: red cross, "Failed after 0:12", the message in a mono well, Retry ⌘R and Copy error (`transcript.rs`, design §9.8; `app.retry`, `--scene failed`). Always shown. A usage limit ends in `run-ID/limited` instead (`app.limit`, `--scene limited`).
- `done` **Provider retries** (common). A `retry` item with the attempt, limit, wait and reason the harness reports (`run.retry`): Pi's auto-retry events, Claude Code's raw `api_retry` message and Codex's retried errors. The row reads "Retrying provider (2/10)", then "Provider recovered (2/10 retries)", "Provider error after 10/10 retries" or "Provider retry stopped (2/10)" (`crates/mikage-ui/src/component/work.rs`, `app.transcript`, `--scene retry`). A usage limit ends the run as limited (`app.limit`) instead of wording the row.
- `n/a` **Thread error banner** (niche). Specific to a hosted ChatGPT workspace plan; mikage has no account or plan limits of its own.
- `partial` **Interrupted run** (core). Escape, the stop button and its "stopping" state stop the run (`app.stop`, `run.cancel`); the run ends with "Run interrupted · Stopped by user" and Retry, which re-sends the prompt and attachments as a new run (`transcript.rs`, `app.retry`), and after a restart running runs fail with "server restarted" and offer Retry (`server.recover`, invariant 5). Missing: an "interrupted" badge in the meta row, and the "You stopped after" fold, which design §9.6 rules out (stopped runs never fold).

### Scrolling and navigation

- `done` **Stick to bottom** (core). `ScrollSpec::stick_bottom()` follows new output while at the bottom (`transcript.rs`, design §7.5); 96 or more above the end, a round `scroll-end` "Scroll to end" button floats above the composer and scrolls back down, re-pinning; sending scrolls to the end (`composer.rs::submit`, `view.rs::scroll`).
- `missing` **Open at your last message** (niche). No setting; threads open at the end.
- `done` **Keyboard scrolling from the composer** (common). With the composer or nothing focused, PageUp and PageDown page the transcript, Home goes to the top and End to the end (`view.rs::scroll`).
- `done` **Timeline minimap** (common). `minimap` at the left edge of the transcript has one tick per prompt from the second on, the turn in view drawn stronger; hovering one opens `minimap-card` with the prompt and the start of its reply, `Jump to message: PROMPT`, and `Previous turn` and `Next turn`, which stop at the ends. Clicking a tick puts its prompt at the top. `Previous turn` and `Next turn` are also palette actions with no key (component/minimap.rs, minimap.rs, action.rs; flow `app.minimap`, `--scene minimap`). At most 96 shorter than the transcript, where the reference takes 14.75rem off a pane that includes its composer. Hidden when the gutter beside the column is under 48 or the window is narrow.
- `done` **Find in thread** (core). ⌘F, or `Find in thread` in the palette, opens `find` at the top right of the transcript (rune-kit's `FindBar`; component/finder.rs): `Find in thread`, `N of M` or `No matches`, `Previous match`, `Next match` and `Close find`. Typing highlights every match in prompts, answers, thoughts and tool detail (command, input, target, output and edit diffs), in `find.match`, the current one in `find.current`, and moves to the first; Enter and ⌘G go to the next, ⇧Enter and ⇧⌘G to the previous, opening the turn fold, summary, thought or tool row and `Show all` that hold it and scrolling it into view; Escape closes it and clears the query (find.rs, state.rs; flow `app.find`). "Searching…" and "Search failed" do not apply: the search is local and synchronous. mikage has no tool-call visibility setting to override.
- `missing` **Prompt deep links** (niche). mikage links to a thread or to a new prompt (flow `app.links`), not to one message of a thread.

### Thread titles

- `partial` **Automatic title generation** (core). The first prompt gets a generated title of 2-5 words beside the turn, unless the user renamed the thread (flow `thread.title`; `text.titles` turns it off). Missing: a later second title when the subject was still unknown.
- `missing` **Title links** (niche). Titles are generated (`thread.title`), but links in the prompt are not resolved first.
- `missing` **Regenerate title** (common). No action in the thread menu or palette (`app.thread-menu`).
- `missing` **Thread title instructions** (niche). No setting.
- `done` **Fork titles** (common). A fork is titled "TITLE fork" at once and can be renamed (`thread.fork`); it is not retitled from its first prompt.

### Accessibility

- `missing` **Screen reader announcements** (niche). Elements carry labels and help text (`transcript.rs`, design §13), but there are no live-region announcements of turn status and no status window title.

Providers
---------

Harnesses, their settings and sign-in, models, sessions, turns, recovery, compaction and usage. Spec: [spec/providers.md](spec/providers.md).

### Harness catalog

- `partial` **Built-in drivers** (core). 8 built-ins in `harnesses.toml` (`antigravity`, `claude-code`, `codex`, `cursor`, `fx`, `kiro`, `opencode`, `pi`) plus copies of them and local ACP commands added as `harness.NAME.*` settings (`server.harness-config`), each with a display label (`Claude`, `Codex`, `OpenCode`...) and an enable switch (`harness.NAME.enabled`, `app.settings.providers`); a disabled harness is recorded as `disabled`, not probed, left out of the picker rail and refused for new work (`harness.probe`). Missing: Muse Code, an ACP Registry driver, the reference's defaults (only Codex and Claude on; every mikage built-in still starts on), featured vs "Show more", the Kiro "Early Access" badge. Brand marks: Claude in its colour; Antigravity, Codex, Cursor, fx, Kiro, OpenCode and Pi in ink.
- `different` **Launch protocol per driver** (core). AGENTS.md Map: adapters are "ACP over stdio, pi over its RPC mode. Native messages become `ProviderEvent`s here and nowhere else." So Claude runs as `npx -y @agentclientprotocol/claude-agent-acp`, Codex as `codex-acp`, OpenCode as `opencode acp` (not the SDK, `codex app-server` or the HTTP server); launch arguments are `args` (`harness.acp`). Real gaps inside that design: ACP is v1 only (`crates/mikage-provider-acp/src/acp.rs` rejects any other version, no v2 negotiation), and launch `args` go to `npx`, not to the underlying CLI.
- `partial` **Capability matrix** (core). Each adapter's `Session::capabilities` (`crates/mikage-protocol/src/capability.rs`: `Configure`, `Steer`, `LoadSession`, `ListSessions`, `ImagePrompts`, `AudioPrompts`, `EmbeddedContext`, `McpHttp`, `McpSse`) is recorded on `session-started` and read by clients from `Session.capabilities`; the server chooses native steer or interrupt-and-restart by `Steer` (`harness.session`, `run.steer`), and the provider `conformance` test checks each declaration. Pi declares `Steer` and `Configure`; ACP agents what `initialize` advertises plus `Configure` when they report options or modes. No flags yet for rollback, compaction, plan toggle, context window or supported runtime modes, and the app does not read them.
- `partial` **Version compatibility gating** (core). A `versions` policy per harness (`broken`, `unsupported`, `limited` ranges in `harnesses.toml`, built in for Antigravity, fx, Kiro and Pi from the same ranges) gives each probe a verdict, `supported`, `limited`, `unsupported` or `broken` (`crates/mikage-provider/src/versions.rs`, `server.harness-config`, `harness.probe`). For the Claude and Codex ACP adapters the version is the adapter's, not the CLI's, so they carry no policy. Missing: recommended versions and "Update available", update-required models.

### Settings, Providers page

- `partial` **Provider list** (core). Settings → Providers (`crates/mikage-ui/src/component/providers.rs`, `app.settings.providers`, `--scene providers`) lists every harness with its brand mark, label, version, status line and enable switch, then Add provider, with `Updated … ago` and Refresh (`probe`, `harness.probe`); the selected row's instance card sits beside the list. Missing: "Limited permissions", drag to reorder. The footer says Updated, not Checked, because the periodic check records nothing when nothing changed.
- `partial` **Status line copy** (core). Probes record `checking`, `ready`, `unauthenticated`, `warning`, `error`, `missing` and `disabled`, and the account from ACP `auth/status` (`harness.probe`); the composer strip names each with the harness's label (`Sign in to NAME`, `NAME is not installed`, `NAME needs attention`, `NAME is unavailable`, `NAME is turned off`; `app.composer.strip`). Missing: "Installed · Sign-in not checked", custom endpoint, update available.
- `partial` **Instance card** (core). Status with the probe's message and sign-in methods, Display name, Binary path, Launch arguments, Variables (secret or plain), Text generation model, Save/Discard, Reset for a built-in and Remove for an added harness behind a confirmation (`crates/mikage-ui/src/component/provider.rs`, `app.settings.providers`, `--scene provider-edit`); every field is a `harness.NAME.*` setting applied without a restart (`server.harness-config`). Missing: accent colour, the per-driver fields below, a host name.
- `missing` **Setup section: Environment, Runtime, Account** (core). No install, update or managed runtime, no account display or sign-out. The host name is not shown anywhere.
- `partial` **Driver fields: Codex** (core). Binary path, launch arguments and variables per harness (the instance card, `server.harness-config`) cover `CODEX_HOME` as a variable, but the program is `npx` running `codex-acp`, not `codex`; no shadow home; no managed/existing setup mode.
- `partial` **Driver fields: Claude** (core). Same `program`/`args`/`env` (`CLAUDE_CONFIG_DIR` as an env var). Launch args reach `npx`, so `--chrome` cannot be passed to `claude`. No auto-compact threshold, no idle-compaction option.
- `partial` **Driver fields: Antigravity** (common). Built in as `agy acp` with `AGY_CLI_DISABLE_AUTO_UPDATE=true` (`harnesses.toml`); keys and GCP settings only as raw variables. No sign-in method, project or location fields, no automatic binary selection.
- `partial` **Driver fields: OpenCode, Pi, fx, Kiro, Muse Code, Grok Build** (common). Binary path, launch arguments and variables cover binary paths, Pi launch args, `KIRO_API_KEY` and `CURSOR_API_KEY` as secrets (the instance card). OpenCode's server URL and password do not apply (mikage runs `opencode acp`). Muse Code has no driver. No field copy or API-key account row.
- `partial` **Driver fields: ACP Registry and local ACP** (common). A local ACP command has a binary path, arguments and variables (Add provider, `app.settings.providers`). No registry agent id, distribution choice (binary/npx/uvx), install under a tools dir with SHA-256 check, or auth method id.
- `done` **Per-instance environment variables** (core). Variables on the instance card and in Add provider, each plain (`harness.NAME.env.VARIABLE`) or secret (`harness.NAME.secret.VARIABLE`, write-only, kept in `DATA/secrets.json` 0600 and out of the log), names checked as `[A-Za-z_][A-Za-z0-9_]*`, passed to the agent at spawn (`server.harness-config`, `harness.acp`).
- `partial` **Advanced provider settings** (common). `serve` reprobes every enabled harness on the `Check every` interval, recording only changes (`harness.reprobe`, `harness.probe`). Missing: update checks and auto-update.
- `missing` **Provider updates** (common). No update detection or runner. `npx -y` fetches the latest Claude and Codex adapters on each spawn, an implicit update the user never sees; Antigravity's own auto-update is switched off (`harnesses.toml`).

### Add provider wizard

- `partial` **Add provider dialog** (core). Settings → Providers' Add provider and the picker rail's "+" open a three-step dialog, Provider, Identity and Config (`crates/mikage-ui/src/component/adding.rs`, `app.settings.providers`, `--scene provider-add`); the new harness is probed and listed without a restart. Missing: the featured list beyond mikage's built-ins.
- `missing` **Show more and ACP Registry browser** (common). No registry fetch or browser; any registry agent can only be added as a local ACP command ([spec/providers.md](spec/providers.md), mikage section).
- `done` **Local ACP command** (niche). The Add provider dialog's `Local ACP command` tile, then binary path, arguments and variables (`app.settings.providers`).
- `partial` **Identity step** (core). A label and an instance id, defaulting to `LABEL 2` and `NAME-2` with the first free number, the id checked as lowercase words joined by hyphens and not in use (`app.settings.providers`). No accent colour.
- `partial` **Config step** (core). Binary path, launch arguments and variables, as on the instance card (`app.settings.providers`). No per-driver fields.
- `partial` **Add ChatGPT account (extra Codex instance)** (common). A second Codex can be added as a copy of `codex` (Add provider) with its own `CODEX_HOME` variable, but there is no shadow home sharing state with `CODEX_HOME`, no sign-in, and a thread can never move between the two (`harness.lock`).

### Onboarding

- `partial` **Welcome agent setup** (core). The welcome page reads "You're set. N agents ready." and lists every enabled harness: the account and "Ready", "Not signed in" with "Sign in" (or the terminal command), a failed check with "Details" (Settings → Providers), "Checking…", and, folded under "N not installed", the program missing from PATH (welcome.rs, readiness.rs; flow `app.welcome`; `--scene welcome`). Missing: installing from the app (the official installer, its progress and Retry) and any install command (mikage's documentation vouches for none), the stepped "Set up" with "Step N of TOTAL", "Add more agents" with "Turn on" (every built-in harness is on already) and the ACP Registry link.

### Authentication

- `partial` **In-app browser sign-in** (core). `sign-in {harness, method}` drives ACP `authenticate` for an agent method in a fresh agent process, then reprobes; a failure or a ten-minute timeout stays on the probe as its message (`harness.sign-in`, `orchestrator/tests.rs::sign_in`). Settings → Providers shows a button per agent method and the composer notice a `Sign in` (`--scene providers`, `--scene signed-out`). What the agent does to sign in (open a browser, a local callback) is up to the adapter. Missing: Claude's and Codex's own browser flows when their adapter offers no agent method, Cancel, and an embedded browser.
- `missing` **Device code sign-in (Codex)** (core). ACP has no device-code method; with `codex-acp` the methods are whatever the adapter advertises, which `harness.sign-in` drives when they are agent methods. Showing a user code and verification URL needs the adapter to report them.
- `missing` **Paste-back code sign-in (Claude, Antigravity, remote hosts)** (common). No way to hand a pasted code to the agent: ACP `authenticate` takes only a method id.
- `partial` **Terminal sign-in fallback** (common). Terminal methods (ACP terminal auth, which mikage declares, and Pi's `/login`) carry the command to run: Settings → Providers shows `` Run `COMMAND` in a terminal, then Refresh `` with Copy command, and the composer notice names it (`harness.sign-in`). Missing: opening the terminal drawer with the command, and a reprobe when it exits (Refresh, or the five-minute check, picks it up).
- `n/a` **Managed ChatGPT connection (Codex)** (common). Depends on the reference vendor's own ChatGPT OAuth client, token broker and a Codex download it manages; mikage runs the user's installed adapter.
- `partial` **API key sign-in** (common). Keys are secret variables on the instance card (`ANTHROPIC_API_KEY`, `CURSOR_API_KEY`, `KIRO_API_KEY`, Gemini keys), kept out of the log (`server.harness-config`). ACP env-var auth methods are listed but not driven; no account label ("OpenAI API Key").
- `partial` **Banner for a missing or signed-out provider** (core). The composer `notice` names the harness by label: `Sign in to NAME`, `NAME is not installed`, `NAME needs attention`, `NAME is unavailable`, `NAME is turned off`, or `NAME VERSION is known to be broken` / `is unsupported`, with the probe's detail and the actions Refresh and Open provider setup (`composer.rs`, `app.composer.strip`, `--scene signed-out`); a send still fails with `` `NAME` is not signed in `` (`harness.unauthenticated`). Missing: the host name in the copy, "No models are available for this provider." (ACP agents need not offer a model option), installing from the banner.

### Models

- `partial` **Default models** (core). A new thread uses the saved default for its harness's `model` option, the project's override first (`settings.configure`, `harness.config`), else the agent's own current model (`ConfigOption.current`). No per-driver default table or fallback order.
- `partial` **Model catalogs** (core). Models come at runtime from each agent's ACP config options or Pi's `get_available_models`, before the first session via the probe (`harness.probe`, `app.picker`). No current/legacy split, "New" badges, aliases or update-required models (the reference gets these from its bundled manifest).
- `partial` **Models section in the instance card** (core). Each model with a favourite star and a Show in picker switch, and the count (`harness.NAME.favorites`, `harness.NAME.hidden`, `app.settings.providers`). Missing: reorder and filter.
- `missing` **Custom models** (common). Model values are the agent's closed ACP list; an unknown value fails with `` failed to set `OPTION` to `VALUE` `` (`harness.config`).

### Composer model picker

- `partial` **Model picker** (core). `crates/mikage-ui/src/component/picker.rs`: Favorites rail entry with "No favorites yet", harness rail (ready first, unusable dimmed with a setup panel), "+ Add provider", `Search models...`, model list with stars, Show more/less, Reasoning column, other settings, speed control, mode footer, Up/Down/Enter, `No models found` (`app.picker`, `--scene picker`, `--scene picker-setup`). Missing: `mod+shift+m`, rail keys (`mod+shift+up/down`), Right/Left between panels, disabled state.
- `done` **Provider lock inside a thread** (core). `harness.lock` (`orchestrator/tests.rs::harness_locked`); other rails are disabled with `Start a new thread to switch harnesses` (`picker.rs`). No continuation groups, since mikage has no shared-home instances.
- `partial` **Reasoning effort** (core). The agent's `thought_level` option fills the Reasoning column (`picker.rs`), Pi's `thinking` likewise (`harness.config`); levels are whatever the adapter offers. Missing: "Default" marker, `mod+shift+e`, `ctrl+shift+,`/`.`, a remembered default across drafts; Ultracode only appears if the adapter reports it, as a generic setting.
- `partial` **Speed, service tier and Fast mode** (common). An adapter's `speed` option is the footer's Standard/Fast segmented control; other `fast`/`fast-mode` options appear as generic settings (`setting-ID`, `app.picker`). No "Fast mode on" chip.
- `done` **Other model options** (niche). Options are the agent's generic ACP config option descriptors rendered by one picker, so new options need no client change (`harness.config`, `app.picker`).
- `partial` **Permissions (runtime mode) menu** (core). The picker footer shows the agent's own `mode` option (`picker.rs`; claude-code's modes, Pi's `full-access`/`manual` per `harness.pi`); the composer's permission chip names them Supervised / Auto-accept edits / Auto / Full access (`app.composer.permissions`), but the picker footer does not yet. No default Full access for new threads, no unavailable-with-reason; `⇧⌘A` is taken by "go to what needs you" (`app.approval`).
- `partial` **Plan (interaction) mode** (common). Plan is reachable as an agent mode value where offered (claude-code, opencode) and plan updates render as plan items (`Item::Plan`, `crates/mikage-ui/src/component/plan.rs`). No plan toggle, no "Proposed plan" card with copy, download or save.
- `missing` **Multi-model send** (niche). None.
- `partial` **@model mentions and /model** (niche). `/model` opens the model picker and `/model NAME` picks a model (`app.composer.slash`); a `/model` the agent itself advertises is listed after it and still passes through when sent as a message. Missing: `@model` mentions.

### Defaults

- `partial` **Default and fallback model for new threads** (core). Hero picker choices apply to the next thread (`app.picker`), not persisted across launches; no settings row, project override, fallback model or default permissions.
- `partial` **Text generation model** (common). `text.harness` with `harness.NAME.text-model` writes thread titles (`thread.title`), commit messages (`worktree.commit`) and pull request titles and bodies (`worktree.pull-request`). Missing: a model picker for it in the app.
- `missing` **Text generators (direct model APIs)** (common). None.
- `done` **Prompt suggestions** (niche). On by default (`text.suggestions`). Each is one extra request to `text.harness`, else the thread's harness, made apart from the thread's session and without tools (`run.suggestion`, `harness.text`).

### Session lifecycle

- `partial` **Session start and status** (core). Sessions open on the first send (`harness.session`, `run.send`); `SessionState` is only `ended`/`running` (`crates/mikage-protocol/src/session_state.rs`); the sidebar shows live timers and the harness mark. No starting/ready/waiting/error states, no generated title, no idle release (a session lives until close, rewind or the agent exits).
- `done` **Native resume** (core). ACP `session/load` when the agent advertises `loadSession` (`acp.rs`), Pi `--session-id` (`pi.rs`); otherwise the first turn carries a handoff (`run.handoff`, `orchestrator.rs`, `1794`). Tests `orchestrator/tests.rs::resume`, `tests/restart.rs::restart`.
- `partial` **Fresh session (/clear)** (common). A fresh message ends the live session and opens one that resumes nothing and gets no handoff; later handoffs start there (`run.fresh`, `orchestrator.rs`). Missing: "Restart agent session".
- `different` **Provider switch with portable handoff** (core). AGENTS.md invariant 7: "A thread is locked to one harness" (`StateError`, `orchestrator/tests.rs::harness_locked`). The handoff text a switch would need already exists (`run.handoff`).
- `different` **Fork** (common). AGENTS.md Map: adapters speak ACP and Pi RPC, and ACP `session/fork` is unstable, so mikage never forks a native session: a fork (`thread.fork`) is a new thread whose first session gets the inherited conversation as a handoff (`run.handoff`), the reference's portable-context path.
- `missing` **Native session import** (niche). `Capability::ListSessions` is detected (`capability.rs`) and never used.
- `partial` **Rollback and checkpoints** (common). `thread.rewind` restores the run's checkpoint (`run.checkpoint`) and opens a fresh session carrying the kept turns, which is the reference's ACP behaviour. Native conversation rollback for Claude and Codex is unavailable because both run over ACP.

### Turn lifecycle

- `done` **Send and stream** (core). `run.send`, `run.stream`, `app.composer.submit`, `app.transcript` (working timer, thoughts, streamed text, send turns into stop, `app.stop`). Replies offer copy, reply, fork and time.
- `partial` **Steer while running** (core). ⌘Enter in the composer (`app.composer.queue`), `t send --steer` and `send_message` with `delivery: interrupt` steer the running run (`run.steer`), and the steered prompt runs next, ahead of queued ones. Pi steers natively: the prompt goes into the running turn and the steered run takes over when the agent reads it. ACP agents, which cannot, restart: the running run is cancelled and the prompt sent (`orchestrator.rs`, chosen by the session's `Steer` capability). A steer shows in the transcript as soon as it is sent, with "Waiting for the agent" until it is read. Missing: the "Steer" tag, the curved-arrow send icon, and backgrounding long shells or subagents.
- `done` **Queue while running** (core). The server queues a run sent while another runs (`run.queue`, `orchestrator.rs`), the CLI can do it (`t send`), and queued runs can be cancelled (`run.cancel`) and show a note (`app.transcript`). The app lists queued runs above the composer, where they can be edited, removed, moved up or down (`move-run`, `run.move`) and sent now (`steer-run`, `run.steer`; `app.composer.queue`).
- `done` **Stop and resume** (core). Stop by Escape or the stop button (`app.stop`, `run.cancel`), footer `Stopped` (`app.transcript`). A stop pauses the runs queued behind it until Resume or the next send (`run.resume`, `app.composer.queue`).
- `done` **Force stop** (common). A stop the harness ignores for 10 s turns the run's working header into "Not responding to stop" with Force stop, which ends the session (`end-session`): the turn fails with `session ended` and the queue stays paused (`app.stop`, `harness.session-end`, `run.resume`; the fake agent's `stuck` prompt).
- `partial` **Retry a failed run** (common). `app.retry` resends the prompt and attachments of a failed or stopped run (`crates/mikage-ui/src/state.rs`, ⌘R for failed runs, `run-ID/retry`). No attempt reasons, failure classes or reset times: `RunState::Failed { message }` only (`crates/mikage-protocol/src/run_state.rs`).
- `done` **Approvals** (core). `approval.request`, `approval.resolve`, `approval.expire`, `app.approval`: native allow once/always and reject options, keys, `N of M`, expiry on turn end, session end and restart. Cards are titled by kind for commands, edits and reads (from the ACP tool detail) and by the agent's request otherwise; a dead provider answers ``approval `ID` has no live permission request``.
- `missing` **Goals** (common). None beyond a `/goal` an agent might advertise.
- `partial` **Provider slash commands and skills** (common). ACP `available_commands_update` → session commands → `/` menu (`acp_session.rs`, `harness.commands`, `app.composer.slash`); Pi's commands at session open. No `$` skills menu; commands are unknown until a session has started, since the probe does not record them.

### Recovery after restart

- `different` **Run reconciliation** (core). AGENTS.md invariant 5: "After a restart, running runs fail with `server restarted`" (`orchestrator.rs`, `server.recover`); queued runs stay queued and run. No resend of unaccepted prompts, automatic resend of delegated prompts, or paused runs with Resume.
- `missing` **Restart note for lost background work** (common). No background-work tracking to report.
- `done` **Keep awake** (niche). On by default (`agents.keep-awake`, `server.keep-awake`).

### Background tasks and subagents

- `partial` **Background work panel** (common). Claude Code's running commands, monitors and subagents show as one line after the last run, with the elapsed time, Details and Stop (`run.jobs`, `app.transcript`). Details lists titles and times only: no command text or live output, and monitors count as commands. Pi reports none. What an agent does when one finishes is a run of its own (`run.wake`) that names what finished.
- `partial` **Subagents** (common). App-owned subagents: `delegate_task` starts a child thread that wakes its parent (`task.delegate`, `task.wake`); task rows open the child (`app.transcript`). Provider-native subagents appear only as tool calls; no read-only "Subagent work" dialog.

### Compaction

- `partial` **Manual and automatic compaction** (common). `/compact` works where the agent advertises it as an ACP command (claude-code; `--scene slash`); auto-compaction is the agent's own. Either one is a transcript item with the tokens before and after (`run.compaction`). Missing: Pi's manual compaction (`/compact` goes to Pi as text, not as its `compact` command) and a Claude threshold setting.
- `missing` **Idle compaction (Claude)** (common). None.
- `missing` **Background compaction (Labs)** (niche). None.
- `partial` **Context window meter** (common). Each ACP turn's last `usage_update` is the thread's context window (`run.usage`, `run.quota`), shown by a ring between the model and permission buttons that turns yellow at 80% and red at 90%, with the tokens used and left, the last turn and the thread's cost in a card on hover or focus (component/context.rs, flow `app.composer.context`). After a compaction it shows the smaller usage (`run.compaction`). Missing: updates during a turn, the auto-compaction tick and Pi's context (it reports none per message).

### Usage and rate limits

- `missing` **Usage access consent** (core). Limits show what a harness reports during a session (`run.quota`); nothing asks first.
- `partial` **Limits view** (core). The Usage dialog's `Limits` tab shows each harness's latest snapshot: pools, meters with `N% left`, a pace tick and the time to reset (flows `app.usage`, `run.quota`; `--scene usage-limits`). Missing: limits pooled across accounts, and their sources.
- `partial` **Usage-limit recovery** (core). A Claude Code or Codex run that is refused at a limit ends as `limited` with its reset time, holds the queue and offers `Resume at reset`, `Snooze until reset` and `Try now`, in the app and the CLI (flows `run.limit`, `run.limit-resume`, `app.limit`). Missing: reset credits, and holding a turn that hits the limit midway instead of ending it.
- `missing` **Auto-resume and snooze settings** (common). Snooze presets are fixed (`thread.snooze`); resuming or snoozing at a reset is asked for per thread (`app.limit`), never automatic.
- `missing` **Usage providers (hubs and HTTP sources)** (niche). None.

### Native events to timeline

- `partial` **Timeline item mapping** (core). `Item` has `message`, `thought`, `tool-call` (kind, input, content, diff, locations), `plan`, `compaction` and `retry` (`crates/mikage-protocol/src/item.rs`, `normalize.rs`); approvals, questions and tasks are separate rows. Missing: assistant phases, user-message intents (steer, queued), checkpoint and interrupt items, system notices, errors, handoff, subagent, dynamic tool, usage.
- `missing` **MCP startup failures** (common). None; an agent's MCP failures are visible only in its stderr log (`server.logs`).

### Per-provider quirks

- `partial` **Codex** (core). Runs as `npx -y @agentclientprotocol/codex-acp` (`harnesses.toml`); its model, reasoning, fast-mode and mode options reach the picker. No plan labels, several provider threads per session, app access approvals, image generation flag, `/feedback` or persistent reasoning.
- `partial` **Claude** (core). Runs as `claude-agent-acp` with mikage's instructions over the MCP server (`harnesses.toml`, `harness.acp`); effort, fast and ultracode options pass through. No account label, a usage limit ends the turn instead of holding it (`run.limit`), `--chrome` cannot reach `claude`; the environment variable that turns on Claude Code's to-do tools can be set as a variable on the instance card.
- `partial` **Antigravity** (common). `agy acp` built in; no managed runtime, usage or audio attachments (audio goes as `resource_link`, `harness.acp`).
- `partial` **Grok Build** (common). Built in as `cursor` (`cursor-agent acp`); sign-in happens outside the app; no API-key account row, no Full-access sandbox mapping.
- `partial` **OpenCode** (common). `opencode acp` instead of the HTTP server; build/plan through its mode option. No `.env` read rule or 1.x "Limited support".
- `done` **Pi** (common). Pi RPC driver: extension dialogs become approvals and composer questions, `full-access`/`manual` mode (`harness.pi`, `approval.question`). No Node version check or `/trust` handling.
- `partial` **Kiro, fx, Muse Code** (niche). `kiro` and `fx` built in over ACP (`harnesses.toml`); no Muse Code driver.
- `partial` **Probe timeouts** (niche). Fixed start limits: 120 s ACP (`acp.rs`), 60 s Pi (`pi.rs`, `harness.probe`); no env overrides.

Git
---

Worktrees, branches, git actions, checkpoints and rewind, the diff pane, pull requests, hosts and issues. Spec: [spec/git.md](spec/git.md).

### Worktrees and workspace modes

- `partial` **Workspace mode selector (composer context strip)** (core). The hero's `placement` menu offers "New worktree" and "Current checkout" with a line on each, and hides the `branch` chip for the latter; once started, `details-worktree` reads "Current checkout" (component/placement.rs, component/details.rs; flows `app.composer.placement`, `thread.checkout`). No "Previous worktree" mode, no ⇧⌘X, no details radio group.
- `missing` **Reuse previous worktree** (common). No "Previous worktree" item; a new thread always gets a fresh worktree on its own branch.
- `missing` **Default workspace mode for new threads** (common). A new thread gets a new worktree unless `Current checkout` is picked on the hero (flow `app.composer.placement`); Settings → Threads has no default for it (flow `app.settings`).
- `partial` **Base branch for a new worktree (branch picker in worktree mode)** (core). Hero `branch` chip lists up to 40 local and remote refs and sets `base` (composer.rs, `app.composer.branch`, `project.branches`); `base` is resolved to a commit at create time (repository.rs). Missing: "From X"/"From X (remote)" label, search, badges (current/worktree/remote/default), default-ref preselection, the picker's "Start from remote" switch (the setting exists, `worktree.start-from-remote`), ⇧⌘G.
- `missing` **WorktreeBaseBranchPicker (standalone)** (niche). Automations have no workspace choice (`app.automations`), so nothing needs a standalone picker.
- `done` **Start new worktrees from remote (setting)** (common). `worktree.start-from-remote`, on by default and per project, fetches the base branch's tracked remote branch, else the same-named branch on `origin`, before `git worktree add` and starts from the fetched commit; the local branch is left alone (worktrees.rs, repository.rs; flow `worktree.start-from-remote`). Departures: a fetch that fails or takes over 15 seconds falls back to the local branch instead of failing the thread; there is no "Fetch base branch" setup stage and no fallback to the remote's default branch.
- `missing` **Multi-repo selection for a new worktree (WorktreeRepositoriesControl)** (common). A project is exactly one git repository (`project.open` resolves `--show-toplevel`, repository.rs).
- `missing` **Adding repositories to a running worktree thread** (niche). No multi-repo projects.
- `partial` **Worktree creation and location** (core). Worktrees are created at `DATA/worktrees/THREAD` (orchestrator.rs) with `git worktree add -b BRANCH PATH [BASE]` (repository.rs, `worktree.add`). Missing: configurable location setting, `<root>/<repo>/<branch>` layout, `~` expansion, remembered previous roots.
- `partial` **Branch naming settings** (common). `Branch prefix` in Settings → Worktrees › Branches (`worktree.branch-prefix`, default `mikage`, may be empty, global or per project) is joined with `/` to a name made from the thread's title without a model (branch_prefix.rs, `worktree.branch-name`, `app.settings.worktrees`). Missing: the "Semantic prefix" and "Custom instructions" modes, which need a model.
- `partial` **Temporary branch names, rename, and collisions** (common). The name is decided once, before the worktree is added, and a taken name gets `-2`, `-3`, decided one at a time so parallel launches do not collide (worktrees.rs, `worktree.branch-name`); a title without ASCII letters or digits gives the last 8 hex digits of the thread id. Missing: no temporary name and no rename to a generated one (the branch is never renamed), no flattening when a parent ref such as `mikage` exists (the worktree then fails, `worktree.add`), and no explicit names.
- `missing` **Submodules setting** (common). `git worktree add` only; submodules are never initialised.
- `missing` **Sparse checkout** (niche). Not supported.
- `missing` **Fast worktree checkout (Labs, macOS)** (niche). Not supported.
- `partial` **Worktree setup card (progress UI)** (core). `setup` at the end of the transcript, headed "Setting up worktree…" with a live timer, then "Worktree setup failed" or "Worktree setup cancelled": one row per stage ("Fetch base branch", "Check out files", each setup command) with its status and time, the last 4 lines of the running command's output, the failure message, and Cancel, which ends the running git or setup command; a cancelled setup leaves the thread Stopped rather than Failed in the sidebar; after a failure or a cancel, Retry on the failed run sets the worktree up again before the run (`app.retry`) (crates/mikage-ui/src/component/setup.rs, crates/mikage-protocol/src/setup.rs; flows `app.transcript.setup`, `worktree.add`, `worktree.setup`). The stages are events and the output tail is live data that is not stored. Missing: the "Init submodules" and "Start agent" stages and a checkout percentage, Details/Open terminal/Work locally buttons, "Worktree ready" and the collapsed summary after the run (the card goes when the worktree is ready), "Preparing worktree" send-button state.
- `partial` **Cancel / Work locally during setup** (common). `setup-cancel` (`Cancel`) on the setup card and `Cancel worktree setup` in the palette send `cancel-worktree` while the worktree is being added or set up: the git or setup command that was running is ended with the processes it started, and the worktree is `cancelled`, so the thread reads as stopped and not as failed (flows `app.transcript.setup`, `worktree.add`). Missing: "Work locally". A cancelled setup keeps the thread, whose next run sets the worktree up again, where the reference deletes the draft thread.
- `done` **Retry workspace preparation** (niche). `run-ID/retry` on a run that failed because the worktree failed or its setup was cancelled, and beside `Run interrupted` on a stopped run, sends the prompt again, and the new run sets the worktree up again first, behind the setup card with its `Cancel` (flows `app.retry`, `worktree.add`, `app.transcript.setup`). A failing setup command is not run again by itself (`worktree.setup`).
- `partial` **Setup scripts on worktree creation (runOnWorktreeCreate, async)** (core). `mikage.toml` `setup = [...]` runs each command with `sh -c` in the worktree with `MIKAGE_ROOT`/`MIKAGE_WORKTREE`, blocking the agent; failure fails the worktree with the last 20 lines (setup_command.rs, orchestrator.rs, `worktree.setup`). Missing: async mode (agent starts while setup runs), running in a visible terminal, settle scripts, a project-actions editor.
- `missing` **Custom worktree layout (worktreeLayout create/remove)** (niche). Not supported.
- `missing` **Layout command approval dialog** (niche). Not supported.
- `missing` **Project Worktree layout settings** (niche). Not supported.
- `partial` **Worktree cleanup rules (Settings → Worktrees → Cleanup)** (common). Delete merged, inactive (days) and unchanged worktrees, with Inherit/Off/Custom per project, on Settings → Worktrees (`app.settings.worktrees`, `worktree.cleanup`). Missing: "Delete worktrees with deleted threads" and "Delete settled worktrees" (deleting a thread or settling it by hand already removes its worktree).
- `done` **Keep worktrees with local changes** (common). Settling keeps a worktree with uncommitted changes (`worktree.remove`); cleanup follows `worktree.keep`: uncommitted changes, edited tracked files or any local files except `node_modules` (`worktree.cleanup`).
- `partial` **Cleanup engine behavior** (common). Cleanup runs at startup, hourly and on demand through the effect outbox, never touching shared worktrees, threads with a running session or pending work, or worktrees with local changes (`worktree.cleanup`). Different: orphan worktrees under `DATA/worktrees` are removed, not only listed. Missing: runs on settings changes and on deletes, the 60 s settle grace and the 200-entry cap.
- `done` **Delete now / Last run** (common). Settings → Worktrees → Cleanup now (`app.settings.worktrees`), `cleanup` and `mikage cleanup` (`cli.cleanup`) run it and report `N removed, N kept[, N failed]` and the bytes recovered. Different: the button is on the Worktrees page, and Last run reports worktrees only.
- `partial` **Deleting a thread that owns a worktree** (core). Deleting a thread queues removing its worktree, keeping it when an open thread shares it or it has uncommitted changes, and keeping the branch (orchestrator.rs `delete_thread`, `thread.delete`). Missing: the "Delete the worktree too?" confirm, keeping the worktree by choice.
- `done` **Archiving a thread with a worktree** (common). Archiving keeps the worktree and sessions as they are (`thread.archive`).
- `partial` **Missing worktree recreation and "Workspace folder missing"** (common). A run sent to a thread whose worktree cleanup removed restores it from its branch first, or from its base when the branch was deleted, and a run sent to a thread whose worktree failed adds it again from what was first asked for (flow `worktree.add`). Missing: a check before a turn for a folder that vanished outside mikage, so a send to such a thread starts the agent in a missing directory, and `diff` returns no files (orchestrator.rs). No "Workspace folder missing" warning.
- `missing` **Moving a thread's workspace (Move to project / directory / scratch)** (niche). Not supported.
- `missing` **Branch picker: switching into existing worktrees** (common). The picker in thread details switches the thread's own worktree to another local branch (flows `app.branches`, `worktree.switch`). A branch checked out in another worktree is dimmed with `Checked out in another worktree`: the thread cannot move into that worktree, or back to the project's checkout.
- `partial` **Worktree branch sync** (niche). `branch` is read again after every run and diff (flow `diff.changes`), and every second for a thread in the project's checkout (`Worktrees::follow`, flow `thread.checkout`). Missing: a worktree's switch made between runs shows only at the next one.
- `partial` **Agent worktree MCP tools** (common). `delegate_task` takes `workspace` `shared` or `worktree` (delegate_task.rs, `mcp.delegate_task`). Missing: worktree handoff, worktree status and list tools.
- `missing` **Multiple-model sends force worktrees** (niche). No multi-model send.
- `partial` **Project inside another repo / worktree container errors** (niche). `open-project` discovers the enclosing repository's top level, so a subfolder opens it; non-repos fail with the raw discovery error (`project.open`). No tailored messages for bare containers or untracked subfolders.
- `partial` **Scratch (no project) folders** (common). `open-scratch` makes one `DATA/scratch` git repo; scratch threads get worktrees like any other, and the branch chip is hidden (composer.rs, `project.scratch`). Differs: one shared repo instead of a folder per thread; worktree, diff and commit controls stay visible; no "Turn into project".
- `missing` **Pull request threads in a worktree** (niche). No PR checkout.
- `n/a` **Mobile branches and worktrees sheet** (niche). mikage has no mobile client (desktop app and web demo only, AGENTS.md Map).

### Branches and checkout

- `partial` **Branch selector in the composer toolbar** (core). Hero-only `branch` chip (composer.rs): shows the current branch or chosen base, menu of 40 refs; hidden once a thread exists and for scratch. A started thread switches branches from the `details-branch` row of thread details instead (flow `app.branches`). Missing: the selector in the composer of a started thread, "Select ref"/"From X" labels, PR/issue badges, right-click copy, ⇧⌘G.
- `partial` **BranchPicker search, list and pagination** (core). `project.branches` lists local + remote refs by committer date, hiding the branches mikage made for threads and `*/HEAD` (orchestrator.rs, repository.rs); the hero and the diff panel show the first 40 as a plain popup (composer.rs, inspector.rs). The picker in thread details lists a thread's local branches with a search field, the current and default ones first and "current", "worktree" and "default" badges (component/branches.rs, branch_picker.rs; flows `app.branches`, `worktree.switch`). Missing: remote refs and the "remote" badge there, search on the hero, paging, "No refs found."
- `done` **Create branch from picker** (core). Typing a name no branch has offers `Create branch “NAME”`, spaces becoming `-`, and `create-branch` makes it at the current commit and switches to it (branch_picker.rs, orchestrator.rs; flows `app.branches`, `worktree.switch`). Difference: a `Create branch…` row asks for the name when nothing is typed.
- `partial` **Checkout (local, remote, other worktree)** (core). `switch-branch` switches a thread's worktree to a local branch with `git switch`, refused while a run or a git action is in progress there (orchestrator.rs, repository.rs; flow `worktree.switch`). A branch checked out in another worktree is listed dimmed. Missing: remote refs (a local tracking branch), moving the thread to the worktree that has the branch.
- `done` **Dirty-tree checkout handling** (common). A plain switch carries uncommitted changes along and stashes nothing; one that would overwrite them is refused with the reference's "Your local changes would be overwritten by switching branches. Commit, stash, or discard them, then switch again." (repository.rs; flow `worktree.switch`).
- `partial` **Shared-checkout busy guard** (common). Threads in one checkout run at the same time, as in the reference, and the composer names the other one (`neighbor`, flow `app.composer.strip`); commits are refused while it runs (flow `worktree.commit`), and so is switching branches while any thread in the worktree has a queued or running run (flow `worktree.switch`). Missing: the refusal does not name the other thread.
- `missing` **Checkout pull request from picker** (common). No PR support.
- `partial` **Branch-in-panel mode** (common). Thread details `details-branch` row shows the branch and opens the branch picker under it, as wide as the row (details.rs, component/branches.rs; flows `app.details`, `app.branches`). Missing: PR and issue rows under it.
- `missing` **Live branch following** (niche). A started thread's `branch` is read again after every run, diff and switch (see **Worktree branch sync**). A draft records no branch: the hero holds only the base picked for the next thread (flow `app.composer.branch`).
- `missing` **Branch mismatch banner and restore** (common). A thread in the project's checkout shows the branch it is on now (flow `thread.checkout`) and no banner says it changed since the last message.
- `partial` **New thread on branch** (common). The header thread menu's `New thread on BRANCH` opens the project's hero with the thread's branch as the base (`State::branch_off`; flows `app.thread-menu`). Difference: the new thread gets its own worktree branched from that branch, since mikage threads never share a worktree. Not in the row menu, as in the reference.

### Git actions: commit, push, pull, publish and PR creation

- `partial` **Git actions row (split button in thread details)** (core). `details-commit` split button with the `details-commit-options` chevron ("Git action options"), shown once the worktree is ready (details.rs, `app.details`, `worktree.commit`). Missing: "Initialize Git", refresh on open/hover/wake.
- `partial` **Quick action resolution (primary button)** (core). Primary is the first action of one table that can run now (git_action.rs, which also builds the menu and the commit dialog's buttons): `Commit, push & PR` (uncommitted, remote, no PR), `Commit & push`, `Commit`, `Create PR` on a clean committed branch without a PR, or `Push` while the branch is ahead of its upstream and not behind; it shows the phase while busy, and is dimmed with "Worktree is clean. Make changes before committing." (details.rs; `app.details`). Missing: detached HEAD, behind → Pull, Sync ref and up-to-date hints.
- `partial` **Git action options menu** (core). `git-menu` offers `Commit…`, which opens the commit dialog, `Commit on new branch…`, with a remote `Push` and `Pull`, and, without a PR, `Commit, push & PR` with uncommitted changes, else `Create PR`; an item that cannot run is dimmed with its reason under its name, in the reference's words where it has them (git_action.rs, details.rs; flows `app.details`, `worktree.sync`). Differences: the reasons are always shown instead of in a hover popover, they say "Pull or rebase" and "Rebase or merge" in words, and Pull is in the menu. Missing: "Publish repository...", the detached and behind warning rows.
- `done` **Commit dialog** (core). `Commit…` opens "Commit changes": the Folder/Branch summary with `Default branch`, the changed files with +N −N and a checkbox each, the selected total, an optional message ("Leave empty to auto-generate") and `Commit`; a commit of some files sends their paths, and the rest stay uncommitted (component/commit.rs, repository.rs; flows `app.commit`, `worktree.commit`). Differences: the checkboxes are always shown instead of behind Edit, `Commit & push` and `Commit, push & PR` are in the dialog beside the filled `Commit`, "leave empty" is said once, in the placeholder, the `Default branch` tag is not in a warning colour, and "Commit on new branch" is in the Git options menu.
- `done` **AI-generated commit message** (core). A blank message is generated from the branch, staged stat and a capped staged patch by the text harness, as a JSON subject and body; a failed generation falls back to the thread title (commit_prompt.rs, orchestrator.rs; `worktree.commit`). Differences: smaller caps; no repository convention sampling.
- `partial` **Commit on new branch / feature branch** (common). `Commit on new branch…` in the Git options menu asks for a name, makes the branch at the current commit and commits there with a generated message (details.rs, state.rs; flows `app.branches`, `worktree.commit`). Missing: a generated branch name, the same choice in the commit dialog and the default-branch question.
- `partial` **Default-branch confirmation dialog** (core). Committing or pushing on the default branch with one click asks `Commit to BRANCH?` first, also for a plain commit, and the server refuses it unless the branch is named; the commit dialog says `Default branch` and `This commits straight to BRANCH.` itself and asks nothing more (component/dialog.rs, component/commit.rs; flows `app.details`, `app.commit`, `worktree.commit`). No pull request is offered there. Missing: moving the changes to a new branch from the dialog.
- `partial` **Expected-branch guard** (common). The commit dialog, the default-branch question and every commit or push from a project's checkout send the branch the user saw, and the server refuses when the worktree has left it: `` `PATH` is no longer on `BRANCH`: nothing was committed `` (orchestrator.rs; flows `app.commit`, `worktree.commit`). Missing: the one-click button and pull in a thread's own worktree send none.
- `partial` **Push** (core). `push {thread}` pushes the branch without committing, and `commit {push: true}` commits first; both run `git push --quiet --set-upstream REMOTE HEAD` with prompts disabled, recording `worktree-commit-failed` on error (repository.rs, orchestrator.rs; flow `worktree.sync`). `Push` is dimmed with "No local commits to push." when the branch is not ahead. Missing: mapped error messages (raw stderr is shown), recorded merge base.
- `partial` **Create PR / Commit, push & create PR** (core). `commit {pr: true}` commits (generated message), pushes, reuses an open PR or runs `gh pr create` with a generated title and body (`--fill` if generation fails), and records the PR on the thread; no `gh`, a non-GitHub remote, no auth, no remote and detached HEAD fail with their messages (github.rs, orchestrator.rs; `worktree.pull-request`). Missing: repository PR templates, base branch choice (uses the repository's default branch), draft PRs, a generated branch name.
- `partial` **Progress display and Cancel** (core). Primary shows the phase while `CommitState::Committing`: `Generating commit message…`, `Committing…`, `Pushing…`, `Pulling…`, `Generating PR content…`, `Creating pull request…` (details.rs). Missing: elapsed timer, hook output line, Cancel for push.
- `partial` **Success and error feedback** (core). Failures show under the row as `details-commit-failure` (details.rs); success flips Changes to `Committed`. Missing: inline "Committed abc1234"/"Pushed … to …"/"Created PR #N" for 10 s, follow-up CTA, error toasts.
- `partial` **Pull (fast-forward only)** (core). `Pull` in the Git options menu fetches the branch's upstream and fast-forwards to it, and refuses with a reason on uncommitted changes, a diverged branch, no upstream, or a queued or running run in the worktree (orchestrator.rs; flow `worktree.sync`). Missing: Pull as the primary action when the branch is behind, the inline "Pulled" and "Already up to date" results.
- `partial` **Behind/ahead counts and upstream tracking** (common). A thread's `upstream {ahead, behind}` is read with its changes and shown on the branch row as `↑N ↓N` (worktrees.rs, details.rs; flow `worktree.sync`). Missing: the background fetch every 30 s (counts are against the upstream as last fetched), the count ahead of the default branch, the status stream.
- `missing` **Multi-repo Git actions (Repositories block)** (common). Single-repo projects only.
- `missing` **"Git actions" visibility preference** (core). The commit row is always shown once the worktree is ready; thread details has no item toggles (details.rs).
- `missing` **Automatically pull default branch** (common). No background pull.
- `missing` **Push hooks approval (agent PR creation)** (niche). `create_pull_request` (flow `mcp.create_pull_request`) has no approval for push hooks.
- `missing` **PR merge conflicts and updating from base** (common). `gh pr view` reads a pull request's state, checks and review only (flow `worktree.pull-request-status`): mergeability and conflicts are not read, and nothing updates the branch from its base.
- `done` **Stash and discard** (niche). Matches: neither app offers stash or discard; undo is rewind with files (`thread.rewind`).
- `missing` **Git error classification** (niche). Git failures carry raw stderr or the library error in the message (`CommandStatus` and `Repository*` errors, repository.rs).
- `n/a` **Mobile Git sheets** (common). mikage has no mobile client (AGENTS.md Map).

### Checkpoints, rewind and fork

- `partial` **Per-turn checkpoints (capture)** (core). When a queued run starts, the worktree (tracked + untracked, not ignored) is written through a scratch index and committed to `refs/mikage/checkpoints/THREAD/RUN`, recorded as `run-checkpointed`; when its turn ends a second commit goes to `refs/mikage/checkpoints/THREAD/RUN-end`, recorded with the turn's file totals as `run-diffed` (repository.rs, orchestrator.rs, `run.checkpoint`, `orchestrator/tests.rs::turn_diff`). Missing: checkpoint status (ready/missing/error/stale) and a capture time budget; `prompt` runs get none.
- `missing` **Turn diff excludes pulled-in changes** (common). A turn diff is its run's start checkpoint against its end checkpoint (`diff.files`), so edits made between turns are left out, but changes a pull brings in during the turn are not.
- `missing` **Multi-repository checkpoints** (niche). Single-repo projects only.
- `done` **"Edit from here" (rewind button on user messages)** (core). `run-ID/edit` under each prompt opens the dialog; while a run is queued or running it shows "Interrupt the current turn before reverting checkpoints." (`app.rewind`, `tests/ui.rs::rewind`).
- `done` **Rewind confirmation dialog** (core). `rewind-dialog` "Edit from here?" with `Cancel`, `Revert files too` (danger) and `Revert and keep changes` (rewind.rs, `app.rewind`). Small differences: body copy omits attachments; `Revert files too` is hidden rather than disabled without a checkpoint. Measured: a 512-wide alert, radius 16, 24 padding, `Edit from here?` at 20/600; 32-tall buttons; a black scrim at 64% with blur. mikage uses its 28-tall pill buttons and no blur.
- `partial` **What a rewind restores** (core). Rewound runs are hidden from transcript, `read_thread` and handoff; the session ends; with files the worktree is restored (tracked + untracked, ignored kept, index reset, HEAD kept); the prompt text replaces the composer and it is focused (orchestrator.rs, repository.rs, state.rs, `thread.rewind`). Missing: restoring the run's attachments, appending to an existing draft instead of replacing it, recreating a deleted worktree first.
- `partial` **Rewind pre-checks and client errors** (common). "Interrupt the current turn before reverting checkpoints." is shown in the banner (`app.rewind`). Other pre-checks (offline, attachments preparing, thread changed) are not reported specifically.
- `partial` **Server-side rewind failures** (common). Fails with ``run `ID` has no checkpoint``, ``thread `ID` shares its worktree with a queued or running run``, already-rewound, closed, busy (`thread.rewind`). Missing: index-lock message and the exact shared-workspace wording.
- `partial` **Restore-isolation safety check** (niche). Blocks file restore while any queued or running run uses the same worktree (orchestrator.rs, `orchestrator/tests.rs::rewind_shared`), and while a side chat in it, even an idle one, has run a tool that can write (`State::side_chat_conflict`; flow `thread.side-chat`). Missing: the same rule for idle subagents.
- `missing` **Multi-repo rewind and skipped repositories** (niche). Single-repo projects only.
- `different` **Provider-native revert (Codex)** (niche). ACP and Pi offer no way to cut an agent's history back to a turn, so rewind ends the session and the next prompt opens a fresh session whose first turn carries the kept turns as a handoff (flows.md `thread.rewind`, `run.handoff`). Codex runs over the ACP adapter, not its native thread API.
- `partial` **Fork from this response** (common). `run-ID/fork` creates "TITLE fork" from that run and opens it (`thread.fork`, `app.fork`); its worktree is a new branch at the run's end checkpoint, with the turn's changes uncommitted. Shown for every harness (handoff, not a native fork). Missing: the pulse while forking and the "did not reach this client" error.

### Diff pane, diff statistics and inline review comments

- `partial` **Opening the Diff pane** (core). ⌘D, `toggle-panel` and `details-changes` toggle the `inspector`; "Open diff" on file change rows and in the file link menu opens it on the tool call or turn (`app.inspector`, `app.transcript`). Missing: a right-panel "+" menu, proactive opening, availability messages.
- `partial` **Diff source (scope) picker** (core). `inspector-scope` offers `Changes`, `Uncommitted`, `Latest turn` and a `Turn` submenu of `Turn N · TIME`, newest first, and reads `Tool call` while one is shown (diff_scope.rs, scope.rs, inspector.rs; `view/tests.rs::inspector`). The pick is kept per thread and, for the first three, as the default (`app.inspector`). Missing: "Commits ›".
- `missing` **Commits submenu** (common). No commit listing.
- `partial` **Base ref ("compare against") picker** (common). `inspector-base` menu of `Automatic` plus up to 40 branches and remotes; a chosen ref is compared from its merge base (inspector.rs, orchestrator.rs, `diff.files`). Missing: search, "head → base" label, Branch/Remote columns and remote switch, per-thread memory.
- `missing` **Repository picker** (niche). Single-repo projects only.
- `done` **Header toolbar controls** (core). `inspector-stat`, `inspector-refresh`, `inspector-expand`, stacked/split, `inspector-wrap`, `inspector-whitespace`, `inspector-tests` (shown when the diff has test files, see **Hide test files**) and `inspector-tree` (see **File tree**) (inspector.rs, `app.inspector`; test `view/tests.rs::diff_tools`).
- `partial` **Per-file collapse and header actions** (core). `change-PATH` header toggles its hunks; collapsed by default; expansion survives refreshes (inspector.rs, diff_panel.rs). Pressing the name (`change-PATH/open`) opens the file in the preferred editor, `change-PATH/copy` is "Copy path", then "Copied", and a right-click offers "Open in EDITOR", "Reveal in Finder", "Copy path" and "Copy relative path" (flow `app.inspector`; test `view/tests.rs::diff_tools`). Missing: the "Open with" submenu.
- `partial` **File tree** (common). `inspector-tree` shows `inspector-tree-pane` beside the patches: "Files", a count, "Collapse all folders" / "Expand all folders", single-child folders merged, and a press that expands the file and scrolls to it; the choice is `file-tree` in `settings.json` (inspector.rs, diff_panel.rs; `--scene file-tree`; test `view/tests.rs::diff_tools`). Missing: resizing the pane, which is 40% of the panel between 160 and 280.
- `done` **Hide test files** (common). `inspector-tests`, shown when the diff has test files: "Hide test files", then "Show N hidden test file(s)"; a file a link asked for stays shown, and a diff of only tests reads "N test file(s) hidden" with "Show test files"; kept as `test-files` in `settings.json` (file_kind.rs, diff_panel.rs; tests `file_kind.rs::of`, `diff_panel.rs::test_files`).
- `missing` **Large diffs, lazy loading and limits** (common). `diff.files` returns every patch at once with no size caps (repository.rs).
- `done` **Diff pane empty, loading and error states** (core). `inspector-empty` reads `No net changes in this selection.` or, for `Latest turn` without turns, `No completed turns yet.`; `inspector-loading` reads `Loading changes…`, `Loading uncommitted changes…`, `Loading checkpoint diff…` or `Loading tool call diff…`; a failed fetch shows its error in red (`inspector-error`) above the files (inspector.rs, diff_panel.rs; `diff_panel.rs::load`). Differences: loading is a line of text, not a skeleton, and there is no raw-patch fallback.
- `done` **Tool-call diff** (common). A file-change tool row expands to an inline unified diff built from the ACP diff content, and "Open diff" shows the same edits in the pane under scope "Tool call", with paths relative to the worktree (work.rs, change.rs; `change.rs::files`, `view/tests.rs::open_diff`).
- `missing` **Image previews in diffs** (niche). Binary files read `Binary file not shown` (`app.inspector`).
- `done` **Find in diff** (common). ⌘F with the focus in the diff panel opens the find bar over the patches as "Find in diff", with a count, next and previous; a file unfolds when a match in it becomes the current one, as in the transcript (flow `app.find`; test `view/tests.rs::diff_tools`).
- `partial` **Live refresh** (common). The inspector refetches when shown, on selection change, when the thread's `changes` change and on refresh (`app.inspector`); `changes` are recomputed only after a run ends (`diff.changes`). Missing: refresh on workspace/git status change mid-run.
- `done` **No revert-file or discard-hunk actions** (niche). Matches: the inspector has no per-file revert, discard or staging; undo is rewind (`app.inspector`, `app.rewind`).
- `done` **File links in assistant messages open the turn diff** (common). A file link's menu offers "Open diff" (`open-diff`) when the newest turn that changed a matching file is unambiguous, by worktree-relative path or a bare name matching one of its files, and opens that `Turn N` with the file expanded (transcript.rs, `state.rs::turn_of`; `app.transcript`). The file is expanded but not scrolled to.
- `missing` **Local commit links open in the Diff pane** (niche). No commit scope.
- `partial` **Diff stat label** (core). `+N −N` in `diff.add`/`diff.del` in the details Changes row, `inspector-stat`, file headers and tool rows (details.rs, inspector.rs, work.rs; design README §4.6). Missing: compact form (1.2k…), accessible label, the header diff chip the design specifies (README line 557).
- `partial` **Thread details "Changes" row** (common). `details-changes` reads `Changes`, `Uncommitted`/`Committed`, `+N −N` and toggles the inspector (details.rs). Missing: "vs REF" base label, breakdown tooltip, using the panel's chosen base/whitespace.
- `done` **Tool-row file change counts** (common). File-change rows show `+N −N`, per-file counts when open and the outline "Open diff" button (work.rs; `app.transcript`).
- `partial` **Inline review comments: create** (core). Selecting lines in the gutter, or with the arrow keys and Enter, opens a box under them; one box at a time, and it keeps its text when the diff refreshes (component/comment.rs, comment_box.rs; flow `app.review-comment`). Missing: `Quote` (the lines without a comment).
- `partial` **Inline review comments: queued in composer** (core). A saved comment is a row above the text, `Base.astro L1 to L3`, and a card in the diff that can be edited and removed; it follows its lines when the diff refreshes, keeps its scope, and is saved with the draft (review.rs, quote.rs; flow `app.review-comment`). Missing: a rewind brings comments back as text, not as comments.
- `missing` **Review comment card in sent messages** (common). Not supported.
- `missing` **Proactive panels** (common). The inspector only opens on request.
- `partial` **Settings → Diffs & pull requests page** (common). The app persists the diff panel's split, wrap and whitespace toggles in `settings.json` (`app.settings`). Missing: a Diffs settings page (layout, hide whitespace default, default file state, diff colours), PR settings.
- `n/a` **Mobile review sheet** (niche). mikage has no mobile client (AGENTS.md Map).

### Pull requests: list, detail and review

- `missing` **Pull requests page (route and layout)** (core). No pull requests page; the sidebar footer has settings and usage only.
- `missing` **List search and query qualifiers** (core). No PR list.
- `missing` **State, involvement, provider and sort controls** (core). No PR list.
- `missing` **Filters menu** (common). No PR list.
- `missing` **Saved views** (common). No PR list.
- `missing` **Grouped list and list rows** (core). No PR list.
- `missing` **List empty, loading and unavailable states** (core). No PR list.
- `missing` **Speed actions (hold Shift)** (common). No PR list.
- `missing` **Shift-drag to close several PRs** (niche). No PR list.
- `missing` **PR detail panel shell and header** (core). No PR detail.
- `missing` **Primary header action, merge button and inline confirms** (core). No PR actions.
- `missing` **Approve button and approve fork workflows** (common). No reviews.
- `missing` **Actions (⋯) menu** (core). No PR actions.
- `missing` **Action toasts and failure hints** (common). No PR actions.
- `missing` **Base branch freshness / update branch** (common). The status mikage reads holds no mergeability and no distance from the base (flow `worktree.pull-request-status`), and nothing updates the branch on the host.
- `missing` **Checks popover** (common). Thread details count a pull request's checks (`N failing`, `N pending` or `N passing`, with every count in the help; flows `app.details`, `worktree.pull-request-status`). No popover lists them, and there are no `Details` links or `Fix`.
- `missing` **Summary tab** (core). No PR detail.
- `missing` **Reviewer picker and label picker** (common). No PR detail.
- `missing` **Reactions** (niche). No PR detail.
- `missing` **Timeline tab** (common). No PR detail.
- `missing` **Code tab (diff review)** (core). No PR diff; the inspector shows only the thread worktree (`diff.files`).
- `missing` **Files viewed** (common). No PR diff.
- `missing` **Review composer and review form** (core). No reviews.
- `missing` **Artifacts tab** (niche). No PR detail.
- `missing` **Review guides (Guide tab)** (common). No PR detail.
- `missing` **Agent handoffs from a PR (Ask, Explain, Fix, Resolve)** (common). No PR detail.

### Pull requests: checkout, linking, watching, stacks and merge settings

- `missing` **Check out a PR from the detail header** (common). No PR checkout.
- `missing` **Checkout PR into a thread dialog (Work on PR)** (common). No PR checkout.
- `partial` **Create PR from a thread (Git actions)** (core). `Create PR` and `Commit, push & PR` in thread details (see Create PR / Commit, push & create PR).
- `missing` **Link PR to thread dialog** (common). No PR links.
- `missing` **Thread links from a PR (linked threads)** (common). No PR links.
- `missing` **Linked items panel (ThreadPullRequestsPanel)** (core). The right panel has the `Diff` tab and one file tab (flows `app.inspector`, `app.file`); no linked-items surface.
- `partial` **Thread details PR rows** (core). `details-pull-request` shows `#N TITLE` and the state (`Open`, `Draft`, `Merged`, `Closed`) for the thread's pull request and opens it; while it is open, a line under it has the checks (`N failing`, `N pending` or `N passing`) and the review (`Approved`, `Changes requested`, `Review required`), read through `gh` when the pull request opens, after a push, when the details are shown and every 2 minutes (details.rs, github.rs; flows `app.details`, `worktree.pull-request-status`). The state is a word and success has no colour, as mikage's colours go. Missing: the tooltip with branches and a file breakdown, the checks popover, the trailing actions (Resolve, Ready, Fix, Merge), conflicts, watching, linking other PRs.
- `missing` **Watching PRs (babysit) — UI** (core). No PR watching.
- `missing` **Watching PRs — server wake and stop rules** (core). No PR watching; the nearest mechanism is task wakes (`task.wake`), which queue a run in the parent thread.
- `missing` **Linked PR sync and auto-link/settle (server)** (common). No PR links.
- `missing` **Stacks (stack popover and stack menu)** (common). No PR support; stacked pull requests come late ([roadmap](roadmap.md#deliberately-last)).
- `missing` **Merge stack, Auto-merge stack, Rebase stack** (common). No PR support.
- `missing` **PR link previews and link handling** (common). Links in answers open externally (transcript.rs).
- `missing` **Copy URL / number keybindings** (common). ⇧⌘C copies the thread as markdown (`app.copy`); no PR URL/number copy.
- `missing` **Pull request sharing across environments** (niche). The app connects to one server (`app.connect`).
- `missing` **Remove agent credits when merging** (niche). No merge.
- `missing` **Default merge method setting** (common). No merge.
- `missing` **Open pull requests in-app setting** (common). No in-app PR view.
- `partial` **Agent PR MCP tools** (core). `commit_changes` and `create_pull_request` queue a commit or a pull request for the caller's thread after its turn (`mcp.commit_changes`, `mcp.create_pull_request`). Missing: PR listing, linking and watching tools.
- `missing` **Composer `#` PR references and prompt links** (niche). Composer completes `@` files and `/` commands only (`app.composer.slash`).
- `n/a` **Mobile pull requests** (niche). mikage has no mobile client (AGENTS.md Map).
- `missing` **Server caching and limits** (niche). The only host read is a thread's pull request status: `gh pr view`, stopped after 15 seconds, when the pull request opens, after a push, on `refresh` and every 2 minutes while it is open (flow `worktree.pull-request-status`). Nothing is cached, and there are no lists or diffs to cache.

### Git hosts, accounts and source control settings

- `missing` **Source control & issues settings page** (core). Settings has no such pane (pane.rs; flow `app.settings`).
- `missing` **Rescan / server discovery** (core). No discovery of git or host CLIs; harness probing exists for agents only (`harness.probe`).
- `missing` **Version Control rows (Git, Jujutsu)** (common). No version-control status rows.
- `missing` **Source control provider rows and statuses** (core). No host integration.
- `missing` **Offer host when adding or publishing (enable/disable hosts)** (core). No host integration.
- `missing` **Turn a host off / on (per hostname)** (common). No host integration.
- `missing` **Default GitHub account per host** (common). No host integration.
- `missing` **Per-owner and per-repository GitHub account overrides** (common). No host integration.
- `missing` **Host tokens (GitHub, TanStack Source)** (common). No host integration.
- `missing` **Sign in with the GitHub app (device flow)** (common). No host integration; would need a mikage GitHub App.
- `missing` **Generic host settings form (Bitbucket, GitCafe) and Bitbucket token help** (common). No host integration.
- `missing` **Capability model (source-control-core)** (niche). No host abstraction.
- `partial` **GitHub host** (core). PR creation goes through the server's `gh` CLI, checking `gh auth status` for the remote's host (github.rs, `worktree.pull-request`). A thread's pull request keeps its state, checks and review in step with GitHub (`worktree.pull-request-status`). Missing: host settings, accounts and PR listing.
- `missing` **GitLab host** (common). No host integration; hosts beyond GitHub come after it ([roadmap](roadmap.md#deliberately-last)).
- `missing` **Forgejo / Gitea host** (common). No host integration.
- `missing` **Bitbucket host** (common). No host integration.
- `missing` **Azure DevOps host** (common). No host integration.
- `missing` **GitCafe host** (niche). No host integration.
- `missing` **Cursor Origin host** (niche). No host integration.
- `missing` **TanStack Source host** (niche). No host integration.
- `partial` **Commits & pull requests writing style** (common). Commit messages and PR titles and bodies are generated (`worktree.commit`, `worktree.pull-request`). Missing: the writing style setting and custom instructions.
- `missing` **Review guides toggle** (common). No review guides.
- `missing` **Source control app access notice and toast** (niche). No GitHub App.
- `missing` **Fork PR badge** (niche). A thread shows only the pull request mikage opened or reused for its branch (flow `worktree.pull-request`); nothing looks one up from a fork.
- `missing` **GitHub star prompt** (niche). No equivalent prompt.

### Projects from git: clone, new project and publish

- `missing` **Clone into host folders (ghq layout)** (common). A clone goes where the dialog's `Destination` says, which starts as the folder holding the current project, else `~`, plus the repository's name (flow `app.project.open`). No "Add project starts in" setting and no host-folder layout.
- `partial` **Add Project: host picker** (core). ⌘O and the palette's `Add project` open the `Sources` page: `New project`, `Open folder…` and `Clone from URL` (flow `app.project.open`; see **Add project: sources**). Missing: a repository source per host (mikage has no host integration). Picking an environment does not apply: the app has one server.
- `partial` **Add Project: repository entry and URL paste** (core). `Clone from URL` opens a dialog with a `Git URL` field. `clone-project` takes `https://`, `ssh://` (and `user@host:path`) and `git://` URLs and refuses the rest, and the refusal shows under the fields (add_project.rs, component/project_form.rs; flows `app.project.open`, `project.clone`). Missing: the `owner/name` shorthand, rewriting a repository page's URL to its clone URL, and host lookups.
- `partial` **Add Project: clone destination step** (core). `Destination`, in the same dialog, follows the URL (the location plus the repository's name without `.git`) until it is edited by hand, and `Clone` starts the clone and closes the dialog. A destination that exists and is not empty, one that is not absolute and one a project or a running clone already has are refused in the dialog (flows `app.project.open`, `project.clone`, `project.create`). Missing: the folder list to browse ("Select where to clone") and `Create & Clone`.
- `missing` **SSH/HTTPS fallback on clone** (common). `git clone` runs once with the URL as typed and cannot prompt (flow `project.clone`). No protocol choice, and no second try over the other transport.
- `partial` **Background clone progress (ProjectCloneToastCoordinator)** (core). A clone runs in the background as the `clone` effect and records its stage (`connecting`, `counting`, `receiving`, `resolving`, `checking-out`) and a percentage in steps of 5. A row under the header reads `Cloning NAME · STAGE · PERCENT%` with `Cancel`, or `Failed to clone NAME: MESSAGE` with `Dismiss` (component/clones.rs; flows `project.clone`, `app.project.open`). A clone that a restart interrupted runs again. Missing: a project that exists before its clone ends (mikage opens it when git succeeds), git's own detail text, `Stalled`, and toasts (see **Toasts region**).
- `missing` **Clone banner and send block in the composer** (common). A project is opened only when its clone succeeds, so no composer exists during a clone to carry a banner, hold a first prompt or block a send. The row under the header has the progress and `Cancel`, and the failure with `Dismiss` (flow `app.project.open`). No `Retry`.
- `partial` **New project (git init, README, first commit)** (core). `New project` on the `Sources` page asks for a `Name` and a `Location`, previews `Creates LOCATION/NAME`, and `create-project` makes the folder, a git repository and one empty commit, then opens it (add_project.rs, component/project_form.rs; flows `app.project.open`, `project.create`). Missing: a README in the first commit.
- `missing` **New project: optional private repository** (common). No host integration.
- `missing` **Publish Repository** (core). No publish; with no remote the commit row reads `Commit` and push is impossible (details.rs).
- `missing` **Add project to another machine** (niche). The app connects to one server (`app.connect`).

### Issue trackers and the Issues page

- `missing` **Issue trackers settings (Linear, Jira)** (core). No issue trackers; they come after GitHub ([roadmap](roadmap.md#deliberately-last)).
- `missing` **Issue tracker project binding and multiple accounts** (common). No issue trackers.
- `missing` **Linear and Jira tracker capabilities** (common). No issue trackers.
- `missing` **Issues page: list** (core). No issues surface.
- `missing` **Issues page: filters and sort** (core). No issues surface.
- `missing` **Issues saved views** (common). No issues surface.
- `missing` **Issue detail panel** (core). No issues surface.
- `missing` **Issue state transitions** (common). No issues surface.
- `missing` **Issue comments** (core). No issues surface.
- `missing` **Link to this thread / linked items** (core). No issue links.
- `missing` **Agent issue MCP tools** (common). No issue tools in `mikage-tools`.

Panels
------

The right panel, thread details, the diff panel, terminal, files, browser preview, editors and scripts. Spec: [spec/panels.md](spec/panels.md).

### Right panel framework

- `partial` **Right panel and surfaces** (core). one fixed panel, the `inspector` (crates/mikage-ui/src/component/inspector.rs, crates/mikage-ui/src/view.rs, flow `app.inspector`), with a `Diff` tab and a file tab that close (surface.rs, `State::surface`; flow `app.file`), a "+" menu and the "Open a surface" launcher (inspector.rs). Two kinds only: no ids, per-thread `isOpen`/surface list, no persistence of open surfaces.
- `partial` **Header panel toggles** (core). `toggle-details`, `toggle-terminal`, `toggle-panel` 28px buttons in the header (crates/mikage-ui/src/component/header.rs); maximize sits in the panel bar (inspector.rs). Missing: shortcut hints in the details and panel tooltips (no ⇧⌘B or ⌥⌘B exists), disabled states without a project, the details toggle moving beside the chat header with aria-expanded.
- `partial` **Toggle right panel** (core). ⌘D, `toggle-panel` and the palette's "Toggle diff panel" toggle the diff panel (crates/mikage-ui/src/action.rs, crates/mikage-ui/src/keys.rs, crates/mikage-ui/src/state.rs). Missing: `mod+alt+b`, closing clears maximize, focus returns to the chat, floating-preview docking (no preview).
- `partial` **"Open a surface" launcher** (core). With every tab closed the panel shows `inspector-launcher`, "Open a surface" over Terminal T, Diff D and Files F rows with keycaps; the bare letters work while nothing editable has focus (inspector.rs, keys.rs::key; `app.inspector`, `view/tests.rs::launcher`, `--scene launcher`). Terminal opens the bottom drawer, since mikage has no terminal surface in the panel. Missing: the other surfaces, arrow-key highlight and Enter, disabled rows with reasons.
- `partial` **Add surface "+" menu** (core). `inspector-add` ("Add panel surface") after the tab strip opens a menu of Terminal T, Diff D and Files F (inspector.rs). Missing: ⌘T and the tooltip shortcut.
- `partial` **Tab strip** (core). `inspector-tab` reads "Diff" and, while a file is open, `inspector-tab-file` reads the file's name. A tab's glyph turns into a close cross on hover (`inspector-tab-close`, "Close Diff"; `inspector-tab-file-close`, `Close NAME`), and pressing a tab brings it to the front (inspector.rs; flows `app.inspector`, `app.file`). No other surfaces, overflow scrolling or labelled region.
- `partial` **Tab selection and reorder** (common). Pressing the Diff tab or the file tab brings it to the front (inspector.rs; flow `app.file`). Missing: Shift+click ranges, drag to reorder and middle-click to close; there are at most two tabs.
- `missing` **Tab context menu** (core). The Diff tab and the file tab have no context menu (inspector.rs).
- `partial` **Closing tabs** (core). `inspector-tab-close` closes the Diff tab and `inspector-tab-file-close` the file's; the other tab comes to the front, and with none the launcher shows. `close-inspector` hides the panel, and showing it again reopens Diff unless a file is in front (inspector.rs, state.rs::inspect, `State::surface`). No terminal close confirmation in the panel.
- `missing` **Close active tab (Mod+W)** (core). ⌘W closes a terminal tab inside the terminal drawer (crates/mikage-ui/src/component/terminals.rs) and the window anywhere else (Rune's Window → Close; flows `app.menu`); it does not close the panel's Diff or file tab.
- `missing` **Reopen closed tab** (common). no closed-surface history.
- `partial` **Maximize panel** (common). `inspector-maximize` toggles "Maximize panel"/"Restore panel size" and fills the space right of the sidebar (inspector.rs, crates/mikage-ui/src/view.rs; test `view/tests.rs::maximize`). Missing: ⌥⌘E, opening maximized when the panel is closed.
- `done` **Panel width and resizing** (core). left-edge `inspector-resize`, default 540, min 360, max 70% of the window leaving 360 (crates/mikage-ui/src/view.rs, crates/mikage-ui/src/state.rs), saved on drag end in `settings.json` (crates/mikage-ui/src/preferences.rs; flows `app.inspector`, `app.settings`). One global width, as with the reference's shared-width setting on; no per-thread widths. Measured: 540 wide, dragged from 360 to 70% of the window leaving 360 beside it; a 52-tall bar with a 24-tall `Diff` chip (radius 6) and 28px buttons 4 apart. mikage matches.
- `missing` **Sheet layout on narrow windows** (core). the panel always docks inline; on narrow windows the chat is only clamped to 360 (state.rs).
- `missing` **Panel animations setting** (common). panels open instantly; the design names `motion.glide` for the inspector (etc/design/README.md) but nothing animates it and there is no duration setting.
- `missing` **Proactive panels** (common). no setting or heuristics.
- `missing` **Device surface** (niche). no simulator support (out of scope, see the [roadmap](roadmap.md#out-of-scope)).
- `partial` **Pull request, linked items, issue, subagent and side chat surfaces** (common). A side chat opens in a pane that takes the right panel's place (crates/mikage-ui/src/component/side_chat.rs; flow `app.side-chat`). Missing: a tab strip that holds several side chats beside Diff, a Side chat row in the launcher, and pull request, linked items, issue and subagent surfaces; other child threads only nest in the sidebar (state.rs `lineage`). Covered by other areas of the spec.

### Thread details card

- `partial` **Thread details card** (core). A full-height sidebar 280 wide between the chat and the diff panel, on `bg_sidebar` (crates/mikage-ui/src/component/details.rs; crates/mikage-ui/src/view.rs; flow `app.details`), a departure listed in design README §18. Missing: popover fallback (it is simply hidden when the main column is under 940, view.rs), rendering suppressed in embedded views (n/a today).
- `partial` **Inline placement geometry** (core). width 280 (=17.5rem), docked, so the chat lane narrows by its width (view.rs); shown only when the main column is ≥940; the rows scroll when they do not fit. Missing: the 640-of-chat fit rule against real lane width.
- `missing` **Popover placement** (core). below 940 the card is not shown at all (crates/mikage-ui/src/view.rs).
- `partial` **Toggle thread details** (core). `toggle-details` button and palette "Toggle thread details" (crates/mikage-ui/src/component/header.rs, crates/mikage-ui/src/action.rs). Missing: ⇧⌘B (action.rs lists no keys), focusing the card on open and returning focus on close, tooltip with shortcut.
- `partial` **Per-thread open state** (common). one global `details` visibility saved in `settings.json` (crates/mikage-ui/src/preferences.rs, crates/mikage-ui/src/state.rs). Not per thread.
- `missing` **Responsive density** (common). the card has one fixed layout.
- `missing` **Item visibility (16 items)** (core). fixed rows: worktree, editor, branch, commit, changes (details.rs).
- `missing` **"Show in thread details" menu** (core). no context menu on the card.
- `missing` **Drag to reorder blocks** (common). no reordering.
- `done` **Card rows and sections styling** (niche). 32-tall rows with icon, hover and press fills, split rows with a 32px chevron, a label over each group (crates/mikage-ui/src/component/details.rs). No "Show N more" (no lists yet).
- `missing` **Thread details settings row** (common). Settings has no row for thread details (flow `app.settings`).
- `missing` **Environment row ("Run on")** (core). mikage has one server per machine and no environment choice (AGENTS.md: `mikage serve` runs harnesses in git worktrees on its host).
- `partial` **Checkout / worktree row** (core). `details-worktree` shows the worktree folder name and reveals it in Finder (crates/mikage-ui/src/component/details.rs). A thread in the project's checkout reads "Current checkout" beside it (flow `thread.checkout`); the choice is made on the hero and fixed after. Missing: a label for a worktree, "Previous worktree", full-path tooltip, ⇧⌘X.
- `partial` **Open in editor row** (core). split row `details-editor` "Open in NAME" plus `details-editors` chooser that only sets the preference (details.rs; flow `app.details`). Missing: editor icons, ⌘O hint, "No installed editors found" (the row disappears instead), "Opened in NAME" announcement.
- `missing` **Project scripts row** (core). no project scripts (only `mikage.toml` setup commands, flow `worktree.setup`).
- `partial` **Branch row** (core). `details-branch` shows the branch the thread is on with its commits ahead of and behind its upstream (`↑2 ↓1`), or `Detached HEAD`, and opens a picker that switches to a local branch or creates one (details.rs, component/branches.rs; flows `app.branches`, `worktree.switch`). Missing: remote refs, PR checkout, copying the name from the row (the thread menu's `Copy other` has it).
- `partial` **Linked pull request rows** (core). `details-pull-request` shows `#N TITLE`, its state and its checks, and opens its URL (component/details.rs; flows `app.details`, `worktree.pull-request-status`). Missing: the detail panel, the tooltip, the trailing quick actions and watching.
- `missing` **Linked issue rows** (common). no issue trackers (issue trackers come after GitHub, see the [roadmap](roadmap.md#deliberately-last)).
- `partial` **Git actions row** (common). `details-commit` split control: "Commit, push & PR" / "Commit & push" / "Commit" / "Create PR" / "Push" / the phase, chevron "Commit…", "Commit on new branch…", "Push", "Pull" and "Commit, push & PR" or "Create PR", failure line (details.rs; flows `worktree.commit`, `worktree.sync`, `worktree.pull-request`). Missing: Cancel, "Initialize Git", off-by-default visibility.
- `done` **Changes row** (core). `details-changes`: file icon, "Changes", "Uncommitted"/"Committed", +N in `diff.add` and −N, toggles the diff panel (details.rs; flows `app.details`, `diff.changes`). Differences: shows "Committed" instead of "vs BASE", no breakdown tooltip.
- `missing` **Repositories section** (common). threads are single-repository.
- `missing` **Servers section** (common). no port discovery.
- `missing` **Automations section** (common). Automations exist (`app.automations`), but thread details do not list the thread's own.
- `missing` **Lineage and Side chats sections** (common). child threads nest in the sidebar (crates/mikage-ui/src/state.rs `lineage`; flow `task.delegate`) but the card has no Lineage or Side chats section.
- `partial` **Agent tasks block** (niche). the agent's plan renders inline in the transcript ("Plan · 1 of 3 done", crates/mikage-ui/src/component/plan.rs), not in the card.
- `missing` **Usage limits block** (common). Thread details show the machine's CPU, memory and disk instead (`app.details`, design README §18); limits are on the Usage page.
- `different` **Context window block** (common). The thread's context window is a ring in the composer, beside the model, instead of a row in the details (flow `app.composer.context`).
- `missing` **Machine load block** (common). no host telemetry.
- `missing` **Host pressure indicator and grading** (common). no host telemetry.
- `missing` **Composer usage-limits banner** (niche). Limits show on the Usage page (`app.usage`) and a limited run ends in a card (`app.limit`); nothing sits above the composer.

### Diff panel

- `done` **Diff surface** (core). `inspector` with bar and `inspector-toolbar`: scope, vs base, +N −N, refresh, expand/collapse all, stacked/split, wrap, whitespace, test-file toggle, file tree toggle (crates/mikage-ui/src/component/inspector.rs; flow `app.inspector`; test `view/tests.rs::inspector`). The bar is a window drag region (inspector.rs). A panel too narrow for the toolbar wraps it onto two rows.
- `done` **Opening the diff** (core). ⌘D, `toggle-panel`, `details-changes` and the palette, "Open diff" on file change rows and in the chat file link menu (crates/mikage-ui/src/keys.rs, header.rs, details.rs, work.rs, transcript.rs). Toggling always closes, since Diff is the only panel.
- `missing` **Proactive diff open** (common). see Proactive panels.
- `partial` **Scope picker** (core). `inspector-scope` with "Changes", "Uncommitted", "Latest turn" and "Turn ›"; picking one of the first three saves it as the default scope (inspector.rs; `DiffScope` in crates/mikage-protocol/src/diff_scope.rs, `Scope` in crates/mikage-ui/src/scope.rs). Missing: "Commits ›". Measured: a 28-tall toolbar; the scope menu is 24 tall, radius 8, 12/500; the stacked/split segment is 32×24, radius 6.
- `done` **Per-thread scope persistence** (core). Each thread's scope and the default are saved in `settings.json` (crates/mikage-ui/src/diff_panel.rs, preferences.rs; `state/tests.rs::persist`); a scope whose turn or tool call is gone falls back to `Latest turn` or `Changes`.
- `done` **Changes scope and automatic base** (core). diffs the worktree against the thread's base, or the merge base of a named ref and HEAD; error "no common commit between `REF` and HEAD" (flow `diff.files`; crates/mikage-orchestration/src/repository.rs `diff`, `merge_base`). Automatic means the thread's recorded base rather than the git-config/origin-HEAD chain.
- `partial` **Comparison target picker** (common). `inspector-base` menu: "Automatic" then up to 40 branches and remotes, help "Change comparison target. Currently X" (inspector.rs). Missing: search field, BRANCH/REMOTE columns, "use remote version" switch, "head → base" label, "No matching refs.".
- `done` **Uncommitted scope** (core). `DiffScope::Uncommitted` against HEAD through a scratch index, so untracked files are included (flow `diff.files`; repository.rs `diff`/`scratch_diff`). No two-phase loading or untracked caps.
- `missing` **Commits submenu** (common). no commit listing.
- `done` **Turn diffs** (core). `DiffScope::Turn` diffs a run's start checkpoint against its end checkpoint (`refs/mikage/checkpoints/THREAD/RUN` and `RUN-end`, flows `run.checkpoint`, `diff.files`; `Run::end` and `Run::changes` in crates/mikage-protocol/src/run.rs; `orchestrator/tests.rs::turn_diff`).
- `missing` **Repository filters** (common). threads are single-repository.
- `done` **Tool-call diff** (common). edit rows in the transcript expand an inline tinted diff ("Edit PATH +1 −0 ›", crates/mikage-ui/src/component/change.rs builds a Markdown diff from `ToolContent::Diff`, counts in work.rs), and "Open diff" shows it in the panel under the "Tool call" scope (`view/tests.rs::open_diff`).
- `done` **Stacked / split layout** (core). `inspector-stacked`/`inspector-split` segment (inspector.rs), saved as `split` in `settings.json` (preferences.rs).
- `done` **Line wrapping toggle** (common). `inspector-wrap`, on by default (diff_panel.rs, inspector.rs); persisted, where the reference only keeps a session override.
- `done` **Whitespace toggle** (common). `inspector-whitespace`, whitespace ignored by default, git `--ignore-all-space` (inspector.rs; flow `diff.files`).
- `done` **Hide test files toggle** (common). `inspector-tests`, shown only when the diff has test or mock files; "Hide test files", then "Show N hidden test file(s)"; an all-test diff reads "N test file(s) hidden" with "Show test files"; kept as `test-files` in `settings.json`. Classification by path, as the reference app does (`FileKind`, file_kind.rs; tests `file_kind.rs::of`, `diff_panel.rs::test_files`).
- `done` **Collapse / expand all files** (common). `inspector-expand` "Expand all files"/"Collapse all files" (inspector.rs, diff_panel.rs; test `diff_panel.rs::toggle_all`).
- `done` **Per-file collapse** (core). `change-PATH` rows collapsed by default, kept expanded by path across refreshes of the same thread (diff_panel.rs; test `diff_panel.rs::load`). No default-state setting.
- `partial` **File header** (core). 32-tall row: chevron, a status glyph (`change-PATH/status`: file-plus in `diff.add` for added, file-minus in `diff.del` for deleted, file-diff in `ink.secondary` otherwise, with `Added`/`Deleted`/`Modified` tooltips), path (middle-truncated), +N −N (inspector.rs; `--scene inspector`). The reference app's square badges (green plus, blue dot) become file glyphs, by the no-square-placeholder and no-blue rules (design §4.5, §18). Missing: renamed files' old name, start-ellipsis, sticky header. Measured: 32-tall file rows; 13/20 mono lines with one line-number column, 4px change bars. mikage uses two line-number columns in stacked view and 3px bars.
- `done` **Copy file path** (common). `change-PATH/copy` on each file header: "Copy path", then "Copied"; copies the worktree-relative path (inspector.rs; test `view/tests.rs::diff_tools`). No error toast.
- `partial` **File header context menu** (common). Right-clicking a file header: "Open in EDITOR" (the preferred editor, when there is one), "Reveal in Finder", "Copy path" (absolute), "Copy relative path" (inspector.rs; test `view/tests.rs::diff_tools`). Missing: "Open" in the default app, the "Open with" submenu, error toasts.
- `partial` **Changed-files tree** (common). `inspector-tree` ("Show file tree" / "Hide file tree", kept as `file-tree`, off by default) shows a pane at the right: "Files", count, "Collapse all folders" / "Expand all folders", folders first, and a press that expands and scrolls to the file (rune-kit `Tree` over `FileTree`; `--scene file-tree`). Status letters become the header's file glyphs (design §4.5, §18). Missing: the resize handle; the pane is 40% of the panel between 160 and 280.
- `partial` **Context expansion** (common). "N unmodified lines" fold rows (`FoldRow::LineInfo`, inspector.rs) open only the context inside the fetched patch; the DiffView `on_fetch_text` hook (rune-kit `diff/view/chrome.rs`) is not wired, so lines outside the patch cannot be loaded.
- `done` **Intra-line (word) emphasis** (common). word washes from `DiffLook::added/removed(.., word(..))` (inspector.rs); visible in `--scene inspector`.
- `done` **Syntax highlighting and theming** (core). `syntax_theme(*theme.syntax)` follows the active theme (inspector.rs). No "Blue & orange" diff colour setting.
- `missing` **Lazy per-file loading for large diffs** (core). `diff` answers every file's full patch in one response (flow `diff.files`), with no metadata-first pass, per-file or total size caps, or partial-preview status.
- `done` **Refresh and live revalidation** (core). `inspector-refresh`; refetches when shown, on selection change and when the thread's changes change (state.rs; flow `app.inspector`). Event-driven, no polling.
- `partial` **Banners, empty and error states** (core). `inspector-empty` "No net changes in this selection." or "No completed turns yet.", per-scope loading labels (`inspector-loading`) and inline red errors (`inspector-error`) (inspector.rs); "Binary file not shown". Missing: the size-limit banner and raw-patch fallback.
- `missing` **Image change preview** (niche). binary files read "Binary file not shown" (flow `app.inspector`).
- `partial` **Line review comments** (core). A plus on hover, click, drag and Shift-click in the gutter, an inline box, and cards under the lines, in every scope, stacked and split (inspector.rs, component/comment.rs; flow `app.review-comment`). Missing: `Quote` and dictation.
- `partial` **Review comment payload** (core). Path, lines, the quoted diff and the comment go into the prompt as Markdown (mikage-prompts `review-comment.txt`; flow `app.review-comment`). Missing: the scope's name, limits on the comment and the quote, and a card in the sent message.
- `missing` **Scroll restore and reveal** (common). no per-scope scroll memory or file/line reveal.
- `done` **Find in diff** (niche). ⌘F inside the diff panel searches the shown files, Enter and ⇧Enter move between matches, and the current match's file unfolds (flow `app.find`). Space and ⇧Space do not page.
- `partial` **Diffs settings page** (core). layout, wrap and whitespace persist from the toolbar (preferences.rs; flow `app.settings`) but Settings has only General and Appearance (crates/mikage-ui/src/pane.rs). Missing: Diffs page, default file state, diff colours, proactive panels switch.
- `done` **Not present: stage/unstage/revert** (niche). mikage has no per-file or per-hunk stage/revert either; commit lives in `details-commit` (flow `worktree.commit`).

### Terminal

- `done` **Thread terminal drawer** (core). `terminal-drawer` below the composer, one per thread, login shell on a pty in the worktree (crates/mikage-ui/src/component/terminals.rs, crates/mikage-ui/src/drawer.rs, crates/mikage-ui/src/pty.rs; flow `app.terminal`; test `tests/ui.rs::terminal`). The pty runs in the app process, not on the server (see Server terminal RPCs).
- `done` **Toggle terminal drawer** (core). ⌘J and `toggle-terminal` "Toggle terminal drawer ⌘J"; opening an empty drawer starts Terminal 1 and focuses it (crates/mikage-ui/src/state.rs, header.rs, action.rs). ⌘J works from inside a terminal (view.rs lets non-chord ⌘ keys through).
- `done` **Drawer toolbar (single terminal)** (core). `terminal-toolbar` floating top right: split, split vertically, new, close (trash), hide (terminals.rs; tooltips "Split terminal horizontally ⌘D" etc.).
- `done` **Hide terminal** (core). `terminal-hide` hides the drawer and keeps sessions (terminals.rs, state.rs).
- `n/a` **Empty drawer** (common). the drawer cannot be empty in mikage: closing the last terminal hides it and opening it starts Terminal 1 (drawer.rs, state.rs). It becomes reachable once terminals are listed by the server (Server list reconciliation).
- `done` **Drawer height** (core). `terminal-resize` top handle (6 px, row-resize), default 280, 180 to 75% of the window (drawer.rs, terminals.rs; flow `app.terminal`). Height is kept per thread in memory only (see UI state persistence). Measured: 280 tall, from 180 to 75% of the window; a 144-wide list of groups once there are two; up to 4 terminals per group. mikage matches.
- `done` **Terminal list sidebar and groups** (core). 144-wide `terminal-list` with the five actions, group headers "Single"/"Side by side"/"Stacked" with counts, 24-tall `terminal-tab-N` rows whose icon closes them (terminals.rs).
- `done` **Split terminal** (core). ⌘D / ⇧⌘D when the terminal is focused, inserted after the active one, at most 4 per group with "(max 4 per group)" help (drawer.rs, terminals.rs; test `drawer.rs::split`).
- `partial` **New terminal** (core). ⌘N in a terminal and `terminal-new` add a single-terminal group, focus it, label "Terminal N" (drawer.rs, terminals.rs). Ids only increase (`next_id`, drawer.rs) rather than reusing the lowest free one; labels never switch to the running process name.
- `partial` **Close terminal with confirmation** (core). ⌘W, the trash button and row icons close an idle shell at once; when the shell runs a foreground job (the pty's foreground process group is not the shell's, `Pty::busy`) they ask `close-terminal-dialog` `Close terminal “Terminal N”?` / "This stops the running process and clears its history." with Cancel and a red Confirm; Escape or the scrim cancels (terminals.rs, state.rs; flow `app.terminal`; `--scene terminal-close`). Missing: the "Terminal close confirmation" setting and the "Close N terminals?" variant (terminals close one at a time).
- `done` **Process exit** (core). an exited shell closes its terminal and the last one hides the drawer (drawer.rs; flow `app.terminal`). mikage removes it at once instead of printing "[terminal] Process exited".
- `partial` **Inline terminal errors** (common). spawn failures land in the app error banner (state.rs, `error::PtySpawn`); writes fail silently (pty.rs). No inline "[terminal] …" lines or cwd-missing message.
- `missing` **Cycle terminals** (common). no previous/next shortcuts.
- `partial` **Keys passed to the shell** (core). with the drawer focused every key without ⌘ goes to the shell, ⌘C/⌘D/⌘N/⌘W go to the drawer and other ⌘ keys reach the app (keys.rs, terminals.rs). ⌘F finds in the terminal (Find in terminal). ⌘K and ⇧⌘B therefore still act on the app instead of the shell.
- `partial` **Terminal-local keys** (common). Ctrl chords, Option+←/→ word moves, Option+Backspace, function keys and bracketed paste are encoded (terminal.rs; test `terminal.rs::encode`). ⌘C copies the selection (terminals.rs). Missing: ⌘K clear (Clear is in the context menu), ⌘←/→ line start/end, ⌘Backspace, ⌘A select all, Shift+PageUp/PageDown scrollback.
- `done` **Find in terminal** (common). ⌘F with the focus in a terminal opens the find bar at the top right of that terminal as "Find in terminal", with a count, "Previous match", "Next match" and "Close find"; it searches the screen and scrollback, selects the newest match first, steps with Enter / ⇧Enter and ⌘G / ⇧⌘G, highlights every match, and Escape closes it and returns focus to the shell (terminal.rs `sites`/`seek`/`marks`, terminals.rs; flow `app.find`; tests `view/tests.rs::terminal_find`, `terminal.rs::find`; `--scene terminal-find`). It is the one find, moved there from the thread or the diff.
- `partial` **Terminal context menu** (common). right click opens Copy (disabled without a selection, ⌘C), Paste (⌘V) and Clear, which drops the scrollback and moves the cursor line to the top (terminals.rs, `Terminal::clear`; flow `app.terminal`). "Add to chat" is there too (Add terminal selection to chat). Missing: Select all, Jump to latest (the `terminal-jump-N` button does that).
- `partial` **Add terminal selection to chat** (core). "Add to chat" in the terminal's context menu puts the selection above the draft as a fenced code block and focuses the composer (state.rs `excerpt`; flow `app.terminal`; test `view/tests.rs::terminal_chat`). Missing: the chip with the terminal's name and line range, its details popover, the 64,000 character limit and the refusal while a question is being answered.
- `partial` **Clickable URLs** (core). http(s) URLs and OSC 8 hyperlinks in a row underline in the link colour on hover with a pointer cursor; a click opens the system browser (hyperlink.rs, terminal.rs `link_at`, state.rs `follow_link`; tests `hyperlink.rs::detect`, `terminal.rs::link_at`; `--scene terminal-scrollback`). Missing: URLs soft-wrapped across rows, the 250 ms hover delay, the in-app browser.
- `partial` **Clickable file paths** (core). `path`, `path:line`, `path:line:col` and `file://` tokens with a slash (or a dot and a position) underline on hover only when they exist, relative to the thread's worktree; a click opens the file in the preferred editor at the line and column, or reveals it without one, as chat file links do (hyperlink.rs, state.rs `follow_link`; flow `app.editor`). Missing: stack-frame formats (Python, tsc `(12,3)`), `~/` paths, the shell's own cwd (paths resolve against the worktree).
- `partial` **Copy, paste and selection** (core). dragging selects cells (kept across scrolling and output, in absolute line numbers), double click a word, triple click a line, dragging past the top or bottom scrolls; the selection is highlighted in `selection` and ⌘C or the context menu copies it, joining wrapped rows and trimming trailing blanks; paste (with bracketed paste) goes to the shell (terminal.rs `press`/`extend`/`selected`, state.rs `drag_terminal`; tests `terminal.rs::select`, `terminal.rs::selected`). Missing: mouse reporting to full-screen programs, chunked pastes over 65,536 chars, Linux primary selection.
- `partial` **Scrollback** (core). the wheel and trackpad scroll through libghostty-vt's scrollback, at least 1,000 lines (it prunes whole pages), keeping the view in place as output arrives and across resizes; in full-screen programs the wheel sends arrow keys; output arriving while scrolled up shows `terminal-jump-N` "Jump to bottom", and typing or pasting returns to the bottom (terminal.rs `scroll`, terminals.rs; test `terminal.rs::scroll`; `--scene terminal-scrollback`). Missing: a scrollbar, the larger history, server-side history.
- `partial` **UI state persistence** (core). drawers (groups, active terminal, height) live in `State::drawers` while the app runs (state.rs); nothing is saved, so a relaunch starts with no terminals and the default height.
- `missing` **Session persistence (server)** (core). shells are children of the app (pty.rs) and die with it (`Drop` kills the child, pty.rs); no history log, no reattach after relaunch or from another client.
- `missing` **Server list reconciliation** (common). terminals exist only in the app.
- `done` **Persistence across thread switches** (core). each thread keeps its `Drawer` in `State::drawers` and every pty is pumped while hidden (state.rs), so switching back shows it unchanged. No limit of 10.
- `partial` **Focus handling** (core). opening, splitting, creating and closing focus the resulting terminal (`focus_when_shown`, terminals.rs, action.rs). Missing: restoring composer-or-terminal focus on thread entry, F6 focus area.
- `missing` **Sidebar running-process indicator** (common). sidebar rows show run status only.
- `missing` **Right-panel terminal surface** (common). terminals live only in the drawer.
- `done` **Run in terminal (chat code blocks)** (common). Hovering a finished `sh`, `bash`, `zsh`, `fish` or `shell` block without control characters shows `…/code-N/run` "Run in terminal", which shows the thread's terminal, opening one when there is none, runs the block there and focuses it (crates/mikage-ui/src/component/transcript.rs `runnable`, state.rs `run_in_terminal`; flow `app.transcript`; test `view/tests.rs::terminal_chat`). No PowerShell, since mikage does not run on Windows.
- `missing` **Worktree setup "Open terminal"** (niche). setup runs headless on the server (flow `worktree.setup`).
- `partial` **Working folder and environment** (core). cwd is the thread worktree, `TERM=xterm-256color`, `COLORTERM=truecolor` (pty.rs). Missing: `MIKAGE_ROOT`/`MIKAGE_WORKTREE`/thread id variables (setup has the first two, flow `worktree.setup`), `TERM_PROGRAM`, stripping TMUX/ZELLIJ/STY.
- `partial` **Shell selection** (core). `CommandBuilder::new_default_prog()` starts the user's login shell (pty.rs). No `MIKAGE_TERMINAL_SHELL` override or zsh `-o nopromptsp`.
- `done` **PTY sizing** (common). fits the pane from a measured cell width and resizes the pty (terminal.rs, terminals.rs; test `terminal.rs::resize`). Multi-viewer sizing needs server terminals.
- `missing` **Permissions** (common). terminals are local to the app; the server has one bearer token and no read/operate scopes (flow `server.auth`).
- `partial` **Renderer, theme and font** (core). Ghostty's libghostty-vt (the `ghostty-vt` crate, native only: the web build shows an empty terminal) rendered as styled spans with an ANSI palette per theme and mode (`theme/ansi.rs`), inverse/dim/bold/italic/underline and a cursor block (terminal.rs). Missing: cursor blink, a terminal font/size setting, bundled Nerd Font glyphs.
- `missing` **Server terminal RPCs** (core). no terminal commands in `Command` (crates/mikage-protocol/src/command.rs).

### File browser and file viewer/editor

- `partial` **Files surface** (core). The right panel shows one file, read-only, as a tab beside Diff: ⌘P or "Files" F in the launcher and "+" menu pick it, and "View in mikage" on a chat file link opens it (file_panel.rs, component/file_view.rs, state.rs `open_file`; flow `app.file`, `--scene file`). Missing: the file browser, an empty state with a tree, several files.
- `missing` **File tree** (core). none.
- `missing` **Preview vs kept file tabs** (core). none.
- `missing` **Tree search** (core). none; `Files` (git ls-files) already serves @ mentions (flow `project.files`).
- `missing` **Refresh and expand/collapse all** (common). none.
- `missing` **Persisted folder expansion** (common). none.
- `missing` **Reveal in tree** (core). none.
- `missing` **Tree row context menu** (core). none.
- `missing` **Drag files into the composer** (core). none: there is no tree to drag from. The composer takes files dropped from outside the app (flow `app.composer.attach`).
- `missing` **Explorer pane beside a file** (core). none.
- `missing` **Breadcrumbs with folder menus** (core). none.
- `partial` **File header toolbar** (core). `file-toolbar` holds the worktree-relative path with the file options on right-click, "Copy path", `N lines · SIZE`, the Markdown rendered/source toggle, word wrap and "Open in EDITOR" at the first line in view (component/file_view.rs; flow `app.file`). Missing: breadcrumbs, the file-type icon, "Add file to chat", the explorer toggle, "Open with", copy contents.
- `missing` **Inline editing with autosave** (core). none.
- `missing` **External change reload** (common). none.
- `done` **Line comments in files** (core). The gutter's "+", a line number, a drag or a Shift-click open the diff's comment box on lines of the viewed file; a saved comment is a card under its line and a `NAME L8` row in the composer that opens the file at the comment, and it is sent with the quoted lines in a block named for the file's extension (quote.rs, review.rs, component/file_view.rs; flows `app.file`, `app.review-comment`). Rendered Markdown takes no comments.
- `missing` **Selection toolbar** (core). none (the transcript has "Reply to this response", transcript.rs).
- `partial` **Open at line** (core). File links in chat and paths in the terminal open the external editor at their line and column (editor.rs; flow `app.editor`). "View in mikage" on a chat file link opens the file viewer scrolled to the link's line, with the line selected (state.rs `open_file`, file_panel.rs `seek`; flow `app.file`). Missing: columns and line ranges in the viewer.
- `missing` **Reading position memory** (niche). none.
- `partial` **Rendered / source toggle** (core). `file-render` ("Show rendered markdown" / "Show markdown source") on Markdown files, source first (component/file_view.rs; flow `app.file`). The choice lasts while the app runs. Missing: the toggle for HTML, SVG, CSV and notebooks, a persisted choice, rendered by default.
- `partial` **Markdown preview** (core). `file-preview` renders a Markdown file as an answer is rendered: headings, lists, tables, quotes, code blocks with copy, links and local images (component/file_view.rs `preview`, transcript.rs `answer`; `--scene file-preview`). Missing: front matter, heading anchors, relative links that open in the viewer, comments on rendered text.
- `missing` **Find in file** (common). none.
- `partial` **Large files** (core). `read-file` reads at most 1 MiB; a longer file shows its start under "Showing the first SHOWN of SIZE." (worktree_path.rs, component/file_view.rs; flows `project.file`, `app.file`). Missing: loading the rest, the plain-text fallback for long lines.
- `missing` **CSV/TSV tables** (common). none.
- `missing` **Images, video, audio, fonts** (common). none.
- `missing` **HTML preview** (common). no webview.
- `missing` **PDF viewer** (common). none (out of scope, see the [roadmap](roadmap.md#out-of-scope)).
- `missing` **Office, notebooks, EPUB, Mermaid, archives, SQLite** (niche). none (out of scope, see the [roadmap](roadmap.md#out-of-scope)).
- `done` **Binary and failure states** (common). A file that is not UTF-8 or holds a NUL reads "No preview for this file"; a failed read shows its error over "Try again"; an empty file reads "This file is empty." (component/file_view.rs, worktree_path.rs; flow `app.file`, `view/tests.rs::file`).
- `missing` **Host files outside the workspace** (common). absolute file links open in the external editor (state.rs), not in an app viewer.
- `partial` **Go to file picker** (core). ⌘P, "Go to file" in the palette and the Thread menu, and "Files" in the panel's launcher open a palette page of the thread's worktree files, name first with the folder beside it, ranked as @ mentions are, at most 50 (action.rs, page.rs, state.rs `entries`, palette.rs; flow `app.file`). Missing: recent files first, file-type icons, a picker without a thread.
- `missing` **Attachment preview** (common). An attached image or video opens the viewer over the window (flows `app.composer.attach`, `app.transcript`) and other files are rows with remove only; no `attachment:` tab in the right panel, with its actions.
- `partial` **Filesystem RPCs** (core). `Files {project, thread}` lists tracked and untracked files (repository.rs `files`; flow `project.files`), and `ReadFile {path, thread}` reads one inside the thread's worktree, refusing `..`, absolute paths and symlinks that leave it, up to 1 MiB (worktree_path.rs; flow `project.file`). No list-entries, search or write.

### Browser preview

- `missing` **Browser surface** (core). no browser; Rune has no webview at the pinned revision (no webview/wry dependency in the rune checkout). Deferred until Rune can host one, see the [roadmap](roadmap.md#deliberately-last).
- `missing` **Availability gating** (common). no browser.
- `missing` **Runtimes: desktop webview vs server-streamed Chromium** (core). no browser.
- `missing` **Server stream and control** (core). no browser.
- `missing` **Toolbar** (core). no browser.
- `missing` **Address bar** (core). no browser.
- `missing` **Search engine** (common). no browser.
- `missing` **Open in system browser** (core). no browser (chat links open via `tx.open_url`, transcript.rs).
- `missing` **More menu** (core). no browser.
- `missing` **Zoom** (common). no browser.
- `missing` **Preview keys** (common). no browser.
- `missing` **Find on page** (common). no browser.
- `missing` **Empty state (new tab page)** (core). no browser.
- `missing` **Unreachable page** (core). no browser.
- `missing` **Device toolbar** (core). no browser.
- `missing` **Appearance per tab** (common). no browser.
- `missing` **Floating preview (mini player)** (core). no browser.
- `missing` **Separate preview window (PiP)** (common). no browser.
- `missing` **Annotations sent to the agent** (core). no browser.
- `missing` **Screenshot and recording** (common). no browser.
- `missing` **Agent-driven browsing** (core). None of mikage's tools (`registry` in crates/mikage-tools/src/lib.rs) drives a browser.
- `missing` **History and favicons** (common). no browser.
- `missing` **Profiles and cookie import** (common). no browser.
- `missing` **Browser settings page** (common). no browser.
- `missing` **Links into the app browser** (core). http(s) links in chat open in the system browser (transcript.rs).
- `missing` **Desktop webview prompts** (niche). no browser.
- `missing` **Preview RPCs** (core). no browser.

### Open in editor

- `partial` **Open-in-editor split button** (core). only in the details card (details.rs); "Open in NAME" plus "Choose editor" that only sets the preference. Missing: editor icons, ⌘O hint, "No installed editors found", the file-viewer variant, "Opened in NAME" announcement.
- `partial` **Supported editors and detection** (core). The reference's editors in its picker order, then Xcode and Finder, detected by their `.app` bundles in `~/Applications`, `/Applications` and the system folders; one table says how each takes a position (`--goto`, `PATH:LINE:COLUMN`, `--line`/`--column` with the worktree, `xed --line`), through the tool inside its bundle and without a shell (crates/mikage-ui/src/editor.rs, jump.rs; flow `app.editor`). Missing: commands found on `PATH`, JetBrains Toolbox bundles with a version in their name, a refresh of the list while the app runs, the error messages.
- `partial` **Preferred editor and Mod+O** (core). the chosen editor is saved by name in `settings.json` (preferences.rs; flow `app.settings`) and used by the palette's "Open in NAME" (action.rs). ⌘O is bound to "Add project" (view.rs, action.rs), so there is no Open Favorite shortcut.
- `partial` **Open at a line and file context menus** (common). `a.rs:12`, `a.rs:12:3` and `file://…#L12C3` become positions, and chat file links open the preferred editor there, else reveal in Finder (location.rs, transcript.rs; flow `app.editor`); a right-click offers Open in EDITOR, View in mikage, Open diff, Reveal in Finder and Copy relative or full path. Missing: Open with, the error messages.
- `missing` **Remote editor links** (niche). the app opens local paths only (editor.rs); a server on another machine would hand it remote paths.

### Project scripts (actions) and dev servers

- `missing` **Project actions control** (core). no named project scripts.
- `missing` **Add/Edit Action dialog** (core). none.
- `missing` **Running a script** (core). none.
- `partial` **Setup and settle scripts** (common). `mikage.toml` `setup = [...]` runs with `sh -c` in each new worktree with `MIKAGE_ROOT`/`MIKAGE_WORKTREE`, before the worktree is ready, failing it on error (flow `worktree.setup`; crates/mikage-orchestration/src/setup_command.rs). Missing: settle scripts, stop-on-settle, async (agent in parallel), running in a visible terminal.
- `partial` **Project file scripts import** (common). `mikage.toml` is mikage's project file but holds only `clone` and `setup` (project_file.rs).
- `missing` **Project actions settings** (common). No project actions, so no settings for them.
- `missing` **Local server discovery** (core). no port scanning.
- `missing` **Servers list** (core). none.
- `missing` **Port forwarding** (common). none; app and server share a machine in every flow today (flow `app.connect`).

### Keybindings and usage

- `partial` **Panel keybindings (defaults)** (core). ⌘B sidebar, ⌘D diff panel, ⌘J terminal, and ⌘D/⇧⌘D/⌘N/⌘W inside the terminal (keys.rs, terminals.rs; tests `view/tests.rs::nav`, `view/tests.rs::keybindings`, `view/tests.rs::terminal`). ⌘P opens "Go to file" (flow `app.file`). Missing: ⇧⌘B, ⌥⌘B, ⌥⌘E, ⌘T, ⌘W (panel), ⇧⌘T, ⇧⌘F, ⌘O (taken by Add project), F6, terminal cycling, and any rebinding with `when` clauses.
- `missing` **Focus areas (F6)** (common). no focus-area cycling.
- `partial` **Usage page** (common). ⌘U, the sidebar footer chart button and `Open usage` open a full-size dialog: `Usage / All providers ▾`, periods Past 24h, 7 days, 30 days and 90 days with their keys, Cost and Tokens (C, T), the total with a row per harness, a daily or hourly chart stacked by harness, totals by token kind and a Model or Day breakdown, `No activity in this window.` when empty (`app.usage`, `--scene usage`). Only harness-reported cost is shown: Codex reports none, so its rows read `Unavailable`, and there are no model prices, cache savings or `API estimate`. Limits (L, the default) shows each harness's latest pools and meters with `N% left`, a pace tick and the time to reset (`--scene usage-limits`). Missing: `Refresh limits` (limits arrive only as agents push them during a turn), reset credits, the environments crumb (one environment per app), the consent dialog and reading agents' own history system-wide, and custom model prices.
- `missing` **Host pressure warning** (common). none.

Settings
--------

Every settings pane, from General to scheduled tasks, webhooks, connections and updates. Spec: [spec/settings.md](spec/settings.md).

### Settings shell

- `partial` **Settings dialog** (core). A modal 40 in from the top and bottom, at most 1280 wide and centred with at least 40 at the sides (80 at 1440 wide), over a scrim with a 240-wide nav, a `Settings / PANE` breadcrumb, a close button, Escape, ⌘, and the sidebar footer button (`app.settings`; `crates/mikage-ui/src/component/settings.rs`, `crates/mikage-ui/src/keys.rs`, `crates/mikage-ui/src/component/sidebar.rs`). Missing: the nav search box, the panes mikage has no feature behind (`crates/mikage-ui/src/pane.rs` has General, Appearance, Keybindings, Providers, Tools, Threads, Worktrees, Archive and About), nav groups, detail pages (Diagnostics, licenses), the close tooltip "Close (Esc)" and the icon rail below 48rem. A URL per pane does not apply (native app). Measured: radius 16, black with an 8% ring; 32-tall 14/500 nav items, selected at 3% white; a 48-tall header.
- `partial` **Settings search** (common). The palette finds settings rows by name, pane or "Settings" and opens the pane (`app.palette`; `crates/mikage-ui/src/state.rs`). Missing: the `/` or ⌘F search box in the settings nav, results in place of the nav, Enter that scrolls to the row, "No settings found".
- `partial` **Scope sentence** (core). Settings → Threads and Worktrees start with a project picker, `threads-scope` and `worktrees-scope`, that turns each change into an override (flows `app.settings`, `app.settings.worktrees`). Missing: the sentence, a scope on the other panes, and environments.
- `missing` **Setting inheritance popover** (core). Values resolve from project, then global, then the default (`settings.configure`), and `Start from remote` reads `Overridden for this project.` or `Inherited from All projects.` (`app.settings.worktrees`); no popover lists the tiers.
- `missing` **Per-row reset** (common). No row knows its default.
- `missing` **Restore device defaults** (common). No reset for `settings.json`.
- `missing` **Managed policy locks** (niche). No policy file or locked rows.
- `partial` **Settings storage** (core). Defaults for new threads and the provider re-check interval are keys in one typed registry (`SettingKey`, `Definition`), stored in the event log as `setting-changed`, validated by `State::apply`, shared by every client and resolved project, then global, then default with the source reported (`settings.configure`, `crates/mikage-protocol/src/settings.rs`, [configuration](configuration.md)); `mikage config` reads and writes them (`cli.config`). Device settings live in `settings.json` under `MIKAGE_CONFIG` and composer drafts in `drafts.json` in the data directory, saved on change and restored at launch (`crates/mikage-ui/src/preferences.rs`, `crates/mikage-ui/src/state.rs`); harness configuration is `harness.NAME.*` keys over the built-ins, secrets in `DATA/secrets.json` (`server.harness-config`). Missing: most of the reference's keys, and the app's shared preferences in the log (configuration C3).

### General

- `done` **Thread notifications** (core). General has the menu with Off (the default), Notifications only, Sound only and Notifications with sound, the reference's copy, and its hints when the system refuses or cannot post notifications (`app.notify`, `app.settings`; `crates/mikage-ui/src/component/settings.rs`, `crates/mikage-ui/src/alert.rs`). Notifications post while the window is unfocused; sounds play either way.
- `missing` **In-app notifications** (common). No toasts; nothing is shown for another thread while the window has focus.
- `partial` **Navigation entries** (common). The sidebar footer has settings, usage (`app.usage`) and the connection dot; pull requests and issues do not exist.
- `missing` **Project grouping** (common). There is one environment per app, so projects never need combining across environments.
- `partial` **Project order** (common). The sidebar orders by recency with pinned threads first (`app.sidebar`). Missing: the Created at and Manual orders and the setting.
- `missing` **Working section** (common). The sidebar has no fold for working threads; the closest is the `Inbox` view with Needs you / Working / Recent lanes (`app.inbox`).
- `partial` **Confirmations** (common). Deleting a thread asks first (`delete-dialog`, `app.sidebar.triage`). Settling is immediate (`app.sidebar.settle`), ⌘W closes a terminal without asking (`crates/mikage-ui/src/component/terminals.rs`), and there is no unpin or archive confirmation.
- `missing` **Show usage consumed** (niche). The limit bars show what is left (`app.usage`); no switch fills them the other way.
- `missing` **Language** (common). All copy is English literals in the view code.
- `missing` **Time format** (common). Stamps use fixed formats (`crates/mikage-ui/src/component/stamp.rs`).

### Appearance and themes

- `done` **Color scheme** (core). System, Light and Dark cards with previews (`crates/mikage-ui/src/component/settings.rs`, `crates/mikage-ui/src/appearance.rs`), saved in `settings.json`, ⌥⇧⌘A opens the palette page with `Current` marked (`crates/mikage-ui/src/keys.rs`; `app.settings`, `app.palette`). The shortcut opens the palette page instead of cycling, a minor difference.
- `partial` **Theme gallery** (core). `Themes` in Settings › Appearance has a card with a preview and swatches for Ink, the default built from `etc/design/tokens.json`, and five more built-in themes derived from a canvas and an accent (`crates/mikage-ui/src/theme/gallery.rs`, `crates/mikage-ui/src/component/themes.rs`, `--scene themes`). Each mode has its own theme, saved in `settings.json` (`app.settings`). Missing: "Create theme" and the card menu (Duplicate, Edit, Export theme file, Remove); a theme of your own is removed by deleting its file.
- `done` **Theme picker from the keyboard** (common). ⌥⌘A or "Change theme" opens a palette page listing every theme with its swatches and `Current`, grouped "For light mode" and "For dark mode" when they differ (`app.palette`, `--scene palette-themes`).
- `missing` **Theme editor** (common). No editor.
- `partial` **Add theme: community search and file import** (common). "Add theme" copies a mikage theme file into `themes` beside `settings.json` (`app.settings`). Missing: community search, VS Code themes, a drop zone and pasted JSON.
- `missing` **Custom CSS** (niche). Rune has no CSS; would map to nothing.
- `missing` **Environment themes** (niche). No server-side theme or `mikage theme` command.
- `missing` **Background image** (niche). No background images or glass surfaces.
- `missing` **Contrast and glass opacity** (niche). Fixed contrast checked by `theme::tests::contrast` (`etc/design/README.md` §13); no glass surfaces.
- `partial` **Layout widths** (common). Sidebar and diff panel widths are set by dragging and saved (`app.sidebar`, `app.inspector`, `crates/mikage-ui/src/preferences.rs`). The chat column is fixed at 644 by design ("One reading column, 644 wide", `etc/design/README.md` §2.1). Missing: "Shared panel width", the Chat width choice (Wide, Full) and HTML preview width.
- `missing` **Thread details items** (common). The details card has a fixed set of rows (`app.details`).
- `missing` **Sidebar thread rows editor** (common). Rows have a fixed layout: project chip, time, title, status word (`app.sidebar`).
- `missing` **Effort display and math** (niche). Reasoning appears only in the picker; no math rendering.
- `missing` **Panel animations** (niche). Motion tokens are fixed (`etc/design/README.md` §11).
- `missing` **Environment identification** (niche). One environment; the footer connection dot shows only connection state.
- `missing` **Composer context** (niche). The composer strip shows run status and harness problems only when relevant (`app.composer.strip`); no always-on context strip.
- `partial` **Typography** (common). Settings → Appearance has `Text size`, 80% to 150%, which scales the whole interface, code and the terminal included, per device (`text_size.rs`; flow `app.zoom`; tests `view/tests.rs::zoom`, `view/tests.rs::settings`). Missing: font families, a separate size for code, prompts and the terminal, font smoothing, and a global word wrap setting (the diff panel has its own wrap toggle).

### Chat

- `missing` **Rich text composer** (common). The composer is plain text.
- `partial` **Send shortcut** (core). "Send shortcut" in General → Composer picks Enter (Shift+Enter or Option+Enter inserts a newline) or ⌘Enter (Enter inserts a newline), saved in `settings.json` (`app.settings`, `app.composer.submit`). Missing: "Mod + Enter for multiline prompts", and a Chat pane to hold it.
- `missing` **Resize image attachments** (niche). The composer always scales large images (`app.composer.attach`); there is no switch that keeps their dimensions.
- `missing` **Show skills in slash menu** (niche). The `/` menu lists the agent's published commands (`harness.commands`); skills are not listed separately.
- `done` **Follow-up behavior** (core). General → Composer has a Steer / Queue setting, Steer by default; while a run is running the send key does what it says and ⌘Enter, or ⇧⌘Enter when ⌘Enter sends, does the opposite (`app.composer.queue`, `app.settings`, `run.queue`, `run.steer`).
- `missing` **Open subagents and side chats in** (common). Task rows open the child thread in the main view only (`app.transcript`); there is no side panel for threads.
- `missing` **Open threads at your last message** (niche). The transcript always opens at the end (`app.transcript`).
- `missing` **Tool calls in chat** (common). Fixed: finished runs fold their steps; edits and failures stay visible (`app.transcript`; design rule "Summary before detail", `etc/design/README.md` §2.3). No Show all / Hide successful / Hide all / Zen choice.
- `missing` **Screen reader announcements** (niche). No live-region announcements or window-title status.

### Diffs & pull requests

- `partial` **Diff display defaults** (common). The diff panel's stacked/split, wrap and whitespace toggles persist in `settings.json` (`crates/mikage-ui/src/preferences.rs`), whitespace is hidden by default and files start collapsed (`app.inspector`). Missing: settings rows for these, the Default diff file state choice, and the Blue & orange diff colours.
- `missing` **Open panels proactively** (niche). The diff panel opens only on request.
- `missing` **Open pull requests in <App>** (niche). No pull request view.

### Keybindings

- `partial` **Keybindings editor** (core). In Settings → Keybindings a row's keycaps are a button that records the next key combination (`Press keys…`, Escape cancels); a conflict names the other command and offers `Replace`; a row menu has `Reset to default` and `Unassign`; `Reset all` restores every default (flow `app.keybindings`, test `view/tests.rs::keybindings`). Reserved and bare keys are refused. Missing: search, adding a second shortcut for a command, the When editor, and a button that opens `keybindings.json`.

### Voice

- `missing` **Transcription** (common). No dictation.
- `missing` **Read aloud** (niche). No speech output.

### Threads

- `missing` **New project defaults** (common). `New project` and `Clone from URL` start at the folder holding the current project, else `~`, and `Open folder…` where the native dialog opens (flow `app.project.open`). No "Add project starts in" setting and no host-folder switch.
- `partial` **Default model and fallback** (core). Settings → Threads sets the default harness and its model and option defaults, for all projects or overridden per project, and the picker's `Set as default` saves the hero's choice (`app.settings`, `app.picker`, `settings.configure`); the hero, CLI, automations and delegated tasks use them. Missing: a fallback model when the default is unavailable.
- `partial` **Default permissions** (core). The agent's `mode` option takes a saved default like any other option, per project too (Settings → Threads, `settings.configure`), within the mode ceiling for delegated tasks (`task.delegate`); each thread can switch it (`picker-mode`, `harness.config`) and approvals are answered per request (`approval.request`). The composer's permission chip shows Supervised / Auto-accept edits / Auto / Full access (`app.composer.permissions`). Missing: Settings → Threads still lists the agent's own mode names.
- `partial` **Default workspace** (core). A new thread always starts at "New worktree"; "Current checkout" is a choice per thread (flow `app.composer.placement`), by design not remembered. Missing: the setting.
- `missing` **Snooze options** (common). The snooze presets are fixed (snooze_choice.rs); no settings for them.
- `missing` **Usage limits** (common). Reported limits are recorded and shown (`run.quota`), and a thread can resume or sleep until the reset (`app.limit`), but there are no settings for them.
- `partial` **Auto-settle** (core). Settings → Threads › Settling has `Settle inactive threads`, on at 7 days, per project too (`thread.settle-inactive`, `app.settings`). Missing: the merged-thread and keep-with-a-PR settings.
- `partial` **Text generation model** (common). `text.harness` picks the harness (`mikage config`) and `Text generation model` on its provider card the model (flows `harness.text`, `app.settings.providers`). Missing: one model picker for both.
- `done` **Suggest next prompt** (niche). The switch in Settings → Threads › Text generation, on by default, per project too (`text.suggestions`, `app.settings`).
- `missing` **Thread title instructions and response streaming** (niche). No setting adds instructions to the title prompt (`thread.title`); output always streams live (`run.stream`).
- `missing` **Compact idle threads** (niche). No compaction control; harnesses compact on their own.

### Agents panes (brief)

- `partial` **Providers** (core). Harnesses are the built-ins plus `harness.NAME.*` settings (label, program, args, env, secrets, enabled, base, text model; `server.harness-config`), probed at startup, on every change, on Refresh and at a re-check interval set in the pane (1, 5, 15 or 60 minutes) with status, version, verdict, account, sign-in methods and model catalog (`harness.probe`); Settings → Providers switches them on and off, edits, resets, removes and adds them, and favourites or hides models (`app.settings.providers`). Agents do the same through `configure_settings` (`mcp.configure_settings`). Missing: account sign-out, custom models and auto-update.
- `partial` **Tools (MCP servers)** (common). Settings → Tools lists `MCP servers` with `Add server`, a switch, edit and remove per server, and the empty state `No MCP servers` (`crates/mikage-ui/src/component/mcp_servers.rs`, `app.settings.tools`, `--scene mcp-servers`); the dialog takes a name, a command with arguments and environment variables or a URL with headers. Missing: the "Found in your agents" import, per-tool approvals and disabled skills.
- `missing` **Browser** (common). No in-app browser.
- `missing` **Devices** (niche). No simulator or emulator support.
- `missing` **SnapShots** (niche). No screen capture for prompts.

### Projects and project settings

- `partial` **Projects list** (core). Projects appear grouped in the sidebar and in the hero project menu (`app.sidebar`, `app.project.open`). Missing: a Projects pane listing each project with path, the import row and Default actions.
- `partial` **Add project** (core). ⌘O and the palette's `Sources` page, not Settings, add a project: `Open folder…` through the native dialog, `New project` (a folder, a repository and its first commit) and `Clone from URL` (flows `app.project.open`, `project.open`, `project.create`, `project.clone`); `No project` scratch threads (`project.scratch`). Missing: the "GitHub repository" clone.
- `missing` **Project page** (core). Projects are named after the repository directory and cannot be renamed, pinned or archived; their defaults are set from the panes with a project picker (`settings.configure`).
- `missing` **Project icon picker** (common). Projects show an automatic monogram chip only.
- `partial` **Remove project** (core). See **Remove project** under Projects.
- `missing` **Project actions (scripts)** (core). Only `mikage.toml` `setup` commands, which run once when a worktree is created (`worktree.setup`, `crates/mikage-orchestration/src/setup_command.rs`). No named actions, top-bar runner, keybindings, preview URL, run-on-settle or stop-on-settle.
- `partial` **<cli>.json project file** (core). `mikage.toml` at the worktree root with `clone = [...]` and `setup = [...]` only, rejecting unknown fields (`crates/mikage-orchestration/src/project_file.rs`, `worktree.setup`); a parse error fails the worktree. Missing: icon path, default workspace, submodules, sparse patterns, ignored repositories, worktree layout commands, scripts, and "Inherited from the repository's file" in settings.
- `missing` **Import actions from <cli>.json** (common). No actions to import into.

### Source control & issues

- `missing` **Repository defaults** (common). No automatic pull or merge.
- `missing` **Version control and hosts** (common). Git is assumed; no detected tools, host sign-in or issue trackers.
- `partial` **Commit and pull request writing** (common). Blank commit messages and PR titles and bodies are generated by the text harness (`worktree.commit`, `worktree.pull-request`). Missing: repository conventions, Conventional Commits, custom instructions, review guides.

### Worktrees and cleanup

- `missing` **Worktree location** (core). Worktrees always go to `DIR/worktrees/THREAD` (crates/mikage-orchestration/src/worktrees.rs).
- `done` **Start new worktrees from remote** (common). Settings → Worktrees › Creation has `Start from remote`, on by default, per project too (`worktree.start-from-remote`, `app.settings.worktrees`).
- `missing` **Worktree submodules** (niche). `git worktree add` does not populate submodules.
- `partial` **Worktree branch naming** (common). `Branch prefix` (`worktree.branch-prefix`, default `mikage`) and a name made from the thread's title (`crates/mikage-protocol/src/branch_prefix.rs`, `worktree.branch-name`). Missing: the mode picker, a semantic prefix chosen by a model, and custom instructions.
- `partial` **Worktree cleanup rules** (core). Settling a thread by hand removes its worktree unless another open thread shares it or it has uncommitted changes, keeping the branch (`thread.close`, `worktree.remove`). Merged, inactive and unchanged rules with project overrides and a keep setting run hourly and on demand (`worktree.cleanup`), set on Settings → Worktrees (`app.settings.worktrees`). Missing: the deleted-threads and settled-after-N-days rules.
- `missing` **Fast worktree checkout** (niche). Plain `git worktree add`.

### Scheduled tasks

- `different` **Scheduled tasks list and empty state** (core). By design (etc/design/README.md §18) the view follows agent-first automations rather than the reference app: the sidebar's `Scheduled` row and the palette's `Open scheduled tasks` open a heading and one line, the prompt box, then with none three template rows under `Recommended` (glyph, title, request, `+`), else `Tasks` with `Active`, `Paused` and `All` pills (`Active` first) over one quiet row per automation the pill keeps (title, schedule in words, next run or `Running now`, a skipped mark and the project; paused rows muted) with `…` on hover. No enable switch and no `New task` (crates/mikage-ui/src/component/automations.rs; flow `app.automations`).
- `different` **Task form** (core). By design (etc/design/README.md §18) an automation is created and changed only through an agent: the hero's composer, with its model picker, permission chip and a project menu that includes `No project`, starts a thread in the chosen project (or none) with the picked harness, model and mode, whose agent sets it up with `create_automation`, passing those options so runs use them, and confirms the schedule; pressing a row opens the automation's thread, the one it was set up in and every run posts in (started anew when it was closed), whose agent changes it with `update_automation` (flows `app.automations`, `mcp.create_automation`, `mcp.update_automation`). There is no form; `mikage automation edit` changes automations from the CLI (flow `cli.automation`).
- `different` **Destination** (core). Every run posts in the automation's own thread, the one it was set up in, which fixes the project and harness; a thread is started for it only when it has none or it was closed (`automation.fire`). There is no new thread per run.
- `different` **Workspace** (core). Runs share the automation's thread and its worktree; a thread the automation starts gets a fresh worktree of the project (`automation.fire`). There is no choice of running in the project's checkout or a chosen branch.
- `partial` **Schedule types** (core). At a time (time and weekdays, saved as cron), once (an RFC 3339 time), every interval (minutes) and raw cron, evaluated in server time (`automation.create`, `automation.fire`). Missing: webhooks and a date and time picker for once.
- `missing` **Gate script** (common). No gate script.
- `different` **Validation** (common). With no form there is nothing to validate in the app; `create_automation` and `update_automation` return a bad schedule's error to the agent, which asks again (`mcp.create_automation`, `automation.create`).
- `different` **Row actions** (core). Following agent-first automations, the row itself opens the automation's thread to change it, and the `…` menu, shown on hover, has Run now, Pause or Resume, and Delete; there is no switch and no Edit (`app.automations`, `automation.manage`). Delete does not ask to confirm.
- `partial` **Run behaviour** (core). A due automation queues its run in its thread, which shows in the sidebar; a run missed while the server was down is skipped with a reason (`automation.fire`). Its history is its thread. Missing: run history on the row.

### Webhooks

- `missing` **Webhook trigger** (core). No HTTP endpoint other than WebSocket and the loopback MCP listener.
- `missing` **Webhook filters** (common). No webhooks.
- `missing` **Webhook age, dedupe and coalescing** (niche). No webhooks.
- `missing` **Webhook signature** (common). No webhooks.
- `missing` **Deliveries log** (common). No webhooks.

### Workflows (Labs)

- `missing` **Workflows** (niche). No workflow engine.

### Connections

- `missing` **Environments** (core). The app talks to one server at `MIKAGE_ADDRESS` (`app.connect`); there is no list of machines, no linking and no renaming.
- `partial` **Sharing & access** (core). Clients authenticate with the bearer token in `DIR/token` (`server.auth`); the WebSocket and MCP are loopback-only (`server.serve`), MCP with per-session tokens (`mcp.listener`, `mcp.credentials`). Missing: the pane (version, network access, MCP URL for outside agents), pairing links, the authorized-clients list and revocation.
- `missing` **Secrets** (niche). No secret providers.

### Maintenance and diagnostics

- `missing` **Provider update checks** (common). Probes record the installed version only (`harness.probe`); ACP adapters launched with `npx -y` fetch their package on start (`server.harness-config`).
- `different` **Continue threads after restarts** (common). After a restart running runs fail with `server restarted` and sessions end, by design (AGENTS.md invariant 5, `server.recover`); queued runs stay queued. mikage does not resume interrupted turns.
- `missing` **Background activity** (niche). Harnesses are probed again every `harness.reprobe` minutes (`harness.probe`); no power policy.
- `done` **Keep awake while agents work** (common). The switch in Settings › General › Maintenance, `agents.keep-awake` (default on), also reached by `mikage config` and `configure_settings` (`server.keep-awake`, `app.settings`).
- `done` **Artifacts and logs retention** (niche). `Delete old logs` in Settings › General › Maintenance, Off or 1 to 3650 days (`logs.delete-old`, 30 at first where the reference starts Off), deletes the logs of sessions that ended that long ago (`server.logs`, `app.settings`). mikage keeps no browser artifacts to delete.
- `partial` **Cleanup now** (niche). Worktree cleanup has Delete now (`app.settings.worktrees`) and `mikage cleanup` (`cli.cleanup`). Old logs go when `serve` starts and once a day, and `mikage cleanup --logs` lists what would go (`server.logs`). Missing: Delete now and a Last run report for logs.
- `partial` **Diagnostics** (common). Per-session agent stderr in `DIR/logs/SESSION.log` and server stderr in `DIR/serve.log` (`server.logs`); failures appear in the banner (`app.errors`). Missing: a Diagnostics page with resource monitor, process table, live logs, recent failures and trace export.

### Labs

- `missing` **Labs warning gate** (common). No Labs pane.
- `missing` **Labs toggles** (niche). No experimental flags.

### About and updates

- `partial` **About** (common). Settings → About shows `Version VERSION` with `Current version of the application.`, the build, links to the documentation, changelog and releases, and the data and config folders with Reveal (component/about.rs; flow `app.settings.about`; `--scene about`). Missing: the mobile app and welcome page rows, the privacy policy and the licenses page.
- `missing` **Update track** (common). No release channels.
- `missing` **Update everything** (core). Nothing updates the app, the server and the provider CLIs in one step. The nearest behaviour: on macOS the app installs its own update from About (`app.update`), replaces a server of a different build that it started with its own, and names which side to update for one it did not start (`app.connect`).
- `missing` **Provider CLI updates** (common). `npx -y` adapters run the latest package; installed CLIs are never updated.

### Archive

- `partial` **Archived threads** (common). Settings › Archive lists archived threads by project with Unarchive and Delete (`app.settings.archive`); settled threads sit on the `Settled N` shelf (`app.sidebar.settle`). Missing: search, and un-settling closed threads (`thread.close`).

### Data import and export

- `missing` **Import projects and their threads** (common). No import of agent history.
- `partial` **Theme export and import** (niche). `Add theme` imports theme files (component/themes.rs; flow `app.settings`). Missing: export, and VS Code or pasted JSON.
- `missing` **Browser cookie import** (niche). No in-app browser.
- `done` **No export of threads or settings** (niche). Everything lives in `DIR` (`mikage.redb`, `token`, `secrets.json`, `logs`); the store migrates older schemas forward on open, in one write transaction (`crates/mikage-storage/src/store.rs`; `server.recover`, `app.connect`). There is no thread export either.

Platform
--------

The server process, transport, CLI, storage, access control, remote access, desktop shell and packaging. Spec: [spec/platform.md](spec/platform.md).

### Server process

- `done` **Single server per data directory** (core). The store holds redb's exclusive lock on `DIR/mikage.redb` while `serve` runs, so a second `serve` on the same data directory fails with ``another mikage server is using `DIR/mikage.redb` `` (f241d3b; flow `server.serve`, `crates/mikage-storage/src/store.rs::lock`). The app attaches to whatever answers on `MIKAGE_ADDRESS`, replaces a server of another build that it started, and shows a notice for one it did not (`app.connect`, crates/mikage-ui/src/backend.rs).
- `done` **Default port and binding** (core). `serve --address` defaults to loopback `127.0.0.1:7271` (src/lib.rs, src/subcommand/serve.rs); `--mcp-address` defaults to `127.0.0.1:0` (src/lib.rs); flow `server.serve`. Differences: any address that is not loopback is refused (crates/mikage-protocol/src/loopback.rs), no env var for the CLI (the app reads `MIKAGE_ADDRESS`, backend.rs), no automatic fallback port (a taken port fails with ``failed to bind``), no `--lan` shorthand (see LAN pairing).
- `partial` **Foreground start opens the browser** (core). mikage has no browser app; the equivalent is "start the server and open the client". The desktop app spawns `mikage serve` when none answers (`app.connect`, backend.rs), and `mikage run` / `thread new` default the repository to the cwd (src/subcommand/run.rs, thread/new.rs). Missing: a `mikage [PATH]` (or `mikage open PATH`) that starts or attaches the server, opens PATH as a project and launches/focuses the desktop app on it; `serve` prints no pairing details.
- `n/a` **One-time bootstrap secrets over a file descriptor** (niche). The app and server share the `0600` token file in the data directory (`server.auth`, crates/mikage-server/src/token.rs); there is no launch secret to hand over.
- `partial` **Server lifecycle stream and heartbeat** (core). `Subscription` reconnects with 1–30 s backoff and resubscribes after the last applied sequence (`server.subscribe`, crates/mikage-client/src/subscription.rs); every connection opens with a `hello` carrying the build fingerprint, pid and version (`server.auth`); the app replaces a server of another build that it started (its pid is in `DATA/serve.pid`), and when another build answers that it did not start, at launch or on reconnect, the banner names which side to update: "The mikage server is an older build than this app. Restart it to connect." or "…a newer build than this app. Update the app to connect." (`app.connect`, `server.subscribe`); the footer shows Connected/Offline (crates/mikage-ui/src/component/sidebar.rs). The server pings every 15 s and the client drops a connection that delivers no frame for 30 s, so a half-open socket after sleep or a network change goes Offline (`server.subscribe`, `app.offline`). Missing: no server-config/lifecycle stream (harness config changes), and the `hello` version is not shown.
- `different` **Continue threads after restarts** (common). AGENTS.md invariant 5: after a restart running runs fail with `server restarted`, approvals expire and sessions end (`server.recover`, orchestrator.rs). Auto-resume would change that invariant; `run.handoff` and `app.retry` cover the manual path.
- `done` **Keep awake while agents work** (common). `serve` runs `caffeinate -i` while a run is running and `agents.keep-awake` is on, in a process group that ends with it (`server.keep-awake`, `Orchestrator::keep_awake`). macOS only.
- `missing` **Background activity profiles** (common). mikage's background work is small: harness probes every `harness.reprobe` minutes (`harness.probe`) and worktree change polling every second (crates/mikage-orchestration/src/timing.rs `poll`). Nothing pauses on idle clients, a locked host or battery.
- `missing` **Host resource pressure notices** (common). No memory/disk/load sampling; nothing in the sidebar.

### Transport: WebSocket RPC and HTTP

- `done` **WebSocket RPC at /ws** (core). One WebSocket per client authenticated by `Authorization: Bearer` on the upgrade (`server.auth`, crates/mikage-server/src/peer.rs), carrying commands, subscribe and shutdown (`server.commands`, `server.subscribe`). No cookie or ticket flow because there are no browser clients; per-method scopes are tracked under Authorization scopes.
- `partial` **Every RPC method** (core). 21 command types plus `subscribe` and `shutdown` (`server.commands`) against 281 methods. Present in kind: orchestration dispatch, diff, files, branches, harnesses. Absent namespaces: server/config, auth and access, projects fs read/write/search, vcs/git, provider install/auth, terminal (mikage runs terminals in the app, crates/mikage-ui/src/pty.rs), preview, device, PRs, issues.
- `partial` **Orchestration commands** (core). Receipted commands exist (`server.receipts`, Invariant 1): create/close/rename/pin/view/mark-unread/archive/snooze/delete/fork thread, send/prompt/cancel, edit/move/steer a queued run and resume a paused queue, resolve, configure, delegate, message, commit, pull, push, switch-branch and create-branch, cancel-worktree, rewind, open-project, create-project, clone-project and cancel-clone, start/end-session. Missing: pin reorder, tags/groups, provider switch, PR/issue link and watch, force-stop, workspace move.
- `partial` **HTTP routes** (core). The WS listener answers only the upgrade; MCP has its own loopback port with `/mcp` (`mcp.listener`, crates/mikage-mcp/src/listener.rs). Most reference routes serve its web app, OAuth, Connect, guests and voice; the ones mikage needs are a pre-auth environment descriptor, a pairing exchange and (later) attachment upload.
- `missing` **Environment descriptor** (common). Identity is only the `hello` (build, pid, version) sent after a successful bearer handshake (peer.rs, `server.auth`); no stable environment id or name.
- `different` **Static web app and dev proxy** (common). AGENTS.md: mikage is a native control plane whose server "serves the desktop app and CLI over a WebSocket"; the browser build runs only against the demo `Remote` (AGENTS.md, `crates/mikage-web`).
- `partial` **Attachment and asset URLs** (common). Attachments are absolute paths on the server's filesystem, checked to exist when queued (crates/mikage-orchestration/src/orchestrator.rs; `run.send`, `app.composer.attach`). Works only when client and server share a disk; no upload, no server-owned `attachments/` directory, no URLs for images in the transcript.

### CLI

- `partial` **Command tree and global flags** (core). clap tree `mikage [--data DIR] {serve, run, thread, mcp-bridge}` with `--help` and `--version` (src/arguments.rs, src/subcommand.rs). Missing: `--completions`, `--log-level`, an env var for `--data` in the CLI (only the app reads `MIKAGE_DATA`, backend.rs), and the access/service/maintenance commands (see below).
- `partial` **Root/start flags** (core). `serve --address --mcp-address` (src/subcommand/serve.rs). Missing: `--lan`, `--log-ws-events`, a positional cwd / auto-create project, port and host env vars. `--no-browser`, `--mode`, `--dev-url`, `--bootstrap-fd` have no meaning for a native client.
- `partial` **Every subcommand with its arguments and flags** (core). Present: `serve`, `run`, `mcp-bridge`, `config {get, list, log, schema, set, unset}`, `project {list, remove}`, `thread {approve, cancel, close, config, list, new, pin, rename, rewind, send, show, unpin, watch}` (src/subcommand/thread.rs, flows `cli.*`). Missing from this area: `pair`, `auth {pairing, session}`, `environment {name, link, list, unlink}`, `mcp url`, `project {add, rename}`, `status`, `up`, `service`, `update`, `install`, `uninstall`, `doctor`, `trace summary`, `open`/`app`. (`workflow`, `theme`, `connect`, `policy`, `feedback`, `triage`, `browser` are out of scope or other areas.)
- `partial` **Thread scripting exit codes** (common). `thread send` queues and returns the run id; `thread watch` streams until runs finish (src/subcommand/thread/watch.rs) but always exits 0. Missing: `send --wait` printing the reply, exit 1 on failed/cancelled, exit 2 when an approval or question waits, `-` for stdin, `thread list` showing `needs input`, `thread send` answering a pending question.
- `missing` **Observed CLI output copy** (common). None of `status`, `pair`, `mcp url`, `service status`, `trace summary`, `environment name` exist.
- `missing` **Shell completions and wizard mode** (niche). No `clap_complete`; no wizard.
- `different` **`BROWSER` shim** (niche). The in-app browser panel it targets is deferred, and its plumbing with it ([roadmap](roadmap.md#out-of-scope)).

### Persistence and migrations

- `done` **Data directory layout** (core). `--data DIR` (default platform data dir + `mikage`, src/arguments.rs) holds `mikage.redb`, `token`, `secrets.json`, `logs/SESSION.log`, `worktrees/ID` (orchestrator.rs), `serve.log` and its last rotation `serve.log.1` (`server.serve`, `server.logs`) and the app's `drafts.json` (`app.composer.draft`) and `attachments/ID` (pasted images and large pastes, `app.composer.attach`). App settings live apart in `MIKAGE_CONFIG` (`app.settings`). Not present: a pid/address file, a CLI env var.
- `done` **Event store with command receipts** (core). One redb file. AGENTS.md Invariant 1; `server.receipts` (orchestrator/tests.rs `receipts`, store.rs `receipt`), `storage.integrity`.
- `done` **Numbered forward migrations** (core). `migrations::MIGRATIONS` (crates/mikage-storage/src/migrations.rs) run in the write transaction that opens the database (store.rs); a newer version is refused with ``database `PATH` has schema version `N`, but this mikage reads up to `M`: upgrade mikage`` and the app banner shows it (`storage.integrity`, `app.connect`); a fixture of the current version's shapes guards them. Not present: a backup before migrating. Not present: progress reporting for long migrations.
- `n/a` **V1 to V2 database migration** (niche). A one-off split of the reference's own database; mikage migrates its one database in place (`storage.integrity`).
- `partial` **Storage cleanup rules** (common). `logs.delete-old` (default 30 days, `off` for never) deletes `logs/SESSION.log` and `logs/SESSION.ts` of sessions that ended that long ago, never a running session's, when `serve` starts and once a day; the last 10 MiB of a `serve.log` over that size move to `serve.log.1` (`server.logs`, `Orchestrator::tidy`). `mikage cleanup --logs` lists what would go (`cli.cleanup`). Missing: Delete now and Last run for logs. The database is not compacted.
- `missing` **Reclaim database space** (common). No redb compaction; no free-page accounting.
- `missing` **`<cli> doctor` repair** (common). No such command.
- `partial` **settings.json hot reload** (common). Server configuration is settings in the log, applied as each change commits (`settings.configure`, `server.harness-config`); the app's `settings.json` is read at launch and a bad file shows ``failed to parse settings `PATH` `` (`app.settings`). Missing: a server settings file, reload on save, running on defaults while invalid.

### Auth, pairing and access control

- `missing` **Pairing page** (core). No pairing: a second device must copy `DIR/token` by hand (`server.auth`), and the app only reads the token from its own data directory (backend.rs). mikage's form would be a native "Connect to a server" screen (address + code, or a pasted `mikage://pair?…` link).
- `missing` **Pairing tokens** (core). None.
- `missing` **Authorization scopes** (core). One bearer token grants every command including `shutdown` (peer.rs, `server.shutdown`).
- `partial` **Sessions** (core). A single static 32-hex token per data directory, mode `0600`, reused forever (crates/mikage-server/src/token.rs). Missing: per-client credentials with label, device, last seen, expiry after 30 idle days, revocation, `auth session issue` for headless clients.
- `missing` **Sharing & access page** (core). Settings has no such pane (crates/mikage-ui/src/pane.rs); the footer tooltip shows only `Connected · 127.0.0.1:7271`.
- `missing` **Authorized clients list** (core). None.
- `missing` **Create pairing link dialog** (core). None.
- `n/a` **Connect device approval** (common). Part of the vendor-hosted relay; mikage is not a service ([roadmap](roadmap.md#out-of-scope)).
- `missing` **Outside agents over OAuth MCP** (common). The MCP listener refuses non-loopback binds and any `Origin` header, and accepts only tokens issued to live sessions (crates/mikage-mcp/src/listener.rs; `mcp.credentials`), so a Claude Code or Codex started outside mikage cannot use its tools. No `mcp url`.
- `missing` **MCP events for bots** (niche). None.
- `different` **Guest links** (niche). Relay-backed sharing, out of scope because mikage is not a service ([roadmap](roadmap.md#out-of-scope)).

### Remote access

- `n/a` **Connect (hosted relay)** (core). Vendor-hosted relay and account service; mikage is not a service ([roadmap](roadmap.md#out-of-scope)).
- `n/a` **Add a machine without signing in on it** (niche). Connect account flow (hosted relay).
- `n/a` **Connect diagnostics** (common). Diagnoses the hosted relay's stages; direct routes are covered by Lifecycle heartbeat and Multiple routes.
- `n/a` **Publish agent activity** (common). Feeds the vendor relay's push and Live Activity service.
- `missing` **LAN pairing** (core). `serve` refuses an address other machines can reach (`server.serve`), because the bearer token would travel over plain `ws://`; the app reads the token from its local data dir, so it cannot hold credentials for a remote host either. The MCP listener stays loopback by design (`mcp.listener`).
- `missing` **Tailscale HTTPS** (common). No TLS on either listener; the client speaks only `ws://`.
- `missing` **`<cli> up` setup** (core). None.
- `missing` **Desktop-managed SSH environments** (common). None; planned as [ideas.md](ideas.md) "Single-binary remotes" (`mikage remote add HOST`, `serve --stdio` over ssh).
- `n/a` **WSL backend** (niche). Windows-only; mikage builds and tests on macOS and Linux (etc/flows.md "Verification layers"; Unix modes in token.rs).
- `different` **Preview tunnel and port forwarding** (common). Exists to load the in-app browser for remote hosts; browser preview is deferred ([roadmap](roadmap.md#out-of-scope)).

### Multiple environments and machines

- `missing` **Environments page (map and list)** (core). The app talks to exactly one server, `MIKAGE_ADDRESS` (backend.rs); State is not keyed by server.
- `missing` **Add Environment (remote link)** (core). None.
- `missing` **Saved environment rows** (core). None.
- `missing` **Multiple routes with failover** (common). None.
- `different` **Load balancing** (niche). Out of scope: one server per machine, with delegation to linked machines for spreading work ([roadmap](roadmap.md#out-of-scope)).
- `missing` **Local environment off (remote-only desktop)** (niche). The app always attaches to or starts a local server (`app.connect`).
- `missing` **Linked environments** (common). None; the orchestrator never talks to another mikage server.
- `missing` **Link several machines** (niche). None.
- `missing` **Read a linked machine's thread** (niche). None.
- `missing` **Continue on another machine (thread handoff)** (common). None; [ideas.md](ideas.md) sketches it as a session bundle plus a push of the thread branch.
- `missing` **Agent delegation to linked machines** (common). `delegate_task` starts child threads only on the local server (`mcp.delegate_task`).

### Desktop shell

- `partial` **Application menu** (core). A native menu bar generated from the action table, so every action is in a menu or explicitly in none, with the palette's labels, shortcuts and availability (`Action::menu`, crates/mikage-ui/src/menu_bar.rs; flow `app.menu`; tests `menu_bar.rs::model`, `tests/ui.rs::menu`), with `Check for updates` in the app menu (`app.settings.about`). Missing: Paste as Text, Speech, and hiding the bar on Windows and Linux until Alt is tapped (Rune decides how it shows there).
- `n/a` **Quit confirmation** (common). Quitting is harmless in mikage: the app starts `serve` in its own process group (backend.rs `process_group(0)`) and agents keep running without a client.
- `done` **No tray icon; dock badge** (common). Badge = threads with a pending approval, cleared at zero (crates/mikage-ui/src/state.rs; `app.notify`). No tray icon, as in the reference.
- `partial` **Single instance and window lifecycle** (core). Closing the window leaves the server and agents running (`app.connect`, which is better than the reference stopping its local server). Missing: a single-instance lock, so a second launch opens a second window and a second `Backend`; links are not forwarded to the first instance. Rune has `open_url::instance`.
- `partial` **Deep links (`<scheme>://`)** (common). The app bundle registers `mikage://` (`CFBundleURLTypes` in Info.plist; `bin/app` gives the development bundle `mikage-dev://`), and macOS hands a link to the running app or starts it: `mikage://threads/ID` opens a thread and `mikage://new?prompt=…&project=NAME` a prefilled new-thread page (mikage-protocol `Link`; state.rs `open_link`; flow `app.links`). Any other link is refused with a notice. Missing: pairing, settings and onboarding links, and a handler on Linux and Windows.
- `partial` **Prompt and thread links** (common). `mikage://new?prompt=…` puts a prompt of up to 8,000 characters in the new-thread composer and never sends it, starts a run, adds a project or changes a setting; `project=NAME` picks a project mikage already has. Hidden characters are removed with a warning, and a draft already there is kept until `Replace draft` (flow `app.links`). Missing: hosted `https://` links and their open-in chooser, the `repo`, `provider`, `model` and `pr` parameters, and thread links pasted as chips.
- `different` **Default browser (macOS)** (niche). Opens links in the in-app browser panel, which is deferred ([roadmap](roadmap.md#out-of-scope)).
- `partial` **Open a folder from the terminal** (common). `mikage thread new --repository DIR` opens the project over the socket and the app shows it live (`cli.thread-new`, `project.open`); ⌘O opens a folder in the app. Folders dropped on the window open as projects too (see **Drop folders to add projects**). Missing: `mikage app PATH` to open and focus it.
- `missing` **Bundled CLI install** (common). `Mikage.app` carries `mikage` beside `mikage-desktop` in `Contents/MacOS` (`bin/package`), and the app starts it as its server (`app.connect`), but nothing installs it as a command or adds it to `PATH`.
- `partial` **Desktop auto-update** (core). The app asks GitHub's releases API for the latest release once a day and on `Check for updates`, and can be told not to; a newer one shows `Update VERSION available.` with `Download`, which opens the release page, and the sidebar's `Update` pill (github.rs; flow `app.settings.about`). A copy installed with Homebrew or Cargo gets the command to run instead (install.rs). On macOS a copy from the disk image has `Update` instead: it downloads the release with progress and `Cancel`, checks it against the signed manifest, and `Restart to update` installs it, after `Restart and stop N running conversations?` when runs are active (upgrade.rs; flow `app.update`; `--scene about-update`, `about-downloading`, `about-ready`, `about-restart`, `about-refused`). Missing: downloading in the background, installing on quit, release notes, the restart countdown, and any of it on Linux.
- `missing` **Update everything button** (core). None. Closest: the app replaces a running server of another build that it started, at launch (`app.connect`).
- `missing` **Update track (Stable/Nightly)** (common). None.
- `n/a` **Custom frontend** (niche). The frontend is a native Rune binary, not web code a dev server could replace.
- `partial` **Startup recovery window** (common). When the spawned server exits the banner shows `mikage server stopped: ` and the last `error:` from `DATA/serve.log`, including the schema-version refusal; other failures name `serve.log` (`app.connect`, backend.rs). Missing: the full server output, Copy details, a releases link and an update check.
- `partial` **System notifications** (core). While unfocused, approvals post "Needs approval: TITLE", root runs post the answer's first line or "Failed: MESSAGE" or "Usage limit reached: MESSAGE", clicks select the thread (crates/mikage-ui/src/alert.rs; state.rs; `app.notify`). Questions post "Input needed: TITLE", Settings picks the mode, with sound or without, and says when permission is denied. Missing: the choice to alert only when a thread needs you.
- `different` **Desktop UI languages** (niche). Out of scope: the copy is one voice in English (etc/design/README.md §3, [roadmap](roadmap.md#out-of-scope)).
- `n/a` **macOS permissions helper** (niche). Serves screen recording and accessibility for browser and device automation, both deferred or out of scope ([roadmap](roadmap.md#out-of-scope)).

### Mobile (brief)

- `missing` **Mobile app** (common). None; planned as [ideas.md](ideas.md) "One UI on every surface" (the same Rune app on iOS/Android) and planned after pairing and scopes ([roadmap milestone 24](roadmap.md#24-several-machines)).
- `n/a` **Push notifications and Live Activities** (common). Needs a vendor-held APNs/FCM sender, i.e. a hosted relay ([roadmap](roadmap.md#out-of-scope)). Local notifications while the app runs come with Mobile app.
- `different` **Home Screen widgets** (niche). Out of scope: they would follow the mobile app ([roadmap](roadmap.md#out-of-scope)).

### MCP tools exposed to agents

- `done` **Per-session MCP server** (core). Streamable HTTP at `http://127.0.0.1:PORT/mcp`, a token per session revoked when it ends, a stdio bridge for agents without HTTP MCP (`mcp.listener`, `mcp.credentials`, `mcp.bridge`, `cli.mcp-bridge`; AGENTS.md invariant 8; crates/mikage-mcp/src/listener.rs, credentials.rs, bridge.rs). Contextual hiding is moot with mikage's small tool set.
- `done` **Deferred tool exposure** (common). `exposure = "proxy"` lists only `cancel_task`, `delegate_task`, `tool_search` (at most 10 results, crates/mikage-mcp/src/registry.rs) and `tool_call` (`mcp.exposure`). Not present: a dynamic mode that adds found tools to the list, and an always-load hint.
- `partial` **Tool access by mode** (core). Each call resolves the caller session's thread and project from its token, and tools act only within the caller's project and task family (crates/mikage-tools/src/lib.rs `descends`; `mcp.send_message`, `mcp.cancel_task`), and settling, snoozing, archiving, deleting or forking a thread it did not start needs full access (`mcp.triage_thread`, `mcp.fork_thread`); a session in a read-only mode cannot commit or open a pull request (`mcp.commit_changes`); failures are tool errors, not protocol errors (lib.rs `failure`). A child started with `delegate_task` runs with at most its parent session's `mode`: the same value when its harness offers it, else the closest lower-ranked mode, else its most restrictive (`task.delegate`, crates/mikage-protocol/src/config_option.rs `ceiling`). `list_projects`, `add_project` and `remove_project` reach every project, not only the caller's, with no approval, but `remove_project` needs a session with full access (`mcp.add_project`, `mcp.remove_project`). `create_automation` and `update_automation` cap an automation's mode at the caller session's (`mcp.create_automation`), and `send_message` refuses a thread with more access than the caller's session (`mcp.send_message`). Missing: the ranking knows only the built-in adapters' mode values.
- `partial` **Every tool with its parameters** (core). 17 tools (`add_project`, `cancel_task`, `commit_changes`, `configure_settings`, `create_automation`, `create_pull_request`, `delegate_task`, `fork_thread`, `list_automations`, `list_projects`, `list_settings`, `list_threads`, `read_thread`, `remove_project`, `send_message`, `triage_thread`, `update_automation`; crates/mikage-tools/src/lib.rs) plus `tool_search`/`tool_call`, against 105. `fork_thread` is the reference's `thread_transfer` `fork` (`mcp.fork_thread`); `merge_back` and `status` are missing. Most missing toolkits belong to other areas (worktrees, PRs, issues, preview, workflows). Platform-relevant gaps: `task_status`, `thread_wait`, `send_to_user`, `request_secret`, `environment_read`, `mcp_servers_read`.
- `partial` **User MCP servers for agents** (common). `mcp.NAME.*` settings (`server.mcp-servers`; the same name rule, a command with arguments and environment or a URL with headers, `enabled`), edited in Settings → Tools and with `mikage config`, secrets and headers in `secrets.json`. Every new session gets the enabled ones beside mikage's own: ACP agents in `session/new` (`crates/mikage-provider-acp/src/acp.rs`; a URL only when the agent advertises HTTP MCP), Pi through its extension (`crates/mikage-provider-pi/src/extension.ts`). Agents cannot change them (`mcp.configure_settings`). Missing: the import from agents' own configs, OAuth, `${NAME}` references, per-project overrides, disabled skills and the MCP gateway.

### Telemetry, privacy and diagnostics

- `n/a` **Product usage telemetry** (core). Vendor analytics to the vendor's ingest host; mikage has no hosted service ([roadmap](roadmap.md#out-of-scope)); the only request the app makes on its own is the release check, which carries nothing about the user (`app.settings.about`).
- `n/a` **Relay connection traces** (niche). Hosted relay tracing.
- `partial` **Diagnostics page** (common). Agent stderr goes to `DIR/logs/SESSION.log` and the app-started server's stderr to `DIR/serve.log` (`server.logs`); `harness.probe` errors appear in the picker. No UI for logs, processes or resources.
- `missing` **Server trace file and `trace summary`** (common). No `tracing` dependency; the server `eprintln!`s errors (crates/mikage-server/src/server.rs).
- `missing` **OpenTelemetry export** (niche). None.
- `n/a` **Agent feedback** (niche). Sends reports to the vendor's team.
- `missing` **Triage helper** (niche). None.
- `missing` **Labs gate** (common). mikage has no experimental features behind toggles, so there is nothing to gate yet.
- `missing` **Open source licenses** (niche). No notices page or generated license list.

### Managed policy

- `different` **Machine-wide managed policy** (niche). Out of scope: a single-user tool on machines its user owns has no fleet to manage ([roadmap](roadmap.md#out-of-scope)).

### Packaging, install, updates and background service

- `missing` **CLI install scripts and npx** (core). No install script and no `npx`. The CLI comes from `cargo install mikage` or from a release archive, which holds `mikage` beside the app (docs/start/install.md, `bin/package`, .github/workflows/release.yaml).
- `partial` **Desktop installers** (core). Each release has a `.dmg` with `Mikage.app` for Apple silicon and Intel, signed ad hoc, and a `.tar.gz` for Linux on aarch64 and x86_64, each with the server and the CLI inside; `brew install terror/tap/mikage` is a cask that installs the `.dmg` and links `mikage`. A release also has an `.app.zip` of the bundle for both Macs and `latest.json`, the signed update manifest that names them (`bin/package`, `bin/manifest`, .github/workflows/release.yaml, docs/start/install.md). Missing: Windows, `.deb`, AppImage, AUR and Nix.
- `missing` **Background service** (core). The server runs only as the app's child process or by hand (`app.connect`, `server.serve`). The app already attaches to a same-build server, so a service fits without UI changes.
- `missing` **OOM protection (Linux)** (niche). None.
- `partial` **Self-update** (core). The app says when a release is newer and how to get it for the way this copy was installed. On macOS a copy from the disk image installs it from About: it downloads the release's `.app.zip`, accepts it only if `latest.json` is signed by a key built into the app and names its size and SHA-256, swaps the bundle and restarts, and puts the old copy back if the new one does not open (`app.update`, upgrade.rs, public_key.rs). A Homebrew or Cargo copy shows the command to run, and Linux gets `Download`, which opens the release page (`app.settings.about`). Missing: Linux, updating without being asked, and the CLI updating itself. Releases are still signed ad hoc (`bin/package`), so macOS's own check of the developer needs Developer ID signing and notarization.
- `partial` **Provider CLI updates** (common). `claude-code` and `codex` run through `npx -y @agentclientprotocol/…` adapters (`server.harness-config`), and probes record each agent's version (`harness.probe`). No check against the latest release, no Update now / Update all, no automatic updates.
- `partial` **Settings scope selector** (common). Threads and Worktrees settings have a project picker (`app.settings`, `app.settings.worktrees`); there are no environments to scope.
- `partial` **About page** (common). Settings → About: the version and build, the update check, links and folders (`app.settings.about`). Missing: the mobile app and welcome page rows, Legal, the update track and the CLI command row.
