# Feature map: secondary panels and tools (the reference app apps/web/src)

Paths are relative to `apps/web/src`. Centrality: **core** = central, used constantly; **std** = regular; **niche** = specialist or edge.

## 0. Right panel framework (core)
Per-thread tabbed workspace panel beside the chat. Surfaces: preview(browser), terminal, diff, files, file, device, pull-request, pull-requests (linked items), subagents, issue, thread (side chat/subagent), linked-thread, workflow-run.
- **Panel tabs**: add a surface from a "+" menu (Browser [per browser profile], Terminal, Files, Diff, Pull request, Linked items, Device, Subagents, Side chat); disabled entries explain why. Tab context menu: Keep open, Rename (device), Copy path, Duplicate (browser), Mute/Unmute (audible browser tab), Open in main view, Close / Close others / Close to the right / Close all / Close selected (multi-select). Scrollable tab strip. Files: `components/RightPanelTabs.tsx`, `rightPanelStore.ts` (zustand, persisted per thread key), `components/chat/RightPanelSurfaceContent.tsx` (lazy-loads each surface).
- **Layout controls**: toggle right panel, toggle terminal drawer, toggle thread details card, maximize/restore panel; shortcuts rightPanel.toggle/new/close/toggleMaximized. Mobile uses a sheet. Files: `components/chat/PanelLayoutControls.tsx`, `components/RightPanelSheet.tsx`, `components/preview/RightPanelResizeHandle.tsx`, `panelAnimations.ts`.
- **Proactive opening**: panel auto-opens Diff after a turn, Subagents when spawned, Linked PRs when created, unless the user acted since (user-action revision guard; setting "Open subagents, pull requests, and changes panels proactively"). `rightPanelStore.ts openProactive`.
- **Reopen closed view** shortcut, preview-tab vs kept-tab file mode (VS Code style). `components/ReopenClosedViewShortcut.tsx`, `closedViewStore.ts`, `reopenClosedView.ts`.

## 1. Browser / preview panel (core, desktop-first)
- **In-app browser tabs**: URL/search bar, back/forward/refresh, open in system browser, favicon, per-thread tabs, history + recent URLs. Two backends: Electron `<webview>` hosted by desktop (`browser/ElectronBrowserHost.tsx`, `browser/HostedBrowserWebview.tsx`) and a server-side headless browser streamed to canvas with input forwarding, file choosers, dialogs (auth/alert), select menus, downloads, take/release control (`browser/ServerBrowserSurface.tsx`). Files: `components/preview/PreviewView.tsx`, `PreviewChromeRow.tsx`, `PreviewPanel.tsx`, `previewStateStore.ts`, `browserHistoryStore.ts`, `browserFaviconStore.ts`.
- **Empty state / local server discovery**: lists recently used URLs and live local dev servers found by a port scanner plus project-script preview URLs; click to open. `components/preview/PreviewEmptyState.tsx`, `useDiscoveredLocalServers.ts`, `portDiscoveryState.ts`.
- **More menu**: separate preview window, device toolbar, zoom in/out/reset, find on page, hard reload, DevTools, appearance (light/dark/system color scheme), clear cookies/cache. `components/preview/PreviewMoreMenu.tsx`, `PreviewFindBar.tsx`, `ZoomIndicator.tsx`.
- **Responsive device toolbar**: device presets, width/height, lock aspect, rotate, drag-resize handles. `browser/BrowserDeviceToolbar.tsx`, `BrowserViewportResizeHandles.tsx`, `useBrowserViewportResize.ts`, `browserViewportLayout.ts`.
- **Annotate -> chat**: pick elements, regions, freehand drawings (with optional voice note) and send as annotation + screenshot to the composer. `PreviewView.tsx`, `components/preview/PreviewAnnotationSpeech.tsx`, `browser/annotationTheme.ts`, `lib/previewAnnotation.ts`.
- **Screenshot & recording**: capture screenshot (shift-click to record video, with keypress/mouse overlays, configurable fps); then Attach to chat or Copy path. `browser/browserRecording.ts`, `browser/recordingCompositor.ts`.
- **Agent-driven browsing**: agents control the shared browser; agent cursor overlay; tabs agents open auto-appear (floating or panel); controller human/agent/none. `components/preview/agentOpenedPreviews.ts`, `AgentBrowserCursor.tsx`, `browser/browserPointerStore.ts`; setting "Agent browser access".
- **Floating mini-player / PiP / pop-out window**: float preview over chat, drag/snap, pop into separate window, native PiP for server stream. `components/preview/ThreadPreviewMiniPlayer.tsx`, `previewMiniPlayerLayout.ts`, `previewMiniPlayerStore.ts`, `browser/serverPictureInPicture.ts`.
- **Link routing**: chat/terminal links open in preview or system browser (setting, Cmd-click override); local files (html/pdf) open in preview. `browser/useOpenLink.ts`, `browserLinkTarget.ts`, `browser/openFileInPreview.ts`, `components/preview/openTerminalLinkInPreview.ts`.
- **Unreachable/crash pages**: friendly "site can't be reached" with tips/reload; webview crash recovery. `components/preview/PreviewUnreachable.tsx`, `browser/webviewCrashRecovery.ts`.
- **Browser profiles & cookie import** (niche): multiple browser profiles, import cookies from Chrome/etc (Full Disk Access flow). `browser/BrowserProfileReporter.ts`, `components/settings/BrowserImportWizard.tsx`; browser defaults (viewport, zoom, search engine) in `components/settings/IntegrationsSettings.tsx`.
- **Port forwarding** (std, remote envs): forward remote ports to localhost, from servers list or command palette. `state/portForwards.ts`, `components/CommandPalettePortForwardItems.tsx`.

