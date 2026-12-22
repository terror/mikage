# Panels

Reference app v0.1.17 (7d83e0cad9), specified 2026-12-20. Screenshots: ~/tmp/mikage-parity/spec/panels/

## Right panel framework

- **Right panel and surfaces** [core] — Each thread has a right panel that holds tabs ("surfaces"). Kinds: diff, files (explorer), file (one file or chat attachment), preview (browser tab), terminal (splittable), device, pull-request, pull-requests ("Linked items"), subagents, issue, thread (side chat or subagent), linked-thread ("Thread on <label>"), workflow-run. One tab per thread for diff, files, pull-requests, subagents and the device picker; many for browser (`browser:<tabId>`), terminal (`terminal:<id>`), file (`file:<relPath>`), attachment, pull-request, issue, device, thread. State per thread: isOpen, activeSurfaceId, surfaces[], maximized, dismissed device tabs, proactive markers. Persisted in localStorage `<app>:right-panel-state:v2` (schema 17, migrated); unknown kinds dropped on load.
  - Driven: yes (06-diff-panel.png, 36-right-panel-terminal.png)
  - Source: apps/web/src/rightPanelStore.ts, apps/web/src/components/chat/RightPanelSurfaceContent.tsx

- **Header panel toggles** [core] — Three icon buttons at the top right of the chat header: "Toggle thread details panel" (⇧⌘B), "Toggle terminal drawer" (⌘J; disabled with tooltip "Terminal drawer is unavailable" without a project), "Toggle right panel" (tooltip "Toggle right panel (⌥⌘B)"; "Right panel is unavailable" without a project). With the panel open, a "Maximize panel" button (⌥⌘E) appears and the details toggle moves beside the chat header.
  - Driven: yes (00-home.png, 40-open-a-surface-launcher.png)
  - Source: apps/web/src/components/chat/PanelLayoutControls.tsx

- **Toggle right panel** [core] — Command `rightPanel.toggle` `mod+alt+b` ("Right Panel: Toggle"). Opening docks any floating preview back into the panel and focuses an active panel terminal. Closing turns maximize off and, with "Auto-show floating preview" on (default), keeps the active browser or device floating over the chat. Mouse-clicking the toggle while focus is inside the panel returns focus to the chat.
  - Driven: yes (40-open-a-surface-launcher.png)
  - Source: apps/web/src/components/chat/useRightPanelActions.ts, apps/web/src/shortcuts/rightPanelShortcuts.ts

- **"Open a surface" launcher** [core] — Empty open panel shows heading "Open a surface" with rows and letter keys: "Browser" B (split chevron "Open browser in a profile"), "Terminal" T, "Files" F, "Diff" D, "Pull request" P, "Linked items" L, "Device" M ("Watch an iOS Simulator or Android Emulator."), "Subagents" A ("Watch and open subagents running for this thread."), "Side chat" S ("Ask a side question while this thread keeps working."). Disabled rows explain why: "Only available in the desktop app.", "Available when a project is open.", "Available for Git repositories.", "No pull request on this branch yet.", "No linked items available.", "Available from a thread.", "No subagents in this thread yet.", "Available after the first message.". Arrow keys move and wrap, Enter activates; bare letter keys work while the panel is open and nothing editable or popup has focus (physical key on non-Latin layouts).
  - Driven: yes (40-open-a-surface-launcher.png)
  - Source: apps/web/src/components/RightPanelTabs.tsx

- **Add surface "+" menu** [core] — "+" at the end of the tab strip, aria "Add panel surface", tooltip "Add panel surface (⌘T)". Same rows and letters as the launcher (Browser opens a profile submenu when several profiles exist). Command `rightPanel.new` `mod+t` when the panel is open and no terminal has focus.
  - Driven: yes (12-add-panel-surface-menu.png)
  - Source: apps/web/src/components/RightPanelTabs.tsx, packages/shared/src/keybindings.ts

- **Tab strip** [core] — Labelled "Workspace panel: <active title>". Titles: "Diff", "Files", file name (italic while a preview tab), page title or host for browser ("Browser" when idle; observed "Demo Server"), "Terminal N" (active pane label), "Linked items", "Subagents", device name, thread title. Side chat/subagent tabs carry a status dot and accessible suffix ("needs approval", "needs input", "running"). Each tab has a close button "Close <title>" (hover). Browser tabs playing audio show "Mute <title>"/"Unmute <title>". Overflow adds "Scroll tabs left"/"Scroll tabs right"; vertical wheel scrolls sideways; the active tab scrolls into view.
  - Driven: yes (27-browser-page.png, 36-right-panel-terminal.png)
  - Source: apps/web/src/components/RightPanelTabs.tsx

- **Tab selection and reorder** [common] — Click activates (browser tab becomes active preview; terminal tab focuses its pane). Shift+click selects a range; Escape clears. Drag reorders horizontally after 6px; dragging a selected tab moves the whole selection. Middle-click closes.
  - Driven: no (single clicks only)
  - Source: apps/web/src/components/RightPanelTabs.tsx, apps/web/src/rightPanelStore.ts

- **Tab context menu** [core] — Items by kind: "Open in main view" (thread tabs), "Keep open" (preview file tabs), "Rename" (device tabs), "Copy path" (file tabs), "Duplicate" and "Mute tab"/"Unmute tab" (browser), then "Close" (or "Close selected tabs"), "Close others" (disabled with ≤1 tab), "Close to the right" (disabled on the last tab), "Close all". Copy-path failure toast "Failed to copy path" / "An error occurred.".
  - Driven: yes (38-tab-context-menu.png)
  - Source: apps/web/src/components/RightPanelTabs.tsx

- **Closing tabs** [core] — Closing a browser tab ends its preview session; closing a terminal tab closes its sessions after confirmation (`Close terminal "Terminal 4"?` / "This stops the running process and clears its history." / "Cancel" "Confirm"; several: "Close N terminals?"). Closing a browser the agent is driving asks "Close browser while the agent is using it?" / "The agent is actively controlling this browser. Closing it may interrupt the current browser action.". Unused side chats are deleted on close. After closing the active tab its left neighbour activates; closing the last tab hides the panel.
  - Driven: yes (39-close-terminal-confirm.png; after "Close all" the panel hid)
  - Source: apps/web/src/hooks/useRightPanelSurfaceClose.ts, apps/web/src/lib/terminalCloseConfirm.ts

- **Close active tab (Mod+W)** [core] — `rightPanel.close` `mod+w` when `!terminalFocus` ("Right Panel: Close"): closes the selection or the active tab; ignores key repeat. With a terminal focused, `mod+w` is `terminal.close`.
  - Driven: no
  - Source: apps/web/src/components/ChatView.tsx

- **Reopen closed tab** [common] — `view.reopenClosed` `mod+shift+t` ("Reopen Closed Tab"). History of 20 entries, newest first, deduplicated, in localStorage `<app>:closed-views:v2`; terminals are not recorded; browser entries keep URL, viewport, profile, zoom and colour scheme (incognito kept in memory only). Reopening navigates to the owning thread or page. Failure toast "Could not reopen view".
  - Driven: no
  - Source: apps/web/src/closedViewStore.ts, apps/web/src/reopenClosedView.ts, apps/web/src/components/ReopenClosedViewShortcut.tsx

- **Maximize panel** [common] — `rightPanel.toggleMaximized` `mod+alt+e`. Button "Maximize panel" / "Restore panel size" (tooltips with shortcut). Maximized, the panel fills the area up to the sidebar; the chat is hidden and the resize handle is hidden. Using it with the panel closed opens it maximized. Never in sheet layout.
  - Driven: yes (35-right-panel-maximized.png)
  - Source: apps/web/src/components/chat/PanelLayoutControls.tsx, apps/web/src/components/preview/PreviewPanelShell.tsx

- **Panel width and resizing** [core] — Left-edge handle (role separator; 4px hit area, 8px on touch, 1px line on hover). Default width 540px, minimum 360px, maximum max(360, min(70% of window, row width − 360)) so the chat keeps 360px. Width saved on drag end in localStorage `<app>:preview-panel-width:<threadKey>`, or one key `<app>:preview-panel-width` when setting "Use the same right panel width in every thread" (`sharedPanelWidth`, default off) is on. Panels sharing a key follow each other across browser tabs.
  - Driven: no (handle present; not dragged)
  - Source: apps/web/src/hooks/usePreviewPanelInlineSize.ts, apps/web/src/components/preview/RightPanelResizeHandle.tsx

- **Sheet layout on narrow windows** [core] — At window width ≤980px the panel becomes a sheet sliding from the right: width min(42vw, 28rem), at least 320px; at ≤760px min(88vw, 24rem). Hidden title "Workspace panel", no close button; outside press or Escape closes. Stays mounted while closed.
  - Driven: no (test viewport fixed at 1280px)
  - Source: apps/web/src/rightPanelLayout.ts, apps/web/src/components/RightPanelSheet.tsx, apps/web/src/hooks/useRightPanelSheetLayout.ts

- **Panel animations setting** [common] — `panelAnimationDurationMs` default 0 (off), range 0–400ms; settings slider "Panel animation duration" with "<n> ms" readout and live preview ("Set how fast panels open and close."). Off under reduced motion. Applies to the right panel, sheet and terminal drawer.
  - Driven: no
  - Source: apps/web/src/panelAnimations.ts, apps/web/src/components/settings/AppearanceSettingsPanel.tsx

- **Proactive panels** [common] — Setting `proactivePanelsEnabled` (default off): opens active subagents or linked PRs first, otherwise Changes after edits to ≥3 files or ≥50 lines. Each offer once per key; user choices win; not in sheet layout or side-chat panes. Agent-revealed tabs activate without stealing keyboard focus.
  - Driven: no
  - Source: apps/web/src/hooks/useProactivePanels.ts, apps/web/src/rightPanelStore.ts

- **Device surface** [niche] — "Device" (M) opens the device picker; without setup it opens the dialog "Set up devices" / "Review what runs on this environment before using simulators and emulators." with steps "Device hub", "Simulators", "Agent access", switch "Enable device hub" ("Enable this environment to open simulators and emulators, whether they run here or on a remote device host."), "Cancel" / "Continue". Device tabs can be renamed ("Device tab name").
  - Driven: yes (41-device-surface.png)
  - Source: apps/web/src/components/device/DeviceSetup.tsx, apps/web/src/components/device/DevicePanel.tsx

- **Pull request, linked items, issue, subagent and side chat surfaces** [common] — One tab per PR (detail sub-tab remembered per tab), "Linked items" lists the thread's PRs, issue tabs per tracker key, side chats and subagents open as thread tabs (setting `sideThreadOpenTarget` "panel" default or "main"). Old servers show "Pull requests unavailable" / "Update this environment's server to browse pull requests." (same for issues). Covered in other areas of the spec.
  - Driven: no (menu items disabled for the draft)
  - Source: apps/web/src/rightPanelStore.ts, apps/web/src/components/chat/RightPanelSurfaceContent.tsx

## Thread details card (right/details panel)

- **Thread details card** [core] — A rounded card titled "Thread details" (region label) that holds every per-thread detail block. One card per thread. By default it floats docked at the top right of the chat canvas ("inline") and is open. When the canvas is too narrow or short it becomes a popover anchored to the header toggle instead. Not rendered in embedded chat views. Sections inside are the regions "Workspace" and "Version Control" (headings hidden), then ungrouped blocks.
  - Driven: yes (02-details-card.png, 04-details-all-cards.png)
  - Source: apps/web/src/components/chat/ThreadDetailsCard.tsx, apps/web/src/components/chat/ThreadDetailsPanel.tsx, apps/web/src/components/chat/threadDetailsCardLayout.ts

- **Inline placement geometry** [core] — Card width is the CSS variable `--thread-details-panel-width: 17.5rem` (scales with UI font size). Gap to the canvas edges is 12px. Inline is used only if the narrowest chat width minus card width, 12px gap, 32px clearance and 48px lane padding still leaves 640px of chat (max chat width 768px). Height is container height minus top offset minus 12px; capped above a floating preview mini player in the same column. Under 160px it falls back to popover. The chat lane shifts left to stay 32px clear of the card. With the thread find bar open, the card's top animates down over 150ms ease-out (no animation with reduced motion). z-index 20.
  - Driven: yes (02-details-card.png)
  - Source: apps/web/src/components/chat/threadDetailsCardLayout.ts, apps/web/src/components/chat/chatCanvasLayout.ts

- **Popover placement** [core] — When inline does not fit, the card opens as a popover under the header toggle (align end, side bottom, never flips). Max height `min(100dvh − 6.5rem, available − 1rem)`. Closes on outside press or focus-out, except into the thread find bar. Escape during a block drag cancels the drag, not the popover. If the layout becomes inline while the popover is open, the card stays open inline.
  - Driven: no (viewport never narrow enough in the test browser)
  - Source: apps/web/src/components/chat/ThreadDetailsCard.tsx

- **Toggle thread details** [core] — Header button with a square-menu icon, aria-label "Toggle thread details panel", tooltip "Toggle thread details (⇧⌘B)" ("Toggle thread details" when unbound). Command `threadPanel.toggle`, default `mod+shift+b` when `!terminalFocus`; keybinding label "Thread Panel: Toggle". Opening focuses the card; closing with focus inside returns focus to the content. When the right panel is open, the toggle moves next to the chat header and shows aria-expanded.
  - Driven: yes (00-home.png shows the three header toggles)
  - Source: apps/web/src/components/chat/PanelLayoutControls.tsx, apps/web/src/components/chat/useRightPanelActions.ts, packages/shared/src/keybindings.ts

- **Per-thread open state** [common] — Stored per thread as `{inlineOpen, popoverOpen}`, default `{inlineOpen: true, popoverOpen: false}`; only non-default entries are kept. Persisted in localStorage `<app>:right-panel-state:v2`; on reload only `inlineOpen: false` survives, popovers never reopen. Opening some right-panel surfaces closes the popover.
  - Driven: no
  - Source: apps/web/src/rightPanelStore.ts

- **Responsive density** [common] — The card measures its content at three densities and uses the first that fits: full (everything); compact (hides Environment and Workspace rows, Servers, Automations, Lineage/Side chats; Git actions compact; Tasks one line); essential (also hides Open in editor and Repositories). Scrolling lists (PRs, issues, lineage, side chats, automations, servers, repositories, tasks) do not count toward the height decision. Popover available height is container height − 52px. Exposed as `data-density`.
  - Driven: no
  - Source: apps/web/src/components/chat/ThreadDetailsCard.tsx, apps/web/src/components/chat/threadDetailsCardLayout.ts