## 2. Terminal (core)
- **Terminal drawer under chat + terminal tabs in right panel**: per-thread PTY sessions persisted across thread switches (hidden mounted LRU). Rendered with libghostty-vt compiled to WASM (custom canvas renderer). Files: `components/ThreadTerminalDrawer.tsx`, `components/PersistentThreadTerminals.tsx`, `components/chat/ChatTerminalDrawers.tsx`, `terminal/ghostty/*`, `terminalUiStateStore.ts`, `state/terminalSessions.ts`.
- **Splits & groups**: new terminal, split horizontal/vertical (max per group), close (optional confirm), next/previous, hide. Shortcuts terminal.new/split/splitVertical/close/next/previous/toggle. `lib/cycleThreadTerminal.ts`, `lib/terminalCloseConfirm.ts`.
- **Context menu**: Add to chat (selection becomes a "terminal excerpt" chip with line range in composer), Copy, Paste; find in terminal; jump to latest; process-exited state. `lib/terminalContext.ts`, `components/chat/TerminalContextInlineChip.tsx`.
- **Link detection**: URLs and file paths (incl. file:line:col, compiler formats) clickable -> preview/file viewer/editor. `terminal-links.ts`.
- **Theme/font from app theme**. `ThreadTerminalDrawer.tsx terminalThemeFromApp`.
- **Project scripts / actions** (core): named commands with icon, keybinding, optional preview URL; run from top bar/thread details; run on worktree creation, on settle, auto-stop; run in a terminal. `components/ProjectScriptsControl.tsx`, `components/projectScriptEditor.tsx`, `projectScripts.ts`, `lib/projectScriptTerminal.ts`.
- **Provider sign-in terminal** (niche): embedded terminal for provider CLI auth. `components/settings/ProviderAuthTerminal.tsx`.

## 3. Diff / changes panel (core)
- **Scopes**: latest turn, specific turn (checkpoint), single tool call, uncommitted, branch commits list (per commit), full branch vs a chosen base ref (searchable, remote refs). Repository selector for multi-repo worktrees. `components/DiffPanel.tsx`, `lib/turnDiffTree.ts`, `lib/toolCallDiff.ts`.
- **View options**: stacked/split, line wrap, whitespace toggle, hide test files, expand/collapse all, file tree sidebar (resizable), copy path, refresh; large-diff truncation notes. Rendered with `@pierre/diffs` in a worker pool. `components/diffs/DiffFileTree.tsx`, `components/DiffWorkerPoolProvider.tsx`, `lib/diffRendering.ts`, `components/diffs/StyledDiffCodeView.tsx`.
- **Line comments -> agent**: select lines, write a review comment, it is queued into the composer as context. `components/diffs/DiffCommentAnnotation.tsx`, `components/diffs/AnnotatableCodeView.tsx`, `reviewCommentContext.ts`.
- Diff stat label in UI, setting for default file state/layout/whitespace. `components/chat/DiffStatLabel.tsx`.

## 4. Files: explorer, viewer, editor (core)
- **File explorer**: lazy tree, search files, expand/collapse all, refresh, breadcrumbs navigation, drag file into composer as mention; row actions Open in new tab, Copy path, Copy mention, Add to chat. `components/files/FileBrowserPanel.tsx`, `FileExplorerPane.tsx`, `FileBreadcrumbs.tsx`, `fileTreeDragMention.ts`, `useDirectoryEntries.ts`.
- **Code viewer/editor**: syntax highlighted (`@pierre/diffs` File/EditProvider, virtualized), editable with 500 ms debounced autosave, conflict-safe save coordinator, read-only mode for read-only connections, word wrap, copy contents, reveal line, Open in editor (OpenInPicker: VS Code/Cursor/JetBrains etc, SSH remote). `components/files/FilePreviewPanel.tsx`, `fileSaveCoordinator.ts`, `fileSaveSessions.ts`, `components/chat/OpenInPicker.tsx`.
- **Selection toolbar**: quote selection into composer, comment on selection (review comment to agent). `components/files/FileSelectionToolbar.tsx`, `fileCommentAnnotations.ts`.
- **Rendered/source toggles**: markdown (with find), mermaid, HTML (render or open in preview browser), CSV/TSV tables. `ChunkedMarkdown.tsx`, `RenderedMarkdownFind.tsx`, `MermaidViewer.tsx`, `VirtualTablePreview.tsx`.
- **Rich previews** (niche, large investment): PDF (zoom, find, pages), Office docx/xlsx/pptx (canvas spreadsheet, slides, encrypted files w/ password), EPUB (chapters, narration), Jupyter notebooks (outputs only), fonts, audio/video, images, archives/zip, SQLite DBs, disk images, large text (worker, 1 MB cap). `components/files/PdfViewer.tsx`, `OfficeViewer.tsx`, `office/*`, `EpubViewer.tsx`, `NotebookPreview.tsx`, `FontViewer.tsx`, `AudioPreview.tsx`, `BinaryViewer.tsx`, `LargeTextViewer.tsx`, `FilePasswordPrompt.tsx`.
- **Attachment preview**: open chat attachments in the panel with same viewers; save/download. `components/files/AttachmentFilePreview.tsx`, `useFileDownload.ts`.
- **Go to file** (Cmd-P) fuzzy picker and **project content search** (regex, case, whole word) dialogs. `components/files/ProjectFilePicker.tsx`, `components/search/ProjectContentSearchDialog.tsx`.

## 5. Git / source control (core)
- **Git actions control**: smart primary action (Commit, Commit & push, Push, Pull, Sync, Create PR, Publish repository, Initialize Git); commit dialog with per-file include checkboxes, auto-generated message, commit on new branch; default-branch guard; publish repo wizard (provider, visibility, protocol). `components/GitActionsControl.tsx`, `GitActionsControl.logic.ts`, `state/sourceControlActions.ts`.
- **Branch toolbar** (composer-adjacent): run-on environment selector (incl. auto balance), local vs worktree mode, branch/ref selector (search, create, switch, copy name), start worktree from remote, multi-repo worktree selection with base branch. `components/BranchToolbar.tsx`, `BranchToolbarBranchSelector.tsx`, `BranchToolbarEnvModeSelector.tsx`, `BranchToolbarEnvironmentSelector.tsx`, `BranchPicker.tsx`, `WorktreeRepositoriesControl.tsx`, `WorktreeBaseBranchPicker.tsx`.
- **Move thread to another project/folder** (niche). `components/chat/ThreadWorkspaceDialog.tsx`.