- **Item visibility (16 items)** [core] — Ids, labels and defaults: environment "Environment" on; workspace "Local checkout or worktree" on; openIn "Open in editor" on; scripts "Project scripts" on; branch "Branch and pull request" on; gitActions "Git actions" off; repositories "Repositories" on; changes "Changes" on; servers "Servers" on; automations "Automations" on; lineage "Lineage" on; sideChats "Side chats" on; tasks "Agent tasks" off; usage "Usage limits" off; context "Context window" off; machineLoad "Machine load" off. Settings keys `threadDetailsItems` (record, default {}), `threadDetailsOrder` (string[], default []); only non-defaults stored. Ids are persisted and never renamed.
  - Driven: yes (03-details-context-menu.png, 04-details-all-cards.png)
  - Source: apps/web/src/components/chat/threadDetailsItems.ts, packages/contracts/src/settings.ts

- **"Show in thread details" menu** [core] — Right-click anywhere on the card opens a menu at the pointer: group label "Show in thread details", one checkbox per item (labels above), separator, "Reset to default" (disabled when visibility and order are default; resets items, order and the retired `threadDetailsUsageEnabled` flag). Native menus are kept for inputs, textareas, contenteditable, links and text selections. If every block is hidden or empty, the card shows one ghost row "Choose what to show" (sliders icon) that opens the same menu.
  - Driven: yes (03-details-context-menu.png)
  - Source: apps/web/src/components/chat/ThreadDetailsItemsMenu.tsx, apps/web/src/components/chat/ThreadDetailsPanel.tsx

- **Drag to reorder blocks** [common] — 14 movable blocks, default order: environment, workspace, openIn, scripts (group Workspace); branch, git, repositories (group Version Control); servers, automations, relationships, tasks, usage, context, machineLoad. Each block has a grip in its left gutter (10×32px, visible on hover or focus, hidden on touch), aria-label "Move <name>" (e.g. "Move Environment", "Move Open in editor"). Pointer drag starts after 4px; keyboard drag supported; vertical axis only. A 2px primary drop line marks the target; the dragged block is 40% opacity with an overlay. Order equal to default saves as []. Screen-reader instructions: "To pick up a block, press Space or Enter. Use the arrow keys to move it, Space or Enter to drop it, and Escape to cancel." Announcements: "Picked up X.", "X is over Y.", "Dropped X at Y.", "Put X back.", "X is back in its place."
  - Driven: yes (grip buttons seen in snapshot; drag not performed)
  - Source: apps/web/src/components/chat/ThreadDetailsBlocks.tsx, apps/web/src/components/chat/threadDetailsItems.ts

- **Card rows and sections styling** [niche] — Rows 32px tall, 13px medium text; hover fill black 3.5% (white 8% dark). Split controls (primary action plus 32px chevron) show a hairline divider only on hover or open. Touch targets min 32px; press scales to 0.97; disabled 64% opacity. Sections have a muted heading with optional actions; empty sections collapse; 1px dividers appear only between units with content. Shared "Show N more" / "Show less" toggles.
  - Driven: yes (04-details-all-cards.png)
  - Source: apps/web/src/components/chat/ThreadDetailsControl.tsx, apps/web/src/components/chat/ThreadDetailsSection.tsx, apps/web/src/components/chat/threadDetailsPanelStyles.ts

- **Thread details settings row** [common] — Settings > Appearance row "Thread details", description "Choose what the thread details card shows. On the card, right-click for this list or drag an item to move it." Button "<n> of 16 on" opens the same menu; a reset button "Reset thread details to default" appears when not default.
  - Driven: no
  - Source: apps/web/src/components/settings/ThreadDetailsItemsRow.tsx

- **Environment row ("Run on")** [core] — Full density only. Shows the machine icon and name (e.g. "<machine name>"), aria-label "Run context: <label>". Menu group "Run on": optional "Auto balance" radio (drafts with load balancing), one radio per environment with a pin button (pinned first, `thread.pin` mod+shift+p), submenu "Add to another machine". Read-only when the environment is locked or there is one choice. When the workspace row is hidden, a small workspace badge sits on the machine icon (tooltip "<machine> · <workspace>"). Shortcut `composer.host` mod+shift+h. Right-click (desktop) offers "Copy full path"; errors "Failed to copy path".
  - Driven: yes (02-details-card.png)
  - Source: apps/web/src/components/BranchToolbar.tsx, apps/web/src/components/BranchToolbarEnvironmentSelector.tsx

- **Checkout / worktree row** [core] — Full density only. Labels "Current checkout", "Current worktree", "New worktree", worktree folder name, "Worktree", "Local checkout"; folder icons differ for new worktree, existing worktree, local checkout. Menu group "Workspace": local option, "New worktree", "Previous worktree (<branch>)". Locked once a started thread has a worktree. With several models selected it reads "New worktree" with tooltip "Each model starts in its own worktree."; otherwise the tooltip is the full path. Shortcut `composer.workspace` mod+shift+x.
  - Driven: yes (02-details-card.png, "Current checkout")
  - Source: apps/web/src/components/BranchToolbar.tsx, apps/web/src/components/BranchToolbar.logic.ts

- **Open in editor row** [core] — Split control: primary "Open in <Editor>" (e.g. "Open in Zed") with the editor icon, or "Open in editor" with no preference; chevron "Choose editor" lists installed editors (preferred one shows ⌘O). Choosing from the chevron only sets the preference. Empty/disabled copy: "No installed editors found", "No SSH route to <env>" / "No SSH route to this machine", "Open from a computer to edit on <env>", hint "Opens over SSH. Needs your key on <env>". Announces "Opened in <Editor>". Hidden at essential density. See also "Open in editor" section.
  - Driven: yes (02-details-card.png)
  - Source: apps/web/src/components/chat/OpenInPicker.tsx, apps/web/src/editorPreferences.ts

- **Project scripts row** [core] — With no scripts: "+ Add project script" row (tooltip "Add project script"). With a primary script (last run, else default): split row with icon and name; run tooltip "Run <name>" (without terminal permission: "Pair this client again with permission to run terminal commands."); chevron "Script actions" lists scripts with their shortcut and a gear "Edit <name>", a group "From <cli>.json" of importable project-file scripts (download icon, aria "Import"), and "Add project script". With only importable scripts: a wrench "Actions" row, chevron "Choose project action". Toasts "Failed to import <name>.", "Failed to import action.". Each script gets command `script.<id>.run`. See also "Dev servers and project scripts".
  - Driven: yes (02-details-card.png)
  - Source: apps/web/src/components/ProjectScriptsControl.tsx, apps/web/src/hooks/use<App>ProjectFileScripts.ts

- **Branch row** [core] — Only when git is offered and the folder is a repository (never for "No project" scratch threads). Select row with branch icon and label ("main", "Select ref", "From <branch>", "From <branch> (remote)"), aria-label "Branch: <label>". Combobox search "Search refs..."; states "Loading refs...", "No refs found.", "Loading more refs...", "Showing X of Y refs"; ref badges current/worktree/remote/default; "Create new ref "<name>""; "Checkout pull request" when the query is a PR reference; for worktree bases a footer switch "Start from remote". Right-click "Copy branch name". Errors "Failed to switch ref.", "Failed to create and switch ref.", "Stop the current turn to switch worktrees.".
  - Driven: yes (02-details-card.png)
  - Source: apps/web/src/components/BranchToolbarBranchSelector.tsx, apps/web/src/components/BranchPicker.tsx

- **Linked pull request rows** [core] — Under the branch row: "#<n>: <title>" with a state icon; aria "Pull request #n, <state>: <title>" (Merge request / Change request on other hosts). Rich tooltip: title, state, "base ← head", checks summary, "Merge conflicts with <base>", file count and diff stat, change breakdown. Click opens the PR detail panel; modifier or middle click opens the host page. Trailing quick action by priority: conflicting "Resolve" ("Preparing..."), draft "Ready" ("Marking..."), failing "Fix" ("Preparing fix"), mergeable "Merge" (confirm "Merge pull request?" / "This merges #n using <method>." / "Cancel" "Merge"; "Merging..."). Watch eye "Stop watching #n" with tooltip "Watching: the agent wakes when checks finish, someone comments, or the branch conflicts. Click to stop." Details refresh every 10 min; checks every 45s while pending, else 60s. Extra linked PRs behind "Show N more"/"Show less", persisted in localStorage `<app>:thread-details-expanded:v1:<threadKey>:pullRequests`.
  - Driven: no (no PR-linked thread available)
  - Source: apps/web/src/components/chat/ThreadDetailsPrRow.tsx, apps/web/src/components/chat/ThreadDetailsPrRows.tsx, apps/web/src/threadDetailsExpandedStore.ts

- **Linked issue rows** [common] — Row: state glyph, title; second line with key, tracker icon, up to 3 assignee avatars then "+N" (tooltip "Assignees: <names>"), comment count. Hover card with author, tracker, scope, updated time. aria "Issue <key>: <title>". Click opens the issue in the right panel when supported, else the browser. First issue shown, rest behind "Show N more" (persisted suffix `:issues`). Shown even when the folder is not a repository.
  - Driven: no
  - Source: apps/web/src/components/chat/ThreadDetailsIssueRows.tsx

- **Git actions row** [common] — Off by default. Split row: quick action ("Commit", "Push", "Create PR" etc.) plus chevron "Git action options". Disabled reasons in a hover popover ("This action is currently unavailable.", "Behind upstream. Pull/rebase first.", detached HEAD). While running, a progress row with "Cancel". "Initialize Git" ("Initializing...") for non-repo folders. Hidden in compact density unless running. Fresh drafts hide commit/push until there is work.
  - Driven: yes (04-details-all-cards.png shows "Commit")
  - Source: apps/web/src/components/GitActionsControl.tsx

- **Changes row** [core] — File-diff icon, "Changes", base label ("Uncommitted" or "vs <baseRef>"), then "+<insertions>" (green when > 0) and "−<deletions>" (red when > 0); aria "Changes Uncommitted 6 additions, 5 deletions". Tooltip shows a change breakdown when there are changes. Click opens the Diff surface with the remembered default scope. Data from `review.getDiffPreview` (metadata only, branch range, honours ignore-whitespace). Only for repositories.
  - Driven: yes (02-details-card.png; click opened 06-diff-panel.png)
  - Source: apps/web/src/components/GitActionsControl.tsx, apps/web/src/components/chat/ThreadDetailsPanel.tsx

- **Repositories section** [common] — For multi-repo threads: tracked repositories the thread changed, user-pinned ones, or task-folder worktrees. Row: chevron, name, branch (or "Not a Git repository" / "Detached HEAD"), "#n" PR, +/− totals; one expanded at a time, holding that repo's Git actions and "Remove from this thread". First 4 visible, "Show N more"/"Show fewer". Empty copy "Repositories appear here once this thread changes them." / "This thread has no repository worktrees yet.". "+ Other repositories..." menu ("Loading repositories...", "No other repositories"); adding a worktree shows "Adding a worktree of <name>..." and toast "Could not add <name>".
  - Driven: no (single-repo project)
  - Source: apps/web/src/components/chat/ThreadRepositorySections.tsx, apps/web/src/threadRepositoryPinsStore.ts

- **Servers section** [common] — Heading "Servers". Lists dev servers started by this thread's terminals or agent (hidden when none; full density; not drafts). Row: globe icon, "localhost:<port>", meta "Forwarded to :<local> · Agent|Terminal · <process>". Tooltip "Open in the browser panel. ⌘-click (Ctrl-click) for your browser." Click opens the in-app browser; modifier/middle click opens the system browser (forwarding first if remote). Hover actions: forward toggle ("Forward localhost:<port> to this machine" / "Stop forwarding localhost:<port>"; tooltips "Forward to this machine, for any app here" / "Forwarded to localhost:<n> on this machine. Click to stop."), stop button "Stop localhost:<port>" (tooltip "Stop server"). 4 per page, "Show N more" adds 4. Errors: "Could not forward port <n>", "Unable to open in browser", "Unable to open preview", "Could not stop server".
  - Driven: no (servers started outside a thread terminal were not listed for the draft)
  - Source: apps/web/src/components/chat/ThreadServersPanel.tsx

- **Automations section** [common] — Heading "Automations" with a settings icon "Manage scheduled tasks" (opens /settings/scheduled-tasks). Lists scheduled tasks bound to the thread: calendar-clock icon with status dot (running sky, queued amber, succeeded emerald, failed red), title, schedule line "<schedule> · next <relative>" or "· paused". Actions: edit "Edit <title>" (tooltip "Edit automation"), run "Run <title> now" (tooltip "Run now", hidden for webhook tasks), switch "Pause <title>" / "Resume <title>". Errors "Could not load automations: <err>", "Could not update automation", "Could not run automation".
  - Driven: no
  - Source: apps/web/src/components/chat/ThreadAutomationsPanel.tsx

- **Lineage and Side chats sections** [common] — Headings "Lineage" / "Lineage · N running" and "Side chats" / "Side chats · N running". Rows for parent, forks, subagents, transfers and side chats with status labels (Starting, Running, Queued, Waiting, Done, Failed, Stopped, Reverted, Consumed, Superseded, Idle) and elapsed time. Collapsible "Previous agents" with "N failed". 6 rows then "Show 12 more". Actions: "Open subagents in panel" / "Close right panel", "More thread actions" > "Disconnect agent session", "Merge back to <parent>", "Stop subagent", "Stop entire workflow". Click opens beside the thread or in its place; context menu "Open in side panel" / "Open in main view".
  - Driven: no (no lineage in test threads)
  - Source: apps/web/src/components/chat/ThreadRelationshipsControl.tsx, apps/web/src/components/chat/ThreadLineageWorkflowRow.tsx

- **Agent tasks block** [niche] — Off by default. Shows the agent's latest plan. Heading "Tasks" with count "done/total" (green when complete); aria "Expand tasks, X of Y completed" / "Collapse tasks, …". Collapsed shows the current step or "All done"; expanded lists steps with check / dot-circle / circle icons and durations, max height 12rem. Compact density: one line "Tasks <step> d/t".
  - Driven: no (enabled, but the draft has no plan)
  - Source: apps/web/src/components/chat/ThreadDetailsTasks.tsx

- **Usage limits block** [common] — Off by default. One collapsible group per provider/account (provider icon and name, e.g. "Codex"; collapsed shows "Weekly 94%"; pools show "N accounts"). Expanded: one tile per window ("Session 86%", "Weekly 94%") with a fill bar, a pace tick, and a trend icon when ahead of pace. Tone warning at ≤20% left or ahead of pace, error at ≤10%. Tile tooltip/aria: "Session: 86% left. Under pace · 72% of the window left. Resets in 3h 37m · 3:51 AM". Click opens /usage. Collapsed state persisted per provider in localStorage `<app>:thread-details:collapsed-limits:[env,instance]`. Setting `usageLimitsShowUsed` (default false) flips to "% used". Unavailable: "Limits" / "Unavailable", or "Set up" opening the usage access dialog.
  - Driven: yes (04-details-all-cards.png, 05-details-usage-expanded.png)
  - Source: apps/web/src/components/chat/ThreadDetailsUsage.tsx, apps/web/src/components/chat/ThreadDetailsUsage.logic.ts