## 6. Thread details card / side info (std)
Configurable, reorderable card of blocks (toggle visibility in "Choose what to show"): Environment, Workspace (checkout/worktree), Open in editor, Project scripts, Branch & PR (with CI-fix / conflict-resolve buttons), Git actions, Repositories (per-repo diffstat, add/remove repo worktree), Changes, Servers (running dev servers: open, forward, stop), Automations (scheduled tasks: run now/pause/edit), Lineage & side chats, Agent tasks (plan checklist), Usage limits, Context window, Machine load (CPU/mem/disk pressure). `components/chat/ThreadDetailsPanel.tsx`, `ThreadDetailsCard.tsx`, `threadDetailsItems.ts`, `ThreadDetailsPrRow.tsx`, `ThreadRepositorySections.tsx`, `ThreadServersPanel.tsx`, `ThreadAutomationsPanel.tsx`, `ThreadDetailsTasks.tsx`, `ThreadDetailsUsage.tsx`, `ThreadDetailsMachineLoad.tsx`.

## 7. Agents beside the chat (std)
- **Subagents panel**: tree of running subagents/workflows with status (needs approval/input), stop subagent/workflow, open in panel or main view, remote children. `components/chat/ThreadSubagentsPanel.tsx`.
- **Side chat pane**: ask side questions in a panel tab while the main thread works; add its result to the main chat; delete. `components/chat/SideThreadPane.tsx`, `lib/sideChatPane.ts`.
- **Linked-thread pane**: read a thread on a paired remote environment (read-only until connected). `components/chat/LinkedThreadPane.tsx`.
- **Lineage control**: parent/fork/subagent navigation, merge fork back, disconnect session. `components/chat/ThreadRelationshipsControl.tsx`.
- **Thread pop-out windows**. `components/ThreadPopoutHost.tsx`, `threadPopoutStore.ts`.

## 8. Pull requests & issues (std, large)
- **PR detail panel**: tabs Summary (description edit, reviewers, labels, comments w/ filters, checks), Code (diff w/ viewed ticks, review annotations, reply/resolve, "Fix in a thread", add to review/agent), Timeline, Guide (agent-written review tour), Artifacts. Actions: checkout (local or worktree), merge/auto-merge, ready/draft, approve workflows, delete branch, revert, submit review, stack merge/rebase. `components/pullRequest/PullRequestDetailPanel.tsx`, `PullRequestSummaryTab.tsx`, `PullRequestCodeTab.tsx`, `PullRequestTimelineTab.tsx`, `PullRequestGuideTab.tsx`, `guide/*`, `PullRequestArtifactsTab.tsx`, `PullRequestActionsMenu.tsx`, `PullRequestDetailActions.tsx`, `PullRequestStackMenu.tsx`, `PullRequestReviewForm.tsx`.
- **Linked items panel** (per thread): linked PRs/issues, watch for changes, unlink, link PR dialog. `components/pullRequest/ThreadPullRequestsPanel.tsx`, `LinkPullRequestDialog.tsx`, `components/PullRequestThreadDialog.tsx`.
- **PR list page** (`/pull-requests`): search with qualifiers, filters, groups, saved views, speed actions (drag to close/merge), opens detail in shared panel. `components/pullRequest/PullRequestsPage.tsx`, `PullRequestListFilters.tsx`, `PullRequestSpeedActions.tsx`, `components/SavedViewsMenu.tsx`.
- **Issues page + issue detail** (`/issues`): multi-tracker list (assigned/opened/mentioning), detail with title/description edit, labels, assignees, comments, linked PRs, state change. `components/issue/IssuesPage.tsx`, `IssueDetailPanel.tsx`.

## 9. Device simulators (niche, heavy)
Stream iOS Simulator / Android Emulator into a panel tab with input; device list (start/stop/open), setup wizard (device hub, agent access), controls rail (rotate, light/dark, text size, screenshot, power off, 3D phone view, fold/duo postures), tools drawer (open URL/deep link, launch app, accessibility toggles, location, push notification, permissions, event log), float over chat; device sources (local, SSH, Expo, Simlock pool). `components/device/DevicePanel.tsx`, `DeviceStreamView.tsx`, `DeviceControlsRail.tsx`, `DeviceToolsPanel.tsx`, `DeviceSetup.tsx`, `components/settings/DeviceSourcesSettings.tsx`.

## 10. Pages: workflows, usage (std/niche)
- **Workflows** (`/workflows`): run inbox + questions-waiting-on-you queue with keyboard triage, run feed (steps, parallel beats, pause/resume/cancel, answer decisions with reason), TS workflow definition editor. `components/workflows/WorkflowsPage.tsx`, `WorkflowInbox.tsx`, `WorkflowRunFeed.tsx`, `WorkflowDefinitionEditor.tsx`.
- **Usage** (`/usage`): tokens/cost charts by hour/day/model/provider across environments, limit windows, custom model price overrides. `components/usage/UsagePage.tsx`, `UsageProviderChart.tsx`, `UsageLimitsPooled.tsx`, `UsagePriceOverrides.tsx`.

## 11. Logs / diagnostics (niche)
- **Diagnostics settings**: live child processes (CPU/mem, process tree, send signals), resource history charts, trace diagnostics (spans, failures, slow spans, copy trace id), open logs folder. `components/settings/DiagnosticsSettings.tsx`.
- **Resource telemetry** (desktop): power/thermal, per-process CPU/RSS/IO timeline. `components/settings/ResourceTelemetryDiagnostics.tsx`.
- **OTel export config**, **connection diagnosis** (copy diagnostics, retry), **background activity policy**, **storage cleanup** (worktrees, rotated logs, browser artifacts). `TelemetryExportSettings.tsx`, `ConnectionDiagnosisDetails.tsx`, `BackgroundActivitySettings.tsx`, `StorageSettings.tsx`.
- Sidebar host pressure warnings (out of area) and dev replay host (dev only, `components/DevReplayHost.tsx`).

## 12. Global tools and overlays (std)
- **Command palette** (Cmd-K): new thread in project, add project (folder/new repo/clone URL), go to file, search contents, find in thread/page, copy prompt link, link PR, show subagents/linked items, share with guest, restart session, open PRs/issues/workflows/usage, themes, settings, port forwards, MCP. `components/CommandPalette.tsx` (+ `CommandPalette*.tsx`).
- **Recent thread switcher** (Ctrl-Tab style hold-to-switch). `components/recentThreads/RecentThreadSwitcher.tsx`.
- **Find in thread** bar. `components/chat/ThreadFindBar.tsx`, `components/FindBar.tsx`.
- **Media lightbox**: expand image/video, draw on image, gallery nav, add to chat; media actions (copy/save/open in viewer). `components/chat/ExpandedImageDialog.tsx`, `components/media/MediaActions.tsx`; HTML render dialog `components/chat/HtmlRenderDialog.tsx`.
- **Snapshot capture** (desktop global hotkey screenshots a window into the draft). `components/desktop/SnapShotCoordinator.tsx`.
- **Notifications** (thread completed/approval needed/failed). `components/ThreadNotificationCoordinator.tsx`.
- **Guest sharing** (one-time link; guest messages need owner approval). `components/chat/GuestShareControls.tsx`, `components/guest/GuestPage.tsx`.
- **Use in another app (MCP)** dialog: expose environment to Claude/Poke etc via tunnel. `components/mcp/UseInAnotherAppDialog.tsx`.
- **Prompt links** (open a URL that starts a thread, optionally cloning repo/checking out PR). `components/promptLinks/NewThreadLinkView.tsx`.
- Misc: swipe history navigation, quit-hold overlay, GitHub star prompt. `HistorySwipeNavigation.tsx`, `QuitHoldOverlay.tsx`, `GitHubStarPrompt.tsx`.

## 13. Home / empty states (std)
No widget dashboard exists. `/` immediately opens a new draft thread in the most recent project (`routes/_chat.index.tsx`); with no projects it shows a "What should we work on?" hero with Add project / Start without a project (`components/NoProjectsHero.tsx`, `components/chat/DraftHeroHeadline.tsx` project chooser). Hosted web with no machine shows pairing instructions (`components/HostedEmptyState.tsx`). `NoActiveThreadState.tsx`, `PageEmptyState.tsx`.

## Centrality
Most central: right panel tabs framework, diff panel, terminal drawer, browser preview (+ annotate/screenshot -> chat), file explorer/viewer/editor, git actions, project scripts, thread details card, command palette.
Regular: PR detail/list, linked items, subagents/side chats, servers/port forwarding, go-to-file/content search, mini-player.
Niche/heavy: device simulators, Office/EPUB/PDF/notebook/archive viewers, workflows, usage pricing, diagnostics/telemetry, guest share, MCP, browser profiles/cookie import, snapshot hotkey.