- **Context window block** [common] — Off by default; shown only once the thread has a context snapshot. Row "Context", 3px bar with a tick at the auto-compaction threshold, value "<used> / <max>" tokens. Warning at ≥80%, error at ≥90%. Tooltip: "Context: X% used", "<used> of <max> tokens", "Input: N, M cached", "Output: N", compaction note.
  - Driven: no (draft thread has no snapshot)
  - Source: apps/web/src/components/chat/ThreadDetailsUsage.tsx

- **Machine load block** [common] — Off by default. Rows with bars: "CPU" (e.g. "100%", red under pressure; tooltip "N CPUs" or "Some tasks are waiting for a free CPU."), "Memory" ("24.5 GB / 32.0 GB"; tooltip "<X> available" or "Agents keep waiting while the system frees up memory."), "Disk" ("703 GB / 1.81 TB"; aria "Disk: 703 GB of 1.81 TB used, 1.13 TB free"), and "Disk I/O" only under pressure ("Elevated wait time" / "High wait time"). Disk tooltip warnings "Almost out of disk space · X free" + "Agents fail once the disk is full. Free space or remove unused worktrees.", "Running low on disk space · X free"; per-disk table. Polls `server.getHostResources` every 15s while visible.
  - Driven: yes (04-details-all-cards.png)
  - Source: apps/web/src/components/chat/ThreadDetailsMachineLoad.tsx, apps/web/src/components/chat/ThreadDetailsMachineLoad.logic.ts

- **Host pressure indicator and grading** [common] — The server samples every 5s and grades pressure. Disk severe when free < min(5 GiB, 5%), elevated < min(20 GiB, 15%) (exit ×1.25). CPU PSI elevated 25 / severe 60 when idle < 10% (fallback load per CPU 1.5 / 3). IO PSI 10 / 30. Memory PSI and macOS memory level ≥2 / ≥4. Pushed to clients as `hostPressureUpdated`. The sidebar footer shows a warning-triangle button "<machine> is overloaded" when pressure is elevated.
  - Driven: yes (00-home.png, warning triangle in the sidebar footer)
  - Source: apps/server/src/resourceTelemetry/HostResources.ts, packages/contracts/src/resourceTelemetry.ts

- **Composer usage-limits banner** [niche] — The `/usage-limits` command opens a banner "Usage limits" with accounts, "Manage usage", reset credits and a dismiss "Dismiss usage limits". No data: toast "Usage limits are unavailable for this provider". Fallback model banner: "Using <model>", "<provider> is out of usage · resets <time>", "Use <model>".
  - Driven: no
  - Source: apps/web/src/components/chat/ComposerUsageLimits.tsx, apps/web/src/components/chat/useUsageLimitsPanel.ts

## Diff panel

- **Diff surface** [core] — A right-panel tab titled "Diff" (file-diff icon). One per thread. Kept mounted while hidden; hidden panels run no queries. Region label "Workspace panel: Diff". Header row: scope picker, "vs" + comparison target, total "+N −N", refresh, collapse/expand all, stacked/split toggle, wrap toggle, whitespace toggle, (test-file toggle), file tree toggle. On desktop the header is a window drag region.
  - Driven: yes (06-diff-panel.png)
  - Source: apps/web/src/components/DiffPanel.tsx, apps/web/src/components/DiffPanelShell.tsx, apps/web/src/components/chat/RightPanelSurfaceContent.tsx

- **Opening the diff** [core] — From the details card "Changes" row, the "+" menu item "Diff" (letter D), command `diff.toggle` (`mod+d` when `!terminalFocus`; label "Diff: Toggle"), tool-call "Open diff" buttons, and chat file-link context menu "Open diff" (when a completed turn changed exactly that file; bare names must match one file). Toggle closes the panel when Diff is active; it does nothing when there is no diff. Adding the surface applies the remembered default scope.
  - Driven: yes (06-diff-panel.png, 12-add-panel-surface-menu.png)
  - Source: apps/web/src/components/chat/useRightPanelActions.ts, apps/web/src/components/chat/MarkdownFileLink.tsx

- **Proactive diff open** [common] — With setting "Open subagents, pull requests, and changes panels proactively" on (default off), after a turn that changed at least 3 files or 50 lines the panel opens on Changes. Waits while the checkpoint or git status is unknown; ignores non-repo folders. Each offer is made once; a user dismissal wins.
  - Driven: no (needs an agent turn)
  - Source: apps/web/src/hooks/useProactivePanels.ts, apps/web/src/components/ChatView.logic.ts

- **Scope picker** [core] — Button "Changes ▾" (aria "Diff scope: <scope>"). Radio items "Changes" (branch vs base), "Uncommitted" (working tree vs HEAD), "Latest turn"; submenu "Turn" listing "Turn <n>" with short timestamps, newest first; submenu "Commits". Picking Changes/Uncommitted/Latest turn also saves it as the global default scope (default "branch"). Labels can also read "Tool call", a commit subject, or "Commit <sha7>". In folders without their own git but with changed tracked repos, Changes/Uncommitted/Commits are hidden and the panel lands on the latest turn.
  - Driven: yes (10-diff-scope-menu.png)
  - Source: apps/web/src/components/DiffPanel.tsx, apps/web/src/diffPanelStore.ts

- **Per-thread scope persistence** [core] — localStorage `<app>:diff-panel-state:v1` stores per-thread selection (tool-call, branch{baseRef}, unstaged, latest-turn, commit{sha}, turn{turnId,filePath}), the default scope, per-thread base ref and repository path. "Latest turn" falls back to Changes while there are no turns. A vanished turn selection becomes the latest turn; a rewound tool call becomes Changes.
  - Driven: no
  - Source: apps/web/src/diffPanelStore.ts

- **Changes scope and automatic base** [core] — Diffs the merge base with the base ref against the working tree. Automatic base: configured `branch.<b>.<app>-merge-base-ref` git config, then origin/HEAD, then "main", then "master" (remote ref preferred). No base: diffs against HEAD. Error "Could not find a common commit between '<baseRef>' and HEAD." Server runs git diff with --find-renames, no color, no ext-diff, no textconv.
  - Driven: yes (06-diff-panel.png; base "Automatic")
  - Source: apps/server/src/vcs/GitVcsDriverCore.ts, packages/contracts/src/review.ts

- **Comparison target picker** [common] — In the Changes scope: "vs" then a combobox "Automatic ▾" (aria "Change comparison target. Currently Automatic"). Below 20rem header width the head is hidden behind "vs"; wider it reads "<head> → <base>". Popup (w-72): search "Search refs...", column headers "BRANCH" / "REMOTE", first item "Automatic" (only with an empty query), empty "No matching refs.". Local branches with a remote twin show a switch "Use remote version of <ref>"; remote-only refs show "Remote only". Loads up to 100 local and 100 remote refs only while open.
  - Driven: yes (11-diff-compare-target.png)
  - Source: apps/web/src/components/DiffPanel.tsx, apps/web/src/lib/baseRefChoices.ts

- **Uncommitted scope** [core] — Working tree (tracked and untracked) vs HEAD. Two-phase load: banner "Showing tracked changes. Checking untracked files..." then untracked files are added; on failure "Showing tracked changes. Untracked changes could not be loaded. Refresh to retry." Caps 5,000 untracked files ("Too many untracked files to count.") and 256 MiB.
  - Driven: no (menu item seen only)
  - Source: packages/client-runtime/src/state/review.ts, apps/web/src/components/DiffPanel.tsx

- **Commits submenu** [common] — Lists commits on the branch since the base (max 100; subject truncated, relative time, 7-char SHA linking to the code host "Open commit <sha7>"). States "Checking file access...", "This connection cannot read local diffs.", "Loading commits...", "No commits on this branch.", "Showing latest <n> commits". Choosing a commit shows "Commit <sha7>" with a SHA link in the header; choosing it again returns to Changes.
  - Driven: yes (16-diff-commits-submenu.png, "No commits on this branch.")
  - Source: apps/web/src/components/DiffPanel.tsx

- **Turn diffs** [core] — "Latest turn" / "Turn <n>" show checkpoint n−1 → n (`orchestration.getTurnDiff`). Output capped at 10,000,000 bytes, truncated patches end with "[truncated]". Empty states "No completed turns yet.", "Turn diffs are unavailable because this project is not a git repository.". Turn changes exclude unrelated files from pull/merge/rebase.
  - Driven: no (needs agent turns)
  - Source: apps/server/src/checkpointing/CheckpointDiffQuery.ts, apps/web/src/components/DiffPanel.tsx

- **Repository filters** [common] — Multi-repo threads get a dropdown "Repository: <name>" (turn scopes: "All repositories" plus each repo; git scopes: project folder plus tracked repos). Switching repo clears commit and base selection.
  - Driven: no
  - Source: apps/web/src/components/DiffPanel.tsx

- **Tool-call diff** [common] — "Open diff" on a file-change tool item opens scope "Tool call" with the provider's recorded patch, always expanded. Without a patch: "The provider recorded file content without a diff." plus "Recorded content before" / "Recorded content after" ("Empty content."). Partial: "This tool call changed <n> files. The recorded patch omits <m> of them." Loading "Loading tool call diff...".
  - Driven: no
  - Source: apps/web/src/components/chat/V2ItemInspector.tsx, apps/web/src/lib/toolCallDiff.ts

- **Stacked / split layout** [core] — Segmented toggle (aria group "Diff layout") "Stacked diff view" / "Split diff view". Writes setting `diffLayout` ("stacked" default | "split"). Split shows old and new columns with hatched filler for missing lines. Hidden under 30rem header width when repo sections exist.
  - Driven: yes (07-diff-file-expanded-stacked.png, 08-diff-split.png)
  - Source: apps/web/src/components/DiffPanel.tsx, packages/contracts/src/settings.ts

- **Line wrapping toggle** [common] — "Enable diff line wrapping" / "Disable diff line wrapping" (tooltip "Enable/Disable line wrapping"). Initial value from setting `wordWrap` (default true); the toggle is a per-panel override, not persisted.
  - Driven: yes (button present, 06-diff-panel.png)
  - Source: apps/web/src/components/DiffPanel.tsx

- **Whitespace toggle** [common] — Pilcrow button "Hide whitespace changes" / "Show whitespace changes". Session-only override of setting `diffIgnoreWhitespace` (default true: whitespace hidden). Server uses --ignore-all-space.
  - Driven: yes (button "Show whitespace changes" seen)
  - Source: apps/web/src/components/DiffPanel.tsx, apps/web/src/diffPanelStore.ts

- **Hide test files toggle** [common] — Shown only when the diff contains test or mock files. aria "Hide test files"; when on, tooltip "Show <n> hidden test file(s)". Persisted in localStorage `<app>.diffHideTestFiles` (default false). All-test diff: "<n> test file(s) hidden" + "Show test files". Classification by path (`*.test.*`, `*.spec.*`, `__tests__`, `fixtures`, `*.snap`, `conftest.py`, etc.).
  - Driven: no (the demo's app.test.ts was unchanged)
  - Source: apps/web/src/components/diffs/useHideTestFiles.ts, packages/shared/src/changedFileKind.ts

- **Collapse / expand all files** [common] — "Collapse all files" / "Expand all files" (chevrons icon). Affects shown files only.
  - Driven: yes (06-diff-panel.png, 07-diff-file-expanded-stacked.png)
  - Source: apps/web/src/components/DiffPanel.tsx, apps/web/src/lib/diffCollapse.ts

- **Per-file collapse** [core] — Chevron per file header, aria "Expand <path>" / "Collapse <path>", tooltip "Expand diff" / "Collapse diff". Default from setting `diffFilesCollapsed` (default true: collapsed). Session-only per scope. Expand fades in over 200ms.
  - Driven: yes (06-diff-panel.png collapsed, 07 expanded)
  - Source: apps/web/src/components/DiffPanel.tsx

- **File header** [core] — Sticky 32px header: change icon (added green "+", deleted red "−", modified blue dot, renamed shows old name), path (start-ellipsis), copy-path button, "+N" / "−N" counts at the right. Click the path to open the file in the right-panel file viewer (falls back to the preferred editor when outside the thread folder).
  - Driven: yes (06-diff-panel.png)
  - Source: apps/web/src/components/diffs/StyledDiffCodeView.tsx, apps/web/src/diffFileActions.ts

- **Copy file path** [common] — Ghost button "Copy file path" (tooltip "Copy path" → "Copied"). Copies the workspace-relative path; errors show an anchored toast.
  - Driven: yes (button seen)
  - Source: apps/web/src/components/DiffFilePathCopyButton.tsx

- **File header context menu** [common] — Right-click a file path: "Open" (default app), "Reveal in Finder" (or "Reveal in File Explorer" / "Reveal in Files"), "Open with ›" editor list. Errors "Could not open file", "Unable to reveal file", "Could not open in <editor>".
  - Driven: yes (15-diff-file-context-menu.png)
  - Source: apps/web/src/fileContextMenu.ts, apps/web/src/components/DiffPanel.tsx

- **Changed-files tree** [common] — Toggle "Show file tree" / "Hide file tree" (persisted `<app>.diffFileTreeOpen`, default false). Pane on the right: header "Files", count, "Collapse all folders"/"Expand all folders"; folders with dot markers; files with status letters (A green, M blue, D red; renames R). Resizable: handle "Resize Changes files", default 40% width, min 160px, max 560px, keeps 256px for the diff; Arrow keys ±16px, Home/End. Clicking a file expands, loads and scrolls to it.
  - Driven: yes (09-diff-file-tree.png)
  - Source: apps/web/src/components/diffs/DiffFileTree.tsx, apps/web/src/components/diffs/diffFileTree.logic.ts

- **Context expansion** [common] — Hunk separators "N unmodified line(s)" (top) and "More unchanged context may be available" (bottom) with expand chevrons. Expanding loads both file versions (`review.getDiffFileContents`). Errors: "This file changed since the diff was loaded. Refresh the diff to expand it.", "Diff file contents are unavailable for this selection."
  - Driven: yes (07-diff-file-expanded-stacked.png)
  - Source: apps/web/src/lib/diffFileContents.ts, apps/web/src/components/diffs/StyledDiffCodeView.tsx

- **Intra-line (word) emphasis** [common] — Changed words inside a modified line pair get a stronger background (e.g. "Hello" on the removed line, "Hi there" and "!" on the added line). Colours come from `--diffs-bg-addition-emphasis` / `--diffs-bg-deletion-emphasis`. Note: the main DiffPanel passes `lineDiffType: "none"` to the renderer, yet the running app showed emphasis; treat the observed behaviour as the oracle.
  - Driven: yes (07-diff-file-expanded-stacked.png, 08-diff-split.png)
  - Source: apps/web/src/lib/diffRendering.ts, apps/web/src/components/DiffPanel.tsx

- **Syntax highlighting and theming** [core] — Highlighting in a worker pool (2–6 workers, idle terminate after 120s, tokenize max line length 1,000). Light/dark themes follow the app theme. Screen readers hear "Added" / "Removed". Diff colors setting: "Red & green (default)" or "Blue & orange" (`diffColorScheme`).
  - Driven: yes (07-diff-file-expanded-stacked.png)
  - Source: apps/web/src/components/DiffWorkerPoolProvider.tsx, apps/web/src/lib/diffRendering.ts

- **Lazy per-file loading for large diffs** [core] — Git scopes fetch metadata first (per-file numstat), auto-load the first 4 files, then load 4 more when within 600px of the end, and a collapsed file when its header nears view or it is expanded. Pending files show as collapsed placeholders; loading boundary "Loading diff…" with up to 4 skeleton headers. Server limits: 1 MiB per file, 120,000-byte whole preview, 16 MiB metadata. Per-file status: "Retry loading diff" button on error; "Partial diff preview" info icon with "This file is too large to show in full. Counts include all changes."
  - Driven: no (small diff)
  - Source: apps/web/src/components/diffs/useReviewFilePatches.ts, apps/web/src/components/diffs/DiffFileStatus.tsx

- **Refresh and live revalidation** [core] — Button "Refresh diff" (spins, "Refreshing diff…"). Auto-refresh on show when data is ≥10s old, on workspace mutations and git status changes; no polling timer.
  - Driven: yes (button seen)
  - Source: apps/web/src/hooks/useLiveRefresh.ts, apps/web/src/components/DiffPanel.tsx

- **Banners, empty and error states** [core] — "This preview exceeds the size limit. Changes shown are incomplete. Totals include all changes.", "Select a thread to inspect turn diffs.", "No net changes in this selection.", "No patch available for this selection.", "This connection cannot read local diffs.", "Checking file access...". Raw fallback "<pre>" with "Unsupported diff format. Showing raw patch." / "Failed to parse patch. Showing raw patch." Loading labels "Loading checkpoint diff...", "Loading uncommitted changes...", "Loading commit...", "Loading changes...".
  - Driven: no
  - Source: apps/web/src/components/DiffPanel.tsx, apps/web/src/components/diffs/DiffFileLoadingBoundary.tsx

- **Image change preview** [niche] — A binary image change in Uncommitted or Changes renders the working-tree image under its header.
  - Driven: no
  - Source: apps/web/src/components/DiffPanel.tsx

- **Line review comments** [core] — Hovering a line number shows a blue "+"; clicking it (or selecting a range in the gutter) opens an inline box: textarea "Add a comment…" (aria "Comment on lines +6"), hint "⌘ + Enter to send", mic button, "Cancel", "Quote", "Comment" (disabled while empty). Esc cancels; Cmd/Ctrl+Enter submits. Submitted comments show inline under the line with a comment icon and a hover "Delete comment" button, and are added to the composer as a chip "app.ts L6" ("Review comment, app.ts L6. Show details"). Quote inserts the selected lines without text. Comments relocate when the diff refreshes; a draft is dropped if its file leaves.
  - Driven: yes (13-diff-line-comment.png, 14-diff-comment-added.png)
  - Source: apps/web/src/components/diffs/AnnotatableCodeView.tsx, apps/web/src/components/diffs/DiffCommentAnnotation.tsx, apps/web/src/reviewCommentContext.ts

- **Review comment payload** [core] — Record: section id (`turn:<id>`, `commit:<sha>`, "branch", "unstaged", `tool-call:…`), section title, file path, range label ("+12", "-4 to -6", "12 to 15"), text (max 16,000 chars), diff excerpt (max 32,000 chars, "… truncated …"). Chip label "<basename> <range>" with ranges shown as "L12", "L4 (before)", "L4 to L6". Sent to the agent as a `<review_comment …>` block with the text and a fenced diff. The sent user message shows a card with path, "<section> · <range>", the comment and the quoted diff.
  - Driven: yes (chip seen in 14-diff-comment-added.png; not sent)
  - Source: apps/web/src/reviewCommentContext.ts, packages/shared/src/reviewCommentFormat.ts, apps/web/src/components/chat/UserMessageReviewCommentCard.tsx

- **Scroll restore and reveal** [common] — Per-scope scroll position restored by line after remount. File/line reveal scrolls a requested file (top) or range (centred), expanding partial hunks with 10 context lines; any user scroll cancels.
  - Driven: no
  - Source: apps/web/src/components/diffs/useCodeViewScrollRestore.ts, apps/web/src/components/diffs/useCodeViewFileReveal.ts

- **Find in diff** [niche] — Docs: `mod+f` inside a diff searches loaded files, unfolds matching files, Enter/Shift+Enter move between matches (orange highlights). Space/Shift+Space page.
  - Driven: no
  - Source: docs/user/diffs.md, apps/web/src/components/DiffPanel.tsx

- **Diffs settings page** [core] — /settings/diffs, title "Diffs & pull requests". Section "Diffs": "Diff layout" (Stacked/Split; "Show diffs stacked or side by side. The toggle in the diff toolbar changes this too."), "Hide whitespace changes" (default on; "Set whether the diff panel ignores whitespace-only edits by default."), "Default diff file state" (Expanded/Collapsed, default Collapsed; "Start with files expanded or collapsed when opening diffs or a pull request's Code tab."), "Diff colors" ("Red & green (default)" / "Blue & orange"; "Choose colors for additions and deletions, including change counts."). Section "Pull requests": proactive panels switch (default off), "Open pull requests in <app>" (default on). Each row has a reset button when non-default.
  - Driven: yes (33-settings-diffs.png)
  - Source: apps/web/src/components/settings/SettingsPanels.tsx, apps/web/src/routes/_chat.settings.diffs.tsx

- **Not present: stage/unstage/revert** [niche] — The diff panel has no stage, unstage or revert actions per file or hunk. Commit lives in Git actions.
  - Driven: yes (no such controls in 06–16)
  - Source: apps/web/src/components/DiffPanel.tsx

## Terminal

- **Thread terminal drawer** [core] — A resizable drawer docked at the bottom of the chat column, one per thread, running PTY-backed shells on the environment host in the thread's worktree or project folder. Region label "Terminal". Rendered only when the thread has a project and a resolvable folder. Hidden drawers stay mounted (inert). With panel animations on, it slides open over the configured duration.
  - Driven: yes (17-terminal-drawer.png)
  - Source: apps/web/src/components/ThreadTerminalDrawer.tsx, apps/web/src/components/chat/ChatTerminalDrawers.tsx

- **Toggle terminal drawer** [core] — Header button "Toggle terminal drawer", tooltip "Toggle terminal drawer (⌘J)"; disabled "Terminal drawer is unavailable" without a project. Command `terminal.toggle` `mod+j` with no `when`, so it works from inside a terminal ("Terminal: Toggle"). Opening an empty drawer reuses a running server terminal for the thread, else opens `term-1`, and focuses it. Needs terminal read or operate permission.
  - Driven: yes (17-terminal-drawer.png)
  - Source: apps/web/src/components/chat/useChatTerminalActions.ts, apps/web/src/components/chat/PanelLayoutControls.tsx

- **Drawer toolbar (single terminal)** [core] — With one terminal, a small floating toolbar at the top right with icon buttons and matching tooltips: "Split Terminal Horizontally (⌘D)", "Split Terminal Vertically (⇧⌘D)", "New Terminal (⌘N)", "Close Terminal (⌘W)" (trash icon), "Hide Terminal (⌘J)" (X). Disabled buttons are 64% opacity.
  - Driven: yes (17-terminal-drawer.png)
  - Source: apps/web/src/components/ThreadTerminalDrawer.tsx

- **Hide terminal** [core] — "Hide Terminal (⌘J)" closes the drawer but keeps sessions running.
  - Driven: yes (used before 21-files-panel.png)
  - Source: apps/web/src/components/ThreadTerminalDrawer.tsx

- **Empty drawer** [common] — "No terminal sessions for this thread yet." with button "New Terminal (⌘N)" (disabled without operate permission) and a lone Hide button.
  - Driven: no
  - Source: apps/web/src/components/ThreadTerminalDrawer.tsx

- **Drawer height** [core] — Top-edge drag handle (6px; 16px on touch; row-resize cursor). Default 280px, minimum 180px, maximum min(max(180, 75% of window height), chat column − header − composer). Saved per thread on pointer-up only. The right-panel terminal has no height handle.
  - Driven: no (not dragged)
  - Source: apps/web/src/components/ThreadTerminalDrawer.tsx, apps/web/src/terminalUiStateStore.ts

- **Terminal list sidebar and groups** [core] — With more than one terminal, a 144px list on the right of the drawer: header with the five toolbar buttons, then group headers "Single", "Side by side" (horizontal split) or "Stacked" (vertical split) with a terminal count, then 24px rows "Terminal N" (aria-pressed when active). Hovering a row's icon turns it into a close button "Close Terminal N" ("Close Terminal N (⌘W)" on the active one). Clicking a group header shows that group; one group is visible at a time.
  - Driven: yes (18-terminal-split-and-tabs.png, 19-terminal-split-group.png)
  - Source: apps/web/src/components/ThreadTerminalDrawer.tsx

- **Split terminal** [core] — `terminal.split` `mod+d` (side by side) and `terminal.splitVertical` `mod+shift+d` (stacked), both when `terminalFocus` (outside a terminal those keys are diff toggle and dictation). Adds a terminal after the active one in the active group; panes share the space equally. Max 4 terminals per group; at the limit the label reads "Split Terminal Horizontally (max 4 per group)" and is disabled. No limit on total terminals.
  - Driven: yes (19-terminal-split-group.png)
  - Source: apps/web/src/terminalUiStateStore.ts, apps/web/src/types.ts

- **New terminal** [core] — `terminal.new` `mod+n` when `terminalFocus` (otherwise `mod+n` is new chat). Creates a new single-terminal group, opens the drawer and focuses it. Ids are client-chosen `term-N` (lowest unused); default label "Terminal N". Labels switch to the running child process name (e.g. "vim") while one runs; there is no manual rename.
  - Driven: yes (18-terminal-split-and-tabs.png, "Terminal 3")
  - Source: apps/web/src/components/terminal/useThreadTerminalActions.ts, packages/shared/src/terminalLabels.ts, apps/server/src/terminal/Manager.ts

- **Close terminal with confirmation** [core] — `terminal.close` `mod+w` when `terminalFocus`; also the trash button and row close buttons. Confirmation (setting "Terminal close confirmation", `confirmTerminalClose` default on; "Ask before closing terminals and stopping their running processes."): `Close terminal "<label>"?` / "This stops the running process and clears its history." with "Cancel" / "Confirm" (red). Several: "Close N terminals?" / "This stops their running processes and clears their histories: "A", "B".". Closing kills the process and deletes history; the next neighbour in the group becomes active.
  - Driven: yes (39-close-terminal-confirm.png)
  - Source: apps/web/src/lib/terminalCloseConfirm.ts, apps/web/src/components/terminal/useThreadTerminalActions.ts

- **Process exit** [core] — On exit the terminal prints "[terminal] Process exited" (or "[terminal] Terminal closed") and its tab is removed automatically for clients with operate permission. Exit code is stored but not displayed.
  - Driven: no
  - Source: apps/web/src/components/ThreadTerminalDrawer.tsx, packages/contracts/src/terminal.ts

- **Inline terminal errors** [common] — Printed as "[terminal] <message>": "Terminal write failed", "Unable to open link", "Unable to read the clipboard", "Terminal paste interrupted. Paste again when the terminal is ready.", etc. Server cwd errors: "Terminal folder does not exist: <cwd>. Restore the folder at this path before retrying.", "Terminal cwd is not a directory: <cwd>". Renderer failure: "<message>. Close and reopen the terminal to retry.".
  - Driven: no
  - Source: apps/web/src/components/ThreadTerminalDrawer.tsx, packages/contracts/src/terminal.ts

- **Cycle terminals** [common] — `terminal.previous` / `terminal.next`: `cmd+shift+[` / `cmd+shift+]` on Mac, `ctrl+alt+[` / `ctrl+alt+]` elsewhere; wrap around within the drawer or the right panel.
  - Driven: no
  - Source: apps/web/src/lib/cycleThreadTerminal.ts

- **Keys passed to the shell** [core] — App shortcuts marked `!terminalFocus` (⌘K palette, ⌘P file picker, ⌘F find, ⇧⌘B details, ⌘T new surface, Escape stop) reach the shell instead. Terminal toggle/split/new/cycle, diff toggle and thread navigation still work. `mod+b` sidebar toggle is ignored with Ctrl held in a terminal (tmux prefix).
  - Driven: no
  - Source: packages/shared/src/keybindings.ts, apps/web/src/keybindings.ts

- **Terminal-local keys** [common] — Clear: Ctrl+L or Cmd+K (Mac). Find: Cmd+F (Mac) / Ctrl+Shift+F. Word moves Option/Alt+←/→, line start/end Cmd+←/→, Cmd+Backspace deletes to line start (outside full-screen apps). Select all Cmd+A / Ctrl+Shift+A. Copy Cmd+C; elsewhere Ctrl+C with a selection, Ctrl+Shift+C or Ctrl+Insert (Ctrl+C without selection interrupts). Paste Cmd+V / Ctrl+V (Windows) / Ctrl+Shift+V (Linux) / Shift+Insert. Shift+PageUp/PageDown scroll; Cmd/Ctrl+Shift+Home/End jump.
  - Driven: no
  - Source: apps/web/src/keybindings.ts, packages/terminal-ghostty/src/surface.ts, docs/user/terminal.md

- **Find in terminal** [common] — Find bar (role search) "Find in terminal" with count "n/total", "Previous match", "Next match", "Close find"; Enter/Shift+Enter and Mod+G/Mod+Shift+G step; Escape closes. Searches scrollback and screen; the newest match is selected first.
  - Driven: no
  - Source: apps/web/src/components/ThreadTerminalDrawer.tsx, apps/web/src/components/FindBar.tsx

- **Terminal context menu** [common] — Right-click: "Add to chat" and "Copy" (disabled without a selection), "Paste" (disabled without operate permission), "Select all", "Jump to latest".
  - Driven: yes (37-terminal-context-menu.png)
  - Source: apps/web/src/components/ThreadTerminalDrawer.tsx

- **Add terminal selection to chat** [core] — "Add to chat" inserts an inline composer chip "<label> line N" / "<label> lines N-M" holding the selected text (max 64,000 chars). Chip aria "Terminal excerpt, <label>"; details popover shows the terminal name, "Lines N–M" and the captured output. Expired chips show "Terminal context expired. Remove and re-add <label> to include it in your message.". Blocked while answering an agent question: "Terminal output can't be added to a question answer." / "Answer or dismiss the question first, then add it to chat.".
  - Driven: no (menu item seen disabled; no selection made)
  - Source: apps/web/src/lib/terminalContext.ts, apps/web/src/components/chat/TerminalContextInlineChip.tsx

- **Clickable URLs** [core] — http(s) URLs (including soft-wrapped and OSC 8 links) underline on hover after 250ms. Click opens them in the thread's in-app browser as a new tab when "Open links in" is set to the app and preview is allowed; Cmd/Ctrl+click forces the system browser; failures fall back to the system browser. Error "Unable to open link".
  - Driven: no (URL echoed in 19-terminal-split-group.png but not clicked)
  - Source: packages/terminal-ghostty/src/links.ts, apps/web/src/components/preview/openTerminalLinkInPreview.ts

- **Clickable file paths** [core] — Detects paths with positions in many tool formats (`path:line:col`, stack frames of Node/Go/Python, tsc, gcc, webpack, `file://…#L12C3`, `~/` paths). A path is clickable only if it resolves to an existing file or folder (checked on the host). Click opens it in the preferred editor at the position.
  - Driven: no
  - Source: packages/terminal-ghostty/src/links.ts, apps/web/src/components/ThreadTerminalDrawer.tsx

- **Copy, paste and selection** [core] — Bracketed paste when enabled; pastes over 65,536 chars are chunked; Ctrl+C/Ctrl+D cancels a pending paste. Middle-click pastes the primary selection on Linux. Click-drag selects, double-click word, triple-click line; edge drag autoscrolls; Shift/Ctrl/Meta bypass app mouse tracking.
  - Driven: no
  - Source: packages/terminal-ghostty/src/surface.ts, apps/web/src/components/terminal/terminalInputWriter.ts

- **Scrollback** [core] — Renderer scrollback 10,000,000 bytes; server history 5,000 lines / 8 MiB; client asks for at most 512 KiB on attach. Custom scrollbar "Terminal scrollback". In full-screen apps the wheel sends arrow keys.
  - Driven: no
  - Source: packages/terminal-ghostty/src/core.ts, apps/server/src/terminal/Manager.ts

- **UI state persistence** [core] — localStorage `<app>:terminal-state:v1` per thread: open flag, height, terminal ids, active id, groups (id, ids, split direction), active group. Default-equal entries removed; deleted threads pruned.
  - Driven: no
  - Source: apps/web/src/terminalUiStateStore.ts

- **Session persistence (server)** [core] — Shells keep running on the server across reloads, reconnects and window closes. Re-attaching replays retained history incrementally. History is written to `<logs>/terminals/terminal_<thread>_<terminal>.log` (250ms debounce). A closed terminal is not resurrected after a restart. Up to 128 exited sessions kept in memory.
  - Driven: yes (terminals kept their output after switching groups, 19-terminal-split-group.png)
  - Source: apps/server/src/terminal/Manager.ts, packages/client-runtime/src/state/terminal.ts

- **Server list reconciliation** [common] — The drawer subscribes to terminal metadata; terminals started elsewhere (another window, setup scripts, agent) appear; ones the server stops listing are removed. Read-only observers see the server order.
  - Driven: no
  - Source: apps/web/src/terminalUiStateStore.ts, apps/web/src/components/PersistentThreadTerminals.tsx

- **Persistence across thread switches** [core] — Drawers for the current thread plus up to 10 other threads with open terminals stay mounted while hidden, so switching back shows them unchanged.
  - Driven: no
  - Source: apps/web/src/components/chat/ChatTerminalDrawers.tsx

- **Focus handling** [core] — Opening, creating, splitting, switching or closing focuses the resulting terminal. Entering a thread restores focus to the last focused composer or terminal. Typing in the composer cancels a pending terminal focus. The drawer is an F6 focus area labelled "Terminal"; the hidden input is "Terminal input".
  - Driven: no
  - Source: apps/web/src/lib/terminalFocus.ts, docs/user/keyboard-focus.md

- **Sidebar running-process indicator** [common] — A pulsing terminal icon on sidebar thread rows when a terminal runs a subprocess: "<n> terminal process(es) running. Open terminal"; click opens that terminal.
  - Driven: no
  - Source: apps/web/src/components/ThreadStatusIndicators.tsx, apps/web/src/lib/revealThreadTerminal.ts

- **Right-panel terminal surface** [common] — "Terminal" (T) in the "+" menu opens a terminal as a right-panel tab ("Terminal 4") with the same split/new/close buttons (no Hide, no height handle). Disabled reasons "Terminal surfaces are only available from a project thread." / "Available when a project is open.". Drawer and panel never share a terminal id.
  - Driven: yes (36-right-panel-terminal.png)
  - Source: apps/web/src/components/PersistentThreadTerminals.tsx, apps/web/src/rightPanelStore.ts

- **Run in terminal (chat code blocks)** [common] — Play button "Run in terminal" on finished shell code blocks (sh, bash, zsh, fish, shell, powershell, pwsh) that end with a newline and contain no control characters. Runs in a drawer terminal and keeps shell history.
  - Driven: no
  - Source: apps/web/src/components/chat/MarkdownCodeBlock.tsx

- **Worktree setup "Open terminal"** [niche] — The worktree setup card has "Open terminal" that opens the setup script's terminal.
  - Driven: no
  - Source: apps/web/src/components/chat/WorktreeSetupCard.tsx

- **Working folder and environment** [core] — Folder is the thread worktree, else the project root. Env adds `<APP>_PROJECT_ROOT`, `<APP>_WORKTREE_PATH`, `<APP>_THREAD_ID`, `TERM_PROGRAM=<app>`, `COLORTERM=truecolor`, a Linux `BROWSER` script that runs `<cli> browser open`; strips TMUX/ZELLIJ/STY vars and app-internal vars. Changing folder or env on reopen restarts the shell.
  - Driven: yes (prompt shows the demo folder, 17-terminal-drawer.png)
  - Source: apps/server/src/terminal/Manager.ts, apps/server/src/terminal/browserCommand.ts

- **Shell selection** [core] — No UI picker. Server env `<APP>_TERMINAL_SHELL` overrides. POSIX fallback: `$SHELL`, /bin/zsh, /bin/bash, /bin/sh. Windows: pwsh.exe, powershell.exe, %ComSpec%, cmd.exe. zsh gets `-o nopromptsp`, macOS bash `-l`.
  - Driven: no
  - Source: apps/server/src/terminal/Manager.ts, docs/user/terminal.md

- **PTY sizing** [common] — Fits the container and sends resizes; default 120×30; cols 1–1000, rows 1–500. Several viewers of one PTY share the smallest size.
  - Driven: no
  - Source: apps/server/src/terminal/Manager.ts, packages/contracts/src/terminal.ts

- **Permissions** [common] — `terminal:read` observes only; `terminal:operate` opens, writes, resizes, closes. Read-only clients get a read-only input, disabled new/split/close, no Paste.
  - Driven: no
  - Source: apps/server/src/auth/RpcAuthorization.ts, apps/web/src/components/ThreadTerminalDrawer.tsx

- **Renderer, theme and font** [core] — WebAssembly Ghostty VT on a canvas (not xterm.js); cursor blinks every 500ms; bundled Nerd Font for prompt glyphs. Colours from `--terminal-background`/`--terminal-foreground`/`--terminal-cursor`/`--terminal-selection-background` with VS Code-style ANSI palettes. Settings "Terminal font" ("Terminal output, independent from code blocks and diffs."), `fontSizeTerminal` default 12 (8–20); applied only with advanced typography, else the code font is used.
  - Driven: yes (17-terminal-drawer.png)
  - Source: packages/terminal-ghostty/src/surface.ts, apps/web/src/components/settings/TypographySettings.tsx

- **Server terminal RPCs** [core] — `terminal.open`, `terminal.attach` (snapshot/output/exited/closed/cleared/restarted stream, incremental resume), `terminal.observe`, `terminal.write`, `terminal.resize`, `terminal.clear`, `terminal.close` (optional id = all, deleteHistory), `subscribeTerminalMetadata`. Stop sends SIGHUP, SIGTERM, then SIGKILL after 1s. Terminals with `stopOnSettle` close when the thread settles; a busy terminal blocks settling.
  - Driven: no
  - Source: packages/contracts/src/rpc.ts, packages/contracts/src/terminal.ts, apps/server/src/terminal/Manager.ts

## File browser and file viewer/editor

- **Files surface** [core] — Right-panel tab "Files" (letter F) showing the project tree. Opening any file replaces the Files tab with a file tab that keeps the tree beside it. Opening path "." opens the explorer. Disabled without a project ("Files are only available when a project is open.").
  - Driven: yes (21-files-panel.png)
  - Source: apps/web/src/components/files/FileBrowserPanel.tsx, apps/web/src/rightPanelStore.ts

- **File tree** [core] — Virtualized compact tree, folders closed initially, single-child folders flattened, file-type icons (TS, Markdown, HTML, JSON…). aria "<project> files". Each folder lists on first expand (`projects.listEntries`, ≤200 entries per call) with a "Loading…" icon. "Loading files…" until ready; error line "<error> Click to retry.". Git-ignored entries are muted. Opening a folder also opens up to 16 nested single-child folders.
  - Driven: yes (21-files-panel.png)
  - Source: apps/web/src/components/files/FileBrowserPanel.tsx, apps/web/src/components/files/useDirectoryEntries.ts

- **Preview vs kept file tabs** [core] — Single click opens a file in a "preview" tab (italic title) that the next single-click open reuses; double click opens a kept tab. A preview tab becomes kept on double-click of the tab, "Keep open" in its menu, or when it gets unsaved edits. Modifier clicks open nothing. Unsaved edits show a dot on the tab icon.
  - Driven: yes (22-file-source-editor.png, italic "new.ts")
  - Source: apps/web/src/components/files/FileBrowserPanel.tsx, apps/web/src/components/RightPanelTabs.tsx

- **Tree search** [core] — Header field "Search files" (aria "Search <project> files"). Server search (`projects.searchEntries`, query ≤256 chars, limit 200, 120ms debounce); non-matching rows hidden. "No matching files.", "More matches available. Refine your search.". Escape clears, then closes. Mod+F in the tree focuses it.
  - Driven: yes (field visible, 21-files-panel.png)
  - Source: apps/web/src/components/files/FileBrowserPanel.tsx

- **Refresh and expand/collapse all** [common] — "Refresh workspace files" (tooltip "Refresh files" / "Refreshing…") re-reads visible folders, search and the open file; files also refresh after each workspace mutation. "Expand all folders" / "Collapse all folders" (skips ignored folders such as node_modules).
  - Driven: yes (buttons visible)
  - Source: apps/web/src/components/files/FileBrowserPanel.tsx, apps/web/src/components/files/fileTreeExpansion.ts

- **Persisted folder expansion** [common] — localStorage `<app>.fileTreeExpandedDirectories` per environment+folder root: 20 roots, 100 paths each.
  - Driven: no
  - Source: apps/web/src/components/files/fileTreeExpansion.ts

- **Reveal in tree** [core] — Opening a file from a chat link, the picker or a breadcrumb expands its ancestors, selects and centres the row, and clears any tree search.
  - Driven: yes (22-file-source-editor.png, selected row)
  - Source: apps/web/src/components/files/FileBrowserPanel.tsx, apps/web/src/components/files/loadFileAncestors.ts

- **Tree row context menu** [core] — "Open in new tab", "Open preview" (Markdown only: opens rendered), "Open" (system default app), "Reveal in Finder" (OS-specific label), "Open with ›" editors, "Download", "Copy path" (absolute), "Copy mention" (composer mention), "Add to chat" (inserts the mention into the composer). Errors "Failed to copy path", "Failed to copy mention", "Unable to add to chat" / "Open a chat for this project and try again.".
  - Driven: yes (24-file-tree-context-menu.png)
  - Source: apps/web/src/components/files/FileBrowserPanel.tsx, apps/web/src/fileContextMenu.ts

- **Drag files into the composer** [core] — Dragging tree rows (or the selection) drops file mentions into the composer, joined by spaces. Desktop also supports a native OS file drag out ("The file is unavailable on this computer.").
  - Driven: no
  - Source: apps/web/src/components/files/fileTreeDragMention.ts, apps/web/src/useNativeFileDrag.ts

- **Explorer pane beside a file** [core] — Resizable column on the right of the file ("File explorer", handle "Resize file explorer"): default 256px, min 160, max 560, file keeps ≥256px; Arrow ±16px, Home/End. Toggle "Hide file explorer" / "Show file explorer", persisted (`<app>.fileExplorerOpen` default true; width `<app>.fileExplorerWidth`). Hidden for attachments and host files.
  - Driven: yes (22-file-source-editor.png)
  - Source: apps/web/src/components/files/FileExplorerPane.tsx, apps/web/src/components/files/FilePreviewPanel.tsx

- **Breadcrumbs with folder menus** [core] — nav "File path": project name, folders, file (current has aria-current). Each crumb is followed by a chevron "Browse <folder>" that lists the folder's entries; folders drill in with "Back to <parent>" (ArrowLeft goes back); files are radio items, current checked. Clicking a folder crumb shows a folder view; deeper crumbs stay as a dimmed trail. States "Loading folder…", "This folder is empty.", "This folder is no longer available.", "Refresh failed. Retry".
  - Driven: yes (22-file-source-editor.png: "demo › src › new.ts")
  - Source: apps/web/src/components/files/FileBreadcrumbs.tsx

- **File header toolbar** [core] — Left to right: open-in split button ("Open file in preferred editor" + "Choose editor" listing e.g. "Zed ⌘O", "Finder"), word wrap toggle ("Disable word wrap"/"Enable word wrap"), rendered/source toggle, "Copy contents" (→ "Copied"; error "Could not copy file"), "Open file in preview browser" (HTML/PDF), "Save file" (downloads; "Preparing file…"), explorer toggle. Header height 40px.
  - Driven: yes (22-file-source-editor.png, 25-file-choose-editor-menu.png)
  - Source: apps/web/src/components/files/FilePreviewPanel.tsx, apps/web/src/components/files/useFileDownload.ts

- **Inline editing with autosave** [core] — Text files open in an editable, syntax-highlighted, virtualized editor with line numbers. No save action is needed: edits autosave 500ms after the last change (`projects.writeFile`). Editing starts after highlighting renders. Not editable (read-only view) when the file is over 1 MB, a symlink outside the workspace, a host path, or the connection lacks write permission. Banner when write access is lost: "Read-only connection. Unsaved edits are kept until write access returns."; drafts are written when access returns. Save failure toast "Could not save file".
  - Driven: yes (22-file-source-editor.png; no edit typed)
  - Source: apps/web/src/components/files/FilePreviewPanel.tsx, apps/web/src/components/files/fileSaveCoordinator.ts, apps/web/src/components/files/fileSaveSessions.ts

- **External change reload** [common] — When the file changes on disk and the editor has no newer edit, the editor takes the new text and clears undo history. Re-read after every workspace mutation.
  - Driven: no
  - Source: apps/web/src/components/files/FilePreviewPanel.tsx

- **Line comments in files** [core] — Click or drag in the gutter, the "+" utility, or the selection toolbar's "Comment" opens a draft box ("Add a comment…", "⌘ + Enter to send", "Cancel", "Quote", "Comment"). Comments become composer chips with section "File comment" and ranges "L<n>" / "L<a> to L<b>"; annotations show "Delete comment". Edits move comments with their lines.
  - Driven: no (same component as diff comments, which were driven)
  - Source: apps/web/src/components/files/FilePreviewPanel.tsx, apps/web/src/components/files/fileCommentAnnotations.ts

- **Selection toolbar** [core] — After selecting text, a floating toolbar "Selection actions" with "Quote" ("Quote selection in composer") and "Comment" ("Comment on selection", editable view only). Escape dismisses. Selections snap to whole lines.
  - Driven: no
  - Source: apps/web/src/components/files/FileSelectionToolbar.tsx

- **Open at line** [core] — Opening "path:line" scrolls to and tints the line (clamped to the last line); rendered views fall back to source until revealed.
  - Driven: no
  - Source: apps/web/src/components/files/fileLineReveal.ts, apps/web/src/components/files/FilePreviewPanel.tsx

- **Reading position memory** [niche] — Scroll position per file kept across remounts (100 entries, LRU).
  - Driven: no
  - Source: apps/web/src/components/files/previewPosition.ts

- **Rendered / source toggle** [core] — Markdown "Show rendered markdown" / "Show markdown source" (eye/code icons; default source, `<app>.renderMarkdown` false), Mermaid "Show rendered diagram"/"Show Mermaid source" (default rendered), CSV/TSV "Show table"/"Show source" (default table), HTML "Show rendered page"/"Show HTML source" (default rendered). Choices persisted in localStorage.
  - Driven: yes (23-file-markdown-preview.png source, 23-file-markdown-rendered.png)
  - Source: apps/web/src/components/files/FilePreviewPanel.tsx

- **Markdown preview** [core] — .md .mdx .markdown .mdown .mkd up to 64 MB, chunked rendering, footnotes, heading anchors, frontmatter hidden, math only with `mathRenderingEnabled`, workspace-relative links and images. Task checkboxes are clickable and edit the file.
  - Driven: yes (23-file-markdown-rendered.png)
  - Source: apps/web/src/components/files/FilePreviewPanel.tsx, apps/web/src/components/files/ChunkedMarkdown.tsx

- **Find in file** [common] — `preview.find` `mod+f` (when the preview has focus) opens "Find in file" over rendered Markdown: count "n/total" (red when 0), "Previous match", "Next match", "Close find"; Enter/Shift+Enter, Escape. Max 200 chars.
  - Driven: no
  - Source: apps/web/src/components/files/RenderedMarkdownFind.tsx

- **Large files** [core] — Reads return the first 1 MB with `truncated`; the panel then streams the whole file. Up to 64 MB / 1,200,000 lines shown highlighted; larger files use a worker-backed plain viewer (pages of 32 rows, 5,000,000 rows max, 1 MB per line, 1,024 columns, 256 MB unless "Load anyway"). Status "<n> lines · <size>". Notices "This file is empty.", "Showing the first 1,024 columns. Source and Save retain every column.". Large copy "File ready to copy. Press Copy again.".
  - Driven: no
  - Source: apps/web/src/components/files/LargeFilePreview.tsx, apps/web/src/components/files/LargeTextViewer.tsx

- **CSV/TSV tables** [common] — Delimiter detection ("," vs ";", "sep=" line), header row, virtualized table (29px rows), Cmd/Ctrl+A then copy copies the whole file.
  - Driven: no
  - Source: apps/web/src/components/files/DelimitedTablePreview.tsx, apps/web/src/components/files/VirtualTablePreview.tsx

- **Images, video, audio, fonts** [common] — Images (.png .jpg .gif .svg .webp .avif .heic .tiff …): "Zoom out", "%", "Zoom in", "Fit image", "Actual image size", 5%–800%, TIFF/HEIF decoded in a worker (32 MP limit). Video player ("Unable to load video."). Audio waveform player ("Play <name>", "Unable to load audio."). Fonts: specimen "Font preview" with "The quick brown fox jumps over the lazy dog." (10 MB limit).
  - Driven: no
  - Source: apps/web/src/components/files/PreviewImageContent.tsx, apps/web/src/components/files/AudioPreview.tsx, apps/web/src/components/files/FontViewer.tsx

- **HTML preview** [common] — .html/.htm render in a sandboxed iframe (scripts and forms allowed, never same-origin). "Open file in preview browser" opens it in the built-in browser ("Unable to open file in browser").
  - Driven: no
  - Source: apps/web/src/components/files/BrowserDocumentFrame.tsx, apps/web/src/browser/openFileInPreview.ts

- **PDF viewer** [common] — "<n> / <count> pages", "Previous page"/"Next page", zoom 25%–300% in 25% steps, "Fit width", "Save file", "Find in PDF". 2,000-page limit ("Preview limited to 2,000 pages. Save this PDF to read it in full."). Password prompt "This file requires a password." / "Unlock" ("Incorrect password. Try again.").
  - Driven: no
  - Source: apps/web/src/components/files/PdfViewer.tsx, apps/web/src/components/files/FilePasswordPrompt.tsx

- **Office, notebooks, EPUB, Mermaid, archives, SQLite** [niche] — docx/xlsx/pptx/odt/ods/odp/rtf up to 50 MB with page/slide/sheet navigation and notices ("Cell values only. Charts, images, and formatting are not shown."); .ipynb (v4, 500 cells, "Saved outputs only. Code is never executed.", 20 cells per page); EPUB reader with chapters and narration; Mermaid diagrams (refuses unsafe diagrams); zip/tar/gz/dmg listing ("Archive contents", 2048 entries, 10 MB per entry); SQLite browser (50 rows per page, "Read-only. Up to 50 columns and 1,024 characters per cell.").
  - Driven: no
  - Source: apps/web/src/components/files/OfficeViewer.tsx, apps/web/src/components/files/NotebookPreview.tsx, apps/web/src/components/files/EpubViewer.tsx, apps/web/src/components/files/BinaryViewer.tsx

- **Binary and failure states** [common] — Unknown binaries: "No preview for this file" + "Save it to open in an app that supports <ext> files.". Read errors: "The path is a directory or special file, not a regular file.", "The requested path is outside the workspace.", "The file could not be accessed or read. It may be missing or inaccessible.", with "Attempted path <path>". Non-UTF-8: "This file is not UTF-8 text. Open it in another app to view its contents.". Access gating "Checking file access...", "This connection cannot read host files.". Loading spinner "Loading file"; failure "Try again".
  - Driven: no
  - Source: apps/web/src/components/files/filePreviewMode.ts, apps/web/src/components/files/previewFailureMessages.ts, apps/web/src/components/files/fileSurfaceChrome.tsx

- **Host files outside the workspace** [common] — Absolute links to files outside the workspace open read-only without the explorer; host folder links open an explorer rooted there.
  - Driven: no
  - Source: apps/web/src/components/files/FilePreviewPanel.tsx

- **Go to file picker** [core] — `filePicker.toggle` `mod+p` ("File Picker: Toggle"); also palette "Go to file". Dialog "Search files…" listing results under the project name with icon, file name and path; footer "↑↓ Navigate", "Enter Open file", "Esc Back". Fuzzy subsequence match with highlights; empty query shows files by frecency; limit 200, 120ms debounce; server index cap 25,000 entries. States "Indexing workspace files…", "Searching workspace files…", "No matching files.", "No files found.", "Open a project to search its files.". Picking opens a kept tab.
  - Driven: yes (42-file-picker.png)
  - Source: apps/web/src/components/files/ProjectFilePicker.tsx, apps/web/src/components/files/ProjectFilePicker.logic.ts

- **Attachment preview** [common] — Chat attachments open in the same viewers as `attachment:<id>` tabs with breadcrumb "Attachment › name › size" and actions Copy contents, Reveal, "Save file", "Add to chat", "Remove from draft", "Close".
  - Driven: no
  - Source: apps/web/src/components/files/AttachmentFilePreview.tsx

- **Filesystem RPCs** [core] — `projects.listEntries`, `projects.searchEntries`, `projects.readFile` (1 MB, `{contents, byteLength, truncated, readOnly}`), `projects.writeFile` (creates parents, refuses escaping symlinks and .git paths), `filesystem.browse`, `filesystem.getMetadata`; downloads via signed asset URLs.
  - Driven: no
  - Source: packages/contracts/src/project.ts, apps/server/src/workspace/WorkspaceFileSystem.ts

## Browser preview

- **Browser surface** [core] — A "Browser" tab in the right panel (letter B in the "+" menu and launcher; split chevron "Open browser in a profile" or a profile submenu when several profiles exist). Many browser tabs per thread. Tab title is the page title (observed "Demo Server"), else the host, else "Browser"; icon is the favicon. Browser tab context menu adds "Duplicate" and "Mute tab"/"Unmute tab"; tabs playing sound get "Mute <title>"/"Unmute <title>". Unavailable: "Only available in the desktop app." / "Browser previews are only available in the <app> desktop app.".
  - Driven: yes (27-browser-page.png, 12-add-panel-surface-menu.png)
  - Source: apps/web/src/components/RightPanelTabs.tsx, apps/web/src/components/preview/addBrowserSurface.ts

- **Availability gating** [common] — Without preview scope: "Pair this client again with preview access to control browser previews.". No runtime: "Preview is only available in the <app> desktop app.". Desktop tab seen from web: "This tab is open in the <app> desktop app.". Popped-out thread: "This browser tab is in the main window" / "Return to main window to view browser". `preview.toggle` without preview: toast "Preview is desktop-only".
  - Driven: no
  - Source: apps/web/src/components/preview/PreviewPanel.tsx, apps/web/src/shortcuts/chatRouteCommands.ts

- **Runtimes: desktop webview vs server-streamed Chromium** [core] — Each tab is "desktop" (Electron webview) or "server" (headless Chromium on the environment host, streamed). Web clients always use server tabs. Move action ("Open in the environment's browser" / "Open in <env>'s browser" / "Open on this computer") reopens the URL, viewport and profile in the other runtime and closes the old tab ("Unable to move the browser tab"). First server tab downloads ~120 MB of Chromium; `<cli> browser setup` installs Linux sandbox, libraries and fonts.
  - Driven: yes (web client used a server tab, 27-browser-page.png)
  - Source: apps/web/src/browser/previewRuntime.ts, apps/server/src/preview/ServerBrowserStream.ts, apps/server/src/cli/browser.ts

- **Server stream and control** [core] — JPEG frames over a WebSocket (`/api/preview-stream`) onto a canvas. Control bar status: "Connecting...", "Read-only", "You have control", "Agent has control", "Another viewer has control", "Watching"; button "Take control" / "Release control". Input proxy "Browser page" ("Press Shift+Escape to leave the browser page.") forwards keys, IME, paste, pointer, wheel. Page copy toast "The page copied text" + "Copy". Native selects open as an in-app menu; file chooser "The page asks for files." with "Cancel"/"Choose files"; JS/auth dialogs "Browser dialog" with "Dismiss"/"Accept" ("Take control to respond."); downloads toast "Downloaded <file>" + "Save". No frame in 10s: "The server's browser loaded this page but is not drawing it. Try reloading, or open the page in a browser on this computer.". Host setup errors show a command (`sudo npx <cli> browser setup`) and "Try again"; 3 auth refusals: "Browser connection was refused." + "Reconnect".
  - Driven: yes ("Connecting..." then "You have control" / "Release control", 27-browser-page.png)
  - Source: apps/web/src/browser/ServerBrowserSurface.tsx, packages/client-runtime/src/preview/serverBrowserStream.ts

- **Toolbar** [core] — Row 40px (28px inline): "Back", "Forward", "Refresh" (becomes "Stop" while loading), optional profile badge, address field, "Annotate preview" (desktop), camera (desktop), "Float preview over chat", "Preview menu" (tooltip "More"). 2px loading bar. Back/Forward disabled without history; Refresh disabled when idle or without control. Mouse thumb buttons navigate.
  - Driven: yes (27-browser-page.png)
  - Source: apps/web/src/components/preview/PreviewChromeRow.tsx

- **Address bar** [core] — "Search or enter URL". Focus selects all; Enter submits; Escape reverts. Loopback hosts (localhost, 127.0.0.1, 0.0.0.0, [::1], *.localhost) default to http://, other hosts to https://; host:port, IPs and dotted hosts are URLs; text with spaces is a search. Rejects about:, blob:, chrome:, data:, file:, ftp:, javascript:, mailto:, sms:, ssh:, tel:, view-source:, ws:, wss: ("Could not open this address" / "Enter an http or https URL."). URL ≤2048, title ≤512 chars.
  - Driven: yes (typed localhost:4801 → http://localhost:4801/, 27-browser-page.png)
  - Source: packages/shared/src/preview.ts, apps/web/src/components/preview/PreviewView.tsx

- **Search engine** [common] — Setting `browserSearchEngine` default "duckduckgo"; options DuckDuckGo, Google, Bing, Brave Search, Kagi, Ecosia, Custom (`browserCustomSearchUrl` with %s; invalid falls back to DuckDuckGo: "Enter an http or https URL containing %s. Searches use DuckDuckGo until then.").
  - Driven: no
  - Source: packages/shared/src/preview.ts, apps/web/src/components/settings/IntegrationsSettings.tsx

- **Open in system browser** [core] — Icon inside the right end of the URL field (hover/focus), "Open in system browser". Remote loopback URLs are rewritten to a reachable route (port forward or private address).
  - Driven: yes (button present, 27-browser-page.png)
  - Source: apps/web/src/components/preview/PreviewChromeRow.tsx, apps/web/src/browser/useOpenInSystemBrowser.ts

- **More menu** [core] — "Find on page" (when possible), "Hard reload", "Open DevTools" (desktop), "Open separate preview window" (desktop), move item, "Show device toolbar"/"Hide device toolbar", "Appearance ›" (System/Light/Dark), "Zoom" row ("Zoom out", "100%", "Zoom in", "Reset zoom"), "Profile: Default", "Clear cookies", "Clear cache". Server-tab failures: "Unable to change the browser tab".
  - Driven: yes (28-browser-preview-menu.png, 32-browser-appearance-submenu.png)
  - Source: apps/web/src/components/preview/PreviewMoreMenu.tsx

- **Zoom** [common] — Levels 25, 33, 50, 67, 75, 80, 90, 100, 110, 125, 150, 175, 200, 250, 300, 400, 500%. Keys when the preview has focus: `mod+=`/`mod++` in, `mod+-` out, `mod+0` reset. A percentage pill shows for 1500ms after a change.
  - Driven: yes (zoom row seen, 28-browser-preview-menu.png)
  - Source: packages/contracts/src/preview.ts, apps/web/src/components/preview/ZoomIndicator.tsx

- **Preview keys** [common] — `preview.refresh` `mod+r`, `preview.focusUrl` `mod+l`, `preview.find` `mod+f` (all when previewFocus), `preview.toggle` `mod+shift+j` toggles the browser for the thread. Keybindings group "Preview & diff".
  - Driven: no
  - Source: packages/shared/src/keybindings.ts

- **Find on page** [common] — Bar "Find in page" with "n/total", next/previous. Desktop-rendered loaded pages only; else toast "Find on page isn't available for this page". Palette "Find on page in browser".
  - Driven: no (web client)
  - Source: apps/web/src/components/preview/PreviewFindBar.tsx

- **Empty state (new tab page)** [core] — Idle tab with nothing to show: "No preview yet" / "Type a URL above, or run a dev script. Local servers this thread starts will show up here automatically.". Otherwise "Recently used" (up to 8, favicon, title, "<label> · <relative time>", remove "Remove <url> from history") and "Local servers" (cards with process name or "Listening" and "host:port"; footer "Select a live local server to open it in this browser tab.").
  - Driven: yes (26-browser-empty-state.png)
  - Source: apps/web/src/components/preview/PreviewEmptyState.tsx

- **Unreachable page** [core] — "This site can't be reached", "<host>: <message>.", error code; "Details"/"Hide details" ("Try:" Checking your connection; Confirming the dev server is running; Checking the proxy and the firewall), move button, "Reload". Messages: ERR_CONNECTION_REFUSED "Connection refused", ERR_NAME_NOT_RESOLVED "DNS address could not be found", ERR_CONNECTION_TIMED_OUT "Connection timed out", ERR_CERT_AUTHORITY_INVALID "Certificate authority is not trusted", ERR_TOO_MANY_REDIRECTS "Too many redirects", ERR_SOCKS_CONNECTION_FAILED "Could not reach this port on the environment", else "Network error".
  - Driven: no
  - Source: apps/web/src/components/preview/PreviewUnreachable.tsx, apps/web/src/components/preview/errorCodeMessages.ts

- **Device toolbar** [core] — "Show device toolbar" adds a 38px toolbar ("Browser device toolbar"): "Dimensions", preset select "Responsive" + group "Standard" (iPhone SE 375×667, iPhone XR 414×896, iPhone 12 Pro 390×844, iPhone 14 Pro Max 430×932, Pixel 7 412×915, Samsung Galaxy S8+ 360×740, Samsung Galaxy S20 Ultra 412×915, iPad Mini 768×1024, iPad Air 820×1180, iPad Pro 1024×1366, Surface Pro 7 912×1368, Surface Duo 540×720, Galaxy Z Fold 5 344×882, Asus Zenbook Fold 853×1280, Samsung Galaxy A51/71 412×914, Nest Hub 1024×600, Nest Hub Max 1280×800), "Viewport width"/"Viewport height" inputs, "Lock viewport aspect ratio", "Rotate viewport", "Close device toolbar". Dimensions 240–3840, area ≤3840×2160. Edge and corner resize handles (arrow keys 10px, Shift 50px). Oversized viewports scale down to fit.
  - Driven: yes (30-browser-device-toolbar.png, 31-browser-device-presets.png)
  - Source: apps/web/src/browser/BrowserDeviceToolbar.tsx, packages/shared/src/previewViewport.ts

- **Appearance per tab** [common] — "Appearance" radio System/Light/Dark sets prefers-color-scheme for the tab.
  - Driven: yes (32-browser-appearance-submenu.png)
  - Source: apps/web/src/components/preview/PreviewMoreMenu.tsx

- **Floating preview (mini player)** [core] — "Float preview over chat" closes the panel and floats the tab over the chat ("Floating browser preview"). Hover pill: "Open preview in right panel", "Pop preview into separate window", "Close floating preview". Draggable, 8 resize handles, keeps aspect ratio; default 320×320, min 240×150, 12px gap; avoids the composer and details card. Opens automatically when an agent opens a browser or when the right panel closes with "Auto-show floating preview" on (default).
  - Driven: yes (29-browser-float-mini-player.png)
  - Source: apps/web/src/components/preview/ThreadPreviewMiniPlayer.tsx, apps/web/src/previewMiniPlayerStore.ts

- **Separate preview window (PiP)** [common] — Desktop: always-on-top window "Preview · <title>", 480×320 (min 240×160). Web server tabs: browser Picture-in-Picture from the canvas (max 1280×1280, view-only).
  - Driven: no
  - Source: apps/desktop/src/preview/Manager.ts, apps/web/src/browser/serverPictureInPicture.ts

- **Annotations sent to the agent** [core] — Desktop only. "Annotate preview" overlays tools "Select" (V), "Region" (R), "Draw" (D), "Erase" (E); editor "Describe the change…" with "Attach" (Enter) or send (Cmd/Ctrl+Enter); optional live style edits (font, colours, spacing, size). Produces a composer chip "Preview annotation" plus image `preview-annotation-<id>.png` with element selectors, regions, strokes and style changes.
  - Driven: no (desktop only)
  - Source: apps/desktop/src/preview/PickPreload.ts, apps/web/src/lib/previewAnnotation.ts

- **Screenshot and recording** [common] — Desktop camera "Capture screenshot" ("Screenshot · Shift-click to record"): toast "Screenshot saved" with "Attach to chat", "Copy path", reveal. Shift-click records ("Stop recording", red dot); "Recording saved". Settings: frame rate 30/60 fps (default 30), "Show key presses in recordings", "Show mouse presses in recordings".
  - Driven: no (desktop only)
  - Source: apps/web/src/components/preview/PreviewView.tsx, apps/web/src/browser/browserRecording.ts

- **Agent-driven browsing** [core] — MCP tools `preview_status`, `preview_open`, `preview_navigate`, `preview_resize`, `preview_set_appearance`, `preview_snapshot` (accessibility tree with refs), `preview_act` (click/type/hover/select/drag), `preview_evaluate` (≤64 KB), `preview_wait_for`, `preview_dialog`, recording start/stop, list, close. Setting "Agent browser access" (default on; per-project override). Agent cursor overlay with click ripple; agent-opened tabs are revealed floating.
  - Driven: no
  - Source: apps/server/src/mcp/toolkits/preview/tools.ts, apps/web/src/components/preview/AgentBrowserCursor.tsx

- **History and favicons** [common] — Visits per project (50 per project, 20 projects; incognito excluded; credentials stripped; loopback hosts deduped as "localhost") in IndexedDB/localStorage `<app>:browser-history:v1`. Favicons cached (`<app>:browser-favicons:v1`, 40 entries); public hosts fall back to a favicon service.
  - Driven: no
  - Source: apps/web/src/browserHistoryStore.ts, apps/web/src/browserFaviconStore.ts

- **Profiles and cookie import** [common] — "Default" and "Incognito" plus up to 24 user profiles (names ≤48). Settings row "Browser profiles" with "Add profile" ("Blank profile", "Import from" Chrome/Chromium/Edge/Brave/Vivaldi/Opera/Arc/Helium/Firefox/Safari), rename, "Set as default", "Clear cookies and cache", "Remove profile and data" (confirm dialogs). Profile fixed per tab.
  - Driven: yes (settings row only, 34-settings-browser.png)
  - Source: apps/web/src/components/settings/IntegrationsSettings.tsx, apps/web/src/components/settings/BrowserImportWizard.tsx

- **Browser settings page** [common] — /settings/browser: "Applying settings for <All projects> across <All environments>"; "Agent access" → "Agent browser access"; "Browsing" (desktop-only rows marked "Only available in the desktop app."): "Browser profiles", "Open links in" (default "Your default browser"; "Hold ⌘ or Ctrl while clicking a link to open it in your default browser either way."), "Auto-show floating preview" (on), "Search engine"; Advanced "Default browser viewport" (Fill panel), "Default browser zoom" (100%), "Default browser appearance" (System); "Recordings".
  - Driven: yes (34-settings-browser.png)
  - Source: apps/web/src/components/settings/IntegrationsSettings.tsx, packages/contracts/src/settings.ts

- **Links into the app browser** [core] — With "Open links in" set to the app, http(s) links in chat and terminal open in the thread's browser; any modifier or middle-click goes to the system browser. Terminals get a `BROWSER` script (`<cli> browser open <url>`) on Linux. HTML/PDF files open from file links and the file viewer.
  - Driven: no
  - Source: apps/web/src/browser/browserLinkTarget.ts, apps/web/src/browser/useOpenLink.ts

- **Desktop webview prompts** [niche] — Permission prompts ("<origin> wants to use your camera and microphone", location, clipboard) with "Allow"/"Block"; "Leave this page?"; "Open this <protocol> link?"; untrusted certificate "Trust and Remember"; popups become tabs; crash auto-recovery (3 tries in 30s).
  - Driven: no (desktop only)
  - Source: apps/desktop/src/preview/Manager.ts, apps/desktop/src/preview/BrowserSession.ts

- **Preview RPCs** [core] — `preview.open`, `preview.resize`, `preview.adjust`, `preview.close`, `preview.list`, `preview.clearProfile`, `preview.reportProfiles`, `preview.reportStatus`, `preview.stopLocalServer`; subscriptions `subscribePreviewEvents` (opened, navigated, resized, failed, closed with revision) and `subscribeDiscoveredLocalServers`. Tab ids `tab_<base36>`.
  - Driven: no
  - Source: packages/contracts/src/preview.ts, packages/client-runtime/src/state/preview.ts

## Open in editor

- **Open-in-editor split button** [core] — In the thread details card ("Open in Zed" observed) and the file viewer toolbar ("Open file in preferred editor"). Group aria "Open in editor". Primary reads "Open in <Editor>" ("Open in editor" when none). Chevron "Choose editor" lists installed editors with icons; the preferred one shows the ⌘O hint (observed "Zed ⌘O", "Finder"). Picking from the toolbar only sets the preference. Empty: "No installed editors found". Screen readers hear "Opened in <Editor>". Disabled without a path or operate permission. Shown only when the thread runs on this computer or can be opened remotely.
  - Driven: yes (02-details-card.png, 25-file-choose-editor-menu.png)
  - Source: apps/web/src/components/chat/OpenInPicker.tsx, apps/web/src/components/chat/OpenInPicker.logic.ts

- **Supported editors and detection** [core] — Picker order: Cursor, Trae, Kiro, VS Code, VS Code Insiders, VSCodium, Zed, Antigravity, Devin, IntelliJ IDEA, Aqua, CLion, DataGrip, DataSpell, GoLand, PhpStorm, PyCharm, Rider, RubyMine, RustRover, WebStorm, File Manager. Launch styles: `--goto file:line:col` (VS Code family, Cursor, Trae, Kiro, Antigravity, Devin), direct path (Zed, file manager), `--line/--column` (JetBrains, 0-based column, project root passed). Server checks commands on PATH, caches 60s. File manager is Finder / File Explorer / Files (xdg-open). Errors "Editor command not found: X", "Unknown editor: X", "X cannot open a path containing line breaks or double quotes".
  - Driven: no (only Zed and Finder installed here)
  - Source: packages/contracts/src/editor.ts, apps/server/src/process/externalLauncher.ts

- **Preferred editor and Mod+O** [core] — Preference in localStorage `<app>:last-editor`, updated on every pick. `editor.openFavorite` `mod+o` ("Editor: Open Favorite") clicks the visible open-in button, else opens the chat's folder. Errors "Cannot open <path> because no environment is selected.", "No available editor can open <path> in environment <id>.", "This connection cannot open an editor on this environment.".
  - Driven: no
  - Source: apps/web/src/editorPreferences.ts, apps/web/src/components/chat/OpenInPickerShortcut.ts

- **Open at a line and file context menus** [common] — RPC `shell.openInEditor {cwd, editor, position?, projectRoot?, reveal?}`; `file://…#L:C` and `a.js:12` suffixes become positions. File menus everywhere offer "Open", "Reveal in Finder" (OS label), "Open with ›". Errors "Could not open in <Editor>", "Could not open file", "Unable to reveal file".
  - Driven: yes (15-diff-file-context-menu.png, 24-file-tree-context-menu.png)
  - Source: apps/web/src/fileContextMenu.ts, apps/web/src/diffFileActions.ts, apps/web/src/editorLabels.ts

- **Remote editor links** [niche] — For threads on another machine, only VS Code family, Cursor, Zed and JetBrains are offered, via `vscode://vscode-remote/ssh-remote+host/path`, `zed://ssh/user@host/path`, `jetbrains://gateway/ssh/…`. One-time hint "Opens over SSH. Needs your key on <environment>"; unavailable "No SSH route to <environment>".
  - Driven: no
  - Source: apps/web/src/remoteOpen.ts

## Project scripts (actions) and dev servers

- **Project actions control** [core] — Split button in the details card: primary "Run <name>" (observed "Run Echo", play icon), chevron "Script actions" listing scripts with icon, label and shortcut, a hover gear "Edit <name>", and "Add project script". Labels add " (setup)", " (on settle)". With no scripts the row reads "Add project script". Primary is the last-run script for the project (`<app>:last-invoked-script-by-project`). Without terminal permission: "Pair this client again with permission to run terminal commands.".
  - Driven: yes (02-details-card.png, 47-project-actions-menu.png)
  - Source: apps/web/src/components/ProjectScriptsControl.tsx, apps/web/src/projectScripts.ts

- **Add/Edit Action dialog** [core] — "Add Action" / "Edit Action", "Actions are project-scoped commands you can run from the top bar or keybindings.". Fields: "Name" (placeholder "Test") with icon picker (Play, Test, Lint, Configure, Build, Debug), "Keybinding" ("Press shortcut"; "Press a shortcut. Use Backspace to clear. Shortcuts are environment-wide. Projects using the same action share its shortcut."), "Command" (placeholder "bun test"), "Preview URL (optional)" (placeholder "http://localhost:5173"; "Open this URL in the in-app preview when this action runs."), checkboxes "Run automatically on worktree creation", "Wait for it to finish before the agent starts", "Run in the thread's worktree when the thread settles", "Stop this action when the thread settles", "Open preview automatically when this action runs". Buttons "Cancel", "Save action"/"Save changes". Delete: `Delete action "<name>"?` / "This action cannot be undone.". Errors "Name is required.", "Command is required.". One setup and one settle script per project.
  - Driven: yes (45-add-action-dialog.png; saved "Echo" / "echo foo")
  - Source: apps/web/src/components/projectScriptEditor.tsx, apps/web/src/projectScripts.ts

- **Running a script** [core] — Runs in a drawer terminal, reusing an idle one (not busy, not a panel terminal), and opens the drawer. Folder: worktree, else project root; env `<APP>_PROJECT_ROOT`, `<APP>_WORKTREE_PATH`. The command is typed with a leading space (kept out of history). With a preview URL and auto-open, the URL opens in the browser. Per-script shortcut command `script.<id>.run` ("Run Script: <Name>"), id 1–24 chars `^[a-z0-9][a-z0-9-]*$`. Error `Failed to run script "<name>".`.
  - Driven: yes (46-run-project-script.png: drawer opened; the echoed output was not visible on reattach)
  - Source: apps/web/src/components/chat/useChatTerminalActions.ts, packages/shared/src/projectScripts.ts

- **Setup and settle scripts** [common] — Setup (`runOnWorktreeCreate`) runs on the server after a new worktree is created; the agent starts in parallel unless "Wait for it to finish" (async:false). Settle (`runOnSettle`) runs in the worktree each time the thread settles; `stopOnSettle` stops the action's terminal. Link-started threads with less than full access skip setup. Completion detected by a random marker; idle after 3s of quiet.
  - Driven: no
  - Source: apps/server/src/project/ProjectSetupScriptRunner.ts

- **Project file scripts import** [common] — A project-root JSON file (`<cli>.json`) declares up to 50 scripts (name, command ≤4096 chars, icon, runOnWorktreeCreate, runOnSettle, stopOnSettle, async, previewUrl, autoOpenPreview). Not-yet-added scripts appear in the menu under "From <cli>.json" with an import icon; settings offer "Import scripts". Invalid file: "<cli>.json is invalid".
  - Driven: no
  - Source: packages/contracts/src/<app>ProjectFile.ts, apps/web/src/components/settings/ProjectActionsSettings.tsx

- **Project actions settings** [common] — "Default actions" ("Inherited by every project on this environment unless overridden.") and per-checkout "Actions" ("Runs in this checkout or its worktree, with an optional shortcut."); empty "No actions configured."; badges "setup", "on settle", "preview · desktop only".
  - Driven: no
  - Source: apps/web/src/components/settings/ProjectActionsSettings.tsx, apps/web/src/components/settings/ProjectActionsList.tsx

- **Local server discovery** [core] — The server scans listening TCP ports every 3s (lsof, /proc fallback, Windows APIs) and attributes each to a thread through `<APP>_THREAD_ID` inherited by terminal and agent children. Agent MCP servers and DevTools ports are excluded. Configured preview URLs are HTTP-probed (1s timeout, 15s cache). `<APP>_PORT_DISCOVERY=0` disables scanning. Loopback only, ≤32 entries.
  - Driven: no (the demo server was started outside the app, so it was not attributed to the thread and the Servers row did not appear)
  - Source: apps/server/src/preview/PortScanner.ts, apps/web/src/portDiscoveryState.ts

- **Servers list** [core] — Details card section "Servers", hidden when empty. Rows "localhost:<port>" with subline "Forwarded to :<port> · Agent|Terminal · <process>"; 4 shown, "Show N more"/"Show less". Click opens in the thread's browser; ⌘/Ctrl- or middle-click opens the system browser ("Open in the browser panel. ⌘-click / Ctrl-click for your browser."). Hover actions: forward toggle ("Forward to this machine, for any app here") and "Stop server" (SIGTERM, then SIGKILL after 3s to the process group). Stop errors "This server is no longer running.", "This server shares a process group with <app>, an agent, or a terminal shell, so it can't be stopped on its own.".
  - Driven: no (see above)
  - Source: apps/web/src/components/chat/ThreadServersPanel.tsx, apps/web/src/components/preview/openDiscoveredPort.ts

- **Port forwarding** [common] — Desktop forwards a remote environment's port to local loopback through a WebSocket tunnel. Command palette "Forwarded ports" ("Forward localhost:<port>", "Forward port <n> from <env>", per-forward "Open in browser", "Copy address", "Stop forwarding"); toast "Forwarded port <port>" / "Apps on this machine reach it at localhost:<localPort>.". Setting "Preview tunnel" ("Allow the preview tunnel") default on.
  - Driven: no (desktop and remote only)
  - Source: apps/web/src/components/CommandPalettePortForwardItems.tsx, apps/web/src/state/portForwards.ts, apps/server/src/preview/PreviewTunnel.ts

## Keybindings and usage

- **Panel keybindings (defaults)** [core] — `sidebar.toggle` mod+b; `workspace.focusNext` f6 / mod+f6, `focusPrevious` shift+f6 / mod+shift+f6; `rightPanel.toggle` mod+alt+b; `rightPanel.toggleMaximized` mod+alt+e; `threadPanel.toggle` mod+shift+b (!terminalFocus); `rightPanel.new` mod+t (rightPanelOpen && !terminalFocus); `rightPanel.close` mod+w (!terminalFocus); `view.reopenClosed` mod+shift+t; `diff.toggle` mod+d (!terminalFocus); `preview.toggle` mod+shift+j; preview refresh/focusUrl/zoom/find (previewFocus); `editor.openFavorite` mod+o; `terminal.toggle` mod+j; split mod+d, splitVertical mod+shift+d, new mod+n, close mod+w (terminalFocus); previous/next cmd+shift+[ ] (Mac) or ctrl+alt+[ ] (others); `filePicker.toggle` mod+p; `projectSearch.toggle` mod+shift+f; `usage.open` mod+u. Rebindable in settings with `when` expressions (identifiers, !, &&, ||, parentheses; context keys terminalFocus, previewFocus, rightPanelOpen, editableFocus, isMac and more; max 256 rules). Observed tooltips: "Toggle right panel (⌥⌘B)", "New Terminal (⌘N)", "Hide Terminal (⌘J)".
  - Driven: partly (⌘P file picker, 42-file-picker.png; tooltips)
  - Source: packages/shared/src/keybindings.ts, packages/contracts/src/keybindings.ts, apps/web/src/components/settings/KeybindingsSettings.logic.ts

- **Focus areas (F6)** [common] — F6 / Shift+F6 cycle focus between sidebar, chat, terminal drawer ("Terminal") and right panel.
  - Driven: no
  - Source: packages/shared/src/keybindings.ts, docs/user/keyboard-focus.md

- **Usage page** [common] — /usage (`usage.open` mod+u; sidebar footer chart icon) opens a full-size dialog: breadcrumb "Usage / All environments ▾ / All providers ▾", metric tabs "Cost", "Tokens", "Limits" (keys c, t, l), "Refresh limits", "Close". First visit asks "Show agent usage?" / "<app> reads these from each agent, system-wide. Pick which agents to allow." with per-provider switches ("Claude" "Session history and sign-in", "Codex" "Session history") and "Don't allow" / "Allow". Period keys day mod+shift+1, week mod+shift+2, month and quarter mod+shift+3/4 (mod+alt+3/4 on Mac). Copy "No activity in this window.", "Model prices".
  - Driven: yes (43-usage-page.png; consent not granted)
  - Source: apps/web/src/components/usage/UsagePage.tsx

- **Host pressure warning** [common] — Sidebar footer warning button "<machine> is overloaded" (several: "<n> machines are overloaded"). Popover explains each pressure kind (CPU, memory, disk; "Its CPU is overloaded (load …"), lists the heaviest agents per machine with usage in memory or cores, links to their threads and offers "Move" (hand off to another machine) and "Force stop" ("Force stopping..."). Dismiss options "Dismiss notice": "Until it clears", "For 1 hour", "Until tomorrow". Per-thread note in the sidebar: "Using <usage> while this machine is overloaded. Stopping it helps the rest.".
  - Driven: yes (button seen in 00-home.png; popover not captured, the warning cleared before it was clicked)
  - Source: apps/web/src/components/sidebar/SidebarHostPressureWarning.tsx, apps/web/src/components/sidebar/SidebarThreadHostPressure.tsx

## Not covered

- Desktop-only behaviour was read from code, not driven: browser annotations, screenshots and recording, DevTools, find on page, native picture-in-picture window, webview permission prompts, cookie import, default-browser handling, port forwarding, native file drag.
- Narrow-window sheet layout (≤980px and ≤760px) and panel resizing by drag; the test browser viewport was fixed at 1280×577.
- Rows of the details card that need a running thread or remote data: pull request and issue rows, lineage and side chats, agent tasks, automations, context window, Servers list (no server was attributed to the draft thread).
- Proactive panels, turn and tool-call diffs, reopen-closed-tab, terminal find, terminal link clicks, terminal context chips, file line comments and autosave writes (editor seen, no edit typed).
- Specialised viewers (PDF, office, notebooks, EPUB, archives, SQLite, fonts, audio, video, images) and large-file streaming.
- Pull request, linked items, issue, subagent, side chat, workflow-run and device panels beyond their entry points; these belong to other areas of the spec.
- Usage page content after consent (cost, tokens, limits charts) and the host-pressure popover (the warning cleared before it was opened).
- Remote environments (SSH, Tailscale), remote editor links and the preview tunnel.

## Completeness check

Items that the [completeness check](README.md#completeness) found in the source and the sections above leave out.

- **Device controls rail and tools panel** [niche] — Inside the Device surface: rotate (Portrait, Landscape left/right, Upside down), text size (up to "Extra large"), color filter (Grayscale, protanopia, deuteranopia, tritanopia), accessibility toggles (Reduce Motion, Increase Contrast, Reduce Transparency, Show Borders, VoiceOver, Liquid Glass), overlay element frames, appearance, location (latitude/longitude, presets), push notification with alert text, privacy permissions (Contacts, Calendar, Reminders, Location, Media library, Physical activity…), launch by URL / bundle id / package name, Terminate, event log ("No events yet."), host diagnostics, "Float device over chat", "Close device panel". panels.md only covers device setup. — apps/web/src/components/device/DeviceToolsPanel.tsx, DeviceControlsRail.tsx, DeviceWorkspace.tsx
- **Device 3D viewport and foldables** [niche] — Interactive 3D phone ("Drag the screen to interact. Drag outside it or swipe with two fingers to turn."), iPhone Duo stands and hinge ("Laptop stand", "Tent stand", "Fold shape"), Android fold/unfold ("Fold command timed out."). 3D needs the H.264 stream and is off while accessibility frames are on ("3D is unavailable on this browser"). Panels (device). — apps/web/src/components/device/DevicePhoneViewport.tsx, DeviceDuoViewport.tsx, DeviceDuoControls.tsx, DeviceAndroidFoldControls.tsx, DeviceStreamView.tsx
- **Device loading and tool updates** [niche] — "Step 1 of 2: open device" / "Step 2 of 2: connect video", "Waiting for device video…"; device tools install/start states ("Installing device tools…", "Starting device tools…", "Device support could not start.", "Retrying…"); "Screenshot capture failed. Try again." Panels (device). — apps/web/src/components/device/DeviceLoadingView.tsx, DeviceHostUpdates.tsx, DeviceToolVersions.tsx
- **Workflows page: inbox, run feed, editor** [niche] — Beyond the Labs toggle and empty states the specs cover: "Questions waiting on you" inbox with filters ("Filter runs", "Filter questions", "Kind of question", "All workflows", "All kinds", "Hide skipped"), keyboard answering ("Pick with a number, then confirm with Enter, or click a choice.", "Reason (r)"), "Nothing waits on you." / "Queue clear.", "Closed elsewhere"; run feed with steps and "Only the failed step runs again; what finished before it is kept.", "may be stalled" progress; definition editor states ("Unsaved changes", "Saved and running", "Saved, but it does not run yet.", "The file changed on disk while you were editing…", "Load the file and drop my changes", "Leave without saving?", "These files do not fit together. What ran before keeps running.", "Defines no workflows"). Panels (pages) or settings (Workflows). — apps/web/src/components/workflows/WorkflowInbox.tsx, WorkflowRunFeed.tsx, WorkflowRunProgress.tsx, WorkflowDefinitionEditor.tsx, WorkflowThreadPane.tsx
- **Usage: custom model prices and model mappings** [common] — Usage page dialog "Custom model prices": per-environment rows of model id, input/output/cache rates ("USD / million tokens"; "Blank cache rates use the input price. Enter 0 for free tokens."), "Counted as" mapping one model to another (`usageModelAliases`), "Set price" / "Unpriced", "Reset to automatic", "Add model price", "Retry failed saves", mixed-environment cells, read-only access. Settings keys `usagePriceOverrides`, `usageModelAliases`. Panels (usage page). — apps/web/src/components/usage/UsagePriceOverrides.tsx, apps/web/src/components/usage/UsageModelDialog.tsx
- **Usage charts and pooled limits** [common] — Charts "Hourly/Daily processed tokens by provider" and "Hourly/Daily cost by provider", a share bar, and a pooled-limits view ("No provider on the selected environments reports subscription limits.", "Click to reveal email"). The consent dialog's per-provider read descriptions (e.g. "Reads its session history.") are also absent. Panels (usage page). — apps/web/src/components/usage/UsageProviderChart.tsx, UsageShareBar.tsx, UsageLimitsPooled.tsx, UsageAccessReads.tsx
- **Document reading size** [niche] — Paged document previews have "Decrease/Increase/Reset reading size". Office viewer errors: "Could not render this Office document.", "This document took too long to preview. Open it in another app.", "Preview limited to 1,000 pages.", spreadsheet "This workbook has no visible sheets." Panels (files). — apps/web/src/components/files/DocumentPages.tsx, files/OpenXmlOfficeViewer.tsx, files/office/WordDocument.tsx, files/office/Spreadsheet.tsx

## From the earlier maps

Facts from the feature maps written between 2026-12-17 and 2026-12-19 that the sections above do not repeat. They describe earlier builds; where they disagree with the sections above, the sections above are newer.

- **Annotation voice note** [niche] — A preview annotation can carry an optional spoken note. (from the 2026-12-17 map; apps/web/src/components/preview/PreviewAnnotationSpeech.tsx)
- **Webview crash recovery** [niche] — A crashed desktop webview is recovered. (from the 2026-12-17 map; apps/web/src/browser/webviewCrashRecovery.ts)
- **Server browser downloads** [niche] — The server-streamed browser handles page downloads. (from the 2026-12-17 map; apps/web/src/browser/ServerBrowserSurface.tsx)
- **Side chat pane actions** [common] — A side chat pane can add its result to the main chat, and can be deleted. (from the 2026-12-17 map; apps/web/src/components/chat/SideThreadPane.tsx, apps/web/src/lib/sideChatPane.ts)
- **Linked-thread pane** [niche] — A thread on a paired remote environment opens read-only until that environment is connected. (from the 2026-12-17 map; apps/web/src/components/chat/LinkedThreadPane.tsx)
- **Subagents surface tree** [common] — The Subagents tab is a tree of running subagents and workflows with status (needs approval, needs input). It can stop a subagent or workflow, open one in the panel or the main view, and lists children on remote environments. (from the 2026-12-17 map; apps/web/src/components/chat/ThreadSubagentsPanel.tsx)
- **Desktop resource telemetry** [niche] — Desktop diagnostics add power and thermal state and a per-process CPU, RSS and IO timeline. Diagnostics can open the logs folder. (from the 2026-12-17 map; apps/web/src/components/settings/ResourceTelemetryDiagnostics.tsx, apps/web/src/components/settings/DiagnosticsSettings.tsx)
- **Media actions** [niche] — Expanded media offers copy, save and open in the system viewer. (from the 2026-12-17 map; apps/web/src/components/media/MediaActions.tsx)
- **Terminal custom shell** [niche] — The integrated terminal can use a custom shell. (from the 2026-12-17 map; docs/user/terminal.md)
- **Physical Android devices** [niche] — The device panel streams physical Android devices as well as simulators and emulators. (from the 2026-12-17 map; docs/user/devices.md)
